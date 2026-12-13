//! Processes: `bw serve`, detached helpers, the front browser's site.

use crate::api::Api;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const PATH: &str = "/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";

pub fn bw_binary() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("bw_path") {
        let p = PathBuf::from(p.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    let home = std::env::var("HOME").unwrap_or_default();
    [
        "/opt/homebrew/bin/bw".to_string(),
        "/usr/local/bin/bw".to_string(),
        format!("{home}/.local/bin/bw"),
        format!("{home}/.npm-global/bin/bw"),
    ]
    .into_iter()
    .map(PathBuf::from)
    .find(|p| p.is_file())
}

pub fn search_path() -> String {
    let home = std::env::var("HOME").unwrap_or_default();
    format!("{PATH}:{home}/.local/bin")
}

/// Starts `bw serve` on loopback if nothing listens on the port yet.
/// Returns false when `bw` is not installed.
pub fn ensure_serve(api: &Api) -> bool {
    if api.is_listening() {
        return true;
    }
    let Some(bw) = bw_binary() else {
        return false;
    };
    let mut cmd = Command::new(bw);
    cmd.args(["serve", "--hostname", "127.0.0.1", "--port"])
        .arg(api.port().to_string())
        .env("PATH", search_path())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0);
    for var in ["BW_SESSION", "BW_PASSWORD", "bwpass"] {
        cmd.env_remove(var);
    }
    let Ok(child) = cmd.spawn() else {
        return false;
    };
    crate::state::write_private("serve.pid", child.id().to_string().as_bytes());
    true
}

pub fn wait_listening(api: &Api, max: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < max {
        if api.is_listening() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(150));
    }
    false
}

/// Re-executes this binary detached (own process group, no stdio).
pub fn spawn_self(args: &[&str]) {
    let Ok(exe) = std::env::current_exe() else {
        return;
    };
    let _ = Command::new(exe)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn();
}

pub fn open_url(url: &str) {
    let _ = Command::new("/usr/bin/open").arg("--").arg(url).status();
}

// ---------------------------------------------------------------- Front site

const CHROMIUM: &[&str] = &[
    "com.google.Chrome",
    "com.google.Chrome.beta",
    "com.google.Chrome.dev",
    "com.google.Chrome.canary",
    "com.brave.Browser",
    "com.microsoft.edgemac",
    "company.thebrowser.Browser",
    "com.vivaldi.Vivaldi",
    "com.operasoftware.Opera",
    "org.chromium.Chromium",
    "at.studio.AsideBrowser",
    "ai.perplexity.comet",
];
const WEBKIT: &[&str] = &[
    "com.apple.Safari",
    "com.apple.SafariTechnologyPreview",
    "com.kagi.kagimacOS",
];

fn front_app_bundle() -> Option<String> {
    // Front-to-back list of visible apps; the Alfred window itself is skipped.
    let out = Command::new("/usr/bin/lsappinfo")
        .arg("visibleProcessList")
        .output()
        .ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    for token in text.split_whitespace() {
        let Some(asn) = token
            .strip_prefix("ASN:")
            .map(|_| token.split("-\"").next().unwrap_or(token))
        else {
            continue;
        };
        let info = Command::new("/usr/bin/lsappinfo")
            .args(["info", "-only", "bundleid", asn])
            .output()
            .ok()?;
        let text = String::from_utf8_lossy(&info.stdout);
        let bundle = text
            .lines()
            .find_map(|l| l.trim().strip_prefix("bundleID="))
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .to_string();
        if bundle.is_empty() || bundle.starts_with("com.runningwithcrayons.") {
            continue;
        }
        return Some(bundle);
    }
    None
}

/// Host of the front browser tab, when the frontmost app is a known browser.
pub fn front_site() -> Option<String> {
    // Tests running against a fixture server never inspect the user's browser.
    if std::env::var_os("BWUI_API").is_some() {
        return None;
    }
    let bundle = front_app_bundle()?;
    let script = if CHROMIUM.contains(&bundle.as_str()) {
        format!("tell application id \"{bundle}\" to get URL of active tab of front window")
    } else if WEBKIT.contains(&bundle.as_str()) {
        format!("tell application id \"{bundle}\" to get URL of front document")
    } else {
        return None;
    };
    let mut child = Command::new("/usr/bin/osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < Duration::from_millis(1500) => {
                std::thread::sleep(Duration::from_millis(20));
            }
            _ => {
                let _ = child.kill();
                return None;
            }
        }
    }
    let out = child.wait_with_output().ok()?;
    crate::model::host_of(String::from_utf8_lossy(&out.stdout).trim())
}

pub fn osascript(script: &str) -> bool {
    Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}
