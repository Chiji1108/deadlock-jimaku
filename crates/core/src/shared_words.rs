//! 用語の共有（DESIGN.md 8.7）。「用語を送って協力する」を選んだ人の、自分で足した用語と、切った標準の用語を、
//! 開発者のサーバーに送る。標準の用語の一覧（`vocabulary.rs`）を手で直すときの材料になる。
//!
//! 送るのは用語だけ。誰のものかは送らない: この PC の分を見分ける番号は、ここで作るでたらめな値で、ベータのコードとも
//! 結びつかない。番号は、同じ人の分を入れ替える・消すためだけに使う。選んでいない人のアプリは、サーバーに何も頼まない。
//! やめたら、サーバーの分を消してから、番号も捨てる

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use serde::Serialize;

use crate::relay;
use crate::settings::Settings;
use crate::store::Store;
use crate::types::LangCode;

/// 番号を置くファイル（データの場所の中）。あれば、サーバーにこの PC の分があるかもしれない
const FILE: &str = "shared-words";
/// 用語を変えてから送るまでに待つ長さ。続けて足している間は送らない
const SETTLE: Duration = Duration::from_secs(5);
/// 送れなかったとき（つながらない、混んでいる）に、送り直すまでの長さ
const RETRY: Duration = Duration::from_secs(600);

/// サーバーに送るもの
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Shared {
    install: String,
    words: Vec<Names>,
    off: Vec<String>,
}

/// 自分で足した用語の、言語ごとの書き方（アプリの中の id は送らない）
#[derive(Clone, Debug, PartialEq, Serialize)]
struct Names {
    names: BTreeMap<LangCode, String>,
}

/// 設定が変わるたびに、サーバーの分を合わせる。アプリが動いている間、ずっと回る
pub async fn run(store: Arc<Store>) {
    let file = store.data_dir().join(FILE);
    let mut settings = store.watch_settings();
    let mut sent = None;
    loop {
        let now = settings.borrow_and_update().clone();
        let synced = sync(&now, &file, &mut sent).await;
        if let Err(e) = &synced {
            tracing::warn!("sharing terms failed: {e:#}");
        }
        let retry = async {
            match synced {
                Ok(()) => std::future::pending().await,
                Err(_) => tokio::time::sleep(RETRY).await,
            }
        };
        tokio::select! {
            changed = settings.changed() => if changed.is_err() { return },
            () = retry => continue,
        }
        loop {
            tokio::select! {
                changed = settings.changed() => if changed.is_err() { return },
                () = tokio::time::sleep(SETTLE) => break,
            }
        }
    }
}

/// サーバーの分を、今の設定に合わせる。`sent` は、この起動で最後に送ったもの（同じなら送らない）
async fn sync(settings: &Settings, file: &Path, sent: &mut Option<Shared>) -> anyhow::Result<()> {
    let saved = tokio::fs::read_to_string(file).await.ok();
    let install = saved.map(|id| id.trim().to_owned()).filter(|id| valid(id));
    if !settings.share_words {
        // 送ったことがなければ、サーバーには何も頼まない
        let Some(install) = install else {
            return Ok(());
        };
        let nothing = Shared {
            install,
            words: Vec::new(),
            off: Vec::new(),
        };
        relay::share_words(&settings.api_base, &nothing).await?;
        tokio::fs::remove_file(file).await?;
        *sent = None;
        return Ok(());
    }
    let install = match install {
        Some(install) => install,
        None => {
            // 送る前に置く（送ったあとに置けないと、サーバーの分を消せなくなる）
            let install = new_install()?;
            tokio::fs::write(file, &install).await?;
            install
        }
    };
    let shared = Shared {
        install,
        words: (settings.words.iter())
            .map(|word| Names {
                names: word.names.clone(),
            })
            .collect(),
        off: settings.words_off.clone(),
    };
    if sent.as_ref() != Some(&shared) {
        relay::share_words(&settings.api_base, &shared).await?;
        *sent = Some(shared);
    }
    Ok(())
}

/// サーバーが受ける番号の形（16 バイトを 16 進で）
fn valid(install: &str) -> bool {
    install.len() == 32
        && install
            .bytes()
            .all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

fn new_install() -> anyhow::Result<String> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| anyhow::anyhow!("no random numbers: {e}"))?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use axum::http::StatusCode;
    use serde_json::{Value, json};

    use super::*;
    use crate::vocabulary::Word;

    /// 偽のサーバー。届いたものを覚える。`down` の間は断る
    struct Server {
        api: String,
        received: Arc<Mutex<Vec<Value>>>,
        down: Arc<Mutex<bool>>,
    }

    async fn server() -> Server {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}/v1", listener.local_addr().unwrap());
        let received = Arc::new(Mutex::new(Vec::new()));
        let down = Arc::new(Mutex::new(false));
        let (log, refuses) = (received.clone(), down.clone());
        let put = move |axum::Json(body): axum::Json<Value>| async move {
            if *refuses.lock().unwrap() {
                return StatusCode::TOO_MANY_REQUESTS;
            }
            log.lock().unwrap().push(body);
            StatusCode::NO_CONTENT
        };
        let router = axum::Router::new().route("/v2/words", axum::routing::put(put));
        tokio::spawn(async move { axum::serve(listener, router).await });
        Server {
            api,
            received,
            down,
        }
    }

    fn settings(api: &str, share: bool) -> Settings {
        Settings {
            api_base: api.to_owned(),
            share_words: share,
            words: vec![Word {
                id: "w1".into(),
                names: BTreeMap::from([("ja".into(), "ガンク".into())]),
            }],
            words_off: vec!["term:farm".into()],
            ..Settings::default()
        }
    }

    #[tokio::test]
    async fn nothing_is_sent_until_sharing_is_chosen() {
        let server = server().await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        let mut sent = None;
        sync(&settings(&server.api, false), &file, &mut sent)
            .await
            .unwrap();
        assert!(server.received.lock().unwrap().is_empty());
        assert!(!file.exists());
    }

    #[tokio::test]
    async fn terms_are_sent_once_and_removed_when_sharing_stops() {
        let server = server().await;
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(FILE);
        let mut sent = None;
        let sharing = settings(&server.api, true);
        sync(&sharing, &file, &mut sent).await.unwrap();
        // 同じ中身は、送り直さない
        sync(&sharing, &file, &mut sent).await.unwrap();
        let install = std::fs::read_to_string(&file).unwrap();
        assert!(valid(&install));
        // アプリの中の id は送らない
        let shared = json!({ "install": install, "words": [{ "names": { "ja": "ガンク" } }], "off": ["term:farm"] });
        assert_eq!(*server.received.lock().unwrap(), vec![shared.clone()]);

        // やめるときに送れなければ、番号を残して、あとで消しに行く
        let stopped = settings(&server.api, false);
        *server.down.lock().unwrap() = true;
        assert!(sync(&stopped, &file, &mut sent).await.is_err());
        assert!(file.exists());
        *server.down.lock().unwrap() = false;
        sync(&stopped, &file, &mut sent).await.unwrap();
        let emptied = json!({ "install": install, "words": [], "off": [] });
        assert_eq!(*server.received.lock().unwrap(), vec![shared, emptied]);
        assert!(!file.exists());
    }
}
