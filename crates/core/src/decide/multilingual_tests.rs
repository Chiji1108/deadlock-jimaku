use super::*;
use crate::lang::LANGUAGES;
use crate::settings::{EmphasisSource, Engines, Settings};
use crate::terms::rules::{CheckScope, RuleAction, RuleCondition, TermRule};

fn library() -> Loaded {
    let mut loaded = tests::loaded();
    let names = LANGUAGES
        .iter()
        .map(|l| (l.code, if l.code == "ja" { "セブン" } else { "Seven" }))
        .collect::<BTreeMap<_, _>>();
    let g = Arc::make_mut(&mut loaded.glossary);
    g.languages = LANGUAGES.iter().map(|l| l.code.to_string()).collect();
    for (reference, kind, word) in [
        ("hero:2", "hero", "Seven"),
        ("term:a0", "term", "Shorty"),
        ("person:5", "person", "Rae"),
    ] {
        let names = if word == "Seven" {
            json!(names)
        } else {
            json!({"en":word,"ja":word})
        };
        g.entities.insert(
            reference.into(),
            serde_json::from_value(json!({"kind":kind,"names":names,"className":word})).unwrap(),
        );
    }
    loaded
}

#[test]
fn shared_dictionary_and_question_shape_cover_every_game_language() {
    assert_eq!(LANGUAGES.len(), 29);
    let loaded = library();
    for l in LANGUAGES.iter() {
        let code = l.code;
        let mut settings = Settings {
            mic_language: code.into(),
            engines: Engines::BETA,
            ..Default::default()
        };
        let plan = settings.plan();
        assert_eq!(plan.partial.emphasis, Some(EmphasisSource::Terms));
        assert_eq!(plan.finals.emphasis, Some(EmphasisSource::Decisions));
        let word = &loaded.glossary.entities["hero:2"].names[code];
        let text = format!("{word}, {word}!");
        let asker = Asker::new(code.into());
        let all = TermRules {
            scope: CheckScope::All,
            ..Default::default()
        };
        let asked = asker.ask_with_rules("", &text, &[], &loaded, &all).unwrap();
        assert_eq!(asked.candidates.len(), 2, "{code}");
        let count = if code == "en" { 1 } else { 2 };
        assert_eq!(
            asked.request["questions"].as_array().unwrap().len(),
            count,
            "{code}"
        );
        let spans = asked.spans(|id| {
            Some(
                match (code, id) {
                    ("en", "c0") => "second",
                    (_, "c0") => "none",
                    (_, "c1") => "hero:2",
                    _ => panic!("unexpected question {id}"),
                }
                .into(),
            )
        });
        assert_eq!(
            spans,
            [
                Span::Text(format!("{word}, ")),
                Span::Entity {
                    reference: "hero:2".into(),
                    spoken: word.clone()
                },
                Span::Text("!".into())
            ],
            "{code}"
        );
        settings.term_rules.scope = CheckScope::Local;
        assert_eq!(settings.plan().finals.emphasis, Some(EmphasisSource::Terms));
        settings.engines = Engines::CHROME;
        settings.term_rules.scope = CheckScope::All;
        assert_eq!(settings.plan().finals.emphasis, Some(EmphasisSource::Terms));
    }
}

#[test]
fn only_ask_about_ambiguous_occurrences_and_never_override_people_or_custom_rules() {
    let loaded = library();
    let asker = Asker::new("en".into());
    let mut rules = TermRules {
        scope: CheckScope::Auto,
        ..Default::default()
    };
    let text = "Seven is down for seven seconds. Rae, Shorty, Echo Shard!";
    let ask = |rules: &TermRules| asker.ask_with_rules("", text, &[], &loaded, rules).unwrap();
    let auto = ask(&rules);
    assert_eq!(auto.candidates.len(), 1);
    assert!(
        auto.request["questions"][0]["instructions"]
            .as_str()
            .unwrap()
            .contains("⟦Seven⟧ is down for seven seconds")
    );
    rules.scope = CheckScope::All;
    let all = ask(&rules);
    assert_eq!(all.candidates.len(), 3);
    assert!(
        all.request["questions"][0]["instructions"]
            .as_str()
            .unwrap()
            .contains("[1:Seven] is down for [2:seven] seconds")
    );
    rules.custom.push(TermRule {
        id: "force".into(),
        language: "en".into(),
        word: "seven".into(),
        condition: RuleCondition::After,
        value: "seconds".into(),
        action: RuleAction::Keep,
        enabled: true,
    });
    assert_eq!(ask(&rules).candidates.len(), 2);
    let resolved = ask(&rules).resolve(|_| Some("none".into()));
    let spoken = resolved
        .spans
        .iter()
        .filter_map(|s| {
            if let Span::Entity { spoken, .. } = s {
                Some(spoken.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    assert_eq!(spoken, ["seven", "Rae", "Shorty"]);
    rules.scope = CheckScope::Local;
    assert!(!ask(&rules).needs_answers());
}

#[test]
fn missing_or_invalid_answers_fall_back_per_occurrence_with_utf16_positions() {
    let loaded = library();
    let text = "🎮 Seven, Seven, Seven, seven seconds.";
    let asked = Asker::new("en".into())
        .ask_with_rules(
            "",
            text,
            &[],
            &loaded,
            &TermRules {
                scope: CheckScope::All,
                ..Default::default()
            },
        )
        .unwrap();
    let judgment = asked.resolve(|q| match q {
        "c0" => Some("none".into()),
        "c1" => Some("hero:13".into()),
        "c2" => Some("hero:2".into()),
        _ => None,
    });
    let TermAudit::Decisions { checks } = judgment.audit else {
        panic!()
    };
    assert_eq!(checks[0].start, 3);
    assert_eq!(checks[0].end, 8);
    assert_eq!(
        checks.iter().map(|c| c.result).collect::<Vec<_>>(),
        [
            CheckResult::Plain,
            CheckResult::Unanswered,
            CheckResult::Game,
            CheckResult::Unanswered
        ]
    );
    assert_eq!(
        judgment
            .spans
            .iter()
            .filter(|s| matches!(s, Span::Entity { .. }))
            .count(),
        2
    );
    let full = judgment
        .spans
        .iter()
        .map(|s| match s {
            Span::Text(t) => t.as_str(),
            Span::Entity { spoken, .. } => spoken.as_str(),
        })
        .collect::<String>();
    assert_eq!(full, text);
}

#[test]
fn paired_questions_preserve_order_and_use_individual_fallbacks() {
    use CheckResult::{Game, Plain, Unanswered};
    let loaded = library();
    let ask = Asker::new("en".into());
    let text = "Seven got Echo Shard, seven seconds left.";
    for (answer, expected, marked) in [
        (
            Some("both"),
            [Game, Game, Game],
            vec!["Seven", "Echo Shard", "seven"],
        ),
        (
            Some("first"),
            [Game, Game, Plain],
            vec!["Seven", "Echo Shard"],
        ),
        (
            Some("second"),
            [Plain, Game, Game],
            vec!["Echo Shard", "seven"],
        ),
        (Some("none"), [Plain, Game, Plain], vec!["Echo Shard"]),
        (
            Some("hero:2"),
            [Unanswered, Game, Unanswered],
            vec!["Seven", "Echo Shard"],
        ),
        (
            None,
            [Unanswered, Game, Unanswered],
            vec!["Seven", "Echo Shard"],
        ),
    ] {
        let asked = ask
            .ask_with_rules("", text, &[], &loaded, &TermRules::default())
            .unwrap();
        assert_eq!(asked.request["questions"].as_array().unwrap().len(), 2);
        let shard = asked.candidates[1].refs[0].clone();
        let judgment = asked.resolve(|q| match q {
            "c0" => answer.map(str::to_owned),
            "c1" => Some(shard.clone()),
            _ => panic!("unexpected question {q}"),
        });
        let TermAudit::Decisions { checks } = judgment.audit else {
            panic!()
        };
        assert_eq!(
            checks.iter().map(|c| c.result).collect::<Vec<_>>(),
            expected
        );
        assert_eq!(
            judgment
                .spans
                .iter()
                .filter_map(|s| match s {
                    Span::Text(_) => None,
                    Span::Entity { spoken, .. } => Some(spoken.as_str()),
                })
                .collect::<Vec<_>>(),
            marked
        );
    }
}
