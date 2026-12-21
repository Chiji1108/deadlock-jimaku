//! 無料ベータの登録と復帰（DESIGN.md 17.5）。鍵の保存とサインインはアプリ内で 1 件ずつ行う。
//! 初めての登録を許すのは操作パネルでの同意だけ。字幕開始や期限切れは同じ利用者への復帰だけを試す。

use crate::{
    access::Server,
    relay::{self, BetaRefusal, CodeStatus, SignIn},
    secrets::beta::{self, Entry, Keyring, Proof, Recovery, Vault},
    store::Store,
};

#[derive(Default)]
pub(crate) struct BetaSession {
    // 応答のあと、OS への保存だけ失敗した場合は同じセッションを保存し直す。
    pending: Option<Pending>,
    /// 配信中、同じ接続先・同じセッションで設定だけを変えたときは状態を再度問い合わせない。
    active: Option<Server>,
    last_interruption: Option<std::time::Instant>,
}

impl BetaSession {
    pub(super) fn checked(&self, server: &Server) -> bool {
        self.active.as_ref() == Some(server)
    }

    fn remember(&mut self, api: &str, token: &str, status: &CodeStatus) {
        self.active = (*status == CodeStatus::Active).then(|| Server::new(api, token.to_owned()));
    }
}

struct Pending {
    replaces: Option<String>,
    bound: Recovery,
    token: String,
}

#[derive(Clone, Copy)]
enum Intent<'a> {
    Enable,
    Resume(Option<&'a str>),
}

type SessionResult = Result<(String, CodeStatus), BetaRefusal>;

pub(crate) async fn enable(store: &Store, api: &str) -> Result<CodeStatus, BetaRefusal> {
    authenticate(store, api, Intent::Enable, Keyring)
        .await
        .map(|(_, status)| status)
}

pub(super) async fn resume(store: &Store, api: &str, sent: Option<&str>) -> SessionResult {
    authenticate(store, api, Intent::Resume(sent), Keyring).await
}

/// 配信中の 401 は失効したセッションかもしれない。同じ人の別のセッションを得られたときだけ
/// 字幕処理を作り直す。短時間に繰り返す場合や状態確認と食い違う場合は再起動を繰り返さない。
pub(super) async fn interrupted(
    store: &Store,
    api: &str,
    storage: impl Vault,
) -> Result<(), BetaRefusal> {
    let rejected = {
        let mut state = store.beta_session.lock().await;
        let Some(active) = &state.active else {
            return Err(BetaRefusal::Recovery);
        };
        let previous = active.code().to_owned();
        if *active != Server::new(api, previous.clone()) {
            return Err(BetaRefusal::Recovery);
        }
        if state
            .last_interruption
            .is_some_and(|last| last.elapsed() < std::time::Duration::from_secs(60))
        {
            return Err(BetaRefusal::Busy);
        }
        state.last_interruption = Some(std::time::Instant::now());
        previous
    };
    let (token, status) =
        authenticate(store, api, Intent::Resume(Some(&rejected)), storage).await?;
    if token == rejected {
        return Err(match status {
            CodeStatus::Revoked => BetaRefusal::Revoked,
            _ => BetaRefusal::Recovery,
        });
    }
    // 同時に操作パネルから復帰済みの場合も、古いセッションを使っていた処理を張り直す。
    store.restart();
    Ok(())
}

/// OS のエラーには資格情報の内容が含まれ得る。ログにも操作パネルにも中身を返さない。
async fn vault<T: Send + 'static>(
    f: impl FnOnce() -> anyhow::Result<T> + Send + 'static,
) -> Result<T, BetaRefusal> {
    tokio::task::spawn_blocking(f)
        .await
        .map_err(|_| BetaRefusal::Storage)?
        .map_err(|_| BetaRefusal::Storage)
}

fn put_verified(storage: &impl Vault, slot: Entry, value: &str) -> anyhow::Result<()> {
    storage.put(slot, value)?;
    anyhow::ensure!(
        storage.get(slot)?.as_deref() == Some(value),
        "credential was not saved"
    );
    Ok(())
}

async fn authenticate(
    store: &Store,
    api: &str,
    intent: Intent<'_>,
    storage: impl Vault,
) -> SessionResult {
    // spawn_blocking の書き込みは操作のキャンセル後も続く。書き込む側にロックを渡し、
    // 書き終える前に別の登録や再認証が古い値を読まないようにする。
    let mut state = store.beta_session.clone().lock_owned().await;
    state.active = None;
    let root = Server::root(api);
    // 操作パネルが先にサインインしていれば新しいセッションを優先する。
    // 認証情報を送る前に、登録したサーバーと現在の利用者に対応しているか確かめる。
    let reader = storage.clone();
    let (held, saved) = vault(move || {
        let session = reader.get(Entry::Session)?;
        let record = reader
            .get(Entry::Recovery)?
            .map(|value| Recovery::read(&value))
            .transpose()?;
        Ok((session, record))
    })
    .await?;
    let current = held.as_deref().or(match intent {
        Intent::Resume(sent) => sent,
        Intent::Enable => None,
    });
    if let Some(record) = &saved
        && (record.root != root || current.is_some_and(|value| !record.matches(value)))
    {
        return Err(BetaRefusal::Recovery);
    }
    if let Some(token) = current.filter(|t| relay::is_session(t)) {
        let status = relay::code_status(api, token).await;
        if status != CodeStatus::Unknown {
            // 保存直後の読み戻しだけ失敗していた場合も、次の確認で状態を更新する。
            if state
                .pending
                .as_ref()
                .is_some_and(|pending| pending.token == token)
            {
                state.pending = None;
                store.restart();
                store.refresh_panel();
            }
            state.remember(api, token, &status);
            return Ok((token.to_owned(), status));
        }
    }
    let recovery = match saved {
        Some(record) => record,
        None => match current {
            Some(code) if !relay::is_session(code) => {
                Recovery::new(root, Proof::Legacy(code.to_owned()))
            }
            None if matches!(intent, Intent::Enable) => {
                let key = beta::device_key().map_err(|_| BetaRefusal::Storage)?;
                let record = Recovery::new(root, Proof::Registering(key));
                // 先に鍵を保存し読み直す。応答を受け取る前にアプリが終了しても再利用できる。
                let writer = storage.clone();
                let (guard, saved) = vault(move || {
                    put_verified(&writer, Entry::Recovery, &serde_json::to_string(&record)?)?;
                    Ok((state, record))
                })
                .await?;
                state = guard;
                saved
            }
            _ => return Err(BetaRefusal::Recovery),
        },
    };

    let pending = state
        .pending
        .take()
        .filter(|p| p.replaces == held && p.bound == recovery);
    let token = match pending {
        Some(pending) => pending.token,
        None => {
            let proof = match &recovery.proof {
                Proof::Legacy(code) => SignIn::Legacy(code),
                Proof::Registering(key) if matches!(intent, Intent::Enable) && held.is_none() => {
                    SignIn::Register(key)
                }
                Proof::Device(key) | Proof::Registering(key) => SignIn::Device(key),
            };
            relay::sign_in(api, proof).await?
        }
    };
    let status = relay::code_status(api, &token).await;
    match status {
        CodeStatus::Revoked => return Err(BetaRefusal::Revoked),
        CodeStatus::Unreachable { detail } => return Err(BetaRefusal::Unreachable { detail }),
        CodeStatus::Unknown | CodeStatus::None => return Err(BetaRefusal::Recovery),
        CodeStatus::Active | CodeStatus::Limit | CodeStatus::Outdated => {}
    }

    // 元のコードを上書きする前に、同じ人として復帰できることを保証する。
    let mut bound = recovery;
    bound.bind(&token, held.as_deref());
    state.pending = Some(Pending {
        replaces: held,
        bound: bound.clone(),
        token: token.clone(),
    });
    let new = token.clone();
    let mut state = vault(move || {
        put_verified(&storage, Entry::Recovery, &serde_json::to_string(&bound)?)?;
        put_verified(&storage, Entry::Session, &new)?;
        state.pending = None;
        Ok(state)
    })
    .await?;
    state.remember(api, &token, &status);
    store.restart();
    store.refresh_panel();
    Ok((token, status))
}

#[cfg(test)]
mod tests;
