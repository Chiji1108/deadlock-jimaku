//! 配布版と同じ、途中 → 確定 → 判定の経路。ループバックのみでテストし、外部 API には接続しない。
use super::*;
use crate::access::Server;
use crate::annotate::Annotator;
use crate::settings::Engines;
use crate::terms::rules::{CheckScope, RuleAction, RuleCondition, TermRule, TermRules};
use crate::types::CheckResult;
use axum::{Json, Router, http::StatusCode, routing::post};
use serde_json::{Value, json};
use std::sync::atomic::{AtomicUsize, Ordering};

const CALL: &str = "Seven is down for seven seconds.";

fn game() -> crate::assets::Loaded {
    let glossary: Glossary = serde_json::from_value(json!({
        "clientVersion":1,"languages":["en","ja"],
        "entities":{
            "hero:2":{"kind":"hero","className":"seven","names":{"en":"Seven","ja":"セブン"}},
            "hero:50":{"kind":"hero","className":"pocket","names":{"en":"Pocket","ja":"ポケット"}},
            "item:1":{"kind":"item","className":"echo_shard","names":{"en":"Echo Shard","ja":"エコーシャード"}}
        }
    })).unwrap();
    crate::assets::Loaded {
        glossary: Arc::new(glossary),
        requested: vec![],
        root: Default::default(),
        aliases: Default::default(),
    }
}

async fn finish_english(
    scope: CheckScope,
    custom: Vec<TermRule>,
    sentence: &str,
    status: StatusCode,
    choices: Value,
) -> (Enriched, usize, Vec<Token>) {
    finish_for("en", scope, custom, sentence, status, choices).await
}

async fn finish_for(
    language: &'static str,
    scope: CheckScope,
    custom: Vec<TermRule>,
    sentence: &str,
    status: StatusCode,
    choices: Value,
) -> (Enriched, usize, Vec<Token>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = format!("http://{}", listener.local_addr().unwrap());
    let route = post(move |Json(body): Json<Value>| async move {
        seen.fetch_add(1, Ordering::Relaxed);
        assert!(!body["questions"].as_array().unwrap().is_empty());
        assert!(
            body["state"]
                .as_str()
                .unwrap()
                .contains(crate::lang::english_name(language))
        );
        assert!(!body.to_string().contains("private-user-rule"));
        (
            status,
            Json(if status == StatusCode::OK {
                json!({"choices":choices})
            } else {
                json!({"error":"busy"})
            }),
        )
    });
    let server = tokio::spawn(async move {
        axum::serve(listener, Router::new().route("/v2/decide", route)).await
    });
    let mut settings = Settings {
        mic_language: language.into(),
        translate_to: vec![],
        engines: Engines::BETA,
        term_rules: TermRules {
            scope,
            custom,
            ..Default::default()
        },
        ..Default::default()
    };
    settings.subtitle_display.furigana = false;
    let dir = tempfile::tempdir().unwrap();
    let store = Store::new(Ok(settings), dir.path().to_owned());
    store.set_glossary(game());
    let settings = store.settings();
    let plan = settings.plan();
    let mut annotator = Annotator::new(store.clone(), &settings).await;
    let (interim, _) = annotator.annotate(sentence, &plan.partial);
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let crate::annotate::Annotation {
        tokens,
        translate,
        review,
    } = annotator.annotate_with_context(sentence, &plan.finals, &[]);
    let accesses = Accesses::default().with_server(Some(Server::new(&api, "test".into())));
    let finisher = Finisher::new(store, &settings, &accesses, None);
    let heard = Heard {
        id: "speech".into(),
        context: vec![],
        tokens,
        review,
        text: sentence.into(),
    };
    let enriched = finisher
        .finish(heard, translate, None, &plan.finals, |_| {})
        .await
        .unwrap();
    server.abort();
    (enriched, calls.load(Ordering::Relaxed), interim)
}

fn terms(tokens: &[Token]) -> Vec<&str> {
    tokens
        .iter()
        .filter_map(|t| match t {
            Token::Entity {
                spoken: Some(s), ..
            } => Some(s.as_str()),
            _ => None,
        })
        .collect()
}

#[tokio::test]
async fn rate_limited_keeps_local_terms_and_never_retries() {
    let (result, calls, interim) = finish_english(
        CheckScope::All,
        vec![],
        CALL,
        StatusCode::TOO_MANY_REQUESTS,
        Value::Null,
    )
    .await;
    assert_eq!(calls, 1);
    assert_eq!(terms(&interim), ["Seven"]);
    assert_eq!(result.source, interim);
    assert_eq!(result.term_audit, Some(TermAudit::Fallback));
}

#[tokio::test]
async fn automatic_checks_only_the_ambiguous_occurrence_and_respects_none() {
    let (result, calls, interim) = finish_english(
        CheckScope::Auto,
        vec![],
        CALL,
        StatusCode::OK,
        json!({"c0":"none"}),
    )
    .await;
    assert_eq!(calls, 1);
    assert_eq!(terms(&interim), ["Seven"]);
    assert!(terms(&result.source).is_empty());
    let Some(TermAudit::Decisions { checks }) = result.term_audit else {
        panic!()
    };
    assert_eq!(checks.len(), 1);
    assert_eq!(checks[0].result, CheckResult::Plain);
    let (result, calls, _) = finish_english(
        CheckScope::All,
        vec![],
        CALL,
        StatusCode::OK,
        json!({"c0":"second"}),
    )
    .await;
    assert_eq!(calls, 1);
    assert_eq!(terms(&result.source), ["seven"]);
}

#[tokio::test]
async fn local_manual_and_unambiguous_paths_make_zero_requests() {
    let mut rule = TermRule {
        id: "my-rule".into(),
        word: "Seven".into(),
        condition: RuleCondition::Always,
        action: RuleAction::Exclude,
        language: "en".into(),
        value: String::new(),
        enabled: true,
    };
    for (scope, rules, text, expected) in [
        (CheckScope::Local, vec![], CALL, vec!["Seven"]),
        (
            CheckScope::Auto,
            vec![],
            "Grab Echo Shard.",
            vec!["Echo Shard"],
        ),
        (CheckScope::All, vec![rule.clone()], CALL, vec![]),
        (
            CheckScope::Auto,
            vec![],
            "Respawning in seven seconds.",
            vec![],
        ),
        (CheckScope::All, vec![], "Reset now!", vec![]),
    ] {
        let (result, calls, interim) =
            finish_english(scope, rules, text, StatusCode::OK, json!({})).await;
        assert_eq!(calls, 0, "{text}");
        assert_eq!(terms(&interim), expected);
        assert_eq!(terms(&result.source), expected);
        assert_eq!(result.term_audit, Some(TermAudit::Local));
    }
    rule.action = RuleAction::Keep;
    let (result, calls, _) =
        finish_english(CheckScope::All, vec![rule], CALL, StatusCode::OK, json!({})).await;
    assert_eq!(calls, 0);
    assert_eq!(terms(&result.source), ["Seven", "seven"]);
}

#[tokio::test]
async fn japanese_adjudication_distinguishes_each_pocket_and_falls_back_on_busy() {
    let sentence = "ポケットに入れる。ポケットを倒した。";
    let (result, calls, interim) = finish_for(
        "ja",
        CheckScope::All,
        vec![],
        sentence,
        StatusCode::OK,
        json!({"c0":"hero:50", "c1":"none"}),
    )
    .await;
    assert_eq!(calls, 1);
    assert_eq!(terms(&interim), ["ポケット"]);
    assert_eq!(terms(&result.source), ["ポケット"]);
    assert!(matches!(result.source.first(), Some(Token::Entity { .. })));
    let Some(TermAudit::Decisions { checks }) = result.term_audit else {
        panic!()
    };
    assert_eq!(checks.len(), 2);
    assert_eq!(checks[0].result, CheckResult::Game);
    assert_eq!(checks[1].result, CheckResult::Plain);
    assert_eq!((checks[0].start, checks[1].start), (0, 9));
    for status in [StatusCode::TOO_MANY_REQUESTS, StatusCode::OK] {
        let (result, calls, _) =
            finish_for("ja", CheckScope::All, vec![], sentence, status, json!({})).await;
        assert_eq!(calls, 1);
        assert_eq!(spans_of(&result.source, None), spans_of(&interim, None));
        if status == StatusCode::OK {
            let Some(TermAudit::Decisions { checks }) = result.term_audit else {
                panic!()
            };
            assert!(checks.iter().all(|c| c.result == CheckResult::Unanswered));
        } else {
            assert_eq!(result.term_audit, Some(TermAudit::Fallback));
        }
    }
}

#[tokio::test]
async fn a_japanese_reading_survives_finalization_and_can_be_pinned_without_a_request() {
    let sentence = "ぽけっとを倒した。";
    let (result, calls, interim) = finish_for(
        "ja",
        CheckScope::All,
        vec![],
        sentence,
        StatusCode::OK,
        json!({"c0":"hero:50"}),
    )
    .await;
    assert_eq!(terms(&interim), ["ぽけっと"]);
    assert_eq!(calls, 1);
    assert_eq!(spans_of(&result.source, None), spans_of(&interim, None));
    let mut rule = TermRule {
        id: "private-user-rule".into(),
        language: "ja".into(),
        word: "ぽけっと".into(),
        condition: RuleCondition::After,
        value: "を倒した".into(),
        action: RuleAction::Exclude,
        enabled: true,
    };
    for action in [RuleAction::Keep, RuleAction::Exclude] {
        rule.action = action;
        let (result, calls, interim) = finish_for(
            "ja",
            CheckScope::All,
            vec![rule.clone()],
            sentence,
            StatusCode::OK,
            json!({}),
        )
        .await;
        assert_eq!(calls, 0);
        assert_eq!(
            terms(&interim).len(),
            usize::from(action == RuleAction::Keep)
        );
        assert_eq!(spans_of(&result.source, None), spans_of(&interim, None));
        assert_eq!(result.term_audit, Some(TermAudit::Local));
    }
    let (result, calls, _) = finish_for(
        "ja",
        CheckScope::All,
        vec![rule],
        "ぽけっとを倒した。セブンが来た。",
        StatusCode::OK,
        json!({"c0":"hero:2"}),
    )
    .await;
    assert_eq!(calls, 1);
    assert_eq!(terms(&result.source), ["セブン"]);
    let Some(TermAudit::Decisions { checks }) = result.term_audit else {
        panic!()
    };
    assert_eq!(checks.len(), 1);
}
