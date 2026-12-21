//! 候補の採否は出現箇所単位で決める。ローカル字幕、判定モデルに渡す候補、操作画面の試算で共有する。
//! 選ばれなかった語も本文には残し、発話の位置は UTF-8 のバイト位置で扱う。
use super::Found;
use super::words::normalized;
use crate::{lang, types::LangCode};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum CheckScope {
    Auto,
    #[default]
    All,
    Local,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RuleAction {
    Keep,
    Exclude,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum RuleCondition {
    Always,
    Before,
    After,
    Phrase,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct TermRule {
    pub id: String,
    pub language: LangCode,
    pub word: String,
    pub condition: RuleCondition,
    pub value: String,
    pub action: RuleAction,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum BuiltinId {
    SevenCount,
    PocketPossession,
    KelvinTemperature,
    SilverIdiom,
    PocketContainer,
    SilverColor,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase")]
#[ts(export)]
pub struct TermRules {
    pub scope: CheckScope,
    pub disabled: Vec<BuiltinId>,
    /// 新しいものを先に試し、最初の一致を使う。開発者への用語共有には含めない。
    pub custom: Vec<TermRule>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(export)]
pub enum TermReason {
    Dictionary,
    Pronunciation,
    Profile,
    Custom,
    Approximate,
    Builtin { id: BuiltinId },
    Rule { id: String },
}

#[derive(Clone, Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct BuiltinExample {
    pub id: BuiltinId,
    pub language: &'static str,
    pub word: &'static str,
    pub exclude: &'static str,
    pub keep: &'static str,
}

use BuiltinId as B;
pub const EXAMPLES: &[BuiltinExample] = &[
    BuiltinExample {
        id: B::SevenCount,
        language: "en",
        word: "Seven",
        exclude: "Seven is down for seven seconds.",
        keep: "Watch out for Seven!",
    },
    BuiltinExample {
        id: B::PocketPossession,
        language: "en",
        word: "Pocket",
        exclude: "I put my phone in my pocket.",
        keep: "Pocket is on the roof.",
    },
    BuiltinExample {
        id: B::KelvinTemperature,
        language: "en",
        word: "Kelvin",
        exclude: "My light is set to 5600 Kelvin.",
        keep: "Kelvin is skating away.",
    },
    BuiltinExample {
        id: B::SilverIdiom,
        language: "en",
        word: "Silver",
        exclude: "There’s a silver lining.",
        keep: "Silver is in the left lane.",
    },
    BuiltinExample {
        id: B::PocketContainer,
        language: "ja",
        word: "ポケット",
        exclude: "スマホをポケットに入れる",
        keep: "ポケットを倒した",
    },
    BuiltinExample {
        id: B::SilverColor,
        language: "ja",
        word: "シルバー",
        exclude: "シルバーの指輪を買った",
        keep: "シルバーが来た",
    },
];

/// 手で足す条件の空白はひとつと数える。字の全角・半角と大文字・小文字もそろえる。
fn key(s: &str) -> String {
    normalized(s)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn word_boundary(language: &str, next: Option<char>) -> bool {
    matches!(language, "ja" | "zh-Hans" | "zh-Hant" | "th")
        || next.is_none_or(|c| !c.is_alphanumeric() && c != '_')
}

/// 頭や末尾が別の単語の一部なら一致しない。"in" は "win" の末尾には当たらない。
fn ends(language: &str, before: &str, value: &str) -> bool {
    value.is_empty()
        || before
            .strip_suffix(value)
            .is_some_and(|rest| word_boundary(language, rest.chars().next_back()))
}
fn starts(language: &str, after: &str, value: &str) -> bool {
    value.is_empty()
        || after
            .strip_prefix(value)
            .is_some_and(|rest| word_boundary(language, rest.chars().next()))
}

fn phrase_positions<'a>(
    language: &'a str,
    value: &'a str,
    word: &'a str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    value.match_indices(word).filter_map(move |(at, _)| {
        let (left, right) = (&value[..at], &value[at + word.len()..]);
        (word_boundary(language, left.chars().next_back())
            && (word_boundary(language, right.chars().next())
                || (language == "ko" && super::korean::starts_with_particle(right))))
        .then_some((left.trim_end(), right.trim_start()))
    })
}

impl TermRule {
    fn matches(&self, word: &str, before: &str, after: &str) -> bool {
        let language = &self.language;
        let value = key(&self.value);
        match self.condition {
            RuleCondition::Always => true,
            RuleCondition::Before => ends(language, before, &value),
            RuleCondition::After => starts(language, after, &value),
            RuleCondition::Phrase => {
                phrase_positions(language, &value, word).any(|(left, right)| {
                    ends(language, before, left) && starts(language, after, right)
                })
            }
        }
    }
}

impl TermRules {
    pub fn sanitized(mut self) -> Result<Self, String> {
        if self.custom.len() > 100 || self.disabled.len() > EXAMPLES.len() {
            return Err("too many term rules".into());
        }
        let mut ids = std::collections::HashSet::new();
        for rule in &mut self.custom {
            rule.word = rule.word.trim().to_string();
            rule.value = rule.value.trim().to_string();
            if lang::find(&rule.language).is_none()
                || rule.id.is_empty()
                || rule.id.len() > 64
                || !ids.insert(rule.id.clone())
                || !(1..=80).contains(&rule.word.chars().count())
                || rule.value.chars().count() > 160
                || (rule.condition != RuleCondition::Always && rule.value.is_empty())
                || (rule.condition == RuleCondition::Phrase
                    && phrase_positions(&rule.language, &key(&rule.value), &key(&rule.word))
                        .next()
                        .is_none())
            {
                return Err("invalid term rule".into());
            }
        }
        Ok(self)
    }

    pub fn custom_at(
        &self,
        language: &str,
        text: &str,
        start: usize,
        end: usize,
    ) -> Option<&TermRule> {
        if self.custom.is_empty() {
            return None;
        }
        let word = key(&text[start..end]);
        self.custom.iter().find(|rule| {
            rule.enabled
                && rule.language == language
                && key(&rule.word) == word
                && rule.matches(&word, &key(&text[..start]), &key(&text[end..]))
        })
    }

    pub fn assess(&self, language: &str, text: &str, found: &Found<'_>) -> Assessment {
        let word = &text[found.start..found.end];
        let reference = &found.term.reference;
        if let Some(rule) = self.custom_at(language, text, found.start, found.end) {
            return Assessment {
                include: rule.action == RuleAction::Keep,
                reason: TermReason::Rule {
                    id: rule.id.clone(),
                },
                ask: false,
                evidence: None,
            };
        }
        if reference.starts_with("person:") {
            return Assessment::fixed(TermReason::Profile);
        }
        if custom_reference(reference) {
            return Assessment::fixed(TermReason::Custom);
        }
        let builtin = builtin_at(language, text, found.start, found.end, reference)
            .filter(|id| !self.disabled.contains(id));
        let reason = match builtin {
            Some(id) => TermReason::Builtin { id },
            None if found.approximate => TermReason::Approximate,
            None if language == "ja" && word != found.term.text => TermReason::Pronunciation,
            None => TermReason::Dictionary,
        };
        Assessment {
            include: builtin.is_none() && !found.approximate,
            reason,
            evidence: None,
            ask: match self.scope {
                CheckScope::All => true,
                CheckScope::Auto => {
                    builtin.is_none()
                        && (language == "ja" || !found.alternatives.is_empty() || found.approximate)
                }
                CheckScope::Local => false,
            },
        }
    }
}

pub struct Assessment {
    pub include: bool,
    pub reason: TermReason,
    pub ask: bool,
    pub evidence: Option<super::evidence::Evidence>,
}
impl Assessment {
    fn fixed(reason: TermReason) -> Self {
        Self {
            include: true,
            reason,
            ask: false,
            evidence: None,
        }
    }
}

/// vocabulary::sanitized が要求する英数字の混在。公式 ID は数字のみ、標準は英字のみ。
pub fn custom_reference(reference: &str) -> bool {
    reference.strip_prefix("term:").is_some_and(|id| {
        id.chars().any(|c| c.is_ascii_digit()) && id.chars().any(|c| c.is_ascii_alphabetic())
    })
}

/// 略称と日常語にもなる公式名を確かめる。複数語の固有名詞はそのまま残せる。
pub(super) fn english_ambiguity(name: &str) -> bool {
    matches!(
        name,
        "Seven"
            | "Pocket"
            | "Kelvin"
            | "Silver"
            | "Haze"
            | "Ivy"
            | "Warden"
            | "Lash"
            | "Paradox"
            | "Mirage"
            | "Wraith"
            | "Graves"
            | "Shiv"
            | "Viscous"
            | "Dynamo"
            | "Drifter"
            | "Violet"
            | "Bebop"
            | "Baba"
            | "Victor"
            | "Billy"
            | "Paige"
            | "Apollo"
            | "Rem"
            | "Guardian"
            | "Patron"
            | "Walker"
            | "Combo"
            | "Flight"
            | "Doorway"
            | "Farm"
            | "Deny"
            | "Roam"
            | "ADS"
            | "Leech"
            | "Berserker"
            | "Decay"
            | "Fortitude"
            | "Stalker"
            | "Grit"
            | "Frenzy"
            | "Unstoppable"
            | "Refresher"
    )
}

pub fn builtin_at(
    language: &str,
    text: &str,
    start: usize,
    end: usize,
    reference: &str,
) -> Option<BuiltinId> {
    if !reference.starts_with("hero:") {
        return None;
    }
    let word = &text[start..end];
    let tail = text[end..].trim_start();
    match language {
        "en" => super::words::exclusion(text, start, end),
        "ja" if word == "ポケット"
            && [
                "に入れ",
                "にいれ",
                "にしま",
                "から出",
                "の中",
                "に手を",
                "に財布",
            ]
            .iter()
            .any(|part| tail.starts_with(part)) =>
        {
            Some(B::PocketContainer)
        }
        "ja" if word == "シルバー"
            && ["の指輪", "の色", "のネックレス", "アクセサリー", "の車"]
                .iter()
                .any(|part| tail.starts_with(part)) =>
        {
            Some(B::SilverColor)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests;
