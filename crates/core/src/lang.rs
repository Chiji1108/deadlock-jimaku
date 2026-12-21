//! ゲーム、音声認識、翻訳で使う言語コード。サーバーと同じ languages.json から読む。

use crate::types::LangCode;
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
pub struct Language {
    /// 内部の言語コード（BCP 47）
    pub code: &'static str,
    /// deadlock-api の `language` パラメータ
    pub api: &'static str,
    /// 音声認識の `languages`（ISO 639-1）
    pub stt: &'static str,
    pub label: &'static str,
    /// 翻訳の指示に使う英語の言語名
    pub name: &'static str,
    /// Qwen-MT は地域を分けない。中国語の簡体と繁体は別
    pub qwen: &'static str,
}

pub static LANGUAGES: LazyLock<Vec<Language>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("languages.json")).expect("valid built-in language table")
});

pub fn find(code: &str) -> Option<&'static Language> {
    LANGUAGES.iter().find(|l| l.code == code)
}

pub fn english_name(code: &str) -> &str {
    find(code).map_or(code, |l| l.name)
}

/// 未知のコードを取り除き、重複をなくす（順序は保つ）
pub fn normalize(codes: impl IntoIterator<Item = LangCode>) -> Vec<LangCode> {
    let mut out: Vec<LangCode> = Vec::new();
    for code in codes {
        if find(&code).is_some() && !out.contains(&code) {
            out.push(code);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn covers_all_deadlock_api_languages_once() {
        let codes: HashSet<_> = LANGUAGES.iter().map(|l| l.code).collect();
        let apis: HashSet<_> = LANGUAGES.iter().map(|l| l.api).collect();
        assert_eq!(codes.len(), 29);
        assert_eq!(apis.len(), 29);
    }

    #[test]
    fn translation_prompts_distinguish_regional_varieties() {
        assert_eq!(english_name("ru"), "Russian");
        assert_eq!(english_name("zh-Hant"), "Traditional Chinese");
        assert_eq!(english_name("pt-BR"), "Brazilian Portuguese");
    }

    #[test]
    fn normalize_drops_unknown_and_duplicates() {
        let got = normalize(["en", "xx", "ja", "en"].map(String::from));
        assert_eq!(got, vec!["en".to_owned(), "ja".to_owned()]);
    }
}
