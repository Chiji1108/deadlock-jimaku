//! 「翻訳と用語」を 2 つの問い合わせに分けたら、安いモデルや翻訳専門のモデルでも足りるかを測る（DESIGN.md 9.3）。
//! 文と正解は `terms_eval.rs` と同じ（`experiments/results/entity_llm.json` の 37 文、GPT-6.1 Terra の区切り）。
//!
//! usage: cargo run -p overlays-core --example split_eval -- MODE MODEL... [--repeat N]
//!   MODE:
//!     terms-segments  アプリが翻訳先なしのときに送る問い合わせ（`Enricher::question`。原文をすべて区切って返す）
//!     terms-list      用語だけを並べて返す問い合わせ（原文をつなぎ直さなくてよい）
//!     terms-decisions アプリと同じ処理（`decide::Decider`）。PC の中で候補を出し、OpenAI の Decisions API に確かめさせる
//!     terms-jev       アプリと同じ候補を、TypeSafe AI の Jev に確かめさせる（MODEL は `jev-latest` など）。
//!                     `d1.2`、`d1.2-ultra` は Liquid AI の判定モデル（`LIQUID_API_KEY`）。
//!                     `会社/モデル` の形なら、OpenRouter の判定モデル（`perplexity/pplx-decider-v1.2` など）に送る。
//!                     `pplx-decider-v1.2` など（会社の名前なし）は、Perplexity に直接（`PERPLEXITY_API_KEY`）
//!     pipeline        アプリと同じ処理で、用語を決めてから訳す（`Decider` → `mt::Translator`）。MODEL は `用語+翻訳` の
//!                     工程の名前（設定と同じ。`decisions+qwenMtFlash`、`jev+hyMt2`、`drexMax+hyMt2` など）
//!     translate       正解の用語を `⟦英語名⟧` に置き換えた原文を訳すだけの問い合わせ（辞書の一覧は送らない）
//!   `SPLIT_EVAL_ASSETS` で辞書の置き場所を替えられる（別名のキャッシュをアプリの置き場所に書かないとき）。
//!   `SPLIT_EVAL_WORDS_OFF` に標準の用語の参照（`term:ads,term:farm`）を並べると、その用語を辞書から外して測る（DESIGN.md 8.6）
//!   出力: experiments/results/split_eval.json（"MODE/MODEL" ごとに足す。同じものは置き換える）。
//!   `summary.at` は測り終えた時刻（UNIX 秒）。translate の `summary.okBy` は、言語ごとの崩れなかった回数。
//!   translate の `summary.shown` は、アプリが訳文から、渡した用語を全部出せた回数（`mt::shown_names`。括弧がなくても、
//!   引用符で囲まれていても、大文字と小文字が違っても拾う。`both` は 2 言語とも）。`ok` と `okBy` は、括弧ごと残ったかを見る厳しい数え方
//!   MODE に `recount` を渡すと（MODEL なし）、もうある translate の結果の `shown` を、API を呼ばずに数え直す
//!   `claude-` は Anthropic、`qwen` は QwenCloud（シンガポール）、ほかは OpenAI に送る。どれも推論は止める。
//!   モデルの名前に `@強さ` を付けると、推論をさせる（`gpt-6-luna@low`、`claude-haiku-5-5@medium`、`qwen3.8-flash@on`）。
//!   `qwen-mt-` は翻訳専門のモデルで、translate だけ。翻訳先ごとに 1 回ずつ同時に送る。
//!   translate で `会社/モデル` の形（`tencent/hy-mt2-1.8b` など）は OpenRouter の翻訳専門のモデル。`+terms` を付けると用語を用語の指定で渡す
//!   `openrouter:会社/モデル`（`openrouter:qwen/qwen3.7-flash` など）は OpenRouter の汎用のモデル。ほかの汎用のモデルと同じ指示文で聞く
//!   `groq:モデル`（`groq:openai/gpt-oss-20b@low` など）は Groq に直接送る汎用のモデル（`GROQ_API_KEY`）。
//!   GPT-OSS は推論を止められないので、`@low` を付ける
//!   `gemini-`（`gemini-3.5-flash-lite`）は Google に直接送る（`GEMINI_API_KEY`）。推論は指定しない（`none` は断られる）
//!   `deepl`（既定のモデル）と `deepl-latency`（速さを優先）は DeepL の翻訳 API（`DEEPL_API_KEY`）で、これも translate だけ

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use overlays_core::access::Access;
use overlays_core::assets;
use overlays_core::assets::Loaded;
use overlays_core::decide::Decider;
use overlays_core::enrich::{Enricher, Question, Span};
use overlays_core::llama::Llama;
use overlays_core::llm;
use overlays_core::mt::{self, Translator};
use overlays_core::secrets::Provider;
use overlays_core::settings::Models;
use overlays_core::settings::{Engines, Settings, TermsEngine, TranslationEngine};
use overlays_core::store::Store;
use overlays_core::types::Token;
use overlays_core::types::{EntityKind, Glossary};
use overlays_core::usage::{Meter, Use};
use serde_json::{Value, json};

const CASES: &str = "experiments/results/entity_llm.json";
const OUT: &str = "experiments/results/split_eval.json";
const TARGETS: [(&str, &str); 2] = [("en", "English"), ("ru", "Russian")];
const TIMEOUT: Duration = Duration::from_secs(8);
/// 翻訳専門のモデルに添える、分野の説明
const MT_DOMAIN: &str = "Casual live commentary by a streamer playing the video game Deadlock, like gamers talk. \
                         Words in ⟦ ⟧ are game terms (names of heroes, items and abilities); \
                         keep them exactly as they are, with the brackets.";
/// OpenRouter の汎用のモデルに付ける印（`openrouter:会社/モデル`）
const OPENROUTER: &str = "openrouter:";
/// Groq に直接送る汎用のモデルに付ける印（`groq:モデル`）
const GROQ: &str = "groq:";
const QWEN: &str =
    "https://ap-southeast-1.maas.qwencloudapi.com/compatible-mode/v1/chat/completions";

/// 送り先と、料金の数え方
struct Client {
    http: reqwest::Client,
    openai: Access,
    anthropic_key: String,
    qwen_key: String,
    deepl_key: String,
    /// OpenAI の分（アプリと同じ単価で数える）
    meter: Meter,
    /// ほかの会社の分（ドル）
    other_usd: std::sync::Mutex<f64>,
    /// 断られてやり直した分の時間（応答の速さに数えない）
    retried: std::sync::Mutex<Duration>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
    let mut args = std::env::args().skip(1);
    let mode = args
        .next()
        .context("usage: split_eval MODE MODEL... [--repeat N]")?;
    let mut models = Vec::new();
    let mut repeat = 3;
    let mut pace = Duration::ZERO;
    let mut cases_path = CASES.to_owned();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--repeat" => repeat = args.next().context("--repeat N")?.parse()?,
            // 発話の間を空ける（ミリ秒）。続けて送ると、回数の上限に当たる会社がある
            "--pace" => pace = Duration::from_millis(args.next().context("--pace MS")?.parse()?),
            // 別の文と正解で測る（`experiments/terms_cases.py` の出力）。結果は文の名前を付けた別のファイルに書く
            "--cases" => cases_path = args.next().context("--cases PATH")?,
            model => models.push(model.to_owned()),
        }
    }
    let env = |name: &str| std::env::var(name).unwrap_or_default();

    let cases: Vec<Value> = serde_json::from_slice(&std::fs::read(&cases_path)?)?;
    let out = match cases_path.as_str() {
        CASES => OUT.to_owned(),
        path => {
            let stem = Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .context("--cases PATH")?;
            OUT.replace(".json", &format!(".{stem}.json"))
        }
    };
    if mode == "recount" {
        return recount(Path::new(&out));
    }
    anyhow::ensure!(!models.is_empty(), "no models");
    let languages: Vec<String> = ["ja", "en", "ru"].map(Into::into).to_vec();
    let glossary = assets::load(
        &overlays_core::default_data_dir().join("assets"),
        &languages,
    )
    .await?
    .glossary;

    let root = overlays_core::default_data_dir().join("assets");
    let app = App::new(
        std::env::var("SPLIT_EVAL_ASSETS").map_or(root, Into::into),
        Access::key(Provider::OpenAi, env("OPENAI_API_KEY")),
    )
    .await?;
    for model in &models {
        let app_usd_before = translate_usd(&app.meter)?;
        let client = Client {
            http: reqwest::Client::new(),
            openai: Access::key(Provider::OpenAi, env("OPENAI_API_KEY")),
            anthropic_key: env("ANTHROPIC_API_KEY"),
            qwen_key: env("QWEN_SOUTH_API_KEY"),
            deepl_key: env("DEEPL_API_KEY"),
            meter: Meter::new(std::env::temp_dir().join("split_eval_usage.json")),
            other_usd: Default::default(),
            retried: Default::default(),
        };
        // 翻訳先なしの Enricher は、用語だけを聞く
        let enricher = Enricher::new(
            client.openai.clone(),
            &Models::default(),
            "ja".into(),
            Vec::new(),
            true,
            Arc::new(Meter::new(
                std::env::temp_dir().join("split_eval_unused.json"),
            )),
        );
        let parts = match mode.as_str() {
            "pipeline" => Some(app.parts(model).await?),
            _ => None,
        };
        let mut runs = Vec::new();
        let (mut ok_count, mut failed) = (0, 0);
        // 言語ごとの、訳文が崩れなかった回数（translate だけ）
        let mut ok_by: BTreeMap<&str, usize> = BTreeMap::new();
        let mut shown_runs = Vec::new();
        let mut times = Vec::new();
        for case in &cases {
            let text = case["text"].as_str().context("text")?;
            let context: Vec<String> = serde_json::from_value(case["context"].clone())?;
            for _ in 0..repeat {
                tokio::time::sleep(pace).await;
                let started = Instant::now();
                let result = match mode.as_str() {
                    "terms-segments" => {
                        terms_segments(&client, model, &enricher, text, &context, &glossary).await
                    }
                    "terms-list" => {
                        terms_list(&client, model, &enricher, text, &context, &glossary).await
                    }
                    "terms-decisions" => terms_decisions(&app, text, &context).await,
                    "terms-jev" => terms_jev(&client, &app, model, text, &context).await,
                    "pipeline" => {
                        let (decider, translator) = parts.as_ref().expect("made for the mode");
                        pipeline(&app, decider, translator, text, &context).await
                    }
                    "translate" => translate(&client, model, case, &context, &glossary).await,
                    other => anyhow::bail!("unknown mode: {other}"),
                };
                let retried = std::mem::take(&mut *client.retried.lock().unwrap());
                let ms = started.elapsed().saturating_sub(retried).as_millis() as u64;
                times.push(ms);
                match result {
                    Ok(Outcome::Terms(terms)) => {
                        let expected = expected_terms(case);
                        let ok = terms == expected;
                        ok_count += usize::from(ok);
                        runs.push(json!({ "text": text, "ms": ms, "ok": ok, "terms": terms, "expected": expected }));
                    }
                    Ok(Outcome::Pipeline(terms, translations)) => {
                        let expected = expected_terms(case);
                        let ok = terms == expected;
                        ok_count += usize::from(ok);
                        // 訳文の崩れは、見つけた用語（正解ではなく）に対して数える
                        let names: Vec<String> = terms
                            .iter()
                            .filter_map(|(_, r)| english(&glossary, r).map(str::to_owned))
                            .collect();
                        let problems: BTreeMap<&str, Vec<String>> = translations
                            .iter()
                            .map(|(lang, t)| (*lang, problems(t, &names)))
                            .collect();
                        runs.push(json!({
                            "text": text, "ms": ms, "ok": ok, "terms": terms, "expected": expected,
                            "translations": translations, "problems": problems,
                        }));
                    }
                    Ok(Outcome::Translations(translations)) => {
                        let names = expected_names(case, &glossary);
                        let problems: BTreeMap<&str, Vec<String>> = translations
                            .iter()
                            .map(|(lang, t)| (*lang, problems(t, &names)))
                            .collect();
                        let ok = problems.values().all(Vec::is_empty);
                        ok_count += usize::from(ok);
                        for (lang, found) in &problems {
                            *ok_by.entry(lang).or_default() += usize::from(found.is_empty());
                        }
                        let shown = shown(&names, &translations);
                        runs.push(json!({
                            "text": text, "ms": ms, "ok": ok, "shown": shown,
                            "source": tagged(case, &glossary), "translations": translations, "problems": problems,
                        }));
                        shown_runs.push(shown);
                    }
                    Err(e) => {
                        failed += 1;
                        runs.push(json!({ "text": text, "ms": ms, "error": format!("{e:#}") }));
                    }
                }
            }
        }
        times.sort_unstable();
        // アプリの部品（Decider と Translator）は、アプリの数え方で数える。このモデルの分だけを取る
        let usd = translate_usd(&client.meter)?
            + *client.other_usd.lock().unwrap()
            + (translate_usd(&app.meter)? - app_usd_before);
        let at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_secs();
        let mut summary = json!({
            "at": at,
            "runs": times.len(),
            "ok": ok_count,
            "failed": failed,
            "medianMs": times[times.len() / 2],
            "p90Ms": times[times.len() * 9 / 10],
            "usd": usd,
        });
        if mode == "translate" {
            summary["okBy"] = json!(ok_by);
            summary["shown"] = shown_summary(&shown_runs);
        }
        println!("{mode}/{model}: {summary}");
        // モデルごとに別々に走らせても消し合わないよう、書く直前に読み直す
        let mut report: BTreeMap<String, Value> = std::fs::read(&out)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        report.insert(
            format!("{mode}/{model}"),
            json!({ "summary": summary, "runs": runs }),
        );
        std::fs::write(Path::new(&out), serde_json::to_vec_pretty(&report)?)?;
    }
    Ok(())
}

/// 言語ごとに、アプリが訳文から、渡した用語を全部出せたか（名前と数が合う）
fn shown<S: AsRef<str>>(
    names: &[String],
    translations: &BTreeMap<S, String>,
) -> BTreeMap<String, bool> {
    let mut expected = names.to_vec();
    expected.sort();
    translations
        .iter()
        .map(|(lang, translation)| {
            let mut found = mt::shown_names(translation, names);
            found.sort();
            (lang.as_ref().to_owned(), found == expected)
        })
        .collect()
}

/// 用語を全部出せた回数。言語ごとと、2 言語とも
fn shown_summary(runs: &[BTreeMap<String, bool>]) -> Value {
    let count = |lang: &str| runs.iter().filter(|r| r.get(lang) == Some(&true)).count();
    let both = runs.iter().filter(|r| r.values().all(|ok| *ok)).count();
    json!({ "en": count("en"), "ru": count("ru"), "both": both })
}

/// もうある translate の結果を、アプリの拾い方で数え直す。渡した用語は、記録してある原文（`source`）の `⟦ ⟧` の中。
/// `source` のない古い形の結果は、そのままにする
fn recount(out: &Path) -> anyhow::Result<()> {
    let mut report: BTreeMap<String, Value> = serde_json::from_slice(&std::fs::read(out)?)?;
    for (key, entry) in report
        .iter_mut()
        .filter(|(k, _)| k.starts_with("translate/"))
    {
        let runs = entry["runs"].as_array_mut().context("runs")?;
        if !runs
            .iter()
            .all(|r| r["source"].is_string() || r["error"].is_string())
        {
            continue;
        }
        let mut shown_runs = Vec::new();
        for run in runs.iter_mut().filter(|r| r["error"].is_null()) {
            let names: Vec<String> = run["source"]
                .as_str()
                .context("source")?
                .split('⟦')
                .skip(1)
                .filter_map(|part| Some(part.split_once('⟧')?.0.to_owned()))
                .collect();
            let translations: BTreeMap<String, String> =
                serde_json::from_value(run["translations"].clone())?;
            let shown = shown(&names, &translations);
            run["shown"] = json!(shown);
            shown_runs.push(shown);
        }
        entry["summary"]["shown"] = shown_summary(&shown_runs);
        println!("{key}: {}", entry["summary"]);
    }
    std::fs::write(out, serde_json::to_vec_pretty(&report)?)?;
    Ok(())
}

enum Outcome {
    /// 見つけた用語（話した言葉と参照）
    Terms(Vec<(String, String)>),
    /// 訳文。用語は `⟦英語名⟧` のまま
    Translations(BTreeMap<&'static str, String>),
    /// 見つけた用語と、その用語で訳した文
    Pipeline(Vec<(String, String)>, BTreeMap<&'static str, String>),
}

/// アプリが翻訳先なしのときに送る問い合わせ。原文をすべて区切って返させ、つなげて原文にならなければ用語を付けない
async fn terms_segments(
    client: &Client,
    model: &str,
    enricher: &Enricher,
    text: &str,
    context: &[String],
    glossary: &Glossary,
) -> anyhow::Result<Outcome> {
    let question = enricher
        .question(text, context, Some(glossary))
        .context("nothing to ask")?;
    let answer = client.ask(model, question).await?;
    let (spans, _) = enricher.read(text, Some(glossary), answer)?;
    Ok(Outcome::Terms(
        spans
            .into_iter()
            .filter_map(|s| match s {
                Span::Entity { reference, spoken } => Some((spoken, reference)),
                Span::Text(_) => None,
            })
            .collect(),
    ))
}

/// 用語だけを、出てくる順に並べて返させる。原文の中に順に見つかったものだけを使い、隣り合う同じ用語は 1 つにする
async fn terms_list(
    client: &Client,
    model: &str,
    enricher: &Enricher,
    text: &str,
    context: &[String],
    glossary: &Glossary,
) -> anyhow::Result<Outcome> {
    // 用語の一覧は、アプリの問い合わせと同じ並べ方のものを使う
    let app = enricher
        .question(text, context, Some(glossary))
        .context("nothing to ask")?;
    let list = &app.system[app.system.find("Glossary (").context("no glossary")?..];
    let system = format!(
        "You find game terms in live commentary from a streamer playing the video game Deadlock. \
         The streamer speaks Japanese. Each request has \"transcript\" (one utterance from speech recognition, \
         which may mishear words; the streamer may also mispronounce names) and \"context\" \
         (the previous utterances, for reference only; do not list their terms).\n\
         \n\
         In \"terms\", list every part of the transcript that names a game term (a hero, item or ability in the \
         glossary below), in the order they appear: \"text\" is the words copied exactly from the transcript, \
         \"ref\" is the term's id. Recognize nicknames, abbreviations and misheard or mispronounced names, \
         and abilities called by their number, by \"ult\" (ability 4) or by part of their name, after their hero \
         (\"グレイブスの3番\" is Graves' ability 3, \"ドアマンのカート\" is Doorman's Luggage Cart). \
         Use the context to tell whose ability it is. List only what the streamer really means as a game term; \
         ordinary words are not terms (\"1番強い\", a web page, a shopping cart). A term's text holds only the words \
         that name it (for \"グレイブスの3番\": \"グレイブス\" is the hero and \"3番\" is the ability; \"の\" is not listed). \
         If the transcript names no game term, answer with an empty list.\n\
         \n\
         {list}"
    );
    let question = Question {
        system: system.into(),
        user: app.user,
        schema: json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["terms"],
            "properties": { "terms": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "required": ["text", "ref"],
                    "properties": { "text": { "type": "string" }, "ref": { "type": "string" } },
                },
            } },
        }),
    };
    let answer = client.ask(model, question).await?;
    let mut terms: Vec<(String, String)> = Vec::new();
    let (mut at, mut last_end) = (0, usize::MAX);
    for term in answer["terms"].as_array().context("no terms")? {
        let (Some(spoken), Some(reference)) = (term["text"].as_str(), term["ref"].as_str()) else {
            continue;
        };
        if spoken.is_empty() || !glossary.entities.contains_key(reference) {
            continue;
        }
        let Some(found) = text[at..].find(spoken) else {
            continue;
        };
        let start = at + found;
        at = start + spoken.len();
        match terms.last_mut() {
            Some((s, r)) if r == reference && last_end == start => s.push_str(spoken),
            _ => terms.push((spoken.to_owned(), reference.to_owned())),
        }
        last_end = at;
    }
    Ok(Outcome::Terms(terms))
}

/// アプリと同じ処理（`decide::Decider`）で用語を決める
async fn terms_decisions(app: &App, text: &str, context: &[String]) -> anyhow::Result<Outcome> {
    let spans = app
        .decider
        .terms(overlays_core::http(), text, context, &app.loaded)
        .await?;
    Ok(Outcome::Terms(entities(spans)))
}

/// Jev の単価（100 万トークンあたりのドル。入力、出力）。TypeSafe AI のサイトの「10 億トークン $42、出力は無料」
/// （料金の解説の記事から。料金のページはない）
const JEV_PRICE: (f64, f64) = (0.042, 0.0);

/// Drex Max の単価（OpenRouter に載っている値と同じ。入力 100 万トークン $0.06、出力は無料）
const DREX_MAX_PRICE: (f64, f64) = (0.06, 0.0);

/// アプリと同じ候補と問いを、TypeSafe AI の Jev に確かめさせる（`TYPESAFE_AI_API_KEY`）。
/// 問いの形だけ Jev に合わせる（`Asked::systemone`）
async fn terms_jev(
    client: &Client,
    app: &App,
    model: &str,
    text: &str,
    context: &[String],
) -> anyhow::Result<Outcome> {
    let Some(asked) = app.decider.ask(text, context, &app.loaded) else {
        return Ok(Outcome::Terms(Vec::new()));
    };
    // `ollaya-` は、この PC の Ollaya（判定モデルの実行環境）。モデルの名前は、その後ろ
    let body = asked.systemone(model.strip_prefix("ollaya-").unwrap_or(model));
    // `会社/モデル` の形なら OpenRouter（判定モデルをまとめて同じ形で呼べる。`OPENROUTER_API_KEY`）
    // `drex-` は Nace に直接（`NACE_API_KEY`）。どこも同じ形の口
    let (url, key, price) = match model {
        m if m.contains('/') => (
            "https://openrouter.ai/api/v1/systemone",
            "OPENROUTER_API_KEY",
            JEV_PRICE,
        ),
        // `local-` は、この PC で待たせた判定モデル（experiments/local_decider_server.py）。料金はかからない
        m if m.starts_with("local-") => ("http://127.0.0.1:8765/v1/systemone", "", (0.0, 0.0)),
        m if m.starts_with("ollaya-") => ("http://127.0.0.1:11435/v1/systemone", "", (0.0, 0.0)),
        // `d1.` は Liquid AI の判定モデル（`LIQUID_API_KEY`）。単価は入力 100 万トークン、d1.2 が $0.02、d1.2-ultra が $0.042
        m if m.starts_with("d1.") => (
            "https://api.liquid.ai/decisions/v1/systemone",
            "LIQUID_API_KEY",
            (if m.ends_with("-ultra") { 0.042 } else { 0.02 }, 0.0),
        ),
        // `pplx-decider-` は Perplexity に直接（`PERPLEXITY_API_KEY`）。単価は入力 100 万トークン $0.02、Flash は $0.01
        m if m.starts_with("pplx-decider-") => (
            "https://api.perplexity.ai/v1/decisions",
            "PERPLEXITY_API_KEY",
            (if m.contains("-flash-") { 0.01 } else { 0.02 }, 0.0),
        ),
        m if m.starts_with("drex-") => (
            "https://console.nace.ai/v1/systemone",
            "NACE_API_KEY",
            DREX_MAX_PRICE,
        ),
        _ => (
            "https://api.typesafe.ai/v1/systemone",
            "TYPESAFE_AI_API_KEY",
            JEV_PRICE,
        ),
    };
    let res = client
        .http
        .post(url)
        .bearer_auth(std::env::var(key).unwrap_or_default())
        .timeout(TIMEOUT)
        .json(&body)
        .send()
        .await?;
    let status = res.status();
    let res: Value = res.json().await?;
    anyhow::ensure!(status.is_success(), "{status}: {res}");
    let n = |k: &str| res["usage"][k].as_f64().unwrap_or(0.0);
    let (input, output) = price;
    // OpenRouter は料金を答えに入れる
    let cost = res["usage"]["cost"].as_f64();
    client.spent(cost.unwrap_or((n("input_tokens") * input + n("output_tokens") * output) / 1e6));
    let spans = asked.spans(|name| res["answers"][name]["choice"].as_str().map(str::to_owned));
    Ok(Outcome::Terms(entities(spans)))
}

/// アプリと同じ処理で、用語を決めてから訳す（`decide::Decider` → `mt::Translator`）
async fn pipeline(
    app: &App,
    decider: &Decider,
    translator: &Translator,
    text: &str,
    context: &[String],
) -> anyhow::Result<Outcome> {
    let http = overlays_core::http();
    let spans = decider.terms(http, text, context, &app.loaded).await?;
    let translations = translator
        .translate(http, &spans, Some(&app.loaded.glossary))
        .await?;
    let written = |lang: &'static str| {
        let tokens = translations
            .get(lang)
            .with_context(|| format!("no {lang}"))?;
        let text: String = tokens
            .iter()
            .map(|t| match t {
                Token::Text { text, .. } => text.clone(),
                Token::Entity { reference, .. } => {
                    format!(
                        "⟦{}⟧",
                        english(&app.loaded.glossary, reference).unwrap_or("?")
                    )
                }
            })
            .collect();
        anyhow::Ok((lang, text))
    };
    Ok(Outcome::Pipeline(
        entities(spans),
        BTreeMap::from([written("en")?, written("ru")?]),
    ))
}

/// 用語と翻訳に使った額（ドル）
fn translate_usd(meter: &Meter) -> anyhow::Result<f64> {
    let session = serde_json::to_value(meter.watch().borrow().session.clone())?;
    Ok(session["translate"]["usd"].as_f64().unwrap_or(0.0))
}

fn entities(spans: Vec<Span>) -> Vec<(String, String)> {
    spans
        .into_iter()
        .filter_map(|s| match s {
            Span::Entity { reference, spoken } => Some((spoken, reference)),
            Span::Text(_) => None,
        })
        .collect()
}

/// アプリの部品。辞書と別名はアプリと同じ処理（`assets::load_into`）で用意する
struct App {
    /// アプリの部品が使った分（辞書の読みと別名は `Use::Readings` で、ここには入らない）
    meter: Arc<Meter>,
    loaded: Loaded,
    decider: Decider,
    settings: Settings,
}

impl App {
    /// `root` はアプリの辞書の置き場所。別名がまだなければ、ここで LLM に作らせて置く
    async fn new(root: std::path::PathBuf, openai: Access) -> anyhow::Result<Self> {
        let settings = Settings {
            translate_to: TARGETS.map(|(code, _)| code.to_owned()).to_vec(),
            // 切っておく標準の用語（`term:ads,term:farm` の形）。用語を入れた場合と入れない場合を比べる
            words_off: std::env::var("SPLIT_EVAL_WORDS_OFF")
                .map(|off| off.split(',').map(str::to_owned).collect())
                .unwrap_or_default(),
            ..Default::default()
        };
        let dir = std::env::temp_dir().join("split_eval_store");
        let store = Store::new(Ok(settings.clone()), dir);
        assets::load_into(store.clone(), root, Some(openai.clone()), true).await;
        let loaded = store.glossary().context("no glossary")?;
        Ok(Self {
            meter: store.meter(),
            loaded,
            decider: Decider::new(
                openai,
                "gpt-6-luna",
                settings.mic_language.clone(),
                store.meter(),
            ),
            settings,
        })
    }

    /// `用語+翻訳` の工程の名前（設定と同じ。`decisions+qwenMtFlash`、`jev+hyMt2` など）から、アプリと同じ部品を作る
    /// `gemma` は PC の中の LLM（`SPLIT_EVAL_LLAMA` に、llama.cpp とモデルの置き場所）
    async fn parts(&self, model: &str) -> anyhow::Result<(Decider, Translator)> {
        let (terms, translation) = model
            .split_once('+')
            .context("pipeline TERMS+TRANSLATION")?;
        let engines = Engines {
            terms: serde_json::from_value(json!(terms))?,
            translation: serde_json::from_value(json!(translation))?,
            ..Engines::CHROME
        };
        let access = |provider| {
            let key = match provider {
                Provider::OpenAi => "OPENAI_API_KEY",
                Provider::Xai => "XAI_API_KEY",
                Provider::Qwen => "QWEN_SOUTH_API_KEY",
                Provider::OpenRouter => "OPENROUTER_API_KEY",
                Provider::TypeSafe => "TYPESAFE_AI_API_KEY",
            };
            Access::key(provider, std::env::var(key).unwrap_or_default())
        };
        let lang = self.settings.mic_language.clone();
        let targets = self.settings.translate_to.clone();
        let meter = self.meter.clone();
        let local = (engines.terms, engines.translation);
        let llama = match local.0 == TermsEngine::Gemma || local.1 == TranslationEngine::Gemma {
            true => {
                let dir = std::env::var("SPLIT_EVAL_LLAMA").context("SPLIT_EVAL_LLAMA")?;
                Some(Arc::new(
                    Llama::start(Path::new(&dir), None, &|_, _| {}).await?,
                ))
            }
            false => None,
        };
        let decider = match (&llama, local.0) {
            (Some(llama), TermsEngine::Gemma) => {
                Decider::local(llama.clone(), lang.clone(), meter.clone())
            }
            _ => {
                let judge = engines.judge().context("terms need a judge")?;
                let access = access(judge.provider);
                Decider::new(access, judge.name, lang.clone(), meter.clone())
            }
        };
        let translator = match (llama, local.1) {
            (Some(llama), TranslationEngine::Gemma) => {
                Translator::local(llama, lang, targets, meter)
            }
            _ => {
                let mt = engines.translation.mt();
                let mt = mt.context("translation needs a model")?;
                Translator::new(access(mt.provider), mt.name, lang, targets, meter)
            }
        };
        Ok((decider, translator))
    }
}

/// 正解の用語を `⟦英語名⟧` に置き換えた原文を訳させる。辞書の一覧は送らず、その文の用語が何かだけを添える
async fn translate(
    client: &Client,
    model: &str,
    case: &Value,
    context: &[String],
    glossary: &Glossary,
) -> anyhow::Result<Outcome> {
    let source = tagged(case, glossary);
    if model.starts_with("deepl") {
        let asked = [("en", "EN-US"), ("ru", "RU")]
            .map(|(_, target)| client.ask_deepl(model, &source, context, target));
        let [en, ru] = asked;
        let (en, ru) = tokio::try_join!(en, ru)?;
        return Ok(Outcome::Translations(BTreeMap::from([
            ("en", en),
            ("ru", ru),
        ])));
    }
    // `会社/モデル` の形は、OpenRouter の翻訳専門のモデル（Hy-MT2）。`+terms` を付けると、原文はそのままにして
    // 用語をモデルの用語の指定（話した言葉 → `⟦英語名⟧`）で渡す
    if model.contains('/') && !model.starts_with(OPENROUTER) && !model.starts_with(GROQ) {
        let (name, by_terms) = match model.strip_suffix("+terms") {
            Some(name) => (name, true),
            None => (model, false),
        };
        let prompt = |target: &str| {
            if !by_terms {
                return format!(
                    "[Background Information]\n{MT_DOMAIN}\n\nPlease translate the following text into {target}, \
                     taking the provided background information into consideration.\n\n[Source Text]\n{source}"
                );
            }
            let terms: String = expected_terms(case)
                .iter()
                .filter_map(|(spoken, r)| {
                    Some(format!(
                        "{spoken} translates to ⟦{}⟧\n",
                        english(glossary, r)?
                    ))
                })
                .collect();
            let reference = if terms.is_empty() {
                String::new()
            } else {
                format!("Reference the following translations:\n{terms}\n")
            };
            format!(
                "{reference}Translate the following text into {target}. Note that you must ONLY output the \
                 translated result without any additional explanation:\n\n{}",
                case["text"].as_str().unwrap_or_default()
            )
        };
        let asked = TARGETS.map(|(_, target)| client.ask_openrouter_mt(name, prompt(target)));
        let [en, ru] = asked;
        let (en, ru) = tokio::try_join!(en, ru)?;
        return Ok(Outcome::Translations(BTreeMap::from([
            ("en", en),
            ("ru", ru),
        ])));
    }
    if model.starts_with("qwen-mt-") {
        let asked = TARGETS.map(|(_, name)| client.ask_qwen_mt(model, &source, name));
        let [en, ru] = asked;
        let (en, ru) = tokio::try_join!(en, ru)?;
        return Ok(Outcome::Translations(BTreeMap::from([
            ("en", en),
            ("ru", ru),
        ])));
    }
    let terms: BTreeMap<String, String> = expected_terms(case)
        .iter()
        .filter_map(|(_, reference)| {
            let e = glossary.entities.get(reference)?;
            let kind = match e.kind {
                EntityKind::Hero => "hero",
                EntityKind::Item => "item",
                EntityKind::Ability => "ability",
                EntityKind::Person => "person",
                EntityKind::Term => "term",
            };
            Some((e.names.get("en")?.clone(), kind.to_owned()))
        })
        .collect();
    let question = Question {
        system: "You translate live commentary from a streamer playing the video game Deadlock, who speaks Japanese. \
                 Each request has \"transcript\" (one utterance; its game terms are already replaced by their English \
                 names in brackets, like ⟦Haze⟧), \"terms\" (what each bracketed term is) and \"context\" \
                 (the previous utterances, for reference only; do not translate them).\n\
                 \n\
                 In \"translations\", translate only the transcript into each requested language, naturally and casually, \
                 like gamers talk. Copy each bracketed term exactly as it is, brackets included, where it belongs; \
                 never translate, transliterate or drop it. When a term starts with \"The\", do not put an article right before it. \
                 Do not attach inflectional endings to a term; rephrase instead (Russian: \"ульта ⟦Haze⟧\", not \"⟦Haze⟧а\"). \
                 The only exception is the English possessive 's, which reads naturally: \"⟦Haze⟧'s ⟦Sleep Dagger⟧\". \
                 Keep common gamer words natural (ult, farm, push, gank).\n"
            .into(),
        user: json!({ "context": context, "transcript": source, "terms": terms }).to_string(),
        schema: json!({
            "type": "object",
            "additionalProperties": false,
            "required": ["translations"],
            "properties": { "translations": {
                "type": "object",
                "additionalProperties": false,
                "required": ["en", "ru"],
                "properties": { "en": { "type": "string" }, "ru": { "type": "string" } },
            } },
        }),
    };
    let answer = client.ask(model, question).await?;
    let read = |lang: &'static str| {
        answer["translations"][lang]
            .as_str()
            .map(|t| (lang, t.to_owned()))
            .with_context(|| format!("no {lang}"))
    };
    Ok(Outcome::Translations(BTreeMap::from([
        read("en")?,
        read("ru")?,
    ])))
}

impl Client {
    /// 構造化出力で聞き、答えの JSON を返す
    /// `モデル@強さ`（`gpt-6-luna@low`、`claude-haiku-5-5@medium`、`qwen3.8-flash@on`）なら、推論をさせる。
    /// 付けなければ、推論は止める
    async fn ask(&self, model: &str, q: Question) -> anyhow::Result<Value> {
        let (model, effort) = match model.split_once('@') {
            Some((model, effort)) => (model, Some(effort)),
            None => (model, None),
        };
        if let Some(model) = model.strip_prefix(OPENROUTER) {
            self.ask_openrouter(model, effort, q).await
        } else if let Some(model) = model.strip_prefix(GROQ) {
            self.ask_groq(model, effort, q).await
        } else if model.starts_with("gemini-") {
            self.ask_gemini(model, effort, q).await
        } else if model.starts_with("claude-") {
            self.ask_claude(model, effort, q).await
        } else if model.starts_with("qwen") {
            self.ask_qwen(model, effort.is_some(), q).await
        } else {
            llm::chat_json(
                &self.http,
                llm::Request {
                    access: &self.openai,
                    model,
                    reasoning_effort: Some(effort.unwrap_or("none")),
                    system: &q.system,
                    user: q.user,
                    schema_name: "analysis",
                    schema: q.schema,
                    timeout: TIMEOUT,
                    meter: &self.meter,
                    purpose: Use::Translate,
                },
            )
            .await
        }
    }

    fn spent(&self, usd: f64) {
        *self.other_usd.lock().unwrap() += usd;
    }

    /// 単価は Claude Haiku 5.5（キャッシュの読み 0.1 倍、5 分の書き込み 1.25 倍）
    /// 推論をさせるときは、考える量をモデルに任せ（adaptive）、`effort` で深さを決める
    async fn ask_claude(
        &self,
        model: &str,
        effort: Option<&str>,
        q: Question,
    ) -> anyhow::Result<Value> {
        anyhow::ensure!(model == "claude-haiku-5-5", "unpriced model: {model}");
        let thinking = match effort {
            Some(_) => "adaptive",
            None => "disabled",
        };
        let body = json!({
            "model": model,
            "max_tokens": 4096,
            "system": [{ "type": "text", "text": &*q.system, "cache_control": { "type": "ephemeral" } }],
            "messages": [{ "role": "user", "content": q.user }],
            "thinking": { "type": thinking },
            "output_config": { "effort": effort.unwrap_or("low"), "format": { "type": "json_schema", "schema": q.schema } },
        });
        let res = self
            .http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.anthropic_key)
            .header("anthropic-version", "2023-06-01")
            .timeout(TIMEOUT)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let res: Value = res.json().await?;
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        anyhow::ensure!(
            res["stop_reason"] == "end_turn",
            "stopped: {}",
            res["stop_reason"]
        );
        let text = res["content"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|b| b["type"] == "text")
            .and_then(|b| b["text"].as_str())
            .context("no text")?;
        let n = |k: &str| res["usage"][k].as_f64().unwrap_or(0.0);
        self.spent(
            (n("input_tokens") * 0.10
                + n("cache_read_input_tokens") * 0.01
                + n("cache_creation_input_tokens") * 0.125
                + n("output_tokens") * 0.50)
                / 1e6,
        );
        Ok(serde_json::from_str(text)?)
    }

    /// 単価はシンガポールの 100 万トークンまでの段（キャッシュの読みは 0.1 倍、書き込みは 1.25 倍）
    async fn ask_qwen(&self, model: &str, thinking: bool, q: Question) -> anyhow::Result<Value> {
        let (input, output) = qwen_price(model)?;
        let body = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": [
                    { "type": "text", "text": &*q.system, "cache_control": { "type": "ephemeral" } },
                ] },
                { "role": "user", "content": q.user },
            ],
            "enable_thinking": thinking,
            "response_format": {
                "type": "json_schema",
                "json_schema": { "name": "analysis", "strict": true, "schema": q.schema },
            },
        });
        let res = self.qwen(body).await?;
        let text = res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?;
        let n = |v: &Value| v.as_f64().unwrap_or(0.0);
        let u = &res["usage"];
        let details = &u["prompt_tokens_details"];
        let (read, written) = (
            n(&details["cached_tokens"]),
            n(&details["cache_creation_input_tokens"]),
        );
        let fresh = n(&u["prompt_tokens"]) - read - written;
        self.spent(
            (fresh * input
                + read * input * 0.1
                + written * input * 1.25
                + n(&u["completion_tokens"]) * output)
                / 1e6,
        );
        Ok(serde_json::from_str(text)?)
    }

    /// 翻訳専門のモデル。user の 1 通だけを受け、言語と分野は `translation_options` で渡す
    async fn ask_qwen_mt(&self, model: &str, source: &str, target: &str) -> anyhow::Result<String> {
        let (input, output) = qwen_price(model)?;
        let body = json!({
            "model": model,
            "messages": [{ "role": "user", "content": source }],
            "translation_options": {
                "source_lang": "Japanese",
                "target_lang": target,
                "domains": MT_DOMAIN,
            },
        });
        let res = self.qwen(body).await?;
        let n = |k: &str| res["usage"][k].as_f64().unwrap_or(0.0);
        self.spent((n("prompt_tokens") * input + n("completion_tokens") * output) / 1e6);
        Ok(res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?
            .to_owned())
    }

    /// OpenRouter の汎用のモデル。料金は答えの `usage.cost`
    async fn ask_openrouter(
        &self,
        model: &str,
        effort: Option<&str>,
        q: Question,
    ) -> anyhow::Result<Value> {
        let body = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": &*q.system },
                { "role": "user", "content": q.user },
            ],
            "reasoning": { "effort": effort.unwrap_or("none") },
            "response_format": {
                "type": "json_schema",
                "json_schema": { "name": "analysis", "strict": true, "schema": q.schema },
            },
        });
        let res = self
            .http
            .post("https://openrouter.ai/api/v1/chat/completions")
            .bearer_auth(std::env::var("OPENROUTER_API_KEY").unwrap_or_default())
            .timeout(TIMEOUT)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let res: Value = res.json().await?;
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        self.spent(res["usage"]["cost"].as_f64().unwrap_or(0.0));
        let reason = &res["choices"][0]["finish_reason"];
        anyhow::ensure!(reason == "stop", "stopped: {reason}");
        let text = res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?;
        Ok(serde_json::from_str(text)?)
    }

    /// Groq の汎用のモデル（OpenAI と同じ形の口）。単価はモデルのページの値（2026-11-24）で、
    /// キャッシュから読んだ入力は半額
    async fn ask_groq(
        &self,
        model: &str,
        effort: Option<&str>,
        q: Question,
    ) -> anyhow::Result<Value> {
        let (input, output) = match model {
            "openai/gpt-oss-120b" => (0.15, 0.60),
            "openai/gpt-oss-20b" => (0.075, 0.30),
            _ => anyhow::bail!("unpriced model: {model}"),
        };
        let body = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": &*q.system },
                { "role": "user", "content": q.user },
            ],
            "reasoning_effort": effort.unwrap_or("none"),
            "response_format": {
                "type": "json_schema",
                "json_schema": { "name": "analysis", "strict": true, "schema": q.schema },
            },
        });
        let res = self
            .http
            .post("https://api.groq.com/openai/v1/chat/completions")
            .bearer_auth(std::env::var("GROQ_API_KEY").unwrap_or_default())
            .timeout(TIMEOUT)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let res: Value = res.json().await?;
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        let n = |v: &Value| v.as_f64().unwrap_or(0.0);
        let u = &res["usage"];
        let cached = n(&u["prompt_tokens_details"]["cached_tokens"]);
        self.spent(
            ((n(&u["prompt_tokens"]) - cached) * input
                + cached * input * 0.5
                + n(&u["completion_tokens"]) * output)
                / 1e6,
        );
        let reason = &res["choices"][0]["finish_reason"];
        anyhow::ensure!(reason == "stop", "stopped: {reason}");
        let text = res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?;
        Ok(serde_json::from_str(text)?)
    }

    /// Google の Gemini（OpenAI と同じ形の口）。推論は、`@強さ` を付けたときだけ指定する（`none` は断られるので、
    /// 付けなければモデルの既定）。単価は料金表の値（2026-11-24）で、出力には推論の分を含む
    async fn ask_gemini(
        &self,
        model: &str,
        effort: Option<&str>,
        q: Question,
    ) -> anyhow::Result<Value> {
        anyhow::ensure!(model == "gemini-3.5-flash-lite", "unpriced model: {model}");
        let mut body = json!({
            "model": model,
            "messages": [
                { "role": "system", "content": &*q.system },
                { "role": "user", "content": q.user },
            ],
            "response_format": {
                "type": "json_schema",
                "json_schema": { "name": "analysis", "strict": true, "schema": q.schema },
            },
        });
        if let Some(effort) = effort {
            body["reasoning_effort"] = json!(effort);
        }
        let res = self
            .http
            .post("https://generativelanguage.googleapis.com/v1beta/openai/chat/completions")
            .bearer_auth(std::env::var("GEMINI_API_KEY").unwrap_or_default())
            .timeout(TIMEOUT)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let res: Value = res.json().await?;
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        // 推論の分は `completion_tokens` に入らないことがあるので、出力は合計から入力を引いて数える
        let n = |k: &str| res["usage"][k].as_f64().unwrap_or(0.0);
        let input = n("prompt_tokens");
        self.spent((input * 0.30 + (n("total_tokens") - input) * 2.50) / 1e6);
        let reason = &res["choices"][0]["finish_reason"];
        anyhow::ensure!(reason == "stop", "stopped: {reason}");
        let text = res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?;
        Ok(serde_json::from_str(text)?)
    }

    /// OpenRouter の翻訳専門のモデル。user の 1 通だけを送る（system はない）。設定はモデルの説明の勧める値。
    /// 料金は答えの `usage.cost`
    async fn ask_openrouter_mt(&self, model: &str, prompt: String) -> anyhow::Result<String> {
        let body = json!({
            "model": model,
            "messages": [{ "role": "user", "content": prompt }],
            "temperature": 0.7,
            "top_p": if model.contains("30b") { 1.0 } else { 0.6 },
            "max_tokens": 512,
        });
        let res = self
            .http
            .post("https://openrouter.ai/api/v1/chat/completions")
            .bearer_auth(std::env::var("OPENROUTER_API_KEY").unwrap_or_default())
            .timeout(TIMEOUT)
            .json(&body)
            .send()
            .await?;
        let status = res.status();
        let res: Value = res.json().await?;
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        self.spent(res["usage"]["cost"].as_f64().unwrap_or(0.0));
        Ok(res["choices"][0]["message"]["content"]
            .as_str()
            .context("no text")?
            .trim()
            .to_owned())
    }

    /// DeepL の翻訳 API。用語は `<t>` で囲み、訳さない所として渡す（`ignore_tags`）。前の発話は `context` に渡す
    /// （訳さず、料金にも数えられない）。料金は API Pro の 100 万文字 $25 で数える（月の基本料金は入れない）
    async fn ask_deepl(
        &self,
        model: &str,
        source: &str,
        context: &[String],
        target: &str,
    ) -> anyhow::Result<String> {
        let escaped = source
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('⟦', "<t>")
            .replace('⟧', "</t>");
        let mut body = json!({
            "text": [escaped],
            "source_lang": "JA",
            "target_lang": target,
            "tag_handling": "xml",
            "ignore_tags": ["t"],
            "context": format!(
                "Casual live commentary by a streamer playing the video game Deadlock. \
                 Words in <t> tags are names of heroes, items and abilities. Previous utterances: {}",
                context.join(" ")
            ),
        });
        if model == "deepl-latency" {
            body["model_type"] = json!("latency_optimized");
        }
        // 無料プランの鍵（`:fx` で終わる）は口が違う
        let host = if self.deepl_key.ends_with(":fx") {
            "api-free.deepl.com"
        } else {
            "api.deepl.com"
        };
        // 回数の上限（429。本文は空）は、待ってやり直す
        let mut attempt = 0;
        let res = loop {
            let started = Instant::now();
            let res = self
                .http
                .post(format!("https://{host}/v2/translate"))
                .header(
                    "Authorization",
                    format!("DeepL-Auth-Key {}", self.deepl_key),
                )
                .timeout(TIMEOUT)
                .json(&body)
                .send()
                .await?;
            attempt += 1;
            if res.status() != reqwest::StatusCode::TOO_MANY_REQUESTS || attempt == 10 {
                break res;
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
            *self.retried.lock().unwrap() += started.elapsed();
        };
        let status = res.status();
        let text = res.text().await?;
        anyhow::ensure!(status.is_success(), "{status}: {text}");
        let res: Value = serde_json::from_str(&text)?;
        self.spent(source.chars().count() as f64 * 25.0 / 1e6);
        Ok(res["translations"][0]["text"]
            .as_str()
            .context("no text")?
            .replace("<t>", "⟦")
            .replace("</t>", "⟧")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&amp;", "&"))
    }

    /// 回数の上限（429）と内容の検査（同じ文でも通ったり断られたりする）は、待ってやり直す
    async fn qwen(&self, body: Value) -> anyhow::Result<Value> {
        let mut attempt = 0;
        let (status, res) = loop {
            let started = Instant::now();
            let res = self
                .http
                .post(QWEN)
                .bearer_auth(&self.qwen_key)
                .timeout(TIMEOUT)
                .json(&body)
                .send()
                .await?;
            let status = res.status();
            let res: Value = res.json().await?;
            let again = status == reqwest::StatusCode::TOO_MANY_REQUESTS
                || res["error"]["code"] == "data_inspection_failed";
            attempt += 1;
            if !again || attempt == 8 {
                break (status, res);
            }
            tokio::time::sleep(Duration::from_secs(3)).await;
            *self.retried.lock().unwrap() += started.elapsed();
        };
        anyhow::ensure!(status.is_success(), "{status}: {res}");
        let reason = &res["choices"][0]["finish_reason"];
        anyhow::ensure!(reason == "stop", "stopped: {reason}");
        Ok(res)
    }
}

/// 100 万トークンあたりのドル（入力、出力）。シンガポールの単価。
/// 翻訳専門のモデルの単価は料金の比較サイトの値で、QwenCloud の料金ページでは確かめていない
fn qwen_price(model: &str) -> anyhow::Result<(f64, f64)> {
    Ok(match model {
        "qwen3.8-flash" => (0.15, 0.47),
        "qwen-mt-lite" => (0.12, 0.36),
        "qwen-mt-flash" => (0.16, 0.49),
        "qwen-mt-plus" => (2.46, 7.37),
        _ => anyhow::bail!("unpriced model: {model}"),
    })
}

/// 正解の区切り（話した言葉と、用語なら参照）。Terra の 3 回の答えは同じなので、最初の答えを使う
fn segments(case: &Value) -> impl Iterator<Item = (&str, Option<&str>)> {
    case["llm"][0]["answer"]["segments"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| Some((s["text"].as_str()?, s["ref"].as_str())))
}

fn expected_terms(case: &Value) -> Vec<(String, String)> {
    segments(case)
        .filter_map(|(text, reference)| Some((text.to_owned(), reference?.to_owned())))
        .collect()
}

fn english<'a>(glossary: &'a Glossary, reference: &str) -> Option<&'a str> {
    Some(glossary.entities.get(reference)?.names.get("en")?.as_str())
}

/// 用語を `⟦英語名⟧` に置き換えた原文
fn tagged(case: &Value, glossary: &Glossary) -> String {
    segments(case)
        .map(
            |(text, reference)| match reference.and_then(|r| english(glossary, r)) {
                Some(name) => format!("⟦{name}⟧"),
                None => text.to_owned(),
            },
        )
        .collect()
}

fn expected_names(case: &Value, glossary: &Glossary) -> Vec<String> {
    expected_terms(case)
        .iter()
        .filter_map(|(_, r)| english(glossary, r).map(str::to_owned))
        .collect()
}

/// 訳文の崩れ。用語が抜けた、知らない用語を書いた、用語に語尾を付けた、日本語が残った、括弧が閉じていない
fn problems(translation: &str, names: &[String]) -> Vec<String> {
    let mut found = Vec::new();
    let mut problems = Vec::new();
    let mut rest = translation;
    while let Some(start) = rest.find('⟦') {
        let Some(len) = rest[start..].find('⟧') else {
            problems.push("unclosed".to_owned());
            break;
        };
        let name = &rest[start + '⟦'.len_utf8()..start + len];
        rest = &rest[start + len + '⟧'.len_utf8()..];
        if !names.iter().any(|n| n == name) {
            problems.push(format!("unknown: {name}"));
        }
        if rest.chars().next().is_some_and(char::is_alphabetic) {
            problems.push(format!("inflected: {name}"));
        }
        found.push(name);
    }
    for name in names {
        if !found.contains(&name.as_str()) {
            problems.push(format!("missing: {name}"));
        }
    }
    if translation
        .chars()
        .any(|c| matches!(c, '\u{3040}'..='\u{30ff}' | '\u{4e00}'..='\u{9fff}'))
    {
        problems.push("japanese".to_owned());
    }
    problems
}
