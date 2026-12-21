//! ゲーム用語らしさの判断材料。確率ではない。文の中の同じ名前でも出現範囲ごとに集める。
use super::Found;
use super::rules::{Assessment, BuiltinId, CheckScope, TermReason, TermRules, english_ambiguity};
use super::words::{Words, normalized};
use serde::Serialize;
use ts_rs::TS;
use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Signal {
    Name,
    Similar,
    Common,
    Several,
    Builtin,
    Gameplay,
    Nearby,
    Recent,
    Everyday,
}

impl Signal {
    fn points(self) -> i8 {
        match self {
            Self::Name | Self::Gameplay => 3,
            Self::Similar => -1,
            Self::Common => -2,
            Self::Several => -3,
            Self::Nearby => 1,
            Self::Recent => 2,
            Self::Everyday | Self::Builtin => -5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Band {
    Game,
    Uncertain,
    Plain,
}

#[derive(Clone, Debug, Serialize, TS)]
#[ts(export)]
pub struct Evidence {
    pub total: i8,
    pub band: Band,
    pub signals: Vec<(Signal, i8)>,
}

impl Evidence {
    fn from_signals(signals: Vec<Signal>) -> Self {
        let signals: Vec<_> = signals.into_iter().map(|s| (s, s.points())).collect();
        let total = signals.iter().map(|(_, points)| points).sum::<i8>();
        let band = match total {
            3.. => Band::Game,
            ..=-3 => Band::Plain,
            _ => Band::Uncertain,
        };
        Self {
            total,
            band,
            signals,
        }
    }
}

/// 常にひとつ前の確定字幕までを使う。文をまたぐ補強は、表記が一致した候補だけ。
fn recent<'a>(
    index: &'a Words,
    language: &str,
    prior: &[String],
    rules: &TermRules,
) -> Vec<&'a str> {
    prior
        .iter()
        .rev()
        .take(2)
        .flat_map(|line| {
            index
                .find_with_rules(line, language, rules)
                .into_iter()
                .filter(|hit| !hit.approximate)
                .map(|hit| hit.term.reference.as_str())
        })
        .collect()
}

fn neighbors(text: &str, a: &Found<'_>, b: &Found<'_>) -> bool {
    if a.term.reference == b.term.reference || b.approximate {
        return false;
    }
    let between = if a.end <= b.start {
        &text[a.end..b.start]
    } else if b.end <= a.start {
        &text[b.end..a.start]
    } else {
        return false;
    };
    between.len() <= 60 && !between.contains(['.', '?', '!', '。', '！', '？', ';', '\n'])
}

/// 言語共通の処理。個別の文脈が扱える言語から、判断材料を足していく。
pub(crate) fn weigh(
    index: &Words,
    language: &str,
    text: &str,
    prior: &[String],
    rules: &TermRules,
    hits: &[Found<'_>],
) -> Vec<Assessment> {
    if hits.is_empty() {
        return vec![];
    }
    let recent = if language == "en" {
        recent(index, language, prior, rules)
    } else {
        vec![]
    };
    hits.iter()
        .enumerate()
        .map(|(i, hit)| {
            let mut local = rules.assess(language, text, hit);
            // ルールで確定したものを点数で覆さない。英語以外は個別に検証するまで同名候補を中心に扱う。
            if language != "en"
                || matches!(
                    local.reason,
                    TermReason::Profile | TermReason::Custom | TermReason::Rule { .. }
                )
            {
                return local;
            }
            let mut signals = vec![if hit.approximate {
                Signal::Similar
            } else {
                Signal::Name
            }];
            if !hit.alternatives.is_empty() {
                signals.push(Signal::Several);
            }
            if !hit.approximate && english_ambiguity(&hit.term.en) {
                signals.push(Signal::Common);
            }
            // 数量や単位のように形のはっきりしたものは、直前の発話で同名のヒーローが出ても混ぜない。
            if matches!(local.reason, TermReason::Builtin { .. }) {
                signals.push(Signal::Builtin);
            } else {
                if recent.contains(&hit.term.reference.as_str()) {
                    signals.push(Signal::Recent);
                }
                let mut adjacent = i
                    .checked_sub(1)
                    .and_then(|j| hits.get(j))
                    .into_iter()
                    .chain(hits.get(i + 1));
                if adjacent.any(|other| neighbors(text, hit, other)) {
                    signals.push(Signal::Nearby);
                }
                english_signals(&mut signals, text, hit, &mut local, rules);
            }
            let evidence = Evidence::from_signals(signals);
            local.include = evidence.total > 0 || evidence.total == 0 && local.include;
            local.ask = match rules.scope {
                CheckScope::All => true,
                CheckScope::Auto => {
                    evidence.band == Band::Uncertain || !hit.alternatives.is_empty()
                }
                CheckScope::Local => false,
            };
            local.evidence = Some(evidence);
            local
        })
        .collect()
}

fn english_signals(
    signals: &mut Vec<Signal>,
    text: &str,
    hit: &Found<'_>,
    local: &mut Assessment,
    rules: &TermRules,
) {
    let boundary = ['.', ',', '?', '!', ';', '\n'];
    let left = normalized(
        text[..hit.start]
            .rsplit(boundary)
            .next()
            .unwrap_or_default(),
    );
    let right = normalized(text[hit.end..].split(boundary).next().unwrap_or_default());
    let prev = left.unicode_words().rev().take(5).collect::<Vec<_>>();
    let next = right.unicode_words().take(5).collect::<Vec<_>>();
    let near = |words: &[&str]| prev.iter().chain(&next).any(|w| words.contains(w));
    let game = near(&[
        "ult",
        "ults",
        "ulted",
        "ulting",
        "gank",
        "ganked",
        "lane",
        "lanes",
        "farming",
        "respawn",
        "respawning",
        "respawned",
        "flank",
        "flanking",
        "pushing",
        "dome",
        "abilities",
        "cooldown",
        "teamfight",
        "stun",
        "stunned",
        "heal",
        "heals",
        "spectating",
    ]);
    let ordinary = if hit.term.reference.starts_with("hero:") {
        match hit.term.en.as_str() {
            "Seven"
                if matches!(next.first(), Some(&"people" | &"thirty" | &"o'clock"))
                    || prev.starts_with(&["to", "count"])
                    || matches!(next.first(), Some(&"kills" | &"assists"))
                        && matches!(
                            prev.first(),
                            Some(&"have" | &"has" | &"got" | &"and" | &"with")
                        ) =>
            {
                Some(BuiltinId::SevenCount)
            }
            "Pocket"
                if near(&[
                    "wallet", "coins", "phone", "keys", "jacket", "pants", "jeans", "purse",
                ]) || prev.starts_with(&["my", "empty"]) =>
            {
                Some(BuiltinId::PocketPossession)
            }
            "Kelvin"
                if near(&[
                    "temperature",
                    "degrees",
                    "thousand",
                    "hundred",
                    "lighting",
                    "convert",
                ]) || prev.starts_with(&["in", "water"]) =>
            {
                Some(BuiltinId::KelvinTemperature)
            }
            "Silver"
                if near(&["gold", "bronze", "metal", "necklace", "jewelry", "ring"])
                    || prev.starts_with(&["of", "made"]) =>
            {
                Some(BuiltinId::SilverIdiom)
            }
            _ => None,
        }
    } else {
        None
    };
    if let Some(id) = ordinary.filter(|id| !rules.disabled.contains(id)) {
        local.reason = TermReason::Builtin { id };
        signals.push(Signal::Everyday);
    } else if game {
        signals.push(Signal::Gameplay);
    }
}
