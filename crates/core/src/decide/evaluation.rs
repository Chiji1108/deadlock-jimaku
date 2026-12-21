//! 開発用の判定評価だけが共有する送信・再生経路。未保存の例には課金の明示許可が必要。
use super::*;
use std::{
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    time::Instant,
};

pub(super) const MODEL: &str = "pplx-decider-v1.2";

pub(super) fn marked(spans: Vec<Span>) -> String {
    spans
        .into_iter()
        .map(|s| match s {
            Span::Text(text) => text,
            Span::Entity { reference, spoken } => format!("[{reference}|{spoken}]"),
        })
        .collect()
}

pub(super) fn request_id(body: &Value) -> String {
    let mut hash = DefaultHasher::new();
    body.to_string().hash(&mut hash);
    format!("{:016x}", hash.finish())
}

pub(super) async fn measured(
    http: &reqwest::Client,
    dir: &Path,
    asked: &Asked,
) -> anyhow::Result<Value> {
    let body = asked.systemone(MODEL);
    let fingerprint = request_id(&body);
    let file = dir.join(format!("{fingerprint}.json"));
    if file.exists() {
        let cached: Value = serde_json::from_slice(&std::fs::read(file)?)?;
        anyhow::ensure!(cached["body"] == body, "mismatched cached request");
        return Ok(cached["result"].clone());
    }
    anyhow::ensure!(
        std::env::var("JIMAKU_DECIDER_BILLING").as_deref() == Ok("enabled"),
        "uncached request; billing disabled"
    );
    let key = std::env::var("PERPLEXITY_API_KEY")?;
    // 逐次実行。429 の試験にはこの経路を使わない。
    tokio::time::sleep(Duration::from_millis(1250)).await;
    let start = Instant::now();
    let res = http
        .post("https://api.perplexity.ai/v1/decisions")
        .bearer_auth(key)
        .timeout(TIMEOUT)
        .json(&body)
        .send()
        .await?;
    anyhow::ensure!(
        res.status().is_success(),
        "Decisions API returned {}",
        res.status()
    );
    // 利用上限の解釈を確かめるため、数値とリセットまでの差だけを表示する。
    let header = |name: &str| res.headers().get(name)?.to_str().ok()?.parse::<f64>().ok();
    if let Some(limit) = header("x-ratelimit-limit") {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs_f64();
        let wait = header("x-ratelimit-reset").map(|v| {
            if v > 1e12 {
                v / 1000. - now
            } else if v > 1e9 {
                v - now
            } else {
                v
            }
        });
        println!(
            "rate: limit {limit}, remaining {:?}, reset delta {wait:?}",
            header("x-ratelimit-remaining")
        );
    }
    let response: Value = res.json().await?;
    let ms = start.elapsed().as_millis();
    let usage = &response["usage"];
    let answers = &response["answers"];
    let questions = asked.request["questions"]
        .as_array()
        .expect("decision questions");
    let picked: BTreeMap<_, _> = questions
        .iter()
        .filter_map(|q| {
            let key = q["name"].as_str()?;
            let value = choice(answers, key)?;
            q["choices"]
                .as_array()?
                .iter()
                .any(|c| c["value"] == value)
                .then_some((key, value))
        })
        .collect();
    let result = json!({
        "id":fingerprint, "ms":ms, "input":usage["input_tokens"], "answered":picked,
        "questions":questions.len()
    });
    crate::write_atomic(
        &file,
        &serde_json::to_vec_pretty(&json!({"body":body,"result":result}))?,
    )
    .await?;
    println!(
        "new request: {} questions, {} input tokens, {ms} ms",
        questions.len(),
        usage["input_tokens"]
    );
    anyhow::ensure!(usage["input_tokens"].is_number(), "missing usage");
    Ok(result)
}

pub(super) fn public_game() -> anyhow::Result<Loaded> {
    let path = std::env::var("JIMAKU_EVAL_GLOSSARY")?;
    game(&std::fs::read(path)?)
}

pub(super) fn game(bytes: &[u8]) -> anyhow::Result<Loaded> {
    let mut glossary: Glossary = serde_json::from_slice(bytes)?;
    // 公開ゲームデータのみ。人名や自作の用語が含まれる辞書は受け付けない。
    anyhow::ensure!(
        glossary
            .entities
            .keys()
            .all(|id| id.split_once(':').is_some_and(|(kind, id)| {
                matches!(kind, "ability" | "hero" | "item" | "term") && id.parse::<u64>().is_ok()
            })),
        "use an unmodified public game glossary"
    );
    crate::vocabulary::apply(&mut glossary, &[], &[]);
    Ok(Loaded {
        glossary: Arc::new(glossary),
        root: Default::default(),
        requested: vec![],
        aliases: Default::default(),
    })
}
