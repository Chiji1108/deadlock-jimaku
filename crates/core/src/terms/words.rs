//! 日本語以外の名前。表記をそろえた単語で比較し、字幕には元のつづり・空白・記号を残す。
//! 途中の字幕でも毎回探すので、辞書を受け取ったら、同じ単語から始まる名前を木にまとめる。
use std::collections::HashMap;
use std::ops::Range;

use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;

use super::{
    Found, Term,
    rules::{BuiltinId, TermRules},
};
use crate::types::Glossary;

#[derive(Default)]
pub struct Words {
    root: Node,
    language: String,
}

#[derive(Default)]
struct Node {
    next: HashMap<String, Node>,
    term: Option<Term>,
    alternatives: Vec<String>,
}

struct Word {
    range: Range<usize>,
    key: String,
}

pub(super) fn normalized(word: &str) -> String {
    word.nfkc().collect::<String>().to_lowercase()
}

/// Unicode の単語境界。Haze’s や I'm はアポストロフィの前でも区切る。
/// ハイフンは音声認識が空白にしやすい。句点やコンマを飛び越して複数の単語をつなげない。
fn words(text: &str) -> Vec<Word> {
    let mut words = Vec::new();
    let mut offset = 0;
    for part in text.split_inclusive(['\'', '’']) {
        let stem = part.trim_end_matches(['\'', '’']);
        for (i, word) in stem.split_word_bound_indices() {
            if word.trim().is_empty() || matches!(word, "-" | "‐" | "‑" | "\u{200b}") {
                continue;
            }
            let start = offset + i;
            words.push(Word {
                range: start..start + word.len(),
                key: normalized(word),
            });
        }
        if stem.len() != part.len() {
            words.push(Word {
                range: offset + stem.len()..offset + part.len(),
                key: "'".into(),
            });
        }
        offset += part.len();
    }
    words
}

/// "Seven is down for seven seconds" のように同じつづりが一文に混じる。
/// 数の単位や慣用句で区別できるときだけヒーロー扱いを外す。句読点は越えない。
pub(super) fn exclusion(text: &str, start: usize, end: usize) -> Option<BuiltinId> {
    let word = normalized(&text[start..end]);
    let key = word.as_str();
    let rule = match key {
        "seven" => BuiltinId::SevenCount,
        "pocket" => BuiltinId::PocketPossession,
        "kelvin" => BuiltinId::KelvinTemperature,
        "silver" => BuiltinId::SilverIdiom,
        _ => return None,
    };
    let words = words(text);
    let at = words.iter().position(|w| w.range.start == start)?;
    let mut before = words[..at].iter().rev().map(|w| w.key.as_str());
    let prev = before.next().unwrap_or_default();
    let next = words.get(at + 1).map_or("", |w| w.key.as_str());
    let matched = match key {
        "seven" => {
            matches!(
                prev,
                "level" | "lvl" | "wave" | "minute" | "round" | "tier" | "number"
            ) || matches!(
                next,
                "seconds"
                    | "secs"
                    | "minutes"
                    | "mins"
                    | "hours"
                    | "days"
                    | "weeks"
                    | "months"
                    | "years"
                    | "times"
                    | "percent"
                    | "%"
                    | "hundred"
                    | "thousand"
                    | "million"
                    | "k"
                    | "souls"
                    | "points"
                    | "stacks"
                    | "players"
                    | "games"
            )
        }
        "pocket" if next != "'" => {
            prev == "back" && matches!(before.next(), Some("my" | "your" | "his" | "her" | "their"))
                || prev == "of" && before.next() == Some("out")
                || matches!(prev, "my" | "your" | "his" | "her" | "their")
                    && matches!(before.next(), Some("in" | "into" | "from" | "check"))
        }
        "kelvin" => prev.chars().next().is_some_and(|c| c.is_ascii_digit()),
        "silver" => matches!(next, "lining" | "medal"),
        _ => false,
    };
    matched.then_some(rule)
}

// 聞き違いを先に直す場合も、手動ルールが元のつづりに当たる場合も、同じ正式名を参照する。
fn english_correction(word: &str) -> Option<(&'static str, &'static str)> {
    Some(match word {
        "beboop" => ("Bebop", "hero:"),
        "midboss" => ("Mid Boss", "term:midboss"),
        "hayes" => ("Haze", "hero:"),
        _ => return None,
    })
}

impl Words {
    pub fn new(glossary: &Glossary, language: &str) -> Self {
        let mut tree = Self {
            language: language.into(),
            ..Self::default()
        };
        // 同じ名前なら、説明を出せるアイテム、ほかの正式名、呼ばれ方の順。
        for (reference, entity) in &glossary.entities {
            let Some(en) = entity.names.get("en") else {
                continue;
            };
            if let Some(name) = entity.spoken_name(language) {
                tree.insert(reference, name, en);
                // 「Mo & Krill」を音声認識は "Mo and Krill" と書くことがある。
                if language == "en" && name.contains('&') {
                    tree.insert(reference, &name.replace('&', " and "), en);
                }
            }
        }
        for (reference, entity) in &glossary.entities {
            if let Some(en) = entity.names.get("en") {
                for alias in &entity.aliases {
                    tree.insert(reference, alias, en);
                }
            }
        }
        if language == "en" && glossary.entities.contains_key("term:zipline") {
            tree.insert("term:zipline", "zip line", "Zipline");
        }
        tree
    }

    /// 英語の音声認識で確認した表記だけを直す。人の名前・登録済みの用語があればそちらを優先する。
    /// Hayes は人名としても使うので、同じ発話にゲームの固有名詞がある場合に限る。
    #[cfg(test)]
    fn correct_english(&self, text: &str) -> String {
        self.correct(text, &crate::settings::Settings::default())
    }

    pub fn correct(&self, text: &str, settings: &crate::settings::Settings) -> String {
        let mut out = String::new();
        let mut start = 0;
        for word in words(text) {
            let Some((name, kind)) = english_correction(&word.key) else {
                continue;
            };
            // 文脈判定に渡す名前や手動ルールが指定した表記は、先に書き換えない。
            if (word.key == "hayes"
                && settings.engines.terms == crate::settings::TermsEngine::Server)
                || settings
                    .term_rules
                    .custom_at("en", text, word.range.start, word.range.end)
                    .is_some()
            {
                continue;
            }
            let Some(official) = self.lookup(name) else {
                continue;
            };
            if !official.reference.starts_with(kind) || self.root.next.contains_key(&word.key) {
                continue;
            }
            if word.key == "hayes"
                && !self.find(text).iter().any(|f| {
                    ["hero:", "ability:", "item:"]
                        .iter()
                        .any(|kind| f.term.reference.starts_with(kind))
                })
            {
                continue;
            }
            out.push_str(&text[start..word.range.start]);
            out.push_str(name);
            start = word.range.end;
        }
        out.push_str(&text[start..]);
        out
    }

    fn lookup(&self, name: &str) -> Option<&Term> {
        let mut node = &self.root;
        for word in words(name) {
            node = node.next.get(&word.key)?;
        }
        node.term.as_ref()
    }

    fn insert(&mut self, reference: &str, name: &str, en: &str) {
        let mut node = &mut self.root;
        let parts = words(name);
        if parts.is_empty() {
            return;
        }
        for word in parts {
            node = node.next.entry(word.key).or_default();
        }
        if let Some(first) = &node.term {
            if first.reference == reference || node.alternatives.iter().any(|r| r == reference) {
                return;
            }
            if !reference.starts_with("item:") {
                node.alternatives.push(reference.into());
                return;
            }
            node.alternatives.push(first.reference.clone());
        }
        node.term = Some(Term {
            reference: reference.into(),
            text: name.into(),
            reading: String::new(),
            en: en.into(),
        });
    }

    pub fn find(&self, text: &str) -> Vec<Found<'_>> {
        self.find_with_rules(text, &self.language, &TermRules::default())
    }

    pub fn find_with_rules(&self, text: &str, language: &str, rules: &TermRules) -> Vec<Found<'_>> {
        self.candidates(text)
            .into_iter()
            .filter(|found| rules.assess(language, text, found).include)
            .collect()
    }

    /// 名前を見つけるところまで。日常語の除外や判定モデルの答えは別の段で適用する。
    pub fn candidates(&self, text: &str) -> Vec<Found<'_>> {
        let words = words(text);
        let mut found = Vec::new();
        let mut i = 0;
        while i < words.len() {
            let mut node = &self.root;
            let mut longest = None;
            for (j, word) in words.iter().enumerate().skip(i) {
                let exact = node.next.get(&word.key);
                if let Some(child) = exact
                    && let Some(term) = &child.term
                {
                    longest = Some((
                        j,
                        word.range.end,
                        term,
                        child.alternatives.as_slice(),
                        false,
                    ));
                } else if self.language == "ko" {
                    // 語全体の登録を先に使う。助詞の後は名前を続けず、本文にそのまま残す。
                    for (stem, end) in super::korean::stems(&word.key, &text[word.range.clone()]) {
                        if let Some(child) = node.next.get(stem)
                            && let Some(term) = &child.term
                        {
                            longest = Some((
                                j,
                                word.range.start + end,
                                term,
                                child.alternatives.as_slice(),
                                false,
                            ));
                            break;
                        }
                    }
                }
                let Some(child) = exact else { break };
                node = child;
            }
            // 単独の短縮名や人名にもなる音は候補だけにする。登録済みの名前を優先。
            if self.language == "en" && longest.is_none() {
                let possible = match words[i].key.as_str() {
                    "mo" | "moe" => Some(("Mo & Krill", "hero:")),
                    key => english_correction(key),
                };
                if let Some((name, kind)) = possible
                    && let Some(term) = self.lookup(name).filter(|t| t.reference.starts_with(kind))
                {
                    longest = Some((i, words[i].range.end, term, &[][..], true));
                }
            }
            if let Some((j, end, term, alternatives, approximate)) = longest {
                found.push(Found {
                    start: words[i].range.start,
                    end,
                    term,
                    alternatives,
                    approximate,
                });
                i = j + 1;
            } else {
                i += 1;
            }
        }
        found
    }
}

/// 一人称の位置。翻訳用の用語には含めない。
pub fn pronouns(text: &str, names: &[String]) -> Vec<Range<usize>> {
    let names: Vec<_> = names.iter().map(|s| normalized(s)).collect();
    words(text)
        .into_iter()
        .filter(|word| names.contains(&word.key))
        .map(|word| word.range)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_the_longest_name_without_damaging_the_original_text() {
        let mut names = Words::default();
        for name in [
            "Haze",
            "Extended",
            "Extended Magazine",
            "Hunter's Aura",
            "High-Velocity Rounds",
            "Straße",
            "İpek",
            "Динамо",
        ] {
            names.insert(name, name, name);
        }
        let text =
            "🎙 HAZE’s extended  magazine, Hunter’s Aura. High velocity Rounds. STRAßE! İpek ДИНАМО";
        let found = names.find(text);
        assert_eq!(
            found
                .iter()
                .map(|t| &text[t.start..t.end])
                .collect::<Vec<_>>(),
            [
                "HAZE",
                "extended  magazine",
                "Hunter’s Aura",
                "High velocity Rounds",
                "STRAßE",
                "İpek",
                "ДИНАМО"
            ]
        );
        assert!(
            names
                .find("unhazed haze2 hazel x_haze hunter. s aura")
                .is_empty()
        );
        assert_eq!(names.find("extended, magazine")[0].term.text, "Extended");
    }

    #[test]
    fn spoken_names_survive_accents_width_and_optional_line_breaks() {
        for (official, spoken) in [
            ("Nébula", "Ne\u{301}bula"),
            ("Chargeur\u{a0}XL", "chargeur XL"),
            ("Haze", "ＨＡＺＥ"),
            ("\u{200b}เฮซ\u{200b}", "เฮซ"),
            ("\u{200b}พัดเดิล\u{200b}พันช์\u{200b}", "พัดเดิลพันช์"),
            ("岚梦", "岚梦"),
        ] {
            let mut names = Words::default();
            names.insert("hero:13", official, "Haze");
            let found = names.find(spoken);
            assert_eq!(found.len(), 1, "{official} / {spoken}");
            assert_eq!(&spoken[found[0].start..found[0].end], spoken);
        }
    }

    #[test]
    fn english_corrections_require_the_glossary_and_respect_names() {
        let mut table = Words::default();
        table.insert("hero:1", "Haze", "Haze");
        table.insert("ability:1", "Bullet Dance", "Bullet Dance");
        table.insert("hero:2", "Bebop", "Bebop");
        let input = "Hayes used Bullet Dance. Beboop’s at MidBoss.";
        assert_eq!(
            table.correct_english(input),
            "Haze used Bullet Dance. Bebop’s at MidBoss."
        );
        table.insert("term:midboss", "Mid Boss", "Mid Boss");
        assert_eq!(
            table.correct_english(input),
            "Haze used Bullet Dance. Bebop’s at Mid Boss."
        );
        assert_eq!(
            table.correct_english("Hayes and MidBosses"),
            "Hayes and MidBosses"
        );
        table.insert("person:a1", "Hayes", "Hayes");
        assert_eq!(
            table.correct_english("Hayes used Bullet Dance"),
            "Hayes used Bullet Dance"
        );
    }

    #[test]
    fn explicit_rules_for_misheard_names_keep_the_original_spelling() {
        use crate::terms::rules::{RuleAction, RuleCondition, TermReason, TermRule};
        let mut names = Words {
            language: "en".into(),
            ..Default::default()
        };
        names.insert("hero:2", "Bebop", "Bebop");
        names.insert("term:midboss", "Mid Boss", "Mid Boss");
        let mut settings = crate::settings::Settings::default();
        let rules = &mut settings.term_rules;
        for (word, action) in [
            ("beboop", RuleAction::Keep),
            ("midboss", RuleAction::Exclude),
        ] {
            rules.custom.push(TermRule {
                id: word.into(),
                word: word.into(),
                condition: RuleCondition::Always,
                action,
                language: "en".into(),
                value: String::new(),
                enabled: true,
            });
        }
        let text = "Beboop’s at MidBoss.";
        assert_eq!(names.correct(text, &settings), text);
        let hits = names.candidates(text);
        let decisions =
            crate::terms::evidence::weigh(&names, "en", text, &[], &settings.term_rules, &hits);
        assert_eq!(hits.len(), 2);
        assert_eq!(hits[0].term.reference, "hero:2");
        assert_eq!(hits[1].term.reference, "term:midboss");
        assert!(decisions[0].include && !decisions[1].include);
        assert!(
            decisions
                .iter()
                .all(|d| !d.ask && matches!(d.reason, TermReason::Rule { .. }))
        );
    }

    #[test]
    fn distinguish_english_callouts_from_numbers_and_common_phrases() {
        let mut names = Words::new(
            &crate::types::Glossary {
                client_version: 1,
                languages: vec!["en".into()],
                entities: Default::default(),
            },
            "en",
        );
        for hero in ["Seven", "Pocket", "Kelvin", "Silver", "Haze"] {
            names.insert(&format!("hero:{hero}"), hero, hero);
        }
        for (text, expected) in [
            ("Seven is down for seven seconds.", vec!["Seven"]),
            ("Seven’s at level seven.", vec!["Seven"]),
            (
                "seven hundred souls to go, then we gank seven",
                vec!["Seven"],
            ),
            ("Seven K souls on Pocket", vec!["Pocket"]),
            ("Seven, minutes ago I called it.", vec!["Seven"]),
            (
                "Look for Seven. Seven kills Haze!",
                vec!["Seven", "Seven", "Haze"],
            ),
            ("It's in my pocket. Pocket is one hit.", vec!["Pocket"]),
            ("Get back Pocket. It's in my back pocket.", vec!["Pocket"]),
            ("Kelvin is here. My light is 5600 Kelvin.", vec!["Kelvin"]),
            ("Silver lining? Our Silver's fed.", vec!["Silver"]),
            ("I was gone for seven minutes, check your pocket.", vec![]),
        ] {
            let found = names
                .find(text)
                .into_iter()
                .map(|f| f.term.en.as_str())
                .collect::<Vec<_>>();
            assert_eq!(found, expected, "{text}");
        }
        // Hayes は数詞と一緒でも人名のまま。
        let phrase = "I met Hayes seven years ago.";
        assert_eq!(names.correct_english(phrase), phrase);
        let mut profiles = Words {
            language: "en".into(),
            ..Words::default()
        };
        profiles.insert("person:seven", "Seven", "Seven");
        assert_eq!(profiles.find("seven seconds").len(), 1);
    }

    #[test]
    fn korean_particles_stay_outside_the_name_and_respect_longer_words() {
        let mut table = Words {
            language: "ko".into(),
            ..Default::default()
        };
        table.insert("hero:13", "헤이즈", "Haze");
        table.insert("item:1", "확장 탄창", "Extended Magazine");
        table.insert("hero:2", "포켓", "Pocket");
        table.insert("hero:79", "렘", "Rem");
        let sentence =
            "🎙 헤이즈가 포켓에게 확장 탄창을 줬어. 렘이랑 헤이즈는? 헤이즈가방 포켓몬 내포켓을";
        let names = table.find(sentence);
        assert_eq!(
            names
                .iter()
                .map(|h| &sentence[h.start..h.end])
                .collect::<Vec<_>>(),
            ["헤이즈", "포켓", "확장 탄창", "렘", "헤이즈"]
        );
        let decomposed = "헤이즈가".nfd().collect::<String>();
        let h = &table.find(&decomposed)[0];
        assert_eq!(normalized(&decomposed[h.start..h.end]), "헤이즈");
        assert_eq!(normalized(&decomposed[h.end..]), "가");
        table.insert("person:1", "헤이즈가", "Custom");
        assert_eq!(table.find("헤이즈가")[0].term.reference, "person:1");
        table.language = "en".into();
        assert!(table.find("헤이즈는").is_empty());
    }

    #[test]
    fn pronouns_keep_their_boundaries() {
        let text = "I’m Ivy. Cover ME!";
        let words = pronouns(text, &["I".into(), "me".into()]);
        assert_eq!(
            words.into_iter().map(|r| &text[r]).collect::<Vec<_>>(),
            ["I", "ME"]
        );
    }
}
