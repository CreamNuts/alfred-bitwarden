//! Builds Alfred UI response JSON (`update` / `variables` / `pulse` / …).

use crate::api::{Api, VaultStatus};
use crate::i18n::{tr, tr_format};
use crate::model::{self, Entry, Kind, Slot};
use crate::state::{UiState, Usage, now};
use anyhow::Result;
use serde_json::{Map, Value, json};

pub fn tabs() -> [(&'static str, &'static str); 6] {
    [
        ("all", tr("All", "전체")),
        ("fav", tr("Favorites", "즐겨찾기")),
        ("login", tr("Logins", "로그인")),
        ("card", tr("Cards", "카드")),
        ("identity", tr("IDs", "신원")),
        ("note", tr("Notes", "메모")),
    ]
}

pub const PANES: [&str; 4] = ["listPane", "lockPane", "loginPane", "busyPane"];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    List,
    Lock,
    Login,
    Busy,
}

impl Pane {
    fn id(self) -> &'static str {
        match self {
            Pane::List => "listPane",
            Pane::Lock => "lockPane",
            Pane::Login => "loginPane",
            Pane::Busy => "busyPane",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Pane::List => "list",
            Pane::Lock => "locked",
            Pane::Login => "login",
            Pane::Busy => "busy",
        }
    }
}

/// Accumulates one response.
#[derive(Default)]
pub struct Resp {
    pub ids: Map<String, Value>,
    pub vars: Map<String, Value>,
    pub extra: Map<String, Value>,
}

impl Resp {
    pub fn set(&mut self, id: &str, props: Value) -> &mut Self {
        match self.ids.get_mut(id) {
            Some(Value::Object(existing)) => {
                if let Value::Object(p) = props {
                    existing.extend(p);
                }
            }
            _ => {
                self.ids.insert(id.to_string(), props);
            }
        }
        self
    }
    pub fn text(&mut self, id: &str, text: impl Into<String>) -> &mut Self {
        self.set(id, json!({ "text": text.into() }))
    }
    pub fn var(&mut self, k: &str, v: impl Into<Value>) -> &mut Self {
        self.vars.insert(k.to_string(), v.into());
        self
    }
    pub fn pulse(&mut self, secs: f64) -> &mut Self {
        self.extra.insert(
            "pulse".into(),
            json!({ "interval": secs, "intervalmode": "delay" }),
        );
        self
    }
    fn resize(&mut self, width: u32, height: u32) {
        self.extra.insert(
            "window".into(),
            json!({
                "resize": { "width": width, "height": height }
            }),
        );
    }
    pub fn into_value(self) -> Value {
        let mut out = self.extra;
        if !self.ids.is_empty() {
            out.insert("update".into(), json!({ "ids": self.ids }));
        }
        if !self.vars.is_empty() {
            out.insert("variables".into(), Value::Object(self.vars));
        }
        Value::Object(out)
    }
}

// Content sizes, excluding Alfred's 12 pt window padding on each edge.
const COMPACT_WIDTH: u32 = 440;
const LOCK_HEIGHT: u32 = 104;
const MESSAGE_HEIGHT: u32 = 22;

pub fn show_pane(r: &mut Resp, pane: Pane) {
    for p in PANES {
        r.set(p, json!({ "hidden": p != pane.id() }));
    }
    match pane {
        Pane::List => r.resize(780, 610),
        Pane::Lock => r.resize(COMPACT_WIDTH, LOCK_HEIGHT),
        Pane::Login => r.resize(COMPACT_WIDTH, 110),
        Pane::Busy => r.resize(COMPACT_WIDTH, 24),
    }
    r.var("pane", pane.name());
}

/// Apply interface labels once, before applying state-specific updates.
pub fn localize(r: &mut Resp) {
    let labels: std::collections::BTreeMap<&str, [&str; 2]> =
        serde_json::from_str(include_str!("labels.json")).expect("valid UI labels");
    for (id, [en, ko]) in labels {
        r.text(id, tr(en, ko));
    }
    let master = tr("Master password", "마스터 비밀번호");
    r.set(
        "pwField",
        json!({ "placeholder": master, "accessibility": { "label": master } }),
    );
    r.set(
        "vaultList",
        json!({ "placeholder": tr("No matching items", "일치하는 항목이 없습니다") }),
    );
}

pub fn style_tabs(r: &mut Resp, active: &str) {
    for (index, (key, label)) in tabs().into_iter().enumerate() {
        let on = key == active;
        r.set(
            &format!("tab_{key}"),
            json!({ "background": if on { json!("controlAccentColor") } else { Value::Null } }),
        );
        r.set(
            &format!("tab_{key}_btn"),
            json!({
                "text": format!("{label}  ⌘{}", index+1),
                "contenttintcolour": if on { "#ffffff" } else { "secondaryLabelColor" },
                "font": { "size": 12, "weight": if on { "semibold" } else { "medium" } }
            }),
        );
    }
}

fn host_label(server_url: &str) -> String {
    model::host_of(server_url).unwrap_or_else(|| "bitwarden.com".into())
}

fn relative_time(iso: Option<&str>) -> String {
    let Some(ts) = iso.and_then(parse_iso) else {
        return tr("Never synced", "동기화 기록 없음").into();
    };
    let ago = now().saturating_sub(ts);
    match ago {
        0..=59 => tr("Synced just now", "방금 동기화").into(),
        60..=3599 => tr_format!("Synced {}m ago", "{}분 전 동기화", ago / 60),
        3600..=86_399 => tr_format!("Synced {}h ago", "{}시간 전 동기화", ago / 3600),
        _ => tr_format!("Synced {}d ago", "{}일 전 동기화", ago / 86_400),
    }
}

/// Seconds since epoch for `YYYY-MM-DDTHH:MM:SS(.fff)Z`.
pub fn parse_iso(s: &str) -> Option<u64> {
    let b = s.as_bytes();
    if b.len() < 19 {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d) = (n(0..4)?, n(5..7)?, n(8..10)?);
    let (h, mi, se) = (n(11..13)?, n(14..16)?, n(17..19)?);
    // Days from civil (Howard Hinnant).
    let y2 = if mo <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * (mo + if mo > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    u64::try_from(days * 86_400 + h * 3600 + mi * 60 + se).ok()
}

// ---------------------------------------------------------------- List

pub struct Listing {
    pub entries: Vec<Entry>,
    pub site_hits: usize,
}

pub fn load_listing(api: &Api, tab: &str, site: &str) -> Result<Listing> {
    let folders = model::folder_map(api.folders().unwrap_or_default());
    let items = api.items()?;
    let usage = Usage::load();
    let mut entries: Vec<(Entry, bool, f64)> = items
        .iter()
        .filter_map(|v| model::entry_from(v, &folders))
        .filter(|e| match tab {
            "fav" => e.favorite,
            "all" | "" => true,
            t => e.kind.tab() == t,
        })
        .map(|e| {
            let hit = model::site_matches(&e, site);
            let score = usage.score(&e.id);
            (e, hit, score)
        })
        .collect();
    entries.sort_by(|a, b| {
        b.1.cmp(&a.1)
            .then(b.2.total_cmp(&a.2))
            .then(b.0.favorite.cmp(&a.0.favorite))
            .then_with(|| a.0.name.to_lowercase().cmp(&b.0.name.to_lowercase()))
    });
    let site_hits = entries.iter().filter(|e| e.1).count();
    Ok(Listing {
        entries: entries.into_iter().map(|(e, _, _)| e).collect(),
        site_hits,
    })
}

fn row(e: &Entry, site: &str) -> Value {
    let hit = model::site_matches(e, site);
    let (badge, badge_col) = if hit {
        (tr("This site", "이 사이트"), "controlAccentColor")
    } else if e.has_totp {
        ("TOTP", "systemGreenColor")
    } else if e.organization {
        (tr("Shared", "공유"), "systemIndigoColor")
    } else {
        ("", "secondaryLabelColor")
    };
    let title = if e.favorite {
        format!("★ {}", e.name)
    } else {
        e.name.clone()
    };
    let sub = if e.subtitle.is_empty() {
        e.kind.label().to_string()
    } else {
        e.subtitle.clone()
    };
    json!({
        "uid": e.id,
        "iid": e.id,
        "match": format!("{} {} {} {} {}", e.name, e.subtitle, e.folder, e.hosts.join(" "), e.kind.label()),
        "cIcon.image": { "type": "symbol", "src": e.kind.symbol(), "size": { "width": 15 } },
        "cIcon.contenttintcolour": e.kind.tint(),
        "cTitle.text": title,
        "cSub.text": sub,
        "cBadge.text": badge,
        "cBadge.colour": badge_col,
        "cMeta.text": e.folder,
    })
}

pub fn list_update(
    r: &mut Resp,
    status: &VaultStatus,
    listing: &Listing,
    st: &UiState,
    keep_select: &str,
) -> String {
    let rows: Vec<Value> = listing.entries.iter().map(|e| row(e, &st.site)).collect();
    let select = listing
        .entries
        .iter()
        .find(|e| e.id == keep_select)
        .or_else(|| listing.entries.first())
        .map(|e| e.id.clone())
        .unwrap_or_default();
    let mut data = json!({ "src": rows });
    if !select.is_empty() {
        data["select"] = json!(select);
    }
    r.set("vaultList", json!({ "data": data }));

    let fav = listing.entries.iter().filter(|e| e.favorite).count();
    let tab_label = tabs()
        .iter()
        .find(|(k, _)| *k == st.tab)
        .map(|(_, l)| *l)
        .unwrap_or(tr("All", "전체"));
    let mut parts = vec![tr_format!(
        "{tab_label} {}",
        "{tab_label} {}개",
        listing.entries.len()
    )];
    if st.tab == "all" && fav > 0 {
        parts.push(tr_format!("Favorites {fav}", "즐겨찾기 {fav}"));
    }
    if listing.site_hits > 0 {
        parts.push(tr_format!(
            "{} matches {}",
            "{} 일치 {}",
            st.site,
            listing.site_hits
        ));
    }
    parts.push(relative_time(status.last_sync.as_deref()));
    r.text("headerSummary", parts.join("  ·  "));
    r.set(
        "searchField",
        json!({ "placeholder": tr_format!("Search {} by name, username, site or folder", "{} 검색 — 이름, 사용자명, 사이트, 폴더", host_label(&status.server_url)) }),
    );
    if listing.entries.is_empty() {
        clear_detail(
            r,
            if st.tab == "all" {
                tr("Your vault is empty", "금고가 비어 있습니다")
            } else {
                tr("No items in this tab", "이 탭에 항목이 없습니다")
            },
        );
    }
    select
}

// ---------------------------------------------------------------- Detail

pub fn clear_detail(r: &mut Resp, msg: &str) {
    r.set("dIcon", json!({ "hidden": true }));
    r.text("dTitle", msg);
    r.text("dMeta", "");
    for i in 1..=4 {
        r.set(&format!("dRow{i}"), json!({ "hidden": true }));
    }
    r.set(
        "primaryBtn",
        json!({ "enabled": false, "text": tr("Copy ↩", "복사 ↩") }),
    );
    r.set("pasteBtn", json!({ "enabled": false }));
    r.set("webBtn", json!({ "enabled": false }));
}

pub struct DetailCtx<'a> {
    pub item: &'a Value,
    pub entry: &'a Entry,
    pub reveal: bool,
    pub totp: Option<(String, u64)>,
}

pub fn totp_text(code: &str, remaining: u64) -> String {
    tr_format!(
        "{}    {}s",
        "{}    {}초",
        model::format_totp(code),
        remaining
    )
}

pub fn detail_update(r: &mut Resp, ctx: &DetailCtx) -> bool {
    let e = ctx.entry;
    let totp_disp = match &ctx.totp {
        Some((code, rem)) => totp_text(code, *rem),
        None if e.has_totp => tr("Loading…", "불러오는 중…").into(),
        None => String::new(),
    };
    let fields = model::detail_fields(ctx.item, e.kind, ctx.reveal, &totp_disp);
    r.set(
        "dIcon",
        json!({
            "hidden": false,
            "image": { "type": "symbol", "src": e.kind.symbol(), "size": { "width": 16 } },
            "contenttintcolour": e.kind.tint()
        }),
    );
    r.text("dTitle", e.name.clone());
    let mut meta = vec![e.kind.label().to_string()];
    if !e.folder.is_empty() {
        meta.push(e.folder.clone());
    }
    if e.favorite {
        meta.push(tr("★ Favorite", "★ 즐겨찾기").into());
    }
    if e.reprompt {
        meta.push(tr("Authentication required", "재확인 필요").into());
    }
    r.text("dMeta", meta.join("  ·  "));

    for (i, f) in fields.iter().enumerate() {
        let n = i + 1;
        let hide = f.label.is_empty() && !f.present;
        r.set(&format!("dRow{n}"), json!({ "hidden": hide }));
        r.text(&format!("dLbl{n}"), f.label);
        r.set(
            &format!("dVal{n}"),
            json!({
                "text": f.value,
                "colour": if f.present { "labelColor" } else { "tertiaryLabelColor" }
            }),
        );
        let usable = f.present && !(e.kind == Kind::Note && f.slot != Slot::Main);
        r.set(
            &format!("dKey{n}"),
            json!({ "text": if usable { f.slot.key() } else { "" } }),
        );
    }
    let main_label = match e.kind {
        Kind::Login => tr("Copy password", "비밀번호 복사"),
        Kind::Card => tr("Copy card number", "카드 번호 복사"),
        Kind::Identity => tr("Copy name", "이름 복사"),
        Kind::Note => tr("Copy note", "메모 복사"),
        Kind::SshKey => tr("Copy public key", "공개 키 복사"),
    };
    let main_present = fields.get(1).is_some_and(|f| f.present);
    r.set(
        "primaryBtn",
        json!({ "enabled": main_present, "text": format!("{main_label}  ↩") }),
    );
    r.set("pasteBtn", json!({ "enabled": main_present }));
    r.set("webBtn", json!({ "enabled": true }));
    r.set(
        "revealHint",
        json!({ "text": if ctx.reveal { tr("⌘I Hide", "⌘I 가리기") } else { tr("⌘I Reveal", "⌘I 보기") } }),
    );
    e.has_totp
}

pub fn footer(r: &mut Resp, msg: &str, tone: &str) {
    let colour = match tone {
        "ok" => "systemGreenColor",
        "warn" => "systemOrangeColor",
        "err" => "systemRedColor",
        _ => "secondaryLabelColor",
    };
    r.set("footerMsg", json!({ "text": msg, "colour": colour }));
}

pub fn footer_hint() -> &'static str {
    tr(
        "↩ Copy and close  ·  ⌘S Favorite",
        "↩ 복사 후 닫기  ·  ⌘S 즐겨찾기",
    )
}

// ---------------------------------------------------------------- Lock / login / busy

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TouchId {
    Disabled,
    Setup,
    Ready,
}

pub fn lock_update(r: &mut Resp, status: &VaultStatus, touch: TouchId) {
    show_pane(r, Pane::Lock);
    let ready = touch == TouchId::Ready;
    let host = host_label(&status.server_url);
    let account = if status.email.is_empty() {
        host
    } else {
        format!("{}  ·  {host}", status.email)
    };
    r.text("lockSub", account);
    r.set(
        "lockIcon",
        json!({ "image": {
            "type": "symbol",
            "src": if ready { "touchid" } else { "lock.fill" },
            "size": { "width": if ready { 24 } else { 20 } }
        }}),
    );
    r.set("touchAction", json!({ "hidden": !ready }));
    r.set("touchBtn", json!({ "enabled": ready }));
    r.set("forgetRow", json!({ "hidden": !ready }));
    r.set("rememberChk", json!({ "hidden": touch != TouchId::Setup }));
    if touch != TouchId::Setup {
        r.set("rememberChk", json!({ "checked": false }));
    }
    r.set("pwField", json!({ "text": "", "focus": true }));
    r.set("lockMsg", json!({ "hidden": true, "text": "" }));
    r.pulse(3.0);
}

pub fn lock_msg(r: &mut Resp, msg: &str, tone: &str) {
    let colour = match tone {
        "err" => "systemRedColor",
        "ok" => "systemGreenColor",
        _ => "secondaryLabelColor",
    };
    r.resize(COMPACT_WIDTH, LOCK_HEIGHT + MESSAGE_HEIGHT);
    r.set(
        "lockMsg",
        json!({ "hidden": false, "text": msg, "colour": colour }),
    );
    r.set("pwField", json!({ "focus": true }));
}

pub fn login_update(r: &mut Resp, title: &str, body: [&str; 2], button: Option<&str>) {
    show_pane(r, Pane::Login);
    r.text("loginTitle", title);
    r.text("loginBody1", body[0]);
    r.text("loginBody2", body[1]);
    match button {
        Some(b) => r.set("loginBtn", json!({ "hidden": false, "text": b })),
        None => r.set("loginBtn", json!({ "hidden": true })),
    };
}

pub fn busy_update(r: &mut Resp, msg: &str) {
    show_pane(r, Pane::Busy);
    r.text("busyLbl", msg);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locked(touch: TouchId) -> Resp {
        let status = VaultStatus {
            status: crate::api::Status::Locked,
            email: "alice@example.com".into(),
            server_url: "https://vault.example.com".into(),
            last_sync: None,
        };
        let mut r = Resp::default();
        lock_update(&mut r, &status, touch);
        r
    }

    #[test]
    fn lock_shows_only_applicable_touch_id_controls() {
        for (mode, ready, setup) in [
            (TouchId::Disabled, false, false),
            (TouchId::Setup, false, true),
            (TouchId::Ready, true, false),
        ] {
            let r = locked(mode).into_value();
            let ids = &r["update"]["ids"];
            assert_eq!(ids["touchAction"]["hidden"], !ready);
            assert_eq!(ids["touchBtn"]["enabled"], ready);
            assert_eq!(ids["forgetRow"]["hidden"], !ready);
            assert_eq!(ids["rememberChk"]["hidden"], !setup);
            assert_eq!(ids["pwField"]["focus"], true);
            assert_eq!(ids["lockMsg"]["hidden"], true);
            assert_eq!(r["pulse"]["interval"], 3.0);
        }
    }

    #[test]
    fn compact_lock_grows_for_feedback_and_restores_the_list() {
        let mut r = locked(TouchId::Ready);
        assert_eq!(
            r.extra["window"]["resize"],
            json!({"width":440,"height":104})
        );
        assert_eq!(r.ids["listPane"]["hidden"], true);
        lock_msg(&mut r, "인증 취소", "");
        assert_eq!(r.extra["window"]["resize"]["height"], 126);
        assert_eq!(r.ids["lockMsg"]["hidden"], false);
        show_pane(&mut r, Pane::List);
        assert_eq!(
            r.extra["window"]["resize"],
            json!({"width":780,"height":610})
        );
        assert_eq!(r.ids["lockPane"]["hidden"], true);
        assert_eq!(r.ids["listPane"]["hidden"], false);
    }

    #[test]
    fn iso_parse() {
        assert_eq!(parse_iso("1970-01-01T00:00:00.000Z"), Some(0));
        assert_eq!(parse_iso("2026-12-10T07:49:17.122Z"), Some(1_796_888_957));
        assert_eq!(parse_iso("bad"), None);
    }

    #[test]
    fn resp_merges_props() {
        let mut r = Resp::default();
        r.set("a", json!({"text": "x"}));
        r.set("a", json!({"hidden": true}));
        let v = r.into_value();
        assert_eq!(v["update"]["ids"]["a"]["text"], "x");
        assert_eq!(v["update"]["ids"]["a"]["hidden"], true);
    }
}
