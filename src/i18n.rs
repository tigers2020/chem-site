//! 언어 / 게임 용어.
//! 영어와 zh, fr, de, ru, es, pl, ja 의 아이템 이름은 설치된 게임의
//! 공식 문자열 표에서 가져온다. 한국어는 커뮤니티 한글 패치다.
//! 공식 한국어·브라질 포르투갈어 번들에는 문자열이 없다.
//! 한글 표기는 도움말 탭의 용어 사전에서 사용자가 고친 값이 우선한다.

use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    En,
    Ko,
    Zh,
    Fr,
    De,
    Ru,
    Es,
    Pl,
    Ja,
}

impl Lang {
    pub fn code(self) -> &'static str {
        match self {
            Lang::En => "en",
            Lang::Ko => "ko",
            Lang::Zh => "zh",
            Lang::Fr => "fr",
            Lang::De => "de",
            Lang::Ru => "ru",
            Lang::Es => "es",
            Lang::Pl => "pl",
            Lang::Ja => "ja",
        }
    }
    /// 공식 문자열이 없는 코드(pt 등)는 영어다.
    pub fn from_code(s: &str) -> Self {
        match s {
            "ko" => Lang::Ko,
            "zh" => Lang::Zh,
            "fr" => Lang::Fr,
            "de" => Lang::De,
            "ru" => Lang::Ru,
            "es" => Lang::Es,
            "pl" => Lang::Pl,
            "ja" => Lang::Ja,
            _ => Lang::En,
        }
    }
}

include!("terms_loc.rs");

#[derive(Clone, Debug, PartialEq)]
pub struct Tx {
    pub lang: Lang,
    /// 사용자가 고친 한글 표기 (키 → 표기)
    pub ko_over: BTreeMap<String, String>,
}

impl Default for Tx {
    fn default() -> Self {
        Tx { lang: Lang::Ko, ko_over: BTreeMap::new() }
    }
}

impl Tx {
    pub fn en() -> Self {
        Tx { lang: Lang::En, ko_over: BTreeMap::new() }
    }
    pub fn ko(&self) -> bool {
        self.lang == Lang::Ko
    }
    /// 화면 문구. 한국어는 기존 문장, 영어는 영어 문장.
    /// 공식 언어는 짧은 라벨만 번역하고, 없는 문장은 영어로 둔다.
    pub fn s(&self, ko: &str, en: &str) -> String {
        if self.ko() {
            return ko.to_string();
        }
        if self.lang == Lang::En {
            return en.to_string();
        }
        ui_line(self.lang, en).unwrap_or(en).to_string()
    }
    /// 게임 용어. 공식 언어는 문자열 표의 표기.
    pub fn t(&self, key: &str) -> String {
        let Some(term) = LOC_TERMS.iter().find(|t| t.key == key) else {
            return key.to_string();
        };
        if self.lang == Lang::Ko {
            return match self.ko_over.get(key) {
                Some(v) if !v.trim().is_empty() => v.trim().to_string(),
                _ => term.ko.to_string(),
            };
        }
        self.official(term).to_string()
    }
    fn official(&self, term: &LocTerm) -> &'static str {
        match self.lang {
            Lang::En | Lang::Ko => term.en,
            Lang::Zh => term.zh,
            Lang::Fr => term.fr,
            Lang::De => term.de,
            Lang::Ru => term.ru,
            Lang::Es => term.es,
            Lang::Pl => term.pl,
            Lang::Ja => term.ja,
        }
    }
}

fn ui_line(lang: Lang, en: &str) -> Option<&'static str> {
    let row = UI_LINES.iter().find(|row| row.en == en)?;
    Some(match lang {
        Lang::Zh => row.zh,
        Lang::Fr => row.fr,
        Lang::De => row.de,
        Lang::Ru => row.ru,
        Lang::Es => row.es,
        Lang::Pl => row.pl,
        Lang::Ja => row.ja,
        Lang::En | Lang::Ko => row.en,
    })
}

/// 사용자 용어 표기 저장 형식: 한 줄에 "키<TAB>표기"
pub fn encode_overrides(m: &BTreeMap<String, String>) -> String {
    m.iter()
        .filter(|(_, v)| !v.trim().is_empty())
        .map(|(k, v)| format!("{}\t{}", k, v.replace(['\t', '\n'], " ")))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn decode_overrides(s: &str) -> BTreeMap<String, String> {
    s.lines()
        .filter_map(|l| l.split_once('\t'))
        .filter(|(k, _)| TERMS.iter().any(|(t, _, _)| t == k))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// 한국어/영어 문구에 인자를 끼워 넣는 format! (언어별 문장 구조가 달라서 둘 다 받는다)
#[macro_export]
macro_rules! tr {
    ($tx:expr, $ko:literal, $en:literal $(, $a:expr)* $(,)?) => {
        if $tx.ko() { format!($ko $(, $a)*) } else { format!($en $(, $a)*) }
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn term_lookup_and_override() {
        let mut tx = Tx::default();
        assert_eq!(tx.t("blender"), "블렌더");
        tx.ko_over.insert("blender".into(), "믹서".into());
        assert_eq!(tx.t("blender"), "믹서");
        assert_eq!(Tx::en().t("blender"), "Blender");
        // 빈 값은 기본값으로
        tx.ko_over.insert("blender".into(), "  ".into());
        assert_eq!(tx.t("blender"), "블렌더");
    }

    #[test]
    fn overrides_roundtrip() {
        let mut m = BTreeMap::new();
        m.insert("dream_cap".to_string(), "꿈버섯".to_string());
        m.insert("bogus".to_string(), "x".to_string());
        let back = decode_overrides(&encode_overrides(&m));
        assert_eq!(back.get("dream_cap").map(String::as_str), Some("꿈버섯"));
        assert!(back.get("bogus").is_none());
    }

    #[test]
    fn english_is_the_fallback_language() {
        assert_eq!(Lang::from_code("en"), Lang::En);
        assert_eq!(Lang::from_code("ko"), Lang::Ko);
        assert_eq!(Lang::from_code("fr"), Lang::Fr);
        assert_eq!(Lang::from_code("pt"), Lang::En);
        assert_eq!(Lang::from_code(""), Lang::En);
    }

    #[test]
    fn official_labels_match_the_steam_tables() {
        let zh = Tx { lang: Lang::Zh, ko_over: BTreeMap::new() };
        let fr = Tx { lang: Lang::Fr, ko_over: BTreeMap::new() };
        assert_eq!(zh.t("dream_cap"), "梦帽菇");
        assert_eq!(fr.t("dream_cap"), "Amanite onirique");
        assert_eq!(zh.t("base"), "碱");
        assert_eq!(fr.t("heating_plate"), "Plaque chauffante");
        assert_eq!(zh.s("지금 할 일", "Do this now"), "现在做这一步");
        assert_eq!(fr.s("없는 문장", "A long sentence with no label entry"), "A long sentence with no label entry");
    }

    #[test]
    fn keys_unique() {
        let mut keys: Vec<_> = TERMS.iter().map(|t| t.0).collect();
        keys.sort();
        let n = keys.len();
        keys.dedup();
        assert_eq!(n, keys.len());
    }
}
