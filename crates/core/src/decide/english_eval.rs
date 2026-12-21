//! 手書きの比較例と Qwen の保存済み認識結果だけを使う。マイク、利用者の設定、ベータのキーには触れない。
//! 実行方法と課金範囲は experiments/results/term-decisions-015.md を参照。
use super::evaluation::{MODEL, marked, measured, public_game, request_id};
use super::*;
use crate::terms::rules::CheckScope;
use std::path::Path;

const DATA: &str = include_str!("../../../../experiments/data/english_terms.json");
const FOLLOWUP: &str = include_str!("../../../../experiments/data/english_followup_terms.json");
const EXTRA: &str = include_str!("../../../../experiments/data/english_context_terms.json");
const SPEECH: &str = include_str!("../../../../experiments/results/english-015.json");

fn transcript(tagged: &str) -> String {
    let mut plain = String::new();
    let mut rest = tagged;
    while let Some((start, entity)) = rest.split_once('[') {
        plain.push_str(start);
        let (mention, tail) = entity.split_once(']').expect("closing bracket");
        plain.push_str(mention.split_once('|').expect("entity separator").1);
        rest = tail;
    }
    plain.push_str(rest);
    plain
}

// 候補抽出と個別の除外だけを使う対照群。同じ文をスコアなしで判定する。
fn rules_only(index: &crate::terms::words::Words, text: &str) -> String {
    let mut tagged = String::new();
    let mut end = 0;
    for hit in index.find_with_rules(text, "en", &TermRules::default()) {
        tagged.push_str(&text[end..hit.start]);
        tagged.push_str(&format!(
            "[{}|{}]",
            hit.term.reference,
            &text[hit.start..hit.end]
        ));
        end = hit.end;
    }
    tagged.push_str(&text[end..]);
    tagged
}

#[test]
fn uses_cached_speech_verbatim() {
    let speech: Value = serde_json::from_str(SPEECH).unwrap();
    let examples: Value = serde_json::from_str(DATA).unwrap();
    let clips = examples["clips"].as_array().unwrap();
    assert_eq!(clips.len(), speech["lines"].as_array().unwrap().len());
    for (i, clip) in clips.iter().enumerate() {
        assert_eq!(
            transcript(clip.as_str().unwrap()),
            speech["lines"][i]["text"]
        );
    }
}

// 録音・鍵・通信・フルサイズのゲーム辞書なしで、実際の回答を配布用コードへ通す。
// 発話のどの位置にどの ID が付いたかを比較し、未回答による偶然の一致も見逃さない。
#[test]
fn replay_saved_english_answers_through_the_app() {
    let data: Value = serde_json::from_str(include_str!(
        "../../../../experiments/results/term-context-015.json"
    ))
    .unwrap();
    let mut glossary: Glossary = serde_json::from_str(include_str!(
        "../../../../experiments/data/english_game_6915.json"
    ))
    .unwrap();
    assert_eq!(data["gameBuild"], glossary.client_version);
    crate::vocabulary::apply(&mut glossary, &[], &[]);
    let index = crate::terms::words::Words::new(&glossary, "en");
    let loaded = Loaded {
        glossary: Arc::new(glossary),
        root: Default::default(),
        requested: vec![],
        aliases: Default::default(),
    };
    let asker = Asker::new("en".into());
    let dictionary = crate::annotate::Dictionary::new(&loaded.glossary, "en", None);
    for case in data["rows"].as_array().unwrap() {
        let text = transcript(case["expected"].as_str().unwrap());
        let context = case["context"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|s| s.as_str().unwrap().to_owned())
            .collect::<Vec<_>>();
        assert_eq!(rules_only(&index, &text), case["rules"]["marked"], "{text}");
        let hits = index.candidates(&text);
        let scores = crate::terms::evidence::weigh(
            &index,
            "en",
            &text,
            &context,
            &TermRules::default(),
            &hits,
        );
        let signals = scores.iter().map(|d| &d.evidence).collect::<Vec<_>>();
        assert_eq!(json!(signals), case["points"], "{text}");
        for (mode, scope) in [
            ("local", CheckScope::Local),
            ("auto", CheckScope::Auto),
            ("all", CheckScope::All),
        ] {
            let rules = TermRules {
                scope,
                ..Default::default()
            };
            let evaluated = asker.ask_with_rules("", &text, &context, &loaded, &rules);
            let reviewed = dictionary
                .review("en", &text, &[], &context, &rules)
                .iter()
                .map(|(hit, decision)| Proposal::occurrence(&text, hit, decision))
                .collect();
            let asked = asker.ask_reviewed("", &text, &context, &loaded, &rules, Some(reviewed));
            assert_eq!(
                asked.as_ref().map(|a| &a.request),
                evaluated.as_ref().map(|a| &a.request),
                "prompt sent from the caption pipeline differs from the evaluation for {text}"
            );
            let key = case[mode]["request"].as_str();
            assert_eq!(
                asked.as_ref().is_some_and(Asked::needs_answers),
                key.is_some(),
                "{mode} {text}"
            );
            let result = match asked {
                None => text.clone(),
                Some(a) => {
                    let answer = key.map(|key| &data["calls"][key]);
                    let count = answer.map_or(0, |call| call["questions"].as_u64().unwrap());
                    assert_eq!(
                        a.request["questions"].as_array().unwrap().len() as u64,
                        count,
                        "{mode} {text}"
                    );
                    let decision = a.resolve(|name| {
                        answer.map(|call| call["answered"][name].as_str().unwrap().to_owned())
                    });
                    if let TermAudit::Decisions { checks } = decision.audit {
                        assert!(
                            checks
                                .iter()
                                .all(|check| check.result != CheckResult::Unanswered),
                            "{mode} {text}"
                        );
                    }
                    marked(decision.spans)
                }
            };
            assert_eq!(result, case[mode]["marked"], "{mode} {text}");
        }
    }
}

#[tokio::test]
#[ignore = "requires an isolated game glossary and explicit opt-in to bill Perplexity for uncached synthetic examples"]
async fn compare_english_decisions() -> anyhow::Result<()> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let http = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()?;
    let experiments = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../experiments");
    let cache = experiments.join("data/tts/decisions");
    std::fs::create_dir_all(&cache)?;
    let loaded = public_game()?;
    let version = loaded.glossary.client_version;
    let requester = Asker::new("en".into());
    let stage = std::env::var("JIMAKU_EVAL_STAGE").unwrap_or_default();
    let dry = stage == "dry";
    let mut sets: BTreeMap<String, Vec<String>> = serde_json::from_str(DATA)?;
    #[derive(serde::Deserialize)]
    struct Extra {
        expected: String,
        #[serde(default)]
        context: Vec<String>,
    }
    let mut previous = BTreeMap::new();
    if matches!(stage.as_str(), "dry" | "release") {
        sets.insert(
            "pairs".into(),
            serde_json::from_str(include_str!(
                "../../../../experiments/data/english_pairs.json"
            ))?,
        );
        for (name, data) in [
            ("additional", EXTRA),
            ("followup", FOLLOWUP),
            (
                "unseen",
                include_str!("../../../../experiments/data/english_unseen_terms.json"),
            ),
        ] {
            let cases: Vec<Extra> = serde_json::from_str(data)?;
            sets.insert(
                name.to_owned(),
                cases.iter().map(|r| r.expected.clone()).collect(),
            );
            previous.insert(name, cases);
        }
    } else if stage != "evaluation" {
        sets.retain(|name, _| name == "clips");
    }
    let mut missing = std::collections::BTreeSet::new();
    let mut rows = vec![];
    let mut calls = BTreeMap::new();
    let index = crate::terms::words::Words::new(&loaded.glossary, "en");
    for (group, cases) in sets {
        for (number, expected) in cases.into_iter().enumerate() {
            let text = transcript(&expected);
            let context = previous
                .get(group.as_str())
                .map_or(&[][..], |group| group[number].context.as_slice());
            let hits = index.candidates(&text);
            let decisions = crate::terms::evidence::weigh(
                &index,
                "en",
                &text,
                context,
                &TermRules::default(),
                &hits,
            );
            let points = decisions.iter().map(|d| &d.evidence).collect::<Vec<_>>();
            let mut row = json!({"set":group,"case":number,"expected":expected,"points":points,
                "rules":{"marked":rules_only(&index,&text),"request":null}});
            if !context.is_empty() {
                row["context"] = json!(context);
            }
            for (label, scope) in [
                ("local", CheckScope::Local),
                ("all", CheckScope::All),
                ("auto", CheckScope::Auto),
            ] {
                let rules = TermRules {
                    scope,
                    ..Default::default()
                };
                let asked = requester.ask_with_rules("", &text, context, &loaded, &rules);
                let mut request = Value::Null;
                let tagged = match asked {
                    None => text.clone(),
                    Some(asked) if !asked.needs_answers() => marked(asked.spans(|_| None)),
                    Some(asked) if dry => {
                        let body = asked.systemone(MODEL);
                        let id = request_id(&body);
                        if !cache.join(format!("{id}.json")).exists() {
                            missing.insert(id);
                        }
                        text.clone()
                    }
                    Some(asked) => {
                        let reply = measured(&http, &cache, &asked).await?;
                        request = reply["id"].clone();
                        calls.insert(request.as_str().unwrap().to_owned(), reply.clone());
                        marked(
                            asked.spans(|name| reply["answered"][name].as_str().map(str::to_owned)),
                        )
                    }
                };
                assert_eq!(transcript(&tagged), text);
                row[label] = json!({"marked":tagged,"request":request});
            }
            rows.push(row);
        }
    }
    if dry {
        println!("{} uncached requests", missing.len());
        return Ok(());
    }
    let result = json!({"model":MODEL,"gameBuild":version,"rows":rows,"calls":calls});
    crate::write_atomic(
        &cache.join("release.json"),
        &serde_json::to_vec_pretty(&result)?,
    )
    .await?;
    println!("{} utterances, {} unique requests", rows.len(), calls.len());
    Ok(())
}

/// 通信を含まない 1 文ごとの処理時間。実配信と同様、作成済みの辞書を繰り返し使う。
#[test]
#[ignore = "requires an isolated game glossary, run with --release"]
fn local_term_timing() -> anyhow::Result<()> {
    use crate::terms::words::Words;
    use std::hint::black_box;
    use std::time::Instant;
    let loaded = public_game()?;
    let index = Words::new(&loaded.glossary, "en");
    let rules = TermRules::default();
    let sets: BTreeMap<String, Vec<String>> = serde_json::from_str(DATA)?;
    let texts = sets
        .into_values()
        .flatten()
        .map(|marked| transcript(&marked))
        .collect::<Vec<_>>();
    for scored in [false, true] {
        let mut times = Vec::new();
        for round in 0..=100 {
            for text in &texts {
                let started = Instant::now();
                if scored {
                    let hits = index.candidates(black_box(text));
                    black_box(crate::terms::evidence::weigh(
                        &index,
                        "en",
                        text,
                        &[],
                        &rules,
                        &hits,
                    ));
                } else {
                    black_box(index.find_with_rules(black_box(text), "en", &rules));
                }
                if round > 0 {
                    times.push(started.elapsed().as_nanos());
                }
            }
        }
        times.sort_unstable();
        println!(
            "scored={scored}, {} measurements, median {} ns p95 {} ns",
            times.len(),
            times[times.len() / 2],
            times[(times.len() * 95).div_ceil(100) - 1]
        );
    }
    Ok(())
}
