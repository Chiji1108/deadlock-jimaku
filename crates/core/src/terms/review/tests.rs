use super::*;
use crate::settings::{Engines, SettingsPatch};
use crate::terms::evidence::Signal;
use crate::terms::rules::{BuiltinId, CheckScope, TermRules};
use serde_json::json;

fn test_store() -> (tempfile::TempDir, Arc<Store>) {
    let dir = tempfile::tempdir().unwrap();
    let settings = Settings {
        mic_language: "ja".into(),
        engines: Engines::BETA,
        people: vec![people::Person {
            id: "1".into(),
            names: BTreeMap::from([("en".into(), "Rae".into())]),
            aliases: vec!["RayRay".into()],
            ..Default::default()
        }],
        words: vec![vocabulary::Word {
            id: "a1".into(),
            names: BTreeMap::from([("en".into(), "Shorty".into())]),
        }],
        words_off: vec!["term:deny".into()],
        ..Default::default()
    };
    let store = Store::new(Ok(settings), dir.path().into());
    let glossary = serde_json::from_value(json!({
        "clientVersion":1,"languages":["en","ja"],
        "entities":{
            "hero:2":{"kind":"hero","className":"seven","names":{"en":"Seven","ja":"セブン"}},
            "hero:50":{"kind":"hero","className":"pocket","names":{"en":"Pocket","ja":"ポケット"}}
        }
    }))
    .unwrap();
    store.set_glossary(Loaded {
        glossary: Arc::new(glossary),
        requested: vec![],
        root: Default::default(),
        aliases: Default::default(),
    });
    (dir, store)
}

fn test_input(language: &str, text: &str) -> TermTest {
    TermTest {
        language: language.into(),
        text: text.into(),
        previous: None,
    }
}

#[tokio::test]
async fn a_warm_index_still_uses_the_current_rules_and_context() {
    let (_dir, store) = test_store();
    let text = "Seven is down for seven seconds.";
    let question = || TermTest {
        previous: Some("Push now.\nSeven is here!".into()),
        ..test_input("en", text)
    };
    let part = check(store.clone(), question()).await.unwrap();
    let ReviewedText::Match {
        include: true,
        evidence: Some(evidence),
        check: true,
        ..
    } = &part[0]
    else {
        panic!("{part:?}")
    };
    assert!(evidence.signals.iter().any(|(s, _)| *s == Signal::Recent));
    assert!(matches!(
        part[2],
        ReviewedText::Match {
            include: false,
            reason: TermReason::Builtin {
                id: BuiltinId::SevenCount
            },
            check: true,
            ..
        }
    ));
    let loaded = store.glossary().unwrap();
    let original = store
        .term_library
        .dictionary(&store, &loaded, "en")
        .await
        .unwrap();
    store
        .update_settings(SettingsPatch {
            term_rules: Some(TermRules {
                scope: CheckScope::Local,
                disabled: vec![BuiltinId::SevenCount],
                ..Default::default()
            }),
            ..Default::default()
        })
        .unwrap();
    let result = check(store.clone(), test_input("en", text)).await.unwrap();
    assert!(matches!(
        result[2],
        ReviewedText::Match {
            include: true,
            check: false,
            ..
        }
    ));
    let ReviewedText::Match {
        evidence: Some(evidence),
        ..
    } = &result[0]
    else {
        panic!()
    };
    assert!(!evidence.signals.iter().any(|(s, _)| *s == Signal::Recent));
    assert!(Arc::ptr_eq(
        &original,
        &store
            .term_library
            .dictionary(&store, &loaded, "en")
            .await
            .unwrap()
    ));
    assert_eq!(store.saved().mic_language, "ja");
}

#[tokio::test]
async fn inactive_language_keeps_people_and_own_terms_without_reenabling_disabled_words() {
    let (_dir, store) = test_store();
    let input = || test_input("ru", "Карман, RayRay, Shorty, Deny.");
    assert_eq!(
        check(store.clone(), input()).await.unwrap_err().0,
        StatusCode::SERVICE_UNAVAILABLE
    );
    store.term_library.names.lock().unwrap().insert(
        (1, "ru".into()),
        Arc::new(BTreeMap::from([("hero:50".into(), "Карман".into())])),
    );
    let part = check(store.clone(), input()).await.unwrap();
    let hits = part
        .iter()
        .filter_map(|item| match item {
            ReviewedText::Match { reason, check, .. } => Some((reason.clone(), *check)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        hits,
        [
            (TermReason::Dictionary, true),
            (TermReason::Profile, false),
            (TermReason::Custom, false)
        ]
    );
    let loaded = store.glossary().unwrap();
    let index = store
        .term_library
        .dictionary(&store, &loaded, "ru")
        .await
        .unwrap();
    let _ = store
        .term_library
        .dictionary(&store, &loaded, "en")
        .await
        .unwrap();
    assert!(Arc::ptr_eq(
        &index,
        &store
            .term_library
            .dictionary(&store, &loaded, "ru")
            .await
            .unwrap()
    ));
    assert!(!loaded.glossary.entities["hero:50"].names.contains_key("ru"));
    let mut new = loaded.clone();
    Arc::make_mut(&mut new.glossary).entities.remove("hero:50");
    store.set_glossary(new);
    let next = check(store.clone(), input()).await.unwrap();
    assert!(matches!(&next[0],ReviewedText::Text{text} if text.starts_with("Карман")));
    assert_eq!(store.term_library.prepared.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn japanese_examples_keep_every_character_and_identify_the_matching_rule() {
    let (_dir, store) = test_store();
    let result = check(
        store,
        test_input("ja", "ポケットに入れる。ポケットを倒した。"),
    )
    .await
    .unwrap();
    assert!(matches!(&result[..],[
        ReviewedText::Match{include:false,reason:TermReason::Builtin{id:BuiltinId::PocketContainer},..},
        ReviewedText::Text{text:first},
        ReviewedText::Match{include:true,..},
        ReviewedText::Text{text:last}
    ] if first=="に入れる。" && last=="を倒した。"));
}

#[tokio::test]
async fn reject_invalid_input_before_preparing_an_index() {
    let (_dir, store) = test_store();
    for invalid in [
        test_input("xx", "Seven"),
        test_input("ja", &"字".repeat(1001)),
        TermTest {
            previous: Some("x".repeat(1001)),
            ..test_input("en", "")
        },
    ] {
        assert_eq!(
            check(store.clone(), invalid).await.unwrap_err().0,
            StatusCode::BAD_REQUEST
        );
    }
    assert!(store.term_library.prepared.lock().unwrap().is_empty());
}
