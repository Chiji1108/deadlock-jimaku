//! 開発者のサーバー（Worker）に自分を示す（DESIGN.md 17.2、17.4、17.5）。匿名でサインインする、まだ使えるか確かめる、
//! 断られた理由を読む。0.14 までは、サインインの代わりにベータのコードをもらって、それを送っていた。型の名前の
//! 「コード」（`CodeStatus` など）は、そのころのもの（画面とやりとりする形なので変えない）

use std::collections::BTreeMap;
use std::time::Duration;

use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::access::{Access, Server};
use crate::types::TranscriptionError;

const TIMEOUT: Duration = Duration::from_secs(10);

/// サーバーから見た、この PC の人（セッション）の状態
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(
    tag = "state",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum CodeStatus {
    /// 保存していない
    None,
    Active,
    /// 止められた
    Revoked,
    /// 今日（UTC）の上限に達した
    Limit,
    /// サーバーが知らない（切れたセッション、ないコード）
    Unknown,
    /// この版のアプリでは、もう中継しない（更新が要る）
    Outdated,
    /// サーバーにつながらない
    Unreachable {
        detail: String,
    },
}

impl CodeStatus {
    /// 持っていてよいセッションか。今日の上限は日が変われば戻り、古い版はアプリを更新すれば使えるので、今は使えなくても有効
    pub fn is_valid(&self) -> bool {
        matches!(self, Self::Active { .. } | Self::Limit | Self::Outdated)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodeAnswer {
    #[serde(default)]
    error: Option<String>,
}

/// サーバーが今日の上限で断るときの理由（JSON の `error`）
pub const LIMIT: &str = "limit";

/// サーバーが、その仕事だけを止めているとき（仕事の口。DESIGN.md 17.4）の理由。ほかの工程は続ける
pub const STOPPED: &str = "stopped";

/// この版のアプリでは、もう中継しないとき（古い口をやめたあと）の理由。0.9.7 から読む
pub const OUTDATED: &str = "outdated";

/// サーバーに伝える、アプリの版と OS（`deadlock-jimaku/0.9.7 (windows)`）。状態を確かめるときと、サインインするときに
/// 付ける。サーバーは、どの版がまだ使われているかを人ごとに持ち、古い口をいつやめられるかを見る（DESIGN.md 17.2）。
/// 中継のほかの要求と、会社へ直接送る要求には付けない
fn app() -> String {
    format!(
        "deadlock-jimaku/{} ({})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    )
}

/// 失敗した応答の本文から、Worker が断った理由を読む。OpenAI の `error` はオブジェクトなので読まない
pub fn refusal_reason(body: &str) -> Option<String> {
    serde_json::from_str::<CodeAnswer>(body).ok()?.error
}

/// 会社が鍵を断った応答なら、字幕を止める理由を返す（送り直しても断られるだけ）
pub fn refusal(access: &Access, status: StatusCode) -> Option<TranscriptionError> {
    (status == StatusCode::UNAUTHORIZED).then_some(TranscriptionError::InvalidKey {
        provider: access.provider(),
    })
}

/// Worker が、誰かを見て断った理由（どの仕事の口でも同じ）。どの工程も同じに断られるので、字幕を止める
/// （止めずに、サーバーを使わない作り方で続けるかは `Store::fall_back`）。その仕事だけを止めているとき
/// （[`STOPPED`]）と、混んでいるときは、ここでは止めない
pub fn code_refusal(status: StatusCode, reason: Option<&str>) -> Option<TranscriptionError> {
    match (status, reason) {
        (StatusCode::UNAUTHORIZED, _) => Some(TranscriptionError::BetaRecovery),
        (StatusCode::FORBIDDEN, Some(LIMIT)) => Some(TranscriptionError::BetaLimit),
        (StatusCode::FORBIDDEN, Some(OUTDATED)) => Some(TranscriptionError::BetaOutdated),
        (StatusCode::FORBIDDEN, Some("revoked")) => Some(TranscriptionError::BetaRefused),
        _ => None,
    }
}

pub async fn code_status(api: &str, code: &str) -> CodeStatus {
    let res = crate::http()
        .get(Server::new(api, code.to_owned()).url("/status"))
        .bearer_auth(code)
        .header(reqwest::header::USER_AGENT, app())
        .timeout(TIMEOUT)
        .send()
        .await;
    let res = match res {
        Ok(res) => res,
        Err(e) => {
            return CodeStatus::Unreachable {
                detail: format!("{e:#}"),
            };
        }
    };
    let status = res.status();
    let answer: CodeAnswer = match res.json().await {
        Ok(answer) => answer,
        Err(e) => {
            return CodeStatus::Unreachable {
                detail: format!("{status}: {e:#}"),
            };
        }
    };
    match (status, answer.error.as_deref()) {
        (StatusCode::OK, _) => CodeStatus::Active,
        (_, Some("revoked")) => CodeStatus::Revoked,
        (_, Some("limit")) => CodeStatus::Limit,
        (_, Some(OUTDATED)) => CodeStatus::Outdated,
        (StatusCode::UNAUTHORIZED, _) => CodeStatus::Unknown,
        _ => CodeStatus::Unreachable {
            detail: status.to_string(),
        },
    }
}

/// サインインできなかった理由
#[derive(Clone, Debug, PartialEq, Serialize, TS)]
#[serde(tag = "error", rename_all = "camelCase")]
#[ts(export)]
pub enum BetaRefusal {
    /// OS に保存したセッションを読めない、または書き込めない
    Storage,
    /// 同じ利用者に戻るための認証情報がない、または認められなかった
    Recovery,
    /// この利用者は停止中
    Revoked,
    /// サインインの回数制限。新規登録の上限とは別
    Busy,
    /// ベータの提供が終わった（開発者がキーを入れていない）
    Closed,
    /// 同じ所から、今日はもう何度ももらっている
    TooMany,
    /// 今日出す分が終わった
    Full,
    /// サーバーにつながらない
    Unreachable { detail: String },
}

/// 資格情報ストアに持っているのが、セッションのトークンか。トークンは署名が `.` でつながっていて、
/// 0.14 までのベータのコード（`K7M2-9QXT-4HNB`）は `.` を含まない
pub fn is_session(held: &str) -> bool {
    held.contains('.')
}

/// サインインの答えの、セッションのトークンが入るヘッダー（Better Auth の bearer プラグイン）
const AUTH_TOKEN: &str = "set-auth-token";

/// 本人確認をする手段。初回の明示的な登録だけが、新しい利用者を作れる。
pub(crate) enum SignIn<'a> {
    Legacy(&'a str),
    Device(&'a str),
    Register(&'a str),
}

pub(crate) async fn sign_in(api: &str, proof: SignIn<'_>) -> Result<String, BetaRefusal> {
    let (path, secret) = match proof {
        SignIn::Legacy(code) => ("/sign-in/code", code),
        SignIn::Device(key) => ("/sign-in/device", key),
        SignIn::Register(key) => ("/register-device", key),
    };
    let unreachable = |detail: String| BetaRefusal::Unreachable { detail };
    let res = crate::http()
        .post(format!("{}/auth{path}", Server::root(api)))
        .bearer_auth(secret)
        .header(reqwest::header::USER_AGENT, app())
        .timeout(TIMEOUT)
        .send()
        .await
        .map_err(|e| unreachable(e.without_url().to_string()))?;
    let status = res.status();
    let token = res.headers().get(AUTH_TOKEN).and_then(|v| v.to_str().ok());
    if let Some(token) = token.filter(|token| status.is_success() && is_session(token)) {
        return Ok(token.to_owned());
    }
    let body = res.text().await.unwrap_or_default();
    Err(match (status, refusal_reason(&body).as_deref()) {
        (StatusCode::UNAUTHORIZED, _) => BetaRefusal::Recovery,
        (StatusCode::FORBIDDEN, Some("revoked")) => BetaRefusal::Revoked,
        (_, Some("closed")) => BetaRefusal::Closed,
        (_, Some("tooMany")) => BetaRefusal::TooMany,
        (_, Some("full")) => BetaRefusal::Full,
        (StatusCode::TOO_MANY_REQUESTS, _) => BetaRefusal::Busy,
        _ if status.is_success() => unreachable(format!("{status}: no {AUTH_TOKEN}")),
        _ => unreachable(status.to_string()),
    })
}

/// サーバーが、ある仕事に今使っているモデル。`id` はサーバーの付けた名前、`label` は画面に出す言い方
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[ts(export)]
pub struct ServerModel {
    pub id: String,
    pub label: String,
}

/// サーバーが仕事（`translate`、`decide`、`transcribe`）ごとに今使っているモデル。サインインは要らない。
/// 操作パネルは、同じモデルを知っていれば、その正確さと速さを出す
pub async fn models(api: &str) -> reqwest::Result<BTreeMap<String, ServerModel>> {
    crate::http()
        .get(format!("{}/models", Server::base(api)))
        .header(reqwest::header::USER_AGENT, app())
        .timeout(TIMEOUT)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}

/// 共有する用語を送る（DESIGN.md 8.7）。サインインは要らない。サーバーは、その番号の分を、送ったもので入れ替える
pub async fn share_words(api: &str, shared: &impl Serialize) -> reqwest::Result<()> {
    crate::http()
        .put(format!("{}/words", Server::base(api)))
        .header(reqwest::header::USER_AGENT, app())
        .timeout(TIMEOUT)
        .json(shared)
        .send()
        .await?
        .error_for_status()?;
    Ok(())
}

/// 動いていない字幕を始めるときに確かめた状態から、始めてよいか。だめなら、字幕を止める理由
pub fn checked(status: CodeStatus) -> Result<(), TranscriptionError> {
    match status {
        CodeStatus::Active => Ok(()),
        CodeStatus::Limit => Err(TranscriptionError::BetaLimit),
        CodeStatus::Outdated => Err(TranscriptionError::BetaOutdated),
        CodeStatus::Revoked | CodeStatus::Unknown | CodeStatus::None => {
            Err(TranscriptionError::BetaRefused)
        }
        CodeStatus::Unreachable { detail } => Err(TranscriptionError::Failed {
            detail: format!("code: {detail}"),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::secrets::Provider;

    /// Worker に匿名でサインインして、アプリの部品が実際に送る頼みごとを通す。手元の Worker（`cf dev`。偽の開発者のキー）なら、
    /// 形が Worker の検査を通れば外に送り、偽のキーなので「外の不調」（502）が返る（400 なら形が合っていない）。
    /// 本番（`https://api.jimaku.deadlock.jp/v1`）なら、文字起こしと、選んだ用語、訳が返る:
    /// `BETA_TEST_API=http://127.0.0.1:8799/v1 cargo test -p overlays-core beta_requests -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "needs a Worker"]
    async fn beta_requests_pass_the_worker() {
        use crate::enrich::Span;
        use crate::settings::Engines;
        use crate::stt::{BatchRequest, Hints, Transcriber};
        use crate::usage::Meter;
        use std::sync::Arc;

        let api = std::env::var("BETA_TEST_API").unwrap();
        // サインインは 1 日に同じ所から 3 回までなので、トークンを持っていれば `BETA_TEST_CODE` で渡す。
        // 0.14 までのコードを渡せば、引き継ぎ（コードの人としてサインインする）を通す
        let held = std::env::var("BETA_TEST_CODE").ok();
        let code = match held.as_deref().filter(|held| is_session(held)) {
            Some(token) => token.to_owned(),
            None => {
                let device = crate::secrets::beta::device_key().unwrap();
                let request = held
                    .as_deref()
                    .map(SignIn::Legacy)
                    .unwrap_or(SignIn::Register(&device));
                sign_in(&api, request).await.unwrap()
            }
        };
        assert!(is_session(&code));
        checked(code_status(&api, &code).await).unwrap();
        let server = Server::new(&api, code);
        let meter = Arc::new(Meter::new(
            std::env::temp_dir().join("overlays-beta-test.json"),
        ));
        // 外が断ったら、Worker は「外の不調」（502）として返す
        let upstream = |e: &anyhow::Error| assert!(format!("{e:#}").contains("upstream"), "{e:#}");

        let wav = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../experiments/data/sample01.wav"
        );
        let request = BatchRequest {
            transcriber: &Transcriber::Server(server.clone()),
            model: "",
            hints: &Hints {
                language: "ja".into(),
                prompt: String::new(),
                keywords: vec!["ヘイズ".into()],
                heroes: Vec::new(),
            },
            wav: std::fs::read(wav).unwrap(),
            seconds: 21.8,
            meter: &meter,
        };
        match crate::stt::transcribe(crate::http(), request).await {
            Ok(text) => println!("transcription: {text}"),
            Err(e) => upstream(&e),
        }

        let state = serde_json::json!("Transcript: ヘイズ強い");
        let questions = serde_json::json!([{
            "name": "c0",
            "instructions": "Which one is meant by ヘイズ?",
            "choices": [
                { "value": "hero:13", "description": "Haze: Deadlock hero" },
                { "value": "none", "description": "not a game term" },
            ],
        }]);
        match crate::decide::ask_server(crate::http(), &server, "/decide", &state, &questions).await
        {
            Ok(chosen) => println!("decision: {chosen:?}"),
            Err(e) => upstream(&e),
        }

        assert!(Engines::BETA.server());
        let translator =
            crate::mt::Translator::server(server, "ja".into(), vec!["en".into()], meter.clone());
        let spans = [Span::Text("強い".into())];
        // 翻訳の失敗は、その文の訳を諦めるだけ（エラーにならず、訳が空になる）。外が断ったことは、Worker の記録で見る
        let translated = translator.translate(crate::http(), &spans, None).await;
        println!("translation: {:?}", translated.unwrap());
    }

    /// 偽の Worker の認証の口。コードからの引き継ぎは `known` のコードだけを受け、匿名サインインは `anonymous` を答える
    async fn auth_server(known: &'static str, anonymous: (StatusCode, &'static str)) -> String {
        use axum::http::HeaderMap;
        use axum::response::IntoResponse;
        use axum::routing::post;
        let token = |token: &'static str| ([(AUTH_TOKEN, token)], "{}").into_response();
        let hand_over = move |headers: HeaderMap| async move {
            match headers["authorization"] == format!("Bearer {known}") {
                true => token("handed.signed"),
                false => StatusCode::UNAUTHORIZED.into_response(),
            }
        };
        let sign_in = move || async move {
            match anonymous {
                (StatusCode::OK, _) => token("new.signed"),
                refused => refused.into_response(),
            }
        };
        let router = axum::Router::new()
            .route("/auth/sign-in/code", post(hand_over))
            .route("/auth/sign-in/device", post(hand_over))
            .route("/auth/register-device", post(sign_in));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        // 設定の `apiBase` と同じく、`/v1` まで
        let api = format!("http://{}/v1", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });
        api
    }

    #[tokio::test]
    async fn signs_in_anonymously_and_hands_an_old_code_over() {
        let api = auth_server("K7M2-9QXT-4HNB", (StatusCode::OK, "")).await;
        assert_eq!(
            sign_in(&api, SignIn::Register("new")).await.unwrap(),
            "new.signed"
        );
        let handed = sign_in(&api, SignIn::Legacy("K7M2-9QXT-4HNB"))
            .await
            .unwrap();
        assert_eq!(handed, "handed.signed");
        // 別の利用者として登録し直さない。
        for proof in [SignIn::Legacy("0000-0000-0000"), SignIn::Device("lost")] {
            assert_eq!(sign_in(&api, proof).await, Err(BetaRefusal::Recovery));
        }
        assert!(is_session(&handed) && !is_session("K7M2-9QXT-4HNB"));
    }

    #[tokio::test]
    async fn tells_why_it_could_not_sign_in() {
        let refused = |status, body| async move {
            let api = auth_server("", (status, body)).await;
            sign_in(&api, SignIn::Register("first")).await.unwrap_err()
        };
        let busy = StatusCode::TOO_MANY_REQUESTS;
        let closed = refused(StatusCode::SERVICE_UNAVAILABLE, r#"{"error":"closed"}"#).await;
        assert_eq!(closed, BetaRefusal::Closed);
        let too_many = refused(busy, r#"{"error":"tooMany"}"#).await;
        assert_eq!(too_many, BetaRefusal::TooMany);
        assert_eq!(
            refused(busy, r#"{"error":"full"}"#).await,
            BetaRefusal::Full
        );
        let down = refused(StatusCode::BAD_GATEWAY, "").await;
        assert!(matches!(down, BetaRefusal::Unreachable { .. }));
        // 引き継ぎの口につながらないときは、新しい人を作らない（コードは、まだ使えるかもしれない）
        let nowhere = sign_in("http://127.0.0.1:1/v1", SignIn::Legacy("K7M2-9QXT-4HNB")).await;
        assert!(matches!(nowhere, Err(BetaRefusal::Unreachable { .. })));
    }

    #[test]
    fn a_refused_beta_code_gets_its_own_reason() {
        use TranscriptionError as E;
        let refused = |reason| code_refusal(StatusCode::FORBIDDEN, Some(reason));
        assert_eq!(refused("limit"), Some(E::BetaLimit));
        assert_eq!(refused("revoked"), Some(E::BetaRefused));
        assert_eq!(
            code_refusal(StatusCode::UNAUTHORIZED, None),
            Some(E::BetaRecovery)
        );
        // 古い口をやめたあとの、この版への答え
        assert_eq!(refused(OUTDATED), Some(E::BetaOutdated));
        // その仕事だけを止めているときと、混んでいるときは、字幕を止めない
        assert_eq!(refused(STOPPED), None);
        assert_eq!(
            code_refusal(StatusCode::TOO_MANY_REQUESTS, Some("busy")),
            None
        );
    }

    #[test]
    fn a_code_at_its_daily_limit_stays_valid() {
        assert!(CodeStatus::Limit.is_valid());
        assert!(CodeStatus::Active.is_valid());
        assert!(!CodeStatus::Revoked.is_valid());
        assert!(!CodeStatus::Unknown.is_valid());
    }

    #[test]
    fn only_a_refused_key_stops_the_subtitles() {
        let key = Access::key(Provider::OpenAi, "sk".into());
        assert_eq!(
            refusal(&key, StatusCode::UNAUTHORIZED),
            Some(TranscriptionError::InvalidKey {
                provider: Provider::OpenAi,
            })
        );
        for status in [StatusCode::FORBIDDEN, StatusCode::TOO_MANY_REQUESTS] {
            assert_eq!(refusal(&key, status), None);
        }
        // 会社の `error` はオブジェクトのことがある（OpenAI）。Worker の理由としては読まない
        assert_eq!(refusal_reason(r#"{"error":{"message":"no"}}"#), None);
        assert_eq!(
            refusal_reason(r#"{"error":"limit"}"#).as_deref(),
            Some(LIMIT)
        );
    }
}
