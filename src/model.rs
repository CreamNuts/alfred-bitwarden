//! Vault items, display rows, detail fields and copy actions.

use crate::i18n::{tr, tr_format};
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Login,
    Note,
    Card,
    Identity,
    SshKey,
}

impl Kind {
    pub fn from_type(t: i64) -> Option<Self> {
        Some(match t {
            1 => Kind::Login,
            2 => Kind::Note,
            3 => Kind::Card,
            4 => Kind::Identity,
            5 => Kind::SshKey,
            _ => return None,
        })
    }
    pub fn tab(self) -> &'static str {
        match self {
            Kind::Login => "login",
            Kind::Note => "note",
            Kind::Card => "card",
            Kind::Identity => "identity",
            Kind::SshKey => "ssh",
        }
    }
    pub fn symbol(self) -> &'static str {
        match self {
            Kind::Login => "key.fill",
            Kind::Note => "note.text",
            Kind::Card => "creditcard.fill",
            Kind::Identity => "person.text.rectangle.fill",
            Kind::SshKey => "terminal.fill",
        }
    }
    pub fn tint(self) -> &'static str {
        match self {
            Kind::Login => "systemBlueColor",
            Kind::Note => "systemOrangeColor",
            Kind::Card => "systemPurpleColor",
            Kind::Identity => "systemTealColor",
            Kind::SshKey => "systemGrayColor",
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Kind::Login => tr("Login", "로그인"),
            Kind::Note => tr("Secure note", "보안 메모"),
            Kind::Card => tr("Card", "카드"),
            Kind::Identity => tr("Identity", "신원"),
            Kind::SshKey => tr("SSH key", "SSH 키"),
        }
    }
}

/// Keyboard slots shared by every item type. The detail panel shows which
/// field each slot copies for the selected item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Main,
    U,
    T,
    O,
}

impl Slot {
    pub fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "main" => Slot::Main,
            "u" => Slot::U,
            "t" => Slot::T,
            "o" => Slot::O,
            _ => return None,
        })
    }
    pub fn key(self) -> &'static str {
        match self {
            Slot::Main => "↩",
            Slot::U => "⌘U",
            Slot::T => "⌘T",
            Slot::O => "⌘O",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    pub favorite: bool,
    pub folder: String,
    pub subtitle: String,
    pub hosts: Vec<String>,
    pub has_totp: bool,
    pub reprompt: bool,
    pub organization: bool,
}

fn s<'a>(v: &'a Value, path: &[&str]) -> &'a str {
    let mut cur = v;
    for p in path {
        match cur.get(*p) {
            Some(n) => cur = n,
            None => return "",
        }
    }
    cur.as_str().unwrap_or("")
}

pub fn host_of(uri: &str) -> Option<String> {
    let u = uri.trim();
    if u.is_empty() {
        return None;
    }
    let rest = match u.find("://") {
        Some(i) => &u[i + 3..],
        None => u,
    };
    let scheme = u.find("://").map(|i| &u[..i]).unwrap_or("https");
    if !matches!(scheme, "http" | "https") {
        return None;
    }
    let host = rest
        .split(['/', '?', '#'])
        .next()?
        .rsplit('@')
        .next()?
        .split(':')
        .next()?
        .trim_start_matches("www.")
        .to_ascii_lowercase();
    (!host.is_empty() && host.contains('.')).then_some(host)
}

/// Registrable-ish domain: last two labels, or three for common 2nd-level
/// public suffixes such as co.kr / co.uk / com.au.
pub fn base_domain(host: &str) -> String {
    let labels: Vec<&str> = host.split('.').collect();
    if labels.len() <= 2 {
        return host.to_string();
    }
    let sld = labels[labels.len() - 2];
    let n = if matches!(
        sld,
        "co" | "or" | "go" | "ne" | "ac" | "com" | "net" | "org" | "gov" | "edu"
    ) && labels[labels.len() - 1].len() == 2
    {
        3
    } else {
        2
    };
    labels[labels.len().saturating_sub(n)..].join(".")
}

pub fn site_matches(entry: &Entry, site: &str) -> bool {
    if site.is_empty() {
        return false;
    }
    let want = base_domain(site);
    entry.hosts.iter().any(|h| base_domain(h) == want)
}

fn last4(n: &str) -> String {
    let digits: String = n.chars().filter(char::is_ascii_digit).collect();
    if digits.len() >= 4 {
        digits[digits.len() - 4..].to_string()
    } else {
        String::new()
    }
}

fn join_nonempty(parts: &[&str], sep: &str) -> String {
    parts
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(sep)
}

fn identity_name(v: &Value) -> String {
    join_nonempty(
        &[
            s(v, &["identity", "firstName"]),
            s(v, &["identity", "middleName"]),
            s(v, &["identity", "lastName"]),
        ],
        " ",
    )
}

fn first_line(text: &str) -> String {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .chars()
        .take(120)
        .collect()
}

pub fn entry_from(v: &Value, folders: &HashMap<String, String>) -> Option<Entry> {
    let id = v.get("id")?.as_str()?.to_string();
    let kind = Kind::from_type(v.get("type")?.as_i64()?)?;
    if v.get("deletedDate").is_some_and(|d| !d.is_null()) {
        return None;
    }
    let name = v
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or(tr("(Untitled)", "(이름 없음)"))
        .to_string();
    let folder = v
        .get("folderId")
        .and_then(Value::as_str)
        .and_then(|f| folders.get(f))
        .cloned()
        .unwrap_or_default();
    let mut hosts = Vec::new();
    if let Some(uris) = v.pointer("/login/uris").and_then(Value::as_array) {
        for u in uris {
            if let Some(h) = u.get("uri").and_then(Value::as_str).and_then(host_of)
                && !hosts.contains(&h)
            {
                hosts.push(h);
            }
        }
    }
    let subtitle = match kind {
        Kind::Login => {
            let user = s(v, &["login", "username"]);
            let host = hosts.first().map(String::as_str).unwrap_or("");
            let more = if hosts.len() > 1 {
                format!(" +{}", hosts.len() - 1)
            } else {
                String::new()
            };
            let h = if host.is_empty() {
                String::new()
            } else {
                format!("{host}{more}")
            };
            join_nonempty(&[user, &h], " · ")
        }
        Kind::Card => {
            let brand = s(v, &["card", "brand"]);
            let l4 = last4(s(v, &["card", "number"]));
            let l4 = if l4.is_empty() {
                String::new()
            } else {
                format!("•••• {l4}")
            };
            join_nonempty(&[brand, &l4, s(v, &["card", "cardholderName"])], " · ")
        }
        Kind::Identity => join_nonempty(&[&identity_name(v), s(v, &["identity", "email"])], " · "),
        // Note bodies are secret: never in the row subtitle or search text.
        Kind::Note => String::new(),
        Kind::SshKey => s(v, &["sshKey", "keyFingerprint"]).to_string(),
    };
    Some(Entry {
        id,
        name,
        kind,
        favorite: v.get("favorite").and_then(Value::as_bool).unwrap_or(false),
        folder,
        subtitle,
        hosts,
        has_totp: !s(v, &["login", "totp"]).is_empty(),
        reprompt: v.get("reprompt").and_then(Value::as_i64).unwrap_or(0) == 1,
        organization: v.get("organizationId").is_some_and(|o| !o.is_null()),
    })
}

pub fn folder_map(folders: Vec<(String, String)>) -> HashMap<String, String> {
    folders
        .into_iter()
        .filter(|(id, _)| !id.is_empty())
        .collect()
}

// ---------------------------------------------------------------- Detail

pub struct Field {
    pub label: &'static str,
    pub value: String,
    pub slot: Slot,
    /// Empty fields render dimmed and their slot is a no-op.
    pub present: bool,
}

pub const MASK: &str = "••••••••••••";

fn field(label: &'static str, value: String, slot: Slot) -> Field {
    let present = !value.trim().is_empty();
    Field {
        label,
        value: if present { value } else { "—".into() },
        slot,
        present,
    }
}

fn masked(raw: &str, reveal: bool) -> String {
    if raw.is_empty() {
        String::new()
    } else if reveal {
        raw.to_string()
    } else {
        MASK.to_string()
    }
}

pub fn totp_period(uri: &str) -> u64 {
    uri.split(['?', '&'])
        .find_map(|kv| kv.strip_prefix("period="))
        .and_then(|p| p.parse().ok())
        .filter(|p| *p > 0)
        .unwrap_or(30)
}

pub fn format_totp(code: &str) -> String {
    if code.len() == 6 && code.chars().all(|c| c.is_ascii_digit()) {
        format!("{} {}", &code[..3], &code[3..])
    } else {
        code.to_string()
    }
}

/// Four rows for the detail panel, in slot order U, Main, T, O.
pub fn detail_fields(v: &Value, kind: Kind, reveal: bool, totp_display: &str) -> Vec<Field> {
    match kind {
        Kind::Login => {
            let uris: Vec<String> = v
                .pointer("/login/uris")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|u| u.get("uri").and_then(Value::as_str))
                        .filter(|u| !u.trim().is_empty())
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            let site = match uris.len() {
                0 => String::new(),
                1 => uris[0].clone(),
                n => format!("{}  (+{})", uris[0], n - 1),
            };
            vec![
                field(
                    tr("Username", "사용자명"),
                    s(v, &["login", "username"]).into(),
                    Slot::U,
                ),
                field(
                    tr("Password", "비밀번호"),
                    masked(s(v, &["login", "password"]), reveal),
                    Slot::Main,
                ),
                field(tr("TOTP", "인증 코드"), totp_display.into(), Slot::T),
                field(tr("Website", "웹사이트"), site, Slot::O),
            ]
        }
        Kind::Card => {
            let number = s(v, &["card", "number"]);
            let number_disp = if reveal || number.is_empty() {
                number.to_string()
            } else {
                format!("•••• •••• •••• {}", last4(number))
            };
            let exp = match (s(v, &["card", "expMonth"]), s(v, &["card", "expYear"])) {
                ("", "") => String::new(),
                (m, y) => format!("{:0>2} / {}", m, y),
            };
            vec![
                field(
                    tr("Cardholder", "소유자"),
                    s(v, &["card", "cardholderName"]).into(),
                    Slot::U,
                ),
                field(tr("Number", "카드 번호"), number_disp, Slot::Main),
                field(
                    tr("CVV", "보안 코드"),
                    masked(s(v, &["card", "code"]), reveal),
                    Slot::T,
                ),
                field(tr("Expires", "유효기간"), exp, Slot::O),
            ]
        }
        Kind::Identity => vec![
            field(
                tr("Email", "이메일"),
                s(v, &["identity", "email"]).into(),
                Slot::U,
            ),
            field(tr("Name", "이름"), identity_name(v), Slot::Main),
            field(
                tr("Phone", "전화"),
                s(v, &["identity", "phone"]).into(),
                Slot::T,
            ),
            field(tr("Address", "주소"), identity_address(v), Slot::O),
        ],
        Kind::Note => {
            let notes = s(v, &["notes"]);
            let lines: Vec<&str> = notes
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .collect();
            let (first, preview) = match (reveal, lines.len()) {
                (_, 0) => (String::new(), String::new()),
                (true, _) => (first_line(notes), lines[1..].join("  ·  ")),
                (false, n) => (
                    MASK.to_string(),
                    tr_format!("{n} lines · ⌘I to reveal", "{n}줄 · ⌘I로 보기"),
                ),
            };
            vec![
                field("", String::new(), Slot::U),
                field(tr("Note", "메모"), first, Slot::Main),
                field("", String::new(), Slot::T),
                field("", preview, Slot::O),
            ]
        }
        Kind::SshKey => vec![
            field(
                tr("Fingerprint", "지문"),
                s(v, &["sshKey", "keyFingerprint"]).into(),
                Slot::U,
            ),
            field(
                tr("Public key", "공개 키"),
                s(v, &["sshKey", "publicKey"]).into(),
                Slot::Main,
            ),
            field(
                tr("Private key", "개인 키"),
                masked(s(v, &["sshKey", "privateKey"]), reveal),
                Slot::T,
            ),
            field("", String::new(), Slot::O),
        ],
    }
}

fn identity_address(v: &Value) -> String {
    join_nonempty(
        &[
            s(v, &["identity", "address1"]),
            s(v, &["identity", "address2"]),
            s(v, &["identity", "city"]),
            s(v, &["identity", "state"]),
            s(v, &["identity", "postalCode"]),
            s(v, &["identity", "country"]),
        ],
        ", ",
    )
}

/// What a slot copies, with a human label for the confirmation message.
pub enum SlotAction {
    Copy { label: &'static str, value: String },
    Totp,
    OpenUrl(String),
    Nothing,
}

pub fn slot_action(v: &Value, kind: Kind, slot: Slot) -> SlotAction {
    let copy = |label: &'static str, value: &str| {
        if value.is_empty() {
            SlotAction::Nothing
        } else {
            SlotAction::Copy {
                label,
                value: value.to_string(),
            }
        }
    };
    match (kind, slot) {
        (Kind::Login, Slot::U) => copy(tr("Username", "사용자명"), s(v, &["login", "username"])),
        (Kind::Login, Slot::Main) => copy(tr("Password", "비밀번호"), s(v, &["login", "password"])),
        (Kind::Login, Slot::T) => {
            if s(v, &["login", "totp"]).is_empty() {
                SlotAction::Nothing
            } else {
                SlotAction::Totp
            }
        }
        (Kind::Login, Slot::O) => v
            .pointer("/login/uris")
            .and_then(Value::as_array)
            .and_then(|a| {
                a.iter()
                    .filter_map(|u| u.get("uri").and_then(Value::as_str))
                    .find_map(launchable_url)
            })
            .map(SlotAction::OpenUrl)
            .unwrap_or(SlotAction::Nothing),
        (Kind::Card, Slot::U) => copy(
            tr("Cardholder", "소유자"),
            s(v, &["card", "cardholderName"]),
        ),
        (Kind::Card, Slot::Main) => {
            let digits: String = s(v, &["card", "number"])
                .chars()
                .filter(|c| !c.is_whitespace())
                .collect();
            copy(tr("Number", "카드 번호"), &digits)
        }
        (Kind::Card, Slot::T) => copy(tr("CVV", "보안 코드"), s(v, &["card", "code"])),
        (Kind::Card, Slot::O) => {
            let (m, y) = (s(v, &["card", "expMonth"]), s(v, &["card", "expYear"]));
            if m.is_empty() && y.is_empty() {
                SlotAction::Nothing
            } else {
                let yy = if y.len() == 4 { &y[2..] } else { y };
                SlotAction::Copy {
                    label: tr("Expires", "유효기간"),
                    value: format!("{:0>2}/{}", m, yy),
                }
            }
        }
        (Kind::Identity, Slot::U) => copy(tr("Email", "이메일"), s(v, &["identity", "email"])),
        (Kind::Identity, Slot::Main) => {
            let n = identity_name(v);
            copy(tr("Name", "이름"), &n)
        }
        (Kind::Identity, Slot::T) => copy(tr("Phone", "전화"), s(v, &["identity", "phone"])),
        (Kind::Identity, Slot::O) => {
            let a = identity_address(v);
            copy(tr("Address", "주소"), &a)
        }
        (Kind::Note, Slot::Main) => copy(tr("Note", "메모"), s(v, &["notes"])),
        (Kind::SshKey, Slot::U) => copy(
            tr("Fingerprint", "지문"),
            s(v, &["sshKey", "keyFingerprint"]),
        ),
        (Kind::SshKey, Slot::Main) => {
            copy(tr("Public key", "공개 키"), s(v, &["sshKey", "publicKey"]))
        }
        (Kind::SshKey, Slot::T) => copy(
            tr("Private key", "개인 키"),
            s(v, &["sshKey", "privateKey"]),
        ),
        _ => SlotAction::Nothing,
    }
}

/// Korean object particle: 을 after a final consonant, 를 otherwise.
pub fn eul_reul(word: &str) -> String {
    let batchim = word
        .chars()
        .last()
        .filter(|c| ('가'..='힣').contains(c))
        .map(|c| !(c as u32 - '가' as u32).is_multiple_of(28))
        .unwrap_or(false);
    format!("{word}{}", if batchim { "을" } else { "를" })
}

pub fn launchable_url(uri: &str) -> Option<String> {
    let u = uri.trim();
    if u.is_empty() || u.contains(char::is_whitespace) {
        return None;
    }
    let lower = u.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        Some(u.to_string())
    } else if !u.contains("://") && u.contains('.') {
        Some(format!("https://{u}"))
    } else {
        None
    }
}

pub fn is_secret_slot(kind: Kind, slot: Slot) -> bool {
    matches!(
        (kind, slot),
        (Kind::Login, Slot::Main)
            | (Kind::Login, Slot::T)
            | (Kind::Card, Slot::Main)
            | (Kind::Card, Slot::T)
            | (Kind::SshKey, Slot::T)
            | (Kind::Note, Slot::Main)
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn hosts_and_domains() {
        assert_eq!(
            host_of("https://www.GitHub.com/login").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            host_of("accounts.google.com").as_deref(),
            Some("accounts.google.com")
        );
        assert_eq!(host_of("androidapp://com.x"), None);
        assert_eq!(
            host_of("https://u:p@host.io:8443/x").as_deref(),
            Some("host.io")
        );
        assert_eq!(base_domain("accounts.google.com"), "google.com");
        assert_eq!(base_domain("www.naver.co.kr"), "naver.co.kr");
        assert_eq!(base_domain("localhost"), "localhost");
    }

    #[test]
    fn login_entry_and_slots() {
        let v = json!({
            "id": "a1", "type": 1, "name": "GitHub", "favorite": true, "folderId": "f1",
            "login": { "username": "alice", "password": "pw", "totp": "otpauth://totp/x?secret=A&period=60",
                       "uris": [{"uri": "https://github.com/login"}, {"uri": "https://gist.github.com"}] }
        });
        let folders = HashMap::from([("f1".to_string(), "Dev".to_string())]);
        let e = entry_from(&v, &folders).unwrap();
        assert_eq!(e.subtitle, "alice · github.com +1");
        assert_eq!(e.folder, "Dev");
        assert!(e.has_totp && e.favorite);
        assert!(site_matches(&e, "gist.github.com"));
        assert!(!site_matches(&e, "gitlab.com"));
        match slot_action(&v, Kind::Login, Slot::Main) {
            SlotAction::Copy { value, .. } => assert_eq!(value, "pw"),
            _ => panic!(),
        }
        match slot_action(&v, Kind::Login, Slot::O) {
            SlotAction::OpenUrl(u) => assert_eq!(u, "https://github.com/login"),
            _ => panic!(),
        }
        assert_eq!(totp_period(s(&v, &["login", "totp"])), 60);
        let f = detail_fields(&v, Kind::Login, false, "123 456");
        assert_eq!(f[1].value, MASK);
        assert_eq!(f[3].value, "https://github.com/login  (+1)");
    }

    #[test]
    fn card_masks_number_and_copies_digits() {
        let v = json!({"id":"c","type":3,"name":"Visa","card":{"number":"4111 1111 1111 1234","brand":"Visa","code":"123","expMonth":"4","expYear":"2029"}});
        let e = entry_from(&v, &HashMap::new()).unwrap();
        assert_eq!(e.subtitle, "Visa · •••• 1234");
        let f = detail_fields(&v, Kind::Card, false, "");
        assert_eq!(f[1].value, "•••• •••• •••• 1234");
        assert_eq!(f[3].value, "04 / 2029");
        match slot_action(&v, Kind::Card, Slot::Main) {
            SlotAction::Copy { value, .. } => assert_eq!(value, "4111111111111234"),
            _ => panic!(),
        }
        match slot_action(&v, Kind::Card, Slot::O) {
            SlotAction::Copy { value, .. } => assert_eq!(value, "04/29"),
            _ => panic!(),
        }
    }

    #[test]
    fn trashed_items_are_skipped() {
        let v = json!({"id":"t","type":2,"name":"x","deletedDate":"2026-01-01"});
        assert!(entry_from(&v, &HashMap::new()).is_none());
    }

    #[test]
    fn particles() {
        assert_eq!(eul_reul("사용자명"), "사용자명을");
        assert_eq!(eul_reul("비밀번호"), "비밀번호를");
        assert_eq!(eul_reul("공개 키"), "공개 키를");
    }

    #[test]
    fn launchable_urls_only() {
        assert_eq!(
            launchable_url("example.com").as_deref(),
            Some("https://example.com")
        );
        assert_eq!(launchable_url("javascript:alert(1)"), None);
        assert_eq!(launchable_url("file:///etc/passwd"), None);
    }
}
