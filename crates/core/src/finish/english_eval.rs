//! 英語の合成実況だけを、実際の用語付け → OpenRouter → 用語復元に通す。設定や録音は読み込まない。
use super::*;
use crate::access::Access;
use crate::annotate::Annotator;
use crate::usage::Use;
use std::path::Path;

fn references(tokens: &[Token]) -> Vec<&str> {
    let mut refs = tokens
        .iter()
        .filter_map(|token| match token {
            Token::Entity { reference, .. } => Some(reference.as_str()),
            Token::Text { .. } => None,
        })
        .collect::<Vec<_>>();
    refs.sort();
    refs
}

/// experiments/english_eval.py --qwen の後にだけ使う。5 発話 × 4 翻訳先、結果は発話ごとに保存。
#[tokio::test]
#[ignore = "sends the cached synthetic English transcripts to OpenRouter (billed)"]
async fn translate_synthetic_english() -> anyhow::Result<()> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let inputs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../experiments/data/tts/en-will");
    let data = crate::data_dir_override()
        .expect("set DEADLOCK_JIMAKU_DATA_DIR to a separate test directory");
    let settings = Settings {
        mic_language: "en".into(),
        translate_to: ["ja", "ru", "zh-Hans", "es"].map(String::from).to_vec(),
        ..Default::default()
    };
    let mut loaded =
        crate::assets::load(&data.join("assets"), &settings.glossary_languages()).await?;
    crate::vocabulary::apply(Arc::make_mut(&mut loaded.glossary), &[], &[]);
    let store = Store::new(Ok(settings.clone()), data);
    store.set_glossary(loaded.clone());
    let mut annotator = Annotator::new(store.clone(), &settings).await;
    // 本番の選択は GET /v2/models で確かめ、明示して実行する。標準設定と稼働中の選択は異なる。
    let id = std::env::var("JIMAKU_EVAL_MODEL")?;
    let (engine, seconds) = match id.as_str() {
        "gemma-4-26b" => (TranslationEngine::Gemma26b, 3),
        "hy-mt2" => (TranslationEngine::HyMt2, 2),
        _ => anyhow::bail!("specify the /v2/models translate ID: gemma-4-26b or hy-mt2"),
    };
    let model = engine.mt().unwrap();
    let mut problem_count = 0;
    for i in 0..5 {
        let raw: serde_json::Value =
            serde_json::from_slice(&std::fs::read(inputs.join(format!("qwen-{i:03}.json")))?)?;
        let heard = raw["text"].as_str().unwrap().trim();
        let (source, _) = annotator.annotate(heard, &settings.plan().finals);
        let path = inputs.join(format!("{id}-{i:03}.json"));
        if !path.exists() {
            let key = Access::key(model.provider, std::env::var("OPENROUTER_API_KEY")?);
            let spans = spans_of(&source, None);
            let requests = settings.translate_to.iter().map(|target| {
                let translator = Translator::new(
                    key.clone(),
                    model.name,
                    settings.mic_language.clone(),
                    vec![target.clone()],
                    store.meter(),
                );
                let glossary = &loaded.glossary;
                let spans = &spans;
                async move {
                    let start = Instant::now();
                    let request = translator.translate(crate::http(), spans, Some(glossary));
                    let received =
                        tokio::time::timeout(std::time::Duration::from_secs(seconds), request)
                            .await;
                    (target, start.elapsed().as_millis(), received)
                }
            });
            let mut latency = std::collections::BTreeMap::new();
            let mut translations = Translations::new();
            for (code, elapsed, result) in futures_util::future::join_all(requests).await {
                latency.insert(code, elapsed);
                if let Ok(answer) = result {
                    translations.extend(answer?);
                }
            }
            let result = serde_json::json!({
                "source": source, "translations": translations, "latencyMs": latency,
                "sessionUsage": store.meter().watch().borrow().session.get(&Use::Translate),
            });
            crate::write_atomic(&path, &serde_json::to_vec_pretty(&result)?).await?;
        }
        let result: Enriched = serde_json::from_slice(&std::fs::read(path)?)?;
        assert_eq!(result.source, source, "cached input changed");
        for lang in &settings.translate_to {
            let translated = result
                .translations
                .get(lang)
                .map(Vec::as_slice)
                .unwrap_or_default();
            if translated.is_empty() || references(&source) != references(translated) {
                println!(
                    "line {i} {lang}: expected {:?}, received {:?}",
                    references(&source),
                    references(translated)
                );
                problem_count += 1;
            }
        }
    }
    println!(
        "new translation calls: {:?}",
        store.meter().watch().borrow().session.get(&Use::Translate)
    );
    println!(
        "{} of 20 translations received with the same entity IDs",
        20 - problem_count
    );
    Ok(())
}
