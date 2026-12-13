//! Workflow settings (from Alfred's environment) and small on-disk state.
//!
//! Nothing secret is written here: only item ids, timestamps and UI state.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

#[derive(Debug, Clone)]
pub struct Settings {
    pub clipboard_secs: u64,
    pub autolock_mins: u64,
    pub lock_on_screen_lock: bool,
    pub sync_mins: u64,
    pub touchid: bool,
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

fn env_bool(key: &str, default: bool) -> bool {
    match std::env::var(key).ok().as_deref().map(str::trim) {
        Some("1" | "true" | "yes") => true,
        Some("0" | "false" | "no") => false,
        _ => default,
    }
}

impl Settings {
    pub fn load() -> Self {
        Self {
            clipboard_secs: env_u64("clipboard_secs", 30),
            autolock_mins: env_u64("autolock_mins", 60),
            lock_on_screen_lock: env_bool("lock_on_screen_lock", true),
            sync_mins: env_u64("sync_mins", 30),
            touchid: env_bool("touchid", true),
        }
    }
}

/// One fixed directory for every entry point (UI scripts, the post-window
/// Run Script, detached helpers), whatever environment Alfred passes.
pub fn state_dir() -> PathBuf {
    let base = std::env::var("BWUI_STATE_DIR")
        .ok()
        .filter(|s| !s.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
            PathBuf::from(home).join("Library/Caches/com.creamnuts.alfred.bitwarden")
        });
    if fs::create_dir_all(&base).is_ok() {
        let _ = fs::set_permissions(&base, fs::Permissions::from_mode(0o700));
    }
    base
}

pub fn write_private(name: &str, data: &[u8]) {
    let dir = state_dir();
    let tmp = dir.join(format!(".{name}.{}", std::process::id()));
    let ok = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(&tmp)
        .and_then(|mut f| f.write_all(data));
    if ok.is_ok() {
        let _ = fs::rename(&tmp, dir.join(name));
    } else {
        let _ = fs::remove_file(&tmp);
    }
}

fn read_json<T: for<'de> Deserialize<'de> + Default>(name: &str) -> T {
    fs::read(state_dir().join(name))
        .ok()
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

// ---------------------------------------------------------------- UI state

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct UiState {
    /// Which pane the window shows: list | locked | login | busy
    pub pane: String,
    pub tab: String,
    pub selected: String,
    /// Bumped on every selection/tab change; a pulse computed under an older
    /// epoch is discarded instead of overwriting newer UI.
    pub epoch: u64,
    pub reveal: bool,
    pub site: String,
    pub last_status_check: u64,
    pub rendered_at: u64,
    pub sel_totp: bool,
    pub sel_period: u64,
}

impl UiState {
    pub fn load() -> Self {
        read_json("ui-state.json")
    }
    pub fn save(&self) {
        if let Ok(b) = serde_json::to_vec(self) {
            write_private("ui-state.json", &b);
        }
    }
}

// ---------------------------------------------------------------- Usage (recency)

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Usage {
    pub items: HashMap<String, (u64, u32)>,
}

impl Usage {
    pub fn load() -> Self {
        read_json("usage.json")
    }
    pub fn record(id: &str) {
        let mut u = Self::load();
        let e = u.items.entry(id.to_string()).or_insert((0, 0));
        e.0 = now();
        e.1 = e.1.saturating_add(1);
        // Keep the file small.
        if u.items.len() > 400 {
            let mut v: Vec<_> = u.items.into_iter().collect();
            v.sort_by_key(|e| std::cmp::Reverse(e.1.0));
            v.truncate(300);
            u.items = v.into_iter().collect();
        }
        if let Ok(b) = serde_json::to_vec(&u) {
            write_private("usage.json", &b);
        }
    }
    /// Frecency score: more recent and more frequent ranks higher.
    pub fn score(&self, id: &str) -> f64 {
        let Some((ts, count)) = self.items.get(id) else {
            return 0.0;
        };
        let age_days = (now().saturating_sub(*ts)) as f64 / 86_400.0;
        let recency = if age_days < 1.0 {
            100.0
        } else if age_days < 7.0 {
            70.0
        } else if age_days < 30.0 {
            40.0
        } else if age_days < 90.0 {
            15.0
        } else {
            0.0
        };
        recency * (1.0 + (*count as f64).ln_1p())
    }
}

// ---------------------------------------------------------------- Activity

pub fn touch_activity() {
    write_private("activity", now().to_string().as_bytes());
}

pub fn last_activity() -> u64 {
    fs::read_to_string(state_dir().join("activity"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

pub fn pid_file(name: &str) -> PathBuf {
    state_dir().join(format!("{name}.pid"))
}

pub fn pid_alive(name: &str) -> bool {
    fs::read_to_string(pid_file(name))
        .ok()
        .and_then(|s| s.trim().parse::<i32>().ok())
        .is_some_and(|pid| pid > 0 && unsafe { libc::kill(pid, 0) } == 0)
}

pub fn write_pid(name: &str) {
    write_private(
        &format!("{name}.pid"),
        std::process::id().to_string().as_bytes(),
    );
}
