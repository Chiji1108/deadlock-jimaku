use super::*;
use crate::terms::Term;
use RuleAction::{Exclude, Keep};
use RuleCondition::{After, Always, Before, Phrase};

fn rule(id: &str, condition: RuleCondition, value: &str, action: RuleAction) -> TermRule {
    TermRule {
        id: id.into(),
        word: "Seven".into(),
        language: "en".into(),
        condition,
        value: value.into(),
        action,
        enabled: true,
    }
}

fn selected(rules: &TermRules, text: &str) -> Vec<Option<RuleAction>> {
    text.to_lowercase()
        .match_indices("seven")
        .map(|(start, s)| {
            rules
                .custom_at("en", text, start, start + s.len())
                .map(|r| r.action)
        })
        .collect()
}

#[test]
fn scope_is_one_occurrence_and_the_newest_matching_rule_wins() {
    let mut rules = TermRules {
        custom: vec![
            rule("short", After, "seconds", Exclude),
            rule("level", Before, "level", Exclude),
            rule("hero", Always, "", Keep),
        ],
        ..Default::default()
    };
    let text = "Seven got level seven in seven seconds. Seven shot seven.";
    assert_eq!(
        selected(&rules, text),
        [
            Some(Keep),
            Some(Exclude),
            Some(Exclude),
            Some(Keep),
            Some(Keep)
        ]
    );
    rules.custom[1].enabled = false;
    rules.custom[2].language = "ja".into();
    assert_eq!(
        selected(&rules, text),
        [None, None, Some(Exclude), None, None]
    );
    assert_eq!(selected(&rules, "seven secondstones"), [None]);
}

#[test]
fn phrase_uses_both_sides_of_this_occurrence_with_unicode_normalization() {
    let rules = TermRules {
        custom: vec![rule(
            "duration",
            Phrase,
            "for   ＳＥＶＥＮ seconds",
            Exclude,
        )],
        ..Default::default()
    }
    .sanitized()
    .unwrap();
    assert_eq!(
        selected(
            &rules,
            "Seven is down for seven  seconds. Seven seconds. For seven minutes."
        ),
        [None, Some(Exclude), None, None]
    );
    assert_eq!(
        selected(&rules, "For seven seconds. Beforefor seven seconds."),
        [Some(Exclude), None]
    );
    let mut jp = rule("container", Phrase, "ポケットに入れる", Exclude);
    jp.language = "ja".into();
    jp.word = "ポケット".into();
    let japanese = TermRules {
        custom: vec![jp],
        ..Default::default()
    }
    .sanitized()
    .unwrap();
    let text = "ポケットに入れる。ポケットを倒した。";
    let applied: Vec<_> = text
        .match_indices("ポケット")
        .map(|(i, w)| japanese.custom_at("ja", text, i, i + w.len()).is_some())
        .collect();
    assert_eq!(applied, [true, false]);
}

#[test]
fn refuses_unknown_languages_duplicate_ids_and_conditions_that_cannot_match() {
    let check = |custom| {
        TermRules {
            custom,
            ..Default::default()
        }
        .sanitized()
        .is_err()
    };
    let mut good = rule("a", Always, "", Keep);
    assert!(check(vec![rule("a", Phrase, "seventeen", Keep)]));
    assert!(check(vec![rule("a", After, "   ", Keep)]));
    assert!(check(vec![good.clone(), good.clone()]));
    assert!(check(
        (0..101)
            .map(|n| rule(&n.to_string(), Always, "", Exclude))
            .collect()
    ));
    good.language = "xx".into();
    assert!(check(vec![good]));
}

#[test]
fn examples_are_executable_and_each_exception_can_be_disabled() {
    for example in EXAMPLES {
        let term = Term {
            reference: "hero:1".into(),
            text: example.word.into(),
            en: example.word.into(),
            reading: String::new(),
        };
        let assess = |text: &str, disabled| {
            let start = text
                .to_lowercase()
                .rfind(&example.word.to_lowercase())
                .unwrap();
            let hit = Found {
                start,
                end: start + example.word.len(),
                term: &term,
                alternatives: &[],
                approximate: false,
            };
            TermRules {
                disabled,
                ..Default::default()
            }
            .assess(example.language, text, &hit)
        };
        let result = assess(example.exclude, vec![]);
        assert_eq!(result.reason, TermReason::Builtin { id: example.id });
        assert!(!result.include);
        assert!(assess(example.keep, vec![]).include);
        assert!(assess(example.exclude, vec![example.id]).include);
    }
}

#[test]
fn korean_phrase_keeps_the_particle_and_the_word_boundary() {
    let phrase = |value: &str| {
        TermRules {
            custom: vec![TermRule {
                word: "헤이즈".into(),
                language: "ko".into(),
                ..rule("kr", Phrase, value, Exclude)
            }],
            ..Default::default()
        }
        .sanitized()
    };
    let rules = phrase("헤이즈가 왔다").unwrap();
    let name = "헤이즈";
    assert!(
        rules
            .custom_at("ko", "헤이즈가 왔다!", 0, name.len())
            .is_some()
    );
    assert!(
        rules
            .custom_at("ko", "헤이즈는 왔다!", 0, name.len())
            .is_none()
    );
    assert!(phrase("헤이즈가방").is_err());
    assert!(phrase("내헤이즈가 왔다").is_err());
}
