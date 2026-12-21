//! 画面、トレイ、通知で共有する言語。音声認識と翻訳の言語（lang.rs）には依存しない。
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// 保存する選択。自動のままなら、次に起動したときの OS の言語を使う。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum UiLanguage {
    #[default]
    System,
    Ja,
    En,
}

/// いま画面に表示する言語。OBS ドックや Chrome の設定が違っていても、アプリの言語にそろえる。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
#[ts(export)]
pub enum Locale {
    Ja,
    En,
}

impl UiLanguage {
    pub fn resolve(self) -> Locale {
        static SYSTEM: LazyLock<Locale> =
            LazyLock::new(|| Locale::preferred(sys_locale::get_locales()));
        match self {
            Self::System => *SYSTEM,
            Self::Ja => Locale::Ja,
            Self::En => Locale::En,
        }
    }
}

impl Locale {
    pub fn text(self, ja: &'static str, en: &'static str) -> &'static str {
        match self {
            Self::Ja => ja,
            Self::En => en,
        }
    }

    fn preferred(tags: impl IntoIterator<Item = impl AsRef<str>>) -> Self {
        tags.into_iter()
            .find_map(|tag| {
                match tag
                    .as_ref()
                    .split(['-', '_', '.'])
                    .next()?
                    .to_ascii_lowercase()
                    .as_str()
                {
                    "ja" => Some(Self::Ja),
                    "en" => Some(Self::En),
                    _ => None,
                }
            })
            .unwrap_or(Self::En)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_supported_language_in_order_then_english() {
        assert_eq!(Locale::preferred(["ja-JP", "en-US"]), Locale::Ja);
        assert_eq!(Locale::preferred(["de-DE", "JA_jp.UTF-8"]), Locale::Ja);
        assert_eq!(Locale::preferred(["en-GB", "ja-JP"]), Locale::En);
        assert_eq!(Locale::preferred(["zh-Hans", "javanese"]), Locale::En);
        assert_eq!(Locale::preferred(Vec::<String>::new()), Locale::En);
        assert_eq!(UiLanguage::En.resolve(), Locale::En);
        assert_eq!(UiLanguage::Ja.resolve(), Locale::Ja);
    }
}
