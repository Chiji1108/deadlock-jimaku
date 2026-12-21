//! 録音・実際の資格情報ストア・本番サーバーに触れずに、再起動と各段階での障害を再現する。

use std::sync::{Arc, Mutex};

use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::json;

use super::*;
use crate::types::ServerMsg;

#[derive(Default, Clone)]
struct Memory(Arc<Mutex<Slots>>);

#[derive(Default)]
struct Slots {
    session: Option<String>,
    recovery: Option<String>,
    unreadable: Option<Entry>,
    unwritable: Option<Entry>,
    lost_write: Option<Entry>,
    writes: usize,
    block: Option<BlockedWrite>,
}

struct BlockedWrite {
    slot: Entry,
    started: tokio::sync::oneshot::Sender<()>,
    finish: std::sync::mpsc::Receiver<()>,
}

impl Slots {
    fn entry(&mut self, which: Entry) -> &mut Option<String> {
        match which {
            Entry::Session => &mut self.session,
            Entry::Recovery => &mut self.recovery,
        }
    }
}

impl Vault for Memory {
    fn get(&self, entry: Entry) -> anyhow::Result<Option<String>> {
        let mut slots = self.0.lock().unwrap();
        anyhow::ensure!(slots.unreadable != Some(entry), "locked");
        Ok(slots.entry(entry).clone())
    }

    fn put(&self, entry: Entry, value: &str) -> anyhow::Result<()> {
        let mut slots = self.0.lock().unwrap();
        if slots
            .block
            .as_ref()
            .is_some_and(|block| block.slot == entry)
        {
            let blocked = slots.block.take().unwrap();
            blocked.started.send(()).unwrap();
            blocked
                .finish
                .recv_timeout(std::time::Duration::from_secs(5))?;
        }
        slots.writes += 1;
        anyhow::ensure!(slots.unwritable != Some(entry), "locked");
        if slots.lost_write != Some(entry) {
            *slots.entry(entry) = Some(value.to_owned());
        }
        Ok(())
    }
}

#[derive(Default)]
struct Worker {
    device: Option<String>,
    accounts: usize,
    enrollments: usize,
    renewals: usize,
    old_codes: usize,
    active: Option<String>,
    lost_ack: bool,
    refusal: Option<(StatusCode, &'static str)>,
    status: Option<(StatusCode, &'static str)>,
}

fn bearer(headers: &HeaderMap) -> &str {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .unwrap()
        .strip_prefix("Bearer ")
        .unwrap()
}

const LEGACY: &str = "K7M2-9QXT-4HNB";

fn sign_in(worker: &mut Worker, path: &str, secret: &str) -> Response {
    if let Some((code, reason)) = worker.refusal {
        return (code, Json(json!({"error":reason}))).into_response();
    }
    match path {
        "register-device" => {
            worker.enrollments += 1;
            assert_eq!(secret.len(), 43);
            if worker.device.is_none() {
                worker.device = Some(secret.to_owned());
                worker.accounts += 1;
            }
            if worker.device.as_deref() != Some(secret) {
                return StatusCode::CONFLICT.into_response();
            }
            if std::mem::take(&mut worker.lost_ack) {
                return StatusCode::BAD_GATEWAY.into_response();
            }
        }
        "sign-in/device" => {
            worker.renewals += 1;
            if worker.device.as_deref() != Some(secret) {
                return StatusCode::UNAUTHORIZED.into_response();
            }
        }
        "sign-in/code" => {
            worker.old_codes += 1;
            if secret != LEGACY {
                return StatusCode::UNAUTHORIZED.into_response();
            }
        }
        _ => panic!("unexpected enrollment path"),
    }
    let token = format!(
        "session{}.signed",
        worker.old_codes + worker.renewals + worker.enrollments
    );
    worker.active = Some(token.clone());
    [("set-auth-token", token)].into_response()
}

struct App {
    _dir: tempfile::TempDir,
    store: Arc<Store>,
    api: String,
    memory: Memory,
    worker: Arc<Mutex<Worker>>,
}

impl App {
    async fn new() -> Self {
        let worker = Arc::new(Mutex::new(Worker::default()));
        let check = worker.clone();
        let issue = worker.clone();
        let sign_in_handler =
            move |headers: HeaderMap, axum::extract::Path(path): axum::extract::Path<String>| async move {
                sign_in(&mut issue.lock().unwrap(), &path, bearer(&headers))
            };
        let status = move |headers: HeaderMap| async move {
            let state = check.lock().unwrap();
            if let Some((code, reason)) = state.status {
                return (code, Json(json!({"error": reason})));
            }
            if state.active.as_deref() == Some(bearer(&headers)) {
                (StatusCode::OK, Json(json!({"remaining": 0.23})))
            } else {
                (StatusCode::UNAUTHORIZED, Json(json!({"error": "unknown"})))
            }
        };
        let router = Router::new()
            .route("/auth/{*path}", post(sign_in_handler))
            .route("/v2/status", get(status));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = format!("http://{}/v1", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, router).await });
        let dir = tempfile::tempdir().unwrap();
        let store = Store::open(dir.path().to_owned());
        Self {
            _dir: dir,
            store,
            api,
            worker,
            memory: Memory::default(),
        }
    }

    fn restart(&mut self) {
        self.store = Store::open(self._dir.path().to_owned());
    }

    async fn call(&self, intent: Intent<'_>) -> SessionResult {
        authenticate(&self.store, &self.api, intent, self.memory.clone()).await
    }

    async fn resume(&self) -> SessionResult {
        let current = self.memory.0.lock().unwrap().session.clone();
        self.call(Intent::Resume(current.as_deref())).await
    }
}

#[tokio::test]
async fn only_explicit_consent_can_create_a_new_identity() {
    let app = App::new().await;
    assert_eq!(app.resume().await, Err(BetaRefusal::Recovery));
    assert_eq!(app.memory.0.lock().unwrap().writes, 0);
    assert_eq!(app.worker.lock().unwrap().enrollments, 0);
    let mut changes = app.store.subscribe();
    let (a, b) = tokio::join!(app.call(Intent::Enable), app.call(Intent::Enable));
    assert!(a.is_ok() && a == b);
    assert!(matches!(changes.try_recv(), Ok(ServerMsg::SettingsChanged)));
    assert!(changes.try_recv().is_err());
    assert_eq!(app.worker.lock().unwrap().enrollments, 1);
    assert_eq!(app.worker.lock().unwrap().accounts, 1);
}

#[tokio::test]
async fn cancelling_a_panel_request_does_not_release_an_in_progress_keyring_write() {
    for slot in [Entry::Recovery, Entry::Session] {
        let app = App::new().await;
        let (started, waiting) = tokio::sync::oneshot::channel();
        let (finish, done) = std::sync::mpsc::channel();
        app.memory.0.lock().unwrap().block = Some(BlockedWrite {
            slot,
            started,
            finish: done,
        });
        let store = app.store.clone();
        let api = app.api.clone();
        let memory = app.memory.clone();
        let request =
            tokio::spawn(async move { authenticate(&store, &api, Intent::Enable, memory).await });
        waiting.await.unwrap();
        request.abort();
        assert!(request.await.unwrap_err().is_cancelled());
        let locked = app.store.beta_session.try_lock().is_err();
        finish.send(()).unwrap();
        assert!(locked);
        assert!(app.call(Intent::Enable).await.is_ok());
        assert_eq!(app.worker.lock().unwrap().accounts, 1);
        assert_eq!(app.worker.lock().unwrap().enrollments, 1);
    }
}

#[tokio::test]
async fn a_legacy_code_is_safe_before_and_after_migration_even_after_restart() {
    let mut app = App::new().await;
    app.memory.put(Entry::Session, LEGACY).unwrap();
    let first = app.resume().await.unwrap();
    assert_eq!(first.1, CodeStatus::Active);
    assert!(relay::is_session(&first.0));
    let saved = app.memory.get(Entry::Recovery).unwrap().unwrap();
    let proof = Recovery::read(&saved).unwrap();
    assert!(proof.matches(LEGACY) && proof.matches(&first.0));
    assert!(!saved.contains(&first.0));
    app.restart();
    assert!(app.resume().await.unwrap() == first);
    app.worker.lock().unwrap().active = None;
    let next = app.resume().await.unwrap();
    assert!(next.0 != first.0);
    app.memory.0.lock().unwrap().session = None;
    app.restart();
    assert_eq!(app.resume().await.unwrap().1, CodeStatus::Active);
    let state = app.worker.lock().unwrap();
    assert_eq!(
        (state.old_codes, state.enrollments, state.accounts),
        (3, 0, 0)
    );
}

#[tokio::test]
async fn expired_or_lost_session_resumes_the_existing_device() {
    let mut app = App::new().await;
    let session = app.call(Intent::Enable).await.unwrap();
    app.restart();
    app.worker.lock().unwrap().active = None;
    let (a, b) = tokio::join!(
        app.call(Intent::Resume(Some(&session.0))),
        app.call(Intent::Resume(Some(&session.0)))
    );
    assert!(a.is_ok() && a == b && a.unwrap().0 != session.0);
    app.memory.0.lock().unwrap().session = None;
    app.restart();
    assert!(app.resume().await.is_ok());
    let state = app.worker.lock().unwrap();
    assert_eq!(
        (state.accounts, state.enrollments, state.renewals),
        (1, 1, 2)
    );
}

#[tokio::test]
async fn a_lost_registration_response_reuses_the_original_key_across_restarts() {
    let mut app = App::new().await;
    app.worker.lock().unwrap().lost_ack = true;
    assert!(matches!(
        app.call(Intent::Enable).await,
        Err(BetaRefusal::Unreachable { .. })
    ));
    let saved = app.memory.get(Entry::Recovery).unwrap().unwrap();
    assert!(!Recovery::read(&saved).unwrap().confirmed());
    app.restart();
    assert!(app.call(Intent::Enable).await.is_ok());
    let state = app.worker.lock().unwrap();
    assert_eq!((state.enrollments, state.accounts), (2, 1));
}

#[tokio::test]
async fn an_unconfirmed_device_does_not_register_silently() {
    let mut app = App::new().await;
    app.worker.lock().unwrap().refusal = Some((StatusCode::TOO_MANY_REQUESTS, "full"));
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Full));
    app.worker.lock().unwrap().refusal = None;
    app.restart();
    assert_eq!(app.resume().await, Err(BetaRefusal::Recovery));
    assert_eq!(app.worker.lock().unwrap().enrollments, 0);
    assert!(app.call(Intent::Enable).await.is_ok());
}

#[tokio::test]
async fn unreadable_or_unverified_storage_prevents_registration() {
    let app = App::new().await;
    for slot in [Entry::Session, Entry::Recovery] {
        app.memory.0.lock().unwrap().unreadable = Some(slot);
        assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Storage));
    }
    app.memory.0.lock().unwrap().unreadable = None;
    app.memory.0.lock().unwrap().unwritable = Some(Entry::Recovery);
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Storage));
    app.memory.0.lock().unwrap().unwritable = None;
    app.memory.0.lock().unwrap().lost_write = Some(Entry::Recovery);
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Storage));
    app.memory.0.lock().unwrap().recovery = Some("malformed".into());
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Storage));
    assert_eq!(app.worker.lock().unwrap().enrollments, 0);
}

#[tokio::test]
async fn a_failed_session_write_is_retried_without_another_enrollment() {
    let mut app = App::new().await;
    let mut changes = app.store.subscribe();
    app.memory.0.lock().unwrap().unwritable = Some(Entry::Session);
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Storage));
    assert!(changes.try_recv().is_err());
    assert!(app.store.beta_session.lock().await.pending.is_some());
    app.memory.0.lock().unwrap().unwritable = None;
    assert!(app.call(Intent::Enable).await.is_ok());
    assert!(app.store.beta_session.lock().await.pending.is_none());
    assert_eq!(app.worker.lock().unwrap().enrollments, 1);
    assert_eq!(app.worker.lock().unwrap().renewals, 0);
    // 期限切れ後の置換に失敗し、アプリごと終了しても前のトークンが残った状態から復帰する。
    app.worker.lock().unwrap().active = None;
    app.memory.0.lock().unwrap().lost_write = Some(Entry::Session);
    assert_eq!(app.resume().await, Err(BetaRefusal::Storage));
    app.restart();
    app.memory.0.lock().unwrap().lost_write = None;
    assert!(app.resume().await.is_ok());
    assert_eq!(app.worker.lock().unwrap().accounts, 1);
}

#[tokio::test]
async fn a_legacy_code_is_never_overwritten_without_a_usable_backup() {
    let mut app = App::new().await;
    app.memory.put(Entry::Session, LEGACY).unwrap();
    for slot in [Entry::Recovery, Entry::Session] {
        app.memory.0.lock().unwrap().lost_write = Some(slot);
        assert_eq!(app.resume().await, Err(BetaRefusal::Storage));
        assert!(app.memory.get(Entry::Session).unwrap().as_deref() == Some(LEGACY));
        app.restart();
    }
    app.memory.0.lock().unwrap().lost_write = None;
    assert!(app.resume().await.is_ok());
    assert_eq!(app.worker.lock().unwrap().accounts, 0);
}

#[tokio::test]
async fn unknown_codes_and_unrecoverable_sessions_are_not_replaced() {
    let app = App::new().await;
    for old in ["UNKNOWN-CODE", "expired.signed"] {
        app.memory.put(Entry::Session, old).unwrap();
        assert_eq!(app.resume().await, Err(BetaRefusal::Recovery));
        assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Recovery));
        assert!(app.memory.get(Entry::Session).unwrap().as_deref() == Some(old));
    }
    assert_eq!(app.worker.lock().unwrap().enrollments, 0);
}

#[tokio::test]
async fn credentials_from_different_servers_or_accounts_are_not_interchangeable() {
    let mut app = App::new().await;
    app.call(Intent::Enable).await.unwrap();
    let other_api = "http://127.0.0.1:1/v1";
    let previous = std::mem::replace(&mut app.api, other_api.into());
    assert_eq!(app.resume().await, Err(BetaRefusal::Recovery));
    app.api = previous;
    app.memory.put(Entry::Session, "other.signed").unwrap();
    assert_eq!(app.resume().await, Err(BetaRefusal::Recovery));
    app.memory.0.lock().unwrap().session = None;
    app.api = other_api.into();
    assert_eq!(app.call(Intent::Enable).await, Err(BetaRefusal::Recovery));
    assert_eq!(app.worker.lock().unwrap().accounts, 1);
}

#[tokio::test]
async fn an_expired_live_session_resumes_once_without_registration_or_retry_loops() {
    for legacy in [false, true] {
        let app = App::new().await;
        if legacy {
            app.memory.put(Entry::Session, LEGACY).unwrap();
        }
        let first = app.call(Intent::Enable).await.unwrap().0;
        let mut changed = app.store.watch_settings();
        app.worker.lock().unwrap().active = None;
        interrupted(&app.store, &app.api, app.memory.clone())
            .await
            .unwrap();
        assert!(changed.has_changed().unwrap());
        changed.borrow_and_update();
        let second = app.memory.get(Entry::Session).unwrap().unwrap();
        assert!(first != second);
        app.worker.lock().unwrap().active = None;
        assert_eq!(
            interrupted(&app.store, &app.api, app.memory.clone()).await,
            Err(BetaRefusal::Busy)
        );
        assert!(!changed.has_changed().unwrap());
        let state = app.worker.lock().unwrap();
        assert_eq!(state.accounts, usize::from(!legacy));
        assert_eq!(state.enrollments, state.accounts);
        assert_eq!(state.renewals + state.old_codes, if legacy { 2 } else { 1 });
    }
}

#[tokio::test]
async fn a_job_rejecting_a_valid_session_does_not_trigger_a_restart_loop() {
    let app = App::new().await;
    app.call(Intent::Enable).await.unwrap();
    let changed = app.store.watch_settings();
    assert_eq!(
        interrupted(&app.store, &app.api, app.memory.clone()).await,
        Err(BetaRefusal::Recovery)
    );
    assert!(!changed.has_changed().unwrap());
    assert_eq!(app.worker.lock().unwrap().renewals, 0);
}

#[tokio::test]
async fn limit_revocation_and_outages_never_request_another_identity() {
    let app = App::new().await;
    app.call(Intent::Enable).await.unwrap();
    let writes = app.memory.0.lock().unwrap().writes;
    for (reason, status) in [
        ("limit", CodeStatus::Limit),
        ("revoked", CodeStatus::Revoked),
        ("outdated", CodeStatus::Outdated),
    ] {
        app.worker.lock().unwrap().status = Some((StatusCode::FORBIDDEN, reason));
        assert_eq!(app.resume().await.unwrap().1, status);
    }
    app.worker.lock().unwrap().status = Some((StatusCode::BAD_GATEWAY, "temporary"));
    assert!(matches!(
        app.resume().await.unwrap().1,
        CodeStatus::Unreachable { .. }
    ));
    app.worker.lock().unwrap().status = None;
    app.worker.lock().unwrap().active = None;
    for (code, reason, expected) in [
        (StatusCode::FORBIDDEN, "revoked", BetaRefusal::Revoked),
        (StatusCode::UNAUTHORIZED, "unknown", BetaRefusal::Recovery),
        (StatusCode::TOO_MANY_REQUESTS, "busy", BetaRefusal::Busy),
    ] {
        app.worker.lock().unwrap().refusal = Some((code, reason));
        assert_eq!(app.resume().await, Err(expected));
    }
    assert_eq!(app.memory.0.lock().unwrap().writes, writes);
    assert_eq!(app.worker.lock().unwrap().enrollments, 1);
}

/// 本物の Worker と Rust を通す。相手はこのテスト用のローカル D1 に限り、OS の資格情報は使わない。
#[tokio::test]
#[ignore = "mise run account-smoke"]
async fn beta_local_worker_client() {
    let port: u16 = std::env::var("JIMAKU_TEST_WORKER_PORT")
        .unwrap()
        .parse()
        .unwrap();
    let host = format!("http://127.0.0.1:{port}");
    let api = format!("{host}/v1");
    for legacy in [true, false] {
        let dir = tempfile::tempdir().unwrap();
        let memory = Memory::default();
        if legacy {
            memory.put(Entry::Session, LEGACY).unwrap();
            let json = json!({
                "format":4, "micLanguage":"en", "translateTo":["ja"], "engines":crate::settings::Engines::BETA,
                "people":[{"id":"test","names":{"en":"Sunny"}}],
                "words":[{"id":"abc","names":{"en":"Push","ja":"プッシュ"}}]
            });
            std::fs::write(dir.path().join("settings.json"), json.to_string()).unwrap();
            let old = rusqlite::Connection::open(dir.path().join("stats.db")).unwrap();
            old.execute_batch(include_str!("../../db/test-0.14.sql"))
                .unwrap();
            old.execute("INSERT INTO sessions VALUES (1,100,150,1,4,1)", [])
                .unwrap();
        }
        let app = Store::open(dir.path().to_owned());
        let intent = if legacy {
            Intent::Resume(Some(LEGACY))
        } else {
            Intent::Enable
        };
        let (first, status) = authenticate(&app, &api, intent, memory.clone())
            .await
            .unwrap();
        assert_eq!(status, CodeStatus::Active);
        if legacy {
            assert_eq!(app.saved().people.len(), 1);
            assert_eq!(app.saved().words.len(), 1);
            assert_eq!(app.tally().view().sessions.len(), 1);
        } else {
            app.update_settings(crate::settings::SettingsPatch {
                engines: Some(crate::settings::Engines::BETA),
                ..Default::default()
            })
            .unwrap();
        }
        drop(app);
        crate::http()
            .post(format!("{host}/fixture/expire"))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
        let app = Store::open(dir.path().to_owned());
        let (renewed, status) =
            authenticate(&app, &api, Intent::Resume(Some(&first)), memory.clone())
                .await
                .unwrap();
        assert_eq!(status, CodeStatus::Active);
        assert!(renewed != first);
        memory.0.lock().unwrap().session = None;
        let (again, status) = authenticate(&app, &api, Intent::Resume(None), memory.clone())
            .await
            .unwrap();
        assert_eq!(status, CodeStatus::Active);
        assert!(again != renewed);
        crate::http()
            .post(format!("{host}/fixture/expire"))
            .send()
            .await
            .unwrap()
            .error_for_status()
            .unwrap();
        interrupted(&app, &api, memory.clone()).await.unwrap();
        let live = memory.get(Entry::Session).unwrap().unwrap();
        assert!(live != again);
        assert_eq!(relay::code_status(&api, &live).await, CodeStatus::Active);
        drop(app);
        let saved = Recovery::read(&memory.get(Entry::Recovery).unwrap().unwrap()).unwrap();
        let proof = match saved.proof {
            Proof::Legacy(s) | Proof::Device(s) => s,
            _ => panic!("registration unfinished"),
        };
        // 資格情報を DB、控え、退避した旧ファイルや付属ファイルに書かない。
        for file in std::fs::read_dir(dir.path())
            .unwrap()
            .flatten()
            .filter(|e| e.path().is_file())
        {
            let data = std::fs::read(file.path()).unwrap();
            for value in [&first, &renewed, &again, &live, &proof] {
                assert!(
                    !data
                        .windows(value.len())
                        .any(|part| part == value.as_bytes())
                );
            }
        }
    }
}
