//! 無料ベータのサインイン（DESIGN.md 17.5）。登録・引き継ぎ・保存はアプリ内で 1 件ずつ行う。

use crate::relay::{self, BetaRefusal, CodeStatus};
use crate::secrets;
use crate::store::Store;

#[derive(Default)]
pub(crate) struct BetaSession {
    /// 字幕処理が送信したあと、別の呼び出しですでにサインインし直しているかもしれない。
    latest: Option<String>,
    /// 発行後に保存だけ失敗した場合。同じ資格情報での再試行では、もう一人登録せずに保存し直す。
    pending: Option<Pending>,
}

struct Pending {
    replaces: Option<String>,
    token: String,
}

type SessionResult = anyhow::Result<Result<(String, CodeStatus), BetaRefusal>>;

/// `sent` は実行中の字幕処理が送ったもの。操作パネルからはその都度、資格情報ストアを確認する。
pub(crate) async fn session(store: &Store, api: &str, sent: Option<&str>) -> SessionResult {
    with_storage(store, api, sent, secrets::beta, secrets::set_beta).await
}

async fn with_storage(
    store: &Store,
    api: &str,
    sent: Option<&str>,
    read: impl FnOnce() -> anyhow::Result<Option<String>> + Send + 'static,
    save: impl FnOnce(&str) -> anyhow::Result<()> + Send + 'static,
) -> SessionResult {
    let mut state = store.beta_session.lock().await;
    let held = match sent {
        Some(sent) => Some(state.latest.clone().unwrap_or_else(|| sent.to_owned())),
        None => match tokio::task::spawn_blocking(read).await? {
            Ok(held) => held,
            Err(_) => return Ok(Err(BetaRefusal::Storage)),
        },
    };
    if let Some(token) = held.as_ref().filter(|value| relay::is_session(value)) {
        let status = relay::code_status(api, token).await;
        if status != CodeStatus::Unknown {
            return Ok(Ok((token.clone(), status)));
        }
    }
    let token = match state.pending.take().filter(|entry| entry.replaces == held) {
        Some(entry) => entry.token,
        None => match relay::sign_in(api, held.as_deref()).await {
            Ok(token) => token,
            Err(refused) => return Ok(Err(refused)),
        },
    };
    let saved = token.clone();
    state.pending = Some(Pending {
        replaces: held,
        token: token.clone(),
    });
    if tokio::task::spawn_blocking(move || save(&saved))
        .await?
        .is_err()
    {
        return Ok(Err(BetaRefusal::Storage));
    }
    state.pending = None;
    state.latest = Some(token.clone());
    store.restart();
    store.credentials_changed();
    let status = relay::code_status(api, &token).await;
    Ok(Ok((token, status)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Settings;
    use axum::routing::{get, post};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    async fn service() -> (String, Arc<AtomicUsize>) {
        let count = Arc::new(AtomicUsize::new(0));
        let attempts = count.clone();
        let router = axum::Router::new()
            .route(
                "/auth/sign-in/anonymous",
                post(move || async move {
                    attempts.fetch_add(1, Ordering::SeqCst);
                    [("set-auth-token", "fixture.signed")]
                }),
            )
            .route(
                "/v2/status",
                get(|| async { axum::Json(serde_json::json!({})) }),
            );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}/v1", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });
        (api, count)
    }

    #[tokio::test]
    async fn unreadable_credentials_never_register_a_new_user() {
        let (api, count) = service().await;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let res = with_storage(
            &store,
            &api,
            None,
            || anyhow::bail!("locked"),
            |_| panic!("must not write"),
        )
        .await
        .unwrap();
        assert_eq!(res, Err(BetaRefusal::Storage));
        assert_eq!(count.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn retrying_a_failed_write_does_not_sign_up_twice() {
        let (api, count) = service().await;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut changes = store.subscribe();
        let first = with_storage(&store, &api, None, || Ok(None), |_| anyhow::bail!("locked"))
            .await
            .unwrap();
        assert_eq!(first, Err(BetaRefusal::Storage));
        assert!(changes.try_recv().is_err());
        let retried = with_storage(
            &store,
            &api,
            None,
            || Ok(None),
            |token| {
                assert_eq!(token, "fixture.signed");
                Ok(())
            },
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(retried.1, CodeStatus::Active);
        assert_eq!(count.load(Ordering::SeqCst), 1);
        assert!(matches!(
            changes.try_recv(),
            Ok(crate::types::ServerMsg::SettingsChanged)
        ));
        assert!(store.beta_session.lock().await.pending.is_none());
    }
}
