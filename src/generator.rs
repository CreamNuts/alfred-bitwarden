//! Password generator sheet. Passwords are generated locally from the OS
//! CSPRNG; passphrases come from `bw serve /generate` (EFF word list).

use crate::api::Api;
use crate::i18n::tr;
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::io::Read;

pub struct Opts {
    pub length: usize,
    pub upper: bool,
    pub lower: bool,
    pub number: bool,
    pub special: bool,
    pub phrase: bool,
}

impl Opts {
    pub fn parse(args: &[String]) -> Self {
        let flag = |i: usize, d: bool| {
            args.get(i)
                .map(|s| matches!(s.as_str(), "1" | "true"))
                .unwrap_or(d)
        };
        let raw_len: usize = args
            .first()
            .and_then(|s| s.trim().parse().ok())
            .unwrap_or(20);
        let phrase = flag(5, false);
        let length = if phrase {
            raw_len.clamp(3, 20)
        } else {
            raw_len.clamp(5, 128)
        };
        let mut o = Self {
            length,
            upper: flag(1, true),
            lower: flag(2, true),
            number: flag(3, true),
            special: flag(4, true),
            phrase,
        };
        if !(o.upper || o.lower || o.number || o.special) {
            o.lower = true;
        }
        o
    }
}

fn random_below(n: u32, pool: &mut impl Read) -> u32 {
    // Rejection sampling: uniform without modulo bias.
    let zone = u32::MAX - (u32::MAX % n);
    loop {
        let mut b = [0u8; 4];
        if pool.read_exact(&mut b).is_err() {
            continue;
        }
        let v = u32::from_le_bytes(b);
        if v < zone {
            return v % n;
        }
    }
}

pub fn password(o: &Opts) -> Result<String> {
    const UPPER: &str = "ABCDEFGHJKLMNPQRSTUVWXYZ";
    const LOWER: &str = "abcdefghijkmnopqrstuvwxyz";
    const DIGIT: &str = "23456789";
    const SPECIAL: &str = "!@#$%^&*-_=+?";
    let mut sets: Vec<&[u8]> = Vec::new();
    if o.upper {
        sets.push(UPPER.as_bytes());
    }
    if o.lower {
        sets.push(LOWER.as_bytes());
    }
    if o.number {
        sets.push(DIGIT.as_bytes());
    }
    if o.special {
        sets.push(SPECIAL.as_bytes());
    }
    if sets.is_empty() || o.length < sets.len() {
        bail!(tr("Check the generator options", "옵션을 확인하세요"));
    }
    let mut rng = std::fs::File::open("/dev/urandom")?;
    let all: Vec<u8> = sets.iter().flat_map(|s| s.iter().copied()).collect();
    // One guaranteed character per enabled set, rest from the union.
    let mut out: Vec<u8> = sets
        .iter()
        .map(|s| s[random_below(s.len() as u32, &mut rng) as usize])
        .collect();
    while out.len() < o.length {
        out.push(all[random_below(all.len() as u32, &mut rng) as usize]);
    }
    for i in (1..out.len()).rev() {
        let j = random_below(i as u32 + 1, &mut rng) as usize;
        out.swap(i, j);
    }
    Ok(String::from_utf8(out)?)
}

pub fn generate(api: &Api, o: &Opts) -> Result<String> {
    if !o.phrase {
        return password(o);
    }
    let path = format!(
        "/generate?passphrase&words={}&separator=-&capitalize{}",
        o.length,
        if o.number { "&includeNumber" } else { "" }
    );
    let data = Api::data(api.get(&path)?)?;
    data.get("data")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| {
            anyhow::anyhow!(tr(
                "Could not generate a passphrase",
                "패스프레이즈를 만들지 못했습니다"
            ))
        })
}

fn regen_action() -> Value {
    json!({
        "type": "script",
        "src": "./bwui-run.sh",
        "args": [
            "gen",
            "{value:genLen.text}",
            "{value:genUpper.checked}",
            "{value:genLower.checked}",
            "{value:genNum.checked}",
            "{value:genSpecial.checked}",
            "{value:genPhrase.checked}"
        ]
    })
}

fn checkbox(id: &str, text: &str, checked: bool) -> Value {
    json!({
        "id": id,
        "type": "checkbox",
        "text": text,
        "checked": checked,
        "events": [{ "triggers": "actioned", "action": regen_action() }]
    })
}

pub fn sheet(initial: &str) -> Value {
    json!({
        "sheet": {
            "id": "genSheet",
            "closeonescape": true,
            "root": {
                "type": "view",
                "layout": "inline",
                "direction": "vertical",
                "padding": 18,
                "spacing": 14,
                "constraints": { "size": { "width": 560, "height": 236 } },
                "components": [
                    {
                        "type": "view",
                        "layout": "border",
                        "components": [
                            {
                                "constraints": { "region": "left" },
                                "type": "label",
                                "text": tr("Password generator", "비밀번호 생성기"),
                                "font": { "size": 15, "weight": "semibold" }
                            },
                            {
                                "constraints": { "region": "right", "position": "centre", "size": { "width": 220 } },
                                "id": "genHint",
                                "type": "label",
                                "text": tr("↩ Copy  ·  ⌘N Generate  ·  Esc Close", "↩ 복사  ·  ⌘N 새로 생성  ·  Esc 닫기"),
                                "textalign": "right",
                                "font": { "size": 11 },
                                "colour": "secondaryLabelColor"
                            }
                        ]
                    },
                    {
                        "type": "view",
                        "layout": "border",
                        "padding": 12,
                        "cornerradius": 8,
                        "background": "#8080801a",
                        "border": { "width": 1, "colour": "#8080802a" },
                        "components": [
                            {
                                "constraints": { "region": "centre", "stretch": "horizontal" },
                                "id": "genOut",
                                "type": "label",
                                "text": initial,
                                "selectable": true,
                                "linebreak": "truncatemiddle",
                                "font": { "size": 17, "weight": "medium", "monospaced": "all" }
                            }
                        ]
                    },
                    {
                        "type": "view",
                        "layout": "inline",
                        "direction": "horizontal",
                        "spacing": 14,
                        "components": [
                            {
                                "type": "label",
                                "text": tr("Length", "길이"),
                                "colour": "secondaryLabelColor",
                                "font": { "size": 12 }
                            },
                            {
                                "id": "genLen",
                                "type": "textfield",
                                "text": "20",
                                "textinsets": { "horizontal": 6, "vertical": 3 },
                                "constraints": { "size": { "width": 48 } },
                                "events": [{ "triggers": "typingstopped", "action": regen_action() }]
                            },
                            checkbox("genUpper", "A-Z", true),
                            checkbox("genLower", "a-z", true),
                            checkbox("genNum", "0-9", true),
                            checkbox("genSpecial", "!@#", true),
                            checkbox("genPhrase", tr("Passphrase", "단어 조합"), false)
                        ]
                    },
                    {
                        "type": "view",
                        "layout": "border",
                        "components": [
                            {
                                "constraints": { "region": "left", "position": "centre" },
                                "id": "genMsg",
                                "type": "label",
                                "text": tr("Length sets the word count for phrases", "단어 조합은 길이를 단어 수로 사용합니다"),
                                "font": { "size": 11 },
                                "colour": "secondaryLabelColor"
                            },
                            {
                                "constraints": { "region": "right", "position": "centre" },
                                "type": "view",
                                "layout": "inline",
                                "direction": "horizontal",
                                "spacing": 6,
                                "components": [
                                    {
                                        "id": "genRegen",
                                        "type": "button",
                                        "text": tr("Generate", "새로 생성"),
                                        "shortcut": "⌘N",
                                        "events": [{ "triggers": "actioned", "action": regen_action() }]
                                    },
                                    {
                                        "id": "genCopy",
                                        "type": "button",
                                        "text": tr("Copy  ↩", "복사  ↩"),
                                        "shortcut": "↩",
                                        "events": [{
                                            "triggers": "actioned",
                                            "action": {
                                                "type": "script",
                                                "src": "./bwui-run.sh",
                                                "args": ["gen-copy"],
                                                "variables": { "bwui_secret": "{value:genOut.text}" }
                                            }
                                        }]
                                    }
                                ]
                            }
                        ]
                    }
                ]
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn password_respects_sets_and_length() {
        let o = Opts::parse(&["24", "1", "0", "1", "0", "0"].map(String::from));
        let p = password(&o).unwrap();
        assert_eq!(p.len(), 24);
        assert!(
            p.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
        );
        assert!(p.chars().any(|c| c.is_ascii_digit()));
        assert!(p.chars().any(|c| c.is_ascii_uppercase()));
    }

    #[test]
    fn clamps_and_falls_back() {
        let o = Opts::parse(&["2", "0", "0", "0", "0", "0"].map(String::from));
        assert_eq!(o.length, 5);
        assert!(o.lower);
        assert!(password(&o).is_ok());
    }
}
