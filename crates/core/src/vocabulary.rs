//! 手で登録する用語（DESIGN.md 8.6）。deadlock-api に項目のないゲームの言葉（ADS、ファーム、ディナイなど）と、
//! 使う人が自分で足す言葉。
//!
//! 用語の辞書に基本用語（`EntityKind::Term`）として足す（`apply`）。そうすると、文字起こしへのヒントと、
//! 翻訳での書き方（その言語の名前に置き換える）が、API から取った基本用語と同じ仕組みで効く。
//! 別名は持たせない。聞き取りたいのは書いてある言葉そのもので、言い換えを当てると、関係ない文で引っかかる。
//! 略した言い方は、同じ英語に当たる別の 1 行として書く

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::types::{Entity, EntityKind, Glossary, LangCode};

/// 標準で入れておく言葉（id、英語、日本語）。パッチで変わらない、ジャンルの言い方だけを書く。
/// ふつうの言葉と重なるもの（プッシュ、ウェーブ、ビルド）は、関係ない文で当たるので載せない。
/// 入れなくても聞き取れて訳せる言葉（ジャングル、ヘッドショット、リロード）も載せない（DESIGN.md 8.6 の実測）。
/// 「ウルト」は、持ち主のスキルにする仕組みが別にある（`decide.rs`）
const STANDARD: &[(&str, &str, &str)] = &[
    ("ads", "ADS", "ADS"),
    ("farm", "Farm", "ファーム"),
    ("deny", "Deny", "ディナイ"),
    ("gank", "Gank", "ガンク"),
    ("roam", "Roam", "ローム"),
    ("zipline", "Zipline", "ジップライン"),
    ("trooper", "Trooper", "トルーパー"),
    ("midboss", "Mid Boss", "ミッドボス"),
    ("rejuvenator", "Rejuvenator", "リジュビネーター"),
];

/// 自分で足せる言葉の数（用語のヒントには上限があるので、増やしすぎない）
pub const MAX_WORDS: usize = 100;
/// 切れる標準の用語の数（標準の用語は数十個。サーバーが受ける数と同じ。DESIGN.md 8.7）
const MAX_OFF: usize = 100;
/// 言葉の長さ（字）。1 字の言葉は、字幕の中で探さない（`decide.rs` の `index`）
const NAME_CHARS: std::ops::RangeInclusive<usize> = 2..=40;

/// 自分で足した言葉
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(default, rename_all = "camelCase")]
#[ts(export)]
pub struct Word {
    /// 用語の参照（`term:{id}`）に使う。英小文字と数字
    pub id: String,
    /// 言語ごとの書き方（話す言語、英語、翻訳先。入れていない言語は `filled` が埋める）
    pub names: BTreeMap<LangCode, String>,
}

/// 標準の用語（API から取った基本用語と、`STANDARD`）。操作パネルの一覧に出す
#[derive(Clone, Debug, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct StandardWord {
    /// `term:{id}`
    pub reference: String,
    pub names: BTreeMap<LangCode, String>,
    /// 使う人が切った（辞書に入れていない）
    pub off: bool,
}

fn reference(id: &str) -> String {
    format!("term:{id}")
}

/// 操作パネルから届いた一覧を、保存できる形に整える。空の書き方は捨てる。
/// 書き方が 1 つもない言葉、短すぎる・長すぎる書き方、同じ id は、エラーにして何も変えない
pub fn sanitized(words: Vec<Word>) -> Result<Vec<Word>, String> {
    if words.len() > MAX_WORDS {
        return Err(format!("too many terms (at most {MAX_WORDS})"));
    }
    let mut ids = BTreeSet::new();
    let mut cleaned = Vec::new();
    for word in words {
        // 標準の言葉（英字だけ）や API の用語（数字だけ）の id と重ならないよう、英字と数字の両方を求める
        let plain = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit();
        let mixed = word.id.chars().any(|c| c.is_ascii_digit())
            && word.id.chars().any(|c| c.is_ascii_lowercase());
        if word.id.len() > 32 || !word.id.chars().all(plain) || !mixed {
            return Err(format!("bad term id: {:?}", word.id));
        }
        if !ids.insert(word.id.clone()) {
            return Err(format!("duplicate term id: {}", word.id));
        }
        let names: BTreeMap<LangCode, String> = (word.names.iter())
            .map(|(lang, name)| (lang.clone(), name.trim().to_owned()))
            .filter(|(_, name)| !name.is_empty())
            .collect();
        let limit = crate::lang::LANGUAGES.len();
        if names.is_empty()
            || names.len() > limit
            || names.keys().any(|code| crate::lang::find(code).is_none())
        {
            return Err(format!("a term needs 1 to {limit} supported names"));
        }
        if let Some(name) =
            (names.values()).find(|name| !NAME_CHARS.contains(&name.chars().count()))
        {
            return Err(format!(
                "the term must be {NAME_CHARS:?} characters: {name:?}"
            ));
        }
        cleaned.push(Word { names, ..word });
    }
    Ok(cleaned)
}

/// 切った標準の用語の参照を整える（同じものは 1 つに）
pub fn sanitized_off(off: Vec<String>) -> Result<Vec<String>, String> {
    let off: BTreeSet<String> = off.into_iter().collect();
    if off.len() > MAX_OFF {
        return Err(format!("too many terms switched off (at most {MAX_OFF})"));
    }
    // 用語の id は、英字と数字（`reference`）
    let valid = |reference: &str| {
        reference.strip_prefix("term:").is_some_and(|id| {
            (1..=59).contains(&id.len())
                && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        })
    };
    match off.iter().find(|reference| !valid(reference)) {
        Some(bad) => Err(format!("bad term reference: {bad:?}")),
        None => Ok(off.into_iter().collect()),
    }
}

/// 辞書の言語に名前がなければ、ある名前で埋める（翻訳でも、その言葉が出るように）。英語、日本語、ほかの順に使う。
/// 名前が 1 つもなければ None
pub(crate) fn filled(
    names: &BTreeMap<LangCode, String>,
    glossary: &Glossary,
) -> Option<BTreeMap<LangCode, String>> {
    let known = ["en", "ja"].iter().find_map(|lang| names.get(*lang));
    let fallback = known.or_else(|| names.values().next())?.clone();
    let mut names = names.clone();
    for lang in glossary.languages.iter().map(String::as_str).chain(["en"]) {
        names
            .entry(lang.to_owned())
            .or_insert_with(|| fallback.clone());
    }
    Some(names)
}

fn entity(id: &str, names: BTreeMap<LangCode, String>) -> Entity {
    Entity {
        kind: EntityKind::Term,
        class_name: id.to_owned(),
        names,
        ruby: None,
        icon: None,
        slot: None,
        hero: None,
        ability_slot: None,
        aliases: Vec::new(),
    }
}

/// 用語の辞書に、標準の言葉（`STANDARD`）と自分で足した言葉を入れ、切ってある標準の用語（`off`）を外す。
/// 戻り値は、標準の用語の一覧（API から取った基本用語も含む。切ってあるものも載せる）
pub fn apply(glossary: &mut Glossary, words: &[Word], off: &[String]) -> Vec<StandardWord> {
    for (id, en, ja) in STANDARD {
        let names = BTreeMap::from([
            ("en".to_owned(), en.to_string()),
            ("ja".to_owned(), ja.to_string()),
        ]);
        if let Some(names) = filled(&names, glossary) {
            glossary.entities.insert(reference(id), entity(id, names));
        }
    }
    let standard: Vec<StandardWord> = (glossary.entities.iter())
        .filter(|(_, entity)| entity.kind == EntityKind::Term)
        .map(|(reference, entity)| StandardWord {
            reference: reference.clone(),
            names: entity.names.clone(),
            off: off.contains(reference),
        })
        .collect();
    glossary
        .entities
        .retain(|reference, _| !off.contains(reference));
    for word in words {
        if let Some(names) = filled(&word.names, glossary) {
            glossary
                .entities
                .insert(reference(&word.id), entity(&word.id, names));
        }
    }
    standard
}

#[cfg(test)]
mod tests {
    use super::*;

    fn glossary() -> Glossary {
        Glossary {
            client_version: 1,
            languages: vec!["ja".into(), "en".into(), "ko".into()],
            entities: BTreeMap::new(),
        }
    }

    fn word(id: &str, names: &[(&str, &str)]) -> Word {
        Word {
            id: id.into(),
            names: (names.iter())
                .map(|(lang, name)| (lang.to_string(), name.to_string()))
                .collect(),
        }
    }

    #[test]
    fn standard_and_own_terms_join_the_glossary() {
        let mut glossary = glossary();
        let own = word("a1", &[("ja", "ねこ船長")]);
        let standard = apply(&mut glossary, &[own], &[]);
        let deny = &glossary.entities["term:deny"];
        assert_eq!(deny.kind, EntityKind::Term);
        assert_eq!(
            (deny.names["ja"].as_str(), deny.names["en"].as_str()),
            ("ディナイ", "Deny")
        );
        // 名前のない言語は、英語で埋める
        assert_eq!(deny.names["ko"], "Deny");
        // 自分の言葉に英語がなければ、ある書き方で埋める
        assert_eq!(glossary.entities["term:a1"].names["en"], "ねこ船長");
        // 一覧に出すのは、標準の用語だけ
        assert!(
            standard
                .iter()
                .any(|term| term.reference == "term:deny" && !term.off)
        );
        assert!(standard.iter().all(|term| term.reference != "term:a1"));
    }

    #[test]
    fn a_standard_term_switched_off_leaves_the_glossary_but_stays_listed() {
        let mut glossary = glossary();
        let standard = apply(&mut glossary, &[], &["term:farm".into()]);
        assert!(!glossary.entities.contains_key("term:farm"));
        assert!(
            standard
                .iter()
                .any(|term| term.reference == "term:farm" && term.off)
        );
    }

    #[test]
    fn one_term_can_keep_names_for_all_game_languages() {
        let mut entry = Word {
            id: "a1".into(),
            names: crate::lang::LANGUAGES
                .iter()
                .map(|l| (l.code.into(), format!("word {}", l.code)))
                .collect(),
        };
        assert_eq!(sanitized(vec![entry.clone()]).unwrap(), vec![entry.clone()]);
        entry.names.clear();
        entry.names.insert("xx".into(), "Unknown".into());
        assert!(sanitized(vec![entry]).is_err());
    }

    #[test]
    fn terms_are_checked_before_saving() {
        let cleaned = sanitized(vec![word("a1", &[("ja", " ガンク "), ("en", "")])]).unwrap();
        assert_eq!(cleaned, vec![word("a1", &[("ja", "ガンク")])]);
        // 1 字の言葉は、字幕の中で探さない
        assert!(sanitized(vec![word("a1", &[("ja", "壺")])]).is_err());
        assert!(sanitized(vec![word("a1", &[("ja", "")])]).is_err());
        // 標準の言葉や API の用語の id とは重ならない
        assert!(sanitized(vec![word("deny", &[("ja", "ディナイ")])]).is_err());
        assert!(sanitized(vec![word("123", &[("ja", "ディナイ")])]).is_err());
        let twice = vec![
            word("a1", &[("ja", "ガンク")]),
            word("a1", &[("ja", "ローム")]),
        ];
        assert!(sanitized(twice).is_err());
        assert!(sanitized_off(vec!["hero:1".into()]).is_err());
        assert!(sanitized_off(vec!["term:".into()]).is_err());
        assert!(sanitized_off(vec!["term:a b".into()]).is_err());
        assert_eq!(
            sanitized_off(vec!["term:farm".into(), "term:farm".into()])
                .unwrap()
                .len(),
            1
        );
    }
}
