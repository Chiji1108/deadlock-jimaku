//! 内蔵テスト字幕から印を外し、実際の辞書・文脈判定で同じ位置と ID に戻るかを調べる。
//! 開発時だけの逐次測定。アプリのテスト字幕と用語画面は引き続き端末内で完結する。
use super::evaluation::{MODEL, marked, measured, public_game, request_id};
use super::*;
use crate::annotate::Dictionary;
use crate::lang::LANGUAGES;
use crate::markup;
use crate::reading::Furigana;
use crate::types::Token;
use std::path::Path;

fn examples() -> BTreeMap<&'static str, [&'static str; 3]> {
    serde_json::from_str(include_str!("../demo-lines.json")).unwrap()
}

fn sample(line: &str) -> (String, String) {
    let tokens = markup::parse(line);
    let text = markup::plain(&tokens);
    let expected = marked(
        tokens
            .into_iter()
            .map(|t| match t {
                Token::Text { text, .. } => Span::Text(text),
                Token::Entity {
                    reference, spoken, ..
                } => Span::Entity {
                    reference,
                    spoken: spoken.expect("examples include a spoken name"),
                },
            })
            .collect(),
    );
    (text, expected)
}

fn assess(
    loaded: &Loaded,
    code: &str,
    dictionary: &Dictionary,
    text: &str,
) -> (String, Option<Asked>) {
    let morphology = (code == "ja")
        .then(Furigana::shared)
        .flatten()
        .map(|f| f.morphemes(text))
        .unwrap_or_default();
    let rules = TermRules::default();
    let reviewed = dictionary.review(code, text, &morphology, &[], &rules);
    let propose = || {
        reviewed
            .iter()
            .map(|(hit, d)| Proposal::occurrence(text, hit, d))
    };
    let local = propose().filter_map(|p| Some((p.candidate, p.local?)));
    let local = marked(spans(text, local));
    let asked = Asker::new(code.into()).ask_reviewed(
        "",
        text,
        &[],
        loaded,
        &rules,
        Some(propose().collect()),
    );
    (local, asked.filter(Asked::needs_answers))
}

fn apply(asked: Asked, reply: &Value) -> String {
    let judgment = asked.resolve(|k| reply["answered"][k].as_str().map(str::to_owned));
    let TermAudit::Decisions { checks } = judgment.audit else {
        panic!("missing audit")
    };
    assert!(checks.iter().all(|c| c.result != CheckResult::Unanswered));
    marked(judgment.spans)
}

#[tokio::test]
#[ignore = "requires a public 29-language glossary and explicit opt-in for uncached Perplexity requests"]
async fn compare_global_decisions() -> anyhow::Result<()> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let cache =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../experiments/data/tts/global-decisions");
    std::fs::create_dir_all(&cache)?;
    let loaded = public_game()?;
    let samples = examples();
    let dry = std::env::var("JIMAKU_EVAL_STAGE").as_deref() == Ok("dry");
    let mut missing = 0;
    let mut planned = 0;
    let mut rows = vec![];
    let mut calls = BTreeMap::new();
    for l in LANGUAGES.iter() {
        let code = l.code;
        let dictionary = Dictionary::new(
            &loaded.glossary,
            code,
            (code == "ja").then(Furigana::shared).flatten(),
        );
        for (index, line) in samples[code].iter().enumerate() {
            let (text, expected) = sample(line);
            let (local, asked) = assess(&loaded, code, &dictionary, &text);
            if local != expected {
                println!("local mismatch {code} {index}: {local}");
            }
            if asked.is_some() != (expected != text) {
                println!("unexpected candidates {code} {index}");
            }
            let mut request = Value::Null;
            let result = if let Some(asked) = asked {
                planned += 1;
                if dry {
                    let id = request_id(&asked.systemone(MODEL));
                    missing += usize::from(!cache.join(format!("{id}.json")).exists());
                    continue;
                }
                let reply = measured(&http, &cache, &asked).await?;
                request = reply["id"].clone();
                let marked = apply(asked, &reply);
                calls.insert(request.as_str().unwrap().to_owned(), reply);
                marked
            } else {
                local.clone()
            };
            if result != expected {
                println!("final mismatch {code} {index}: {result}");
            }
            rows.push(json!({"set":code, "case":index, "expected":expected,
                "local":{"marked":local,"request":null},
                "all":{"marked":result,"request":request}}));
        }
    }
    println!("{planned} requests for {} utterances", samples.len() * 3);
    if dry {
        println!("{missing} uncached requests");
    } else {
        let result = json!({"model":MODEL,"gameBuild":loaded.glossary.client_version,"rows":rows,"calls":calls});
        crate::write_atomic(
            &cache.join("release.json"),
            &serde_json::to_vec_pretty(&result)?,
        )
        .await?;
    }
    Ok(())
}

/// 公開用の小さな辞書と元のテスト字幕から、録音も通信もせずに各回答を再生する。
#[test]
fn replay_saved_global_answers_through_the_app() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../../experiments/results/global-015.json"
    ))
    .unwrap();
    let loaded = evaluation::game(include_bytes!(
        "../../../../experiments/data/global_game_6916.json"
    ))
    .unwrap();
    let samples = examples();
    assert_eq!(data["gameBuild"], loaded.glossary.client_version);
    assert_eq!(data["model"], MODEL);
    let rows = data["rows"].as_array().unwrap();
    assert_eq!(samples.len(), LANGUAGES.len());
    assert_eq!(rows.len(), samples.len() * 3);
    for l in LANGUAGES.iter() {
        let code = l.code;
        let dictionary = Dictionary::new(
            &loaded.glossary,
            code,
            (code == "ja").then(Furigana::shared).flatten(),
        );
        for (index, line) in samples[code].iter().enumerate() {
            let row = rows
                .iter()
                .find(|r| r["set"] == code && r["case"] == index)
                .expect("demo row");
            let (text, expected) = sample(line);
            assert_eq!(row["expected"], expected, "{code} {text}");
            let (local, asked) = assess(&loaded, code, &dictionary, &text);
            assert_eq!(row["local"]["marked"], local, "{code} {text}");
            assert_eq!(local, expected, "{code} {text}");
            assert_eq!(asked.is_some(), text != expected, "{code} {text}");
            let id = &row["all"]["request"];
            let result = if let Some(asked) = asked {
                let call = &data["calls"][id.as_str().unwrap()];
                assert_eq!(
                    call["questions"],
                    asked.request["questions"].as_array().unwrap().len()
                );
                apply(asked, call)
            } else {
                assert!(id.is_null());
                local
            };
            assert_eq!(row["all"]["marked"], result, "{code} {text}");
            assert_eq!(result, expected, "{code} {text}");
        }
    }
}
