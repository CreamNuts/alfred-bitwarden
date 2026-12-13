#![recursion_limit = "512"]
mod api;
mod generator;
mod i18n;
mod mac;
mod model;
mod state;
mod system;
mod ui;

use crate::i18n::{tr, tr_format};
use anyhow::Result;
use api::{Api, Status, VaultStatus};
use model::{Entry, Slot, SlotAction};
use serde_json::{Value, json};
use state::{Settings, UiState, Usage, now};
use std::time::Duration;
use ui::{DetailCtx, Pane, Resp, TouchId};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().cloned().unwrap_or_default();
    let rest = &args[args.len().min(1)..];

    // Background helpers print nothing.
    match cmd.as_str() {
        "watch" => return watch(),
        "clip-clear" => return clip_clear(rest),
        "bg-sync" => return bg_sync(),
        "after" => return after(),
        _ => {}
    }

    let mut out = match run(&cmd, rest) {
        Ok(v) => v,
        Err(e) => {
            let mut r = Resp::default();
            let msg = tr_format!("Error · {e}", "오류: {e}");
            if cmd == "pulse" && arg(rest, 0) != "1" {
                ui::busy_update(&mut r, &msg);
            } else {
                match UiState::load().pane.as_str() {
                    "locked" => ui::lock_msg(&mut r, &msg, "err"),
                    "list" => ui::footer(&mut r, &msg, "err"),
                    "login" => {
                        r.text("loginBody2", msg);
                    }
                    _ => ui::busy_update(&mut r, &msg),
                }
            }
            r.into_value()
        }
    };
    // Alfred keeps action variables between pulses. Clear on success and error.
    if matches!(cmd.as_str(), "unlock" | "gen-copy") {
        out["variables"]["bwui_secret"] = json!("");
    }
    println!("{out}");
}

fn arg(rest: &[String], i: usize) -> &str {
    rest.get(i).map(String::as_str).unwrap_or("").trim()
}

fn run(cmd: &str, rest: &[String]) -> Result<Value> {
    let api = Api::from_env()?;
    let settings = Settings::load();
    if cmd != "pulse" {
        state::touch_activity();
    }
    match cmd {
        "pulse" => pulse(&api, &settings, arg(rest, 0) == "1"),
        "select" => select(&api, arg(rest, 0)),
        "tab" => tab(&api, arg(rest, 0)),
        "copy" => copy(
            &api,
            &settings,
            arg(rest, 0),
            arg(rest, 1),
            arg(rest, 2) == "close",
        ),
        "paste" => paste(arg(rest, 0)),
        "reveal" => reveal(&api, arg(rest, 0)),
        "fav" => favorite(&api, arg(rest, 0)),
        "web" => web_vault(&api, arg(rest, 0)),
        "sync" => sync(&api),
        "lock" => lock(&api),
        "unlock" => unlock(
            &api,
            &settings,
            &std::io::read_to_string(std::io::stdin())?,
            matches!(arg(rest, 0), "true" | "1"),
        ),
        "unlock-touchid" => unlock_touchid(&api, &settings),
        "forget-touchid" => forget_touchid(&api, &settings),
        "login-terminal" => login_terminal(&api),
        "recheck" => recheck(&api, &settings),
        "gen-open" => gen_open(&api),
        "gen" => gen_regen(&api, rest),
        "gen-copy" => gen_copy(&settings, &std::io::read_to_string(std::io::stdin())?),
        other => anyhow::bail!(tr_format!(
            "Unknown command ({other})",
            "알 수 없는 명령: {other}"
        )),
    }
}

// ================================================================ Dispatch

/// Renders whichever pane matches the vault's current state.
fn dispatch(api: &Api, settings: &Settings, st: &mut UiState, r: &mut Resp) -> Result<()> {
    if system::bw_binary().is_none() && !api.is_listening() {
        ui::login_update(
            r,
            tr(
                "Bitwarden CLI is missing",
                "Bitwarden CLI가 설치되어 있지 않습니다",
            ),
            [
                tr(
                    "In Terminal, run brew install bitwarden-cli",
                    "터미널에서 brew install bitwarden-cli 로 설치하고",
                ),
                tr(
                    "then bw login. Reopen this window when finished.",
                    "bw login 으로 로그인한 뒤 다시 여세요.",
                ),
            ],
            None,
        );
        st.pane = "login".into();
        r.pulse(5.0);
        return Ok(());
    }
    if !system::ensure_serve(api) || !system::wait_listening(api, Duration::from_millis(3500)) {
        ui::busy_update(
            r,
            tr(
                "Starting the Bitwarden CLI…",
                "Bitwarden 서비스를 시작하는 중…",
            ),
        );
        st.pane = "busy".into();
        r.pulse(1.0);
        return Ok(());
    }
    let status = api.status()?;
    st.last_status_check = now();
    match status.status {
        Status::Unauthenticated => {
            ui::login_update(
                r,
                tr("Sign in to Bitwarden", "Bitwarden 계정 로그인이 필요합니다"),
                [
                    tr(
                        "Self-hosted? Run bw config server <URL> first.",
                        "자체 호스팅 서버라면 먼저 bw config server <URL> 을 실행하세요.",
                    ),
                    tr(
                        "When you finish in Terminal, click Check again.",
                        "터미널에서 로그인을 마치고 다시 확인을 누르세요.",
                    ),
                ],
                Some(tr("Sign in via Terminal", "터미널에서 로그인")),
            );
            st.pane = "login".into();
            r.pulse(3.0);
        }
        Status::Locked => {
            let touch = if !settings.touchid || status.email.is_empty() {
                TouchId::Disabled
            } else if mac::keychain_has(&status.email) {
                TouchId::Ready
            } else {
                TouchId::Setup
            };
            ui::lock_update(r, &status, touch);
            st.epoch += 1;
            st.reveal = false;
            st.sel_totp = false;
            st.pane = "locked".into();
        }
        Status::Unlocked => {
            render_list(api, st, r, &status, "")?;
            start_watch();
            maybe_bg_sync(settings, &status);
        }
    }
    Ok(())
}

fn render_list(
    api: &Api,
    st: &mut UiState,
    r: &mut Resp,
    status: &VaultStatus,
    keep: &str,
) -> Result<()> {
    if st.pane != "list" {
        ui::show_pane(r, Pane::List);
        r.set("pwField", json!({ "text": "" }));
    }
    if st.tab.is_empty() {
        st.tab = "all".into();
    }
    ui::style_tabs(r, &st.tab);
    let listing = ui::load_listing(api, &st.tab, &st.site)?;
    let keep = if keep.is_empty() {
        st.selected.clone()
    } else {
        keep.to_string()
    };
    let sel = ui::list_update(r, status, &listing, st, &keep);
    st.pane = "list".into();
    st.rendered_at = now();
    if sel != st.selected {
        st.reveal = false;
    }
    st.selected = sel.clone();
    st.epoch += 1;
    let entry = listing.entries.iter().find(|e| e.id == sel);
    match entry {
        Some(e) => {
            let item = api.item(&e.id)?;
            render_detail(api, st, r, &item, e);
        }
        None => {
            st.sel_totp = false;
            r.pulse(5.0);
        }
    }
    r.set("searchField", json!({ "focus": true }));
    ui::footer(r, ui::footer_hint(), "");
    r.var("sel", sel);
    Ok(())
}

fn render_detail(api: &Api, st: &mut UiState, r: &mut Resp, item: &Value, e: &Entry) {
    let totp = if e.has_totp && !e.reprompt {
        api.totp(&e.id).ok().map(|c| (c, totp_remaining(item)))
    } else {
        None
    };
    let has_totp = ui::detail_update(
        r,
        &DetailCtx {
            item,
            entry: e,
            reveal: st.reveal,
            totp,
        },
    );
    if e.has_totp && e.reprompt {
        r.text(
            "dVal3",
            tr(
                "Authentication required · ⌘T to copy",
                "재확인 후 표시 — ⌘T 로 복사",
            ),
        );
    }
    st.sel_totp = has_totp && !e.reprompt;
    st.sel_period = item
        .pointer("/login/totp")
        .and_then(Value::as_str)
        .map(model::totp_period)
        .unwrap_or(30);
    r.pulse(if st.sel_totp { 1.0 } else { 5.0 });
}

fn totp_remaining(item: &Value) -> u64 {
    let period = item
        .pointer("/login/totp")
        .and_then(Value::as_str)
        .map(model::totp_period)
        .unwrap_or(30);
    period - now() % period
}

fn entry_for(api: &Api, item: &Value) -> Option<Entry> {
    let folders = model::folder_map(api.folders().unwrap_or_default());
    model::entry_from(item, &folders)
}

// ================================================================ Pulse

fn pulse(api: &Api, settings: &Settings, initialized: bool) -> Result<Value> {
    let mut r = Resp::default();
    if !initialized {
        // New windows always start on All.
        let mut st = UiState {
            tab: "all".into(),
            ..Default::default()
        };
        let site = std::thread::spawn(system::front_site);
        ui::localize(&mut r);
        r.var("initialized", "1");
        st.site = site.join().ok().flatten().unwrap_or_default();
        state::touch_activity();
        dispatch(api, settings, &mut st, &mut r)?;
        st.save();
        return Ok(r.into_value());
    }

    let mut st = UiState::load();
    let epoch = st.epoch;
    match st.pane.as_str() {
        "login" => {
            let still = api.is_listening()
                && api
                    .status()
                    .is_ok_and(|s| s.status == Status::Unauthenticated);
            if still {
                r.pulse(3.0);
                return Ok(r.into_value());
            }
            dispatch(api, settings, &mut st, &mut r)?;
        }
        "busy" => dispatch(api, settings, &mut st, &mut r)?,
        "locked" => match api.status().map(|s| s.status) {
            Ok(Status::Locked) => {
                r.pulse(3.0);
                return Ok(r.into_value());
            }
            _ => dispatch(api, settings, &mut st, &mut r)?,
        },
        "list" => {
            if now().saturating_sub(st.last_status_check) >= 10 {
                st.last_status_check = now();
                match api.status() {
                    Ok(s) if s.status == Status::Unlocked => {
                        if sync_marker() > st.rendered_at {
                            render_list(api, &mut st, &mut r, &s, "")?;
                            ui::footer(
                                &mut r,
                                tr(
                                    "Vault synced in the background",
                                    "백그라운드 동기화를 반영했습니다",
                                ),
                                "ok",
                            );
                        }
                    }
                    _ => {
                        dispatch(api, settings, &mut st, &mut r)?;
                        return Ok(finish_pulse(st, epoch, r));
                    }
                }
            }
            if st.sel_totp && !st.selected.is_empty() {
                if let Ok(code) = api.totp(&st.selected) {
                    let period = st.sel_period.max(1);
                    let rem = period - now() % period;
                    r.set(
                        "dVal3",
                        json!({ "text": ui::totp_text(&code, rem),
                                "colour": if rem <= 5 { "systemOrangeColor" } else { "labelColor" } }),
                    );
                }
                r.pulse(1.0);
            } else if !r.extra.contains_key("pulse") {
                r.pulse(5.0);
            }
        }
        _ => dispatch(api, settings, &mut st, &mut r)?,
    }
    Ok(finish_pulse(st, epoch, r))
}

/// Drops a pulse whose view of the selection is stale.
fn finish_pulse(st: UiState, epoch: u64, r: Resp) -> Value {
    let latest = UiState::load();
    if latest.epoch != epoch {
        let mut quiet = Resp::default();
        quiet.pulse(if latest.sel_totp { 1.0 } else { 5.0 });
        return quiet.into_value();
    }
    st.save();
    r.into_value()
}

// ================================================================ List interactions

fn select(api: &Api, id: &str) -> Result<Value> {
    let mut st = UiState::load();
    let mut r = Resp::default();
    if id.is_empty() {
        ui::clear_detail(&mut r, tr("No matching items", "일치하는 항목이 없습니다"));
        st.selected.clear();
        st.sel_totp = false;
        st.epoch += 1;
        st.save();
        return Ok(r.into_value());
    }
    st.epoch += 1;
    let my_epoch = st.epoch;
    if st.selected != id {
        st.reveal = false;
    }
    st.selected = id.to_string();
    st.save();

    let item = api.item(id)?;
    let Some(e) = entry_for(api, &item) else {
        return Ok(json!({}));
    };
    render_detail(api, &mut st, &mut r, &item, &e);
    r.var("sel", id);

    let latest = UiState::load();
    if latest.epoch != my_epoch {
        return Ok(json!({}));
    }
    st.save();
    Ok(r.into_value())
}

fn tab(api: &Api, key: &str) -> Result<Value> {
    let mut st = UiState::load();
    if !ui::tabs().iter().any(|(k, _)| *k == key) {
        return Ok(json!({}));
    }
    st.tab = key.to_string();
    st.selected.clear();
    let mut r = Resp::default();
    let status = api.status()?;
    if status.status != Status::Unlocked {
        let settings = Settings::load();
        dispatch(api, &settings, &mut st, &mut r)?;
    } else {
        render_list(api, &mut st, &mut r, &status, "")?;
    }
    st.save();
    Ok(r.into_value())
}

/// Touch ID gate for items with "master password re-prompt".
fn reprompt_ok(e: &Entry, what: &str) -> bool {
    if !e.reprompt {
        return true;
    }
    matches!(
        mac::authenticate(&tr_format!(
            "Access {what} for “{}”",
            "“{}” 항목의 {what}에 접근",
            e.name
        )),
        mac::AuthResult::Ok
    )
}

fn copy_to_clipboard(settings: &Settings, value: &str) {
    let count = mac::clipboard_set_secret(value);
    if settings.clipboard_secs > 0 {
        system::spawn_self(&[
            "clip-clear",
            &count.to_string(),
            &settings.clipboard_secs.to_string(),
        ]);
    }
}

fn finish(action: &str, item: &str) -> Value {
    json!({ "finish": { "variables": { "bw_action": action, "bw_item": item }, "args": [] } })
}

fn copy(api: &Api, settings: &Settings, slot: &str, id: &str, close: bool) -> Result<Value> {
    let mut r = Resp::default();
    let (Some(slot), false) = (Slot::parse(slot), id.is_empty()) else {
        return Ok(json!({}));
    };
    let item = api.item(id)?;
    let Some(e) = entry_for(api, &item) else {
        return Ok(json!({}));
    };
    let secret = model::is_secret_slot(e.kind, slot);
    let clear_note = if settings.clipboard_secs > 0 {
        tr_format!(
            " · Clears in {}s",
            " · {}초 후 지워집니다",
            settings.clipboard_secs
        )
    } else {
        String::new()
    };
    match model::slot_action(&item, e.kind, slot) {
        SlotAction::Copy { label, value } => {
            if secret && !reprompt_ok(&e, label) {
                ui::footer(
                    &mut r,
                    tr("Authentication cancelled", "인증이 취소되었습니다"),
                    "warn",
                );
                return Ok(r.into_value());
            }
            copy_to_clipboard(settings, &value);
            Usage::record(id);
            if close {
                return Ok(finish("close", id));
            }
            ui::footer(
                &mut r,
                &if i18n::korean() {
                    format!("{} 복사했습니다{clear_note}", model::eul_reul(label))
                } else {
                    format!("Copied {label}{clear_note}")
                },
                "ok",
            );
        }
        SlotAction::Totp => {
            if !reprompt_ok(&e, tr("TOTP", "인증 코드")) {
                ui::footer(
                    &mut r,
                    tr("Authentication cancelled", "인증이 취소되었습니다"),
                    "warn",
                );
                return Ok(r.into_value());
            }
            let code = api.totp(id)?;
            copy_to_clipboard(settings, &code);
            Usage::record(id);
            if close {
                return Ok(finish("close", id));
            }
            let rem = totp_remaining(&item);
            ui::footer(
                &mut r,
                &tr_format!(
                    "Copied {} · Valid for {}s",
                    "인증 코드 {}를 복사했습니다 · {}초 유효",
                    model::format_totp(&code),
                    rem
                ),
                "ok",
            );
        }
        SlotAction::OpenUrl(url) => {
            // Open the site and keep the password ready on the clipboard.
            let pw = match model::slot_action(&item, e.kind, Slot::Main) {
                SlotAction::Copy { value, .. } if reprompt_ok(&e, tr("Password", "비밀번호")) => {
                    Some(value)
                }
                _ => None,
            };
            if let Some(pw) = pw {
                copy_to_clipboard(settings, &pw);
            }
            Usage::record(id);
            system::open_url(&url);
            return Ok(finish("close", id));
        }
        SlotAction::Nothing => {
            let label = model::detail_fields(&item, e.kind, false, "")
                .into_iter()
                .find(|f| f.slot == slot)
                .map(|f| f.label)
                .unwrap_or("");
            let msg = if label.is_empty() {
                tr_format!(
                    "Nothing to copy with {}",
                    "이 항목에는 {}로 복사할 값이 없습니다",
                    slot.key()
                )
            } else {
                tr_format!("{label} is empty", "{label} 값이 비어 있습니다")
            };
            ui::footer(&mut r, &msg, "warn");
        }
    }
    Ok(r.into_value())
}

fn paste(id: &str) -> Result<Value> {
    if id.is_empty() {
        return Ok(json!({}));
    }
    Ok(finish("paste", id))
}

/// Runs after the window closed (workflow Run Script): paste into the app that
/// regains focus.
fn after() {
    let action = std::env::var("bw_action").unwrap_or_default();
    let id = std::env::var("bw_item").unwrap_or_default();
    if action != "paste" || id.is_empty() {
        return;
    }
    let Ok(api) = Api::from_env() else { return };
    let settings = Settings::load();
    let Ok(item) = api.item(&id) else { return };
    let Some(e) = entry_for(&api, &item) else {
        return;
    };
    let SlotAction::Copy { value, label } = model::slot_action(&item, e.kind, Slot::Main) else {
        return;
    };
    if !reprompt_ok(&e, label) {
        return;
    }
    copy_to_clipboard(&settings, &value);
    Usage::record(&id);
    std::thread::sleep(Duration::from_millis(250));
    system::osascript("tell application \"System Events\" to keystroke \"v\" using command down");
}

fn reveal(api: &Api, id: &str) -> Result<Value> {
    let mut st = UiState::load();
    let mut r = Resp::default();
    if id.is_empty() || st.selected != id {
        return Ok(json!({}));
    }
    let item = api.item(id)?;
    let Some(e) = entry_for(api, &item) else {
        return Ok(json!({}));
    };
    if !st.reveal && !reprompt_ok(&e, tr("hidden fields", "숨김 정보")) {
        return Ok(json!({}));
    }
    st.reveal = !st.reveal;
    st.epoch += 1;
    render_detail(api, &mut st, &mut r, &item, &e);
    st.save();
    Ok(r.into_value())
}

fn favorite(api: &Api, id: &str) -> Result<Value> {
    if id.is_empty() {
        return Ok(json!({}));
    }
    let mut item = api.item(id)?;
    let fav = !item
        .get("favorite")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    item["favorite"] = json!(fav);
    Api::data(api.put(&format!("/object/item/{}", api::encode(id)), &item)?)?;
    let mut st = UiState::load();
    let mut r = Resp::default();
    let status = api.status()?;
    render_list(api, &mut st, &mut r, &status, id)?;
    ui::footer(
        &mut r,
        if fav {
            tr("Added to favorites", "즐겨찾기에 추가했습니다")
        } else {
            tr("Removed from favorites", "즐겨찾기에서 뺐습니다")
        },
        "ok",
    );
    st.save();
    Ok(r.into_value())
}

fn web_vault(api: &Api, id: &str) -> Result<Value> {
    let status = api.status()?;
    let base = if status.server_url.is_empty() {
        "https://vault.bitwarden.com".to_string()
    } else {
        status.server_url.trim_end_matches('/').to_string()
    };
    let url = if id.is_empty() {
        format!("{base}/#/vault")
    } else {
        format!("{base}/#/vault?itemId={}", api::encode(id))
    };
    if model::launchable_url(&url).is_some() {
        system::open_url(&url);
    }
    Ok(finish("close", id))
}

fn sync(api: &Api) -> Result<Value> {
    let mut r = Resp::default();
    Api::data(api.post("/sync", None, Duration::from_secs(90))?)?;
    mark_synced();
    let mut st = UiState::load();
    let status = api.status()?;
    if status.status == Status::Unlocked {
        render_list(api, &mut st, &mut r, &status, "")?;
        ui::footer(&mut r, tr("Vault synced", "동기화를 마쳤습니다"), "ok");
    }
    st.save();
    Ok(r.into_value())
}

fn lock(api: &Api) -> Result<Value> {
    let _ = api.post("/lock", None, Duration::from_secs(10));
    let mut st = UiState::load();
    let mut r = Resp::default();
    let settings = Settings::load();
    dispatch(api, &settings, &mut st, &mut r)?;
    st.save();
    Ok(r.into_value())
}

// ================================================================ Unlock

fn unlocked_response(api: &Api, st: &mut UiState, msg: &str) -> Result<Value> {
    let mut r = Resp::default();
    let status = api.status()?;
    render_list(api, st, &mut r, &status, "")?;
    ui::footer(&mut r, msg, "ok");
    st.save();
    start_watch();
    maybe_bg_sync(&Settings::load(), &status);
    Ok(r.into_value())
}

fn post_unlock(api: &Api, password: &str) -> Result<bool> {
    let body = json!({ "password": password });
    let resp = api.post("/unlock", Some(&body), Duration::from_secs(60))?;
    Ok(resp.get("success").and_then(Value::as_bool) == Some(true))
}

fn unlock(api: &Api, settings: &Settings, password: &str, remember: bool) -> Result<Value> {
    let mut st = UiState::load();
    if password.is_empty() {
        let mut r = Resp::default();
        ui::lock_msg(
            &mut r,
            tr("Enter your master password", "마스터 비밀번호를 입력하세요"),
            "err",
        );
        return Ok(r.into_value());
    }
    let status = api.status()?;
    if status.status == Status::Unlocked {
        return unlocked_response(
            api,
            &mut st,
            tr("Vault is already unlocked", "이미 열려 있습니다"),
        );
    }
    if !post_unlock(api, password)? {
        let mut r = Resp::default();
        ui::lock_msg(
            &mut r,
            tr(
                "Incorrect master password",
                "마스터 비밀번호가 올바르지 않습니다",
            ),
            "err",
        );
        r.set("pwField", json!({ "text": "", "focus": true }));
        return Ok(r.into_value());
    }
    let mut msg = tr("Vault unlocked", "잠금을 해제했습니다").to_string();
    if remember && settings.touchid && !status.email.is_empty() {
        match mac::keychain_save(&status.email, password) {
            Ok(()) => {
                msg = tr(
                    "Vault unlocked · Touch ID is ready for next time",
                    "잠금 해제 · 다음부터 Touch ID 버튼을 사용할 수 있습니다",
                )
                .into()
            }
            Err(e) => msg = tr_format!("Vault unlocked · {e}", "잠금 해제 · {e}"),
        }
    }
    unlocked_response(api, &mut st, &msg)
}

fn unlock_touchid(api: &Api, settings: &Settings) -> Result<Value> {
    let mut st = UiState::load();
    if st.pane != "locked" {
        return Ok(json!({}));
    }
    let status = api.status()?;
    let mut r = Resp::default();
    if status.status != Status::Locked || !settings.touchid || status.email.is_empty() {
        dispatch(api, settings, &mut st, &mut r)?;
        st.save();
        return Ok(r.into_value());
    }
    if !mac::keychain_has(&status.email) {
        ui::lock_update(&mut r, &status, TouchId::Setup);
        ui::lock_msg(
            &mut r,
            tr(
                "No password saved in Keychain",
                "키체인에 저장된 비밀번호가 없습니다",
            ),
            "err",
        );
        return Ok(r.into_value());
    }
    match mac::authenticate(tr(
        "Unlock your Bitwarden vault",
        "Bitwarden 금고 잠금 해제",
    )) {
        mac::AuthResult::Ok => {}
        mac::AuthResult::Cancelled => {
            ui::lock_msg(
                &mut r,
                tr("Touch ID cancelled", "Touch ID 인증을 취소했습니다"),
                "",
            );
            return Ok(r.into_value());
        }
        mac::AuthResult::Unavailable(why) => {
            ui::lock_msg(
                &mut r,
                &tr_format!(
                    "Touch ID unavailable ({why})",
                    "Touch ID를 사용할 수 없습니다: {why}"
                ),
                "err",
            );
            return Ok(r.into_value());
        }
    }
    let Some(password) = mac::keychain_load(&status.email) else {
        ui::lock_msg(
            &mut r,
            tr(
                "Could not read your password from Keychain",
                "키체인에서 비밀번호를 읽지 못했습니다",
            ),
            "err",
        );
        return Ok(r.into_value());
    };
    if !post_unlock(api, &password)? {
        mac::keychain_delete(&status.email);
        ui::lock_update(&mut r, &status, TouchId::Setup);
        ui::lock_msg(
            &mut r,
            tr(
                "Saved password expired. Enter your current master password.",
                "저장된 비밀번호가 맞지 않습니다. 새 비밀번호를 입력하세요",
            ),
            "err",
        );
        return Ok(r.into_value());
    }
    unlocked_response(
        api,
        &mut st,
        tr(
            "Vault unlocked with Touch ID",
            "Touch ID로 잠금을 해제했습니다",
        ),
    )
}

fn forget_touchid(api: &Api, settings: &Settings) -> Result<Value> {
    let status = api.status()?;
    mac::keychain_delete(&status.email);
    let mut r = Resp::default();
    let mut st = UiState::load();
    dispatch(api, settings, &mut st, &mut r)?;
    if st.pane == "locked" {
        ui::lock_msg(
            &mut r,
            tr(
                "Removed saved password from Keychain",
                "키체인에 저장된 비밀번호를 지웠습니다",
            ),
            "ok",
        );
    }
    st.save();
    Ok(r.into_value())
}

fn login_terminal(_api: &Api) -> Result<Value> {
    let bw = system::bw_binary()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "bw".into());
    let cmd = format!("'{}' login", bw.replace('\'', "'\\''"));
    let script = format!(
        "tell application \"Terminal\"\nactivate\ndo script \"{}\"\nend tell",
        cmd.replace('\\', "\\\\").replace('"', "\\\"")
    );
    system::osascript(&script);
    let mut r = Resp::default();
    r.text(
        "loginBody1",
        tr(
            "Sign in to Bitwarden in Terminal.",
            "터미널에서 로그인을 진행하세요.",
        ),
    );
    r.text(
        "loginBody2",
        tr(
            "When finished, click Check again.",
            "끝나면 다시 확인을 누르세요.",
        ),
    );
    r.pulse(3.0);
    Ok(r.into_value())
}

/// After logging in from a terminal the running `bw serve` may still hold the
/// old (logged-out) state; restart it when the CLI disagrees.
fn recheck(api: &Api, settings: &Settings) -> Result<Value> {
    let serve_unauth = api
        .status()
        .map(|s| s.status == Status::Unauthenticated)
        .unwrap_or(false);
    if serve_unauth && let Some(bw) = system::bw_binary() {
        let out = std::process::Command::new(bw)
            .args(["status", "--nointeraction"])
            .env("PATH", system::search_path())
            .output();
        let cli_logged_in = out
            .ok()
            .and_then(|o| serde_json::from_slice::<Value>(&o.stdout).ok())
            .and_then(|v| v.get("status").and_then(Value::as_str).map(str::to_string))
            .is_some_and(|s| s != "unauthenticated");
        if cli_logged_in {
            restart_serve(api);
        }
    }
    let mut st = UiState::load();
    let mut r = Resp::default();
    dispatch(api, settings, &mut st, &mut r)?;
    st.save();
    Ok(r.into_value())
}

fn restart_serve(api: &Api) {
    // Never stop an independently started server or an unrelated listener.
    let Some(pid) = std::fs::read_to_string(state::pid_file("serve"))
        .ok()
        .and_then(|v| v.trim().parse::<i32>().ok())
        .filter(|p| *p > 1)
    else {
        return;
    };
    let pid_str = pid.to_string();
    let listening = std::process::Command::new("/usr/sbin/lsof")
        .args([
            "-nP",
            "-t",
            "-a",
            "-p",
            &pid_str,
            &format!("-iTCP@127.0.0.1:{}", api.port()),
            "-sTCP:LISTEN",
        ])
        .output()
        .is_ok_and(|out| {
            out.status.success() && String::from_utf8_lossy(&out.stdout).trim() == pid_str
        });
    if !listening {
        return;
    }
    let Some(binary) = system::bw_binary() else {
        return;
    };
    let expected = format!(
        "{} serve --hostname 127.0.0.1 --port {}",
        binary.display(),
        api.port()
    );
    let matches_cli = std::process::Command::new("/bin/ps")
        .args(["-ww", "-o", "command=", "-p", &pid_str])
        .output()
        .is_ok_and(|out| {
            String::from_utf8_lossy(&out.stdout)
                .trim()
                .ends_with(&expected)
        });
    if !matches_cli || unsafe { libc::kill(pid, libc::SIGTERM) } != 0 {
        return;
    }
    std::thread::sleep(Duration::from_millis(400));
    system::ensure_serve(api);
    system::wait_listening(api, Duration::from_secs(5));
}

// ================================================================ Generator

fn gen_open(api: &Api) -> Result<Value> {
    let o = generator::Opts::parse(&[]);
    let pw = generator::generate(api, &o)?;
    Ok(generator::sheet(&pw))
}

fn gen_regen(api: &Api, rest: &[String]) -> Result<Value> {
    let o = generator::Opts::parse(rest);
    let mut r = Resp::default();
    match generator::generate(api, &o) {
        Ok(pw) => {
            r.text("genOut", pw);
            let note = if o.phrase {
                tr_format!("{} words", "단어 {}개", o.length)
            } else {
                tr_format!("{} characters", "{}자", o.length)
            };
            r.set(
                "genMsg",
                json!({ "text": note, "colour": "secondaryLabelColor" }),
            );
        }
        Err(e) => {
            r.set(
                "genMsg",
                json!({ "text": e.to_string(), "colour": "systemRedColor" }),
            );
        }
    }
    Ok(r.into_value())
}

fn gen_copy(settings: &Settings, value: &str) -> Result<Value> {
    if value.is_empty() {
        return Ok(json!({}));
    }
    copy_to_clipboard(settings, value);
    let mut r = Resp::default();
    ui::footer(
        &mut r,
        tr(
            "Generated password copied",
            "생성한 비밀번호를 복사했습니다",
        ),
        "ok",
    );
    r.extra
        .insert("sheet".into(), json!({ "close": "genSheet" }));
    Ok(r.into_value())
}

// ================================================================ Background

fn sync_marker() -> u64 {
    std::fs::read_to_string(state::state_dir().join("synced"))
        .ok()
        .and_then(|s| s.trim().parse().ok())
        .unwrap_or(0)
}

fn mark_synced() {
    state::write_private("synced", now().to_string().as_bytes());
}

fn maybe_bg_sync(settings: &Settings, status: &VaultStatus) {
    if settings.sync_mins == 0 || state::pid_alive("sync") {
        return;
    }
    let last = status
        .last_sync
        .as_deref()
        .and_then(ui::parse_iso)
        .unwrap_or(0);
    if now().saturating_sub(last) >= settings.sync_mins * 60 {
        system::spawn_self(&["bg-sync"]);
    }
}

fn bg_sync() {
    if state::pid_alive("sync") {
        return;
    }
    state::write_pid("sync");
    if let Ok(api) = Api::from_env()
        && api
            .post("/sync", None, Duration::from_secs(120))
            .and_then(Api::data)
            .is_ok()
    {
        mark_synced();
    }
    let _ = std::fs::remove_file(state::pid_file("sync"));
}

fn start_watch() {
    let s = Settings::load();
    if (s.autolock_mins > 0 || s.lock_on_screen_lock) && !state::pid_alive("watch") {
        system::spawn_self(&["watch"]);
    }
}

/// Auto-lock: idle timeout and screen lock. Exits once the vault is locked.
fn watch() {
    if state::pid_alive("watch") {
        return;
    }
    state::write_pid("watch");
    let settings = Settings::load();
    let Ok(api) = Api::from_env() else { return };
    let mut ticks: u64 = 0;
    loop {
        std::thread::sleep(Duration::from_secs(3));
        ticks += 1;
        if !api.is_listening() {
            break;
        }
        let idle = now().saturating_sub(state::last_activity());
        let idle_hit = settings.autolock_mins > 0 && idle >= settings.autolock_mins * 60;
        let screen_hit = settings.lock_on_screen_lock && mac::screen_is_locked();
        if idle_hit || screen_hit {
            let _ = api.post("/lock", None, Duration::from_secs(10));
            break;
        }
        if ticks.is_multiple_of(10) {
            match api.status() {
                Ok(s) if s.status == Status::Unlocked => {}
                _ => break,
            }
        }
    }
    let _ = std::fs::remove_file(state::pid_file("watch"));
}

fn clip_clear(rest: &[String]) {
    let count: isize = arg(rest, 0).parse().unwrap_or(-1);
    let secs: u64 = arg(rest, 1).parse().unwrap_or(30);
    std::thread::sleep(Duration::from_secs(secs));
    mac::clipboard_clear_if(count);
}
