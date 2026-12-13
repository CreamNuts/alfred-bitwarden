//! Language is fixed for the lifetime of one Alfred action. Only interface
//! strings pass through here. Vault data stays exactly as the CLI returned it.

use core_foundation::{array::CFArray, base::TCFType, string::CFString};
use core_foundation_sys::locale::CFLocaleCopyPreferredLanguages;
use std::sync::LazyLock;

fn system_language() -> String {
    // Core Foundation returns a retained array of BCP 47 language tags.
    let languages: CFArray<CFString> =
        unsafe { CFArray::wrap_under_create_rule(CFLocaleCopyPreferredLanguages()) };
    languages.get(0).map(|s| s.to_string()).unwrap_or_default()
}

fn choose_korean(setting: &str, system: impl FnOnce() -> String) -> bool {
    match setting {
        "ko" => true,
        "en" => false,
        _ => system()
            .split(['-', '_'])
            .next()
            .is_some_and(|tag| tag.eq_ignore_ascii_case("ko")),
    }
}

static KOREAN: LazyLock<bool> = LazyLock::new(|| {
    choose_korean(
        &std::env::var("bw_language").unwrap_or_default(),
        system_language,
    )
});

pub fn korean() -> bool {
    *KOREAN
}

pub fn tr<'a>(en: &'a str, ko: &'a str) -> &'a str {
    if korean() { ko } else { en }
}

// Both branches are checked by format!, including named placeholders.
macro_rules! tr_format {
    ($en:literal, $ko:literal $(, $arg:expr)* $(,)?) => {
        if $crate::i18n::korean() {
            format!($ko $(, $arg)*)
        } else {
            format!($en $(, $arg)*)
        }
    };
}
pub(crate) use tr_format;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_or_follow_system() {
        assert!(choose_korean("ko", || panic!()));
        assert!(!choose_korean("en", || panic!()));
        assert!(choose_korean("auto", || "ko-KR".into()));
        assert!(choose_korean("", || "ko_KR".into()));
        assert!(!choose_korean("auto", || "en-KR".into()));
        assert!(!choose_korean("auto", || "de-DE".into()));
    }
}
