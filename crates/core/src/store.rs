//! 状態ストア + broadcast（DESIGN.md 10 章）。状態はサーバーが持ち、変更は最新の状態をそのまま流す。

use std::collections::{BTreeMap, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::sync::{Notify, broadcast, watch};

use crate::assets::Loaded;
use crate::chrome::{self, Browser};
use crate::db::{self, Document, snapshot::Backups};
use crate::fonts::Library;
use crate::settings::storage::{self, Local};
use crate::settings::{self, Engines, FinalSource, Settings, SettingsPatch, SubtitleDisplay};
use crate::stats::Tally;
use crate::types::StorageNotice;
use crate::types::{
    ChromeCommand, ChromeMic, Decided, Downloading, Heard, ItemCardsView, LiveState, LiveStatus,
    Overlay, Purchase, PurchaseCardsView, RankState, ScreenStatus, Segment, ServerMsg, Stage,
    TranscriptionError, Translated,
};
use crate::usage::Meter;

/// snapshot で送る直近の Segment の数
const KEEP_SEGMENTS: usize = 50;

/// Chrome のページから字幕の処理へ（確定の文を落とさない）。字幕を止めていれば誰も受け取らない
#[derive(Clone, Debug, PartialEq)]
pub enum ChromeEvent {
    Heard(Heard),
    Translated(Translated),
    Decided(Decided),
    /// ページが閉じられた
    Closed,
}

/// 聞いているページ（DESIGN.md 9.6）
#[derive(Default)]
pub struct ChromeTab {
    /// つなぐたびに増える。今より古いページは閉じる
    pub id: u64,
    status: Option<LiveStatus>,
    /// ウィンドウを開けない、閉じられた理由。ページがつながっている間は出さない
    window: Option<LiveStatus>,
    /// ページが開いているマイク
    mic: Option<ChromeMic>,
}

impl ChromeTab {
    fn view(&self) -> Option<LiveStatus> {
        self.status.clone().or_else(|| self.window.clone())
    }
}

/// 設定の読み書きを直列にし、操作パネルごとにどの変更まで受け取ったかを区別する。
struct Persistence {
    /// 読み込みに失敗したら元のファイルを既定値で上書きしない。
    unsaved: Option<String>,
    /// この起動中だけ使う番号。設定ファイルやアカウントには保存しない。
    revision: u32,
    /// 最後のコミット後の設定。画面側の更新に失敗しても、差分の基準は DB とそろう。
    baseline: Option<Document>,
    /// マイクは停止済み。停止を DB に保存し直すまでは自動で始めない。
    pending_stop: bool,
    writer: Option<rusqlite::Connection>,
}

impl Persistence {
    fn save(&mut self, dir: &Path, settings: &Settings) -> anyhow::Result<bool> {
        if self.unsaved.is_some() {
            return Ok(false);
        }
        let doc = settings::document(settings)?;
        let writer = match self.writer.as_mut() {
            Some(conn) => conn,
            None => self.writer.insert(db::open(dir)?),
        };
        if let Some(previous) = &self.baseline {
            db::update(writer, previous, &doc)?;
        } else {
            db::write(writer, &doc)?;
        }
        self.baseline = Some(doc);
        Ok(true)
    }
}

pub struct Store {
    /// 変わったら `runtime` が処理を張り直す
    settings: watch::Sender<Settings>,
    /// 設定・辞書・キャッシュを置く場所
    data_dir: PathBuf,
    persistence: Mutex<Persistence>,
    notices: Vec<StorageNotice>,
    backups: Option<Arc<Backups>>,
    /// このアプリの操作パネルと字幕処理が同時にサインインしないようにする。
    pub(crate) beta_session: Arc<tokio::sync::Mutex<crate::runtime::BetaSession>>,
    /// 字幕を始められなかった理由（操作パネルに出す）
    transcription_error: Mutex<Option<TranscriptionError>>,
    /// ベータのコードで断られた理由と、そのあとの続け方（DESIGN.md 17.2）。保存はしない
    fallback: Mutex<Option<(TranscriptionError, Fallback)>>,
    /// 新しい版があれば、その版（デスクトップアプリが調べて知らせる。操作パネルに出す）
    update: Mutex<Option<String>>,
    /// 操作パネルの「更新する」が押された（デスクトップアプリが待つ）
    update_requested: Notify,
    /// PC の中の文字起こしを準備している
    preparing: AtomicBool,
    /// 準備の間に取っているファイルの進み具合
    downloading: Mutex<Option<Downloading>>,
    segments: Mutex<VecDeque<Segment>>,
    glossary: watch::Sender<Option<Loaded>>,
    pub(crate) term_library: crate::terms::review::LibraryCache,
    /// 新しい版の辞書を作り直すよう頼んだ回数。変わると `runtime` が辞書の処理を張り直す
    glossary_refreshes: AtomicU64,
    rank: Mutex<Option<RankState>>,
    tx: broadcast::Sender<ServerMsg>,
    /// マイクの入力レベル（dBFS）。1 秒に 10 回届くので、字幕などと同じ broadcast には流さない
    /// （購読していないオーバーレイを起こさず、取りこぼしの原因にもしない）
    level: watch::Sender<f32>,
    live_status: Mutex<Option<LiveStatus>>,
    chrome_events: broadcast::Sender<ChromeEvent>,
    chrome_commands: broadcast::Sender<ChromeCommand>,
    chrome_tab: watch::Sender<ChromeTab>,
    /// 字幕を出している間の Chrome。落とすと閉じる。利用者が閉じても、字幕を始め直すか開き直すまで持つ
    browser: Mutex<Option<Browser>>,
    /// ハイブリッドの発話を閉じた回数
    chrome_cuts: AtomicU32,
    /// OBS の中で開いているオーバーレイの数（種類ごと。つながっていない種類は入れない）。
    /// 買ったアイテムがつながっている間だけ、ゲームの画面を読む（DESIGN.md 18.1）
    obs: watch::Sender<BTreeMap<Overlay, u32>>,
    screen_status: Mutex<ScreenStatus>,
    /// 標準の用語の一覧（切ってあるものも含む）。辞書を作るたびに置き換える
    standard_words: Mutex<Arc<Vec<crate::vocabulary::StandardWord>>>,
    /// OBS のパスワードを保存し直した回数。画面を読む側が、変わったときだけ資格情報ストアを読み直す
    obs_password_changes: std::sync::atomic::AtomicU64,
    meter: Arc<Meter>,
    tally: Arc<Tally>,
    fonts: Arc<Library>,
}

/// OBS の中でつながっているオーバーレイ。切れたら（落としたら）数から外す
pub struct InObs {
    store: Arc<Store>,
    overlay: Overlay,
}

impl Drop for InObs {
    fn drop(&mut self) {
        let mut gone = false;
        self.store.obs.send_modify(|counts| {
            if let Some(count) = counts.get_mut(&self.overlay) {
                *count -= 1;
                gone = *count == 0;
            }
            if gone {
                counts.remove(&self.overlay);
            }
        });
        if gone {
            let _ = self.store.tx.send(self.store.obs_status());
        }
    }
}

impl Store {
    pub fn open(data_dir: PathBuf) -> Arc<Self> {
        let local = storage::open(&data_dir, crate::secrets::has_beta);
        let app = Self::init(data_dir, local);
        app.retry_stop();
        app
    }

    /// 既存のデータを移さず、指定した設定で起動するテスト・評価用。
    pub fn new(settings: std::io::Result<Settings>, data_dir: PathBuf) -> Arc<Self> {
        let local = settings.map_err(anyhow::Error::from).and_then(|settings| {
            Ok(Local {
                settings,
                baseline: None,
                pending_stop: false,
                conn: db::open(&data_dir)?,
                notices: vec![],
                backups: None,
            })
        });
        Self::init(data_dir, local)
    }

    fn init(data_dir: PathBuf, local: anyhow::Result<Local>) -> Arc<Self> {
        let mut unsaved = None;
        let Local {
            settings,
            baseline,
            pending_stop,
            conn,
            notices,
            backups,
        } = local.unwrap_or_else(|e| {
            tracing::error!("cannot open database: {e}; using defaults without saving");
            unsaved = Some(e.to_string());
            Local {
                settings: Settings::default(),
                baseline: None,
                pending_stop: false,
                conn: db::in_memory(),
                notices: vec![],
                backups: None,
            }
        });
        let meter = Arc::new(Meter::new(data_dir.join("usage.json")));
        let tally = Arc::new(Tally::from_connection(conn, backups.clone()));
        let fonts = Arc::new(Library::new(&data_dir));
        Arc::new(Self {
            settings: watch::Sender::new(settings),
            data_dir,
            persistence: Mutex::new(Persistence {
                unsaved,
                revision: 0,
                baseline,
                pending_stop,
                writer: None,
            }),
            backups,
            notices,
            beta_session: Default::default(),
            transcription_error: Mutex::new(None),
            fallback: Mutex::new(None),
            update: Mutex::new(None),
            update_requested: Notify::new(),
            preparing: AtomicBool::new(false),
            downloading: Mutex::new(None),
            segments: Mutex::new(VecDeque::new()),
            glossary: watch::Sender::new(None),
            term_library: Default::default(),
            glossary_refreshes: AtomicU64::new(0),
            rank: Mutex::new(None),
            tx: broadcast::channel(256).0,
            level: watch::Sender::new(f32::NEG_INFINITY),
            live_status: Mutex::new(None),
            chrome_events: broadcast::channel(256).0,
            chrome_commands: broadcast::channel(256).0,
            chrome_tab: watch::Sender::new(ChromeTab::default()),
            browser: Mutex::new(None),
            chrome_cuts: AtomicU32::new(0),
            obs: watch::Sender::new(BTreeMap::new()),
            screen_status: Mutex::new(ScreenStatus::Off),
            standard_words: Default::default(),
            obs_password_changes: Default::default(),
            meter,
            tally,
            fonts,
        })
    }

    /// 今の字幕の作り方。ベータのコードで断られて Chrome で続けている間は、工程だけ Chrome のモードにしたもの。
    /// 自分のキーで続けている間は、サーバーに頼む工程だけ、自分のキーで頼むものにしたもの
    pub fn settings(&self) -> Settings {
        self.settings_for_language(None)
    }

    /// 別言語の判定を試すときも、実行中のフォールバックと工程の制限を適用する。
    pub(crate) fn settings_for_language(&self, language: Option<&str>) -> Settings {
        let mut settings = self.saved();
        if let Some(language) = language {
            settings.mic_language = language.to_owned();
            settings.translate_to.retain(|code| code != language);
        }
        settings.engines = match self.continues_with() {
            Some(Fallback::Chrome) => Engines::CHROME,
            Some(Fallback::OwnKeys) => settings.engines.with_own_keys(),
            None => settings.engines,
        };
        settings.engines = settings.engines_for_language();
        settings
    }

    pub fn locale(&self) -> crate::locale::Locale {
        self.settings.borrow().ui_language.resolve()
    }

    /// 保存してある設定（利用者が選んだもの）
    pub fn saved(&self) -> Settings {
        self.settings.borrow().clone()
    }

    /// ベータのコードで断られた理由（断られていなければ None）
    pub fn fallback(&self) -> Option<TranscriptionError> {
        let fallback = self.fallback.lock().unwrap();
        fallback.as_ref().map(|(refused, _)| refused.clone())
    }

    /// ベータのコードで断られたあとの続け方
    pub fn continues_with(&self) -> Option<Fallback> {
        let fallback = self.fallback.lock().unwrap();
        fallback.as_ref().map(|(_, with)| *with)
    }

    /// ベータのコードで断られたら、字幕を止めずに続ける。配信の途中で字幕が消えるのがいちばん困るため。続けるなら true。
    /// 途中の字幕に Chrome を使っていれば、無料の Chrome で続ける。ほかのモードでは、
    /// 必要な自分のキーがないときは続けない（開いていない
    /// Chrome を開いて、選んでいない送り先に音声を送ることになる）
    pub fn fall_back(&self, refused: &TranscriptionError, own_keys: bool) -> bool {
        let beta = refused.can_continue_with_own_keys()
            || matches!(
                refused,
                TranscriptionError::BetaRecovery
                    | TranscriptionError::BetaStorage
                    | TranscriptionError::BetaBusy
            );
        let chrome = self.saved().plan().uses_chrome();
        // Chrome で続けられるときは、別のモード用に保存してある個人のキーを自動で使わない。
        let with = if own_keys && !chrome && refused.can_continue_with_own_keys() {
            Fallback::OwnKeys
        } else {
            Fallback::Chrome
        };
        // 自分のキーでも断られたのなら、もう続けようがない
        let again = self.continues_with() == Some(Fallback::OwnKeys);
        if !beta || again || (with == Fallback::Chrome && !chrome) {
            return false;
        }
        tracing::info!("beta refused ({refused:?}); continuing with {with:?}");
        *self.fallback.lock().unwrap() = Some((refused.clone(), with));
        let _ = self.tx.send(ServerMsg::SettingsChanged);
        self.restart();
        true
    }

    /// 新しい版があれば、その版
    pub fn update(&self) -> Option<String> {
        self.update.lock().unwrap().clone()
    }

    /// 新しい版があるか（デスクトップアプリが調べるたびに知らせる）。変わったら、操作パネルに取り直させる
    pub fn set_update(&self, version: Option<String>) {
        let mut update = self.update.lock().unwrap();
        if *update != version {
            *update = version;
            let _ = self.tx.send(ServerMsg::SettingsChanged);
        }
    }

    /// 操作パネルの「更新する」。待っているデスクトップアプリが、入れ替えて再起動する
    pub fn request_update(&self) {
        self.update_requested.notify_one();
    }

    /// 操作パネルの「更新する」が押されるまで待つ
    pub async fn update_requested(&self) {
        self.update_requested.notified().await;
    }

    /// 待っていない間に押された「更新する」を忘れる。ダイアログで聞いている間や、入れ替えている間に押された分を
    /// 残すと、「あとで」と答えたあとや、入れ替えに失敗したあとに、黙って入れ替えが始まる
    pub fn forget_update_request(&self) {
        use futures_util::FutureExt;
        let _ = self.update_requested.notified().now_or_never();
    }

    pub fn watch_settings(&self) -> watch::Receiver<Settings> {
        self.settings.subscribe()
    }

    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    pub(crate) fn backups(&self) -> Option<Arc<Backups>> {
        self.backups.clone()
    }

    pub(crate) fn can_save(&self) -> bool {
        self.persistence.lock().unwrap().unsaved.is_none()
    }

    /// 前回の停止を書き直せたときだけ、次の録音開始を許す。
    fn save_stop(&self, state: &mut Persistence) -> anyhow::Result<()> {
        if state.pending_stop {
            state.save(&self.data_dir, &self.saved())?;
            storage::clear_stop(&self.data_dir)?;
            state.pending_stop = false;
            if let Some(backups) = &self.backups {
                backups.request();
            }
            self.refresh_panel();
        }
        Ok(())
    }

    fn retry_stop(&self) {
        if let Err(e) = self.save_stop(&mut self.persistence.lock().unwrap()) {
            tracing::warn!("could not persist microphone stop: {e}");
        }
    }

    pub fn flush_backup(&self) {
        self.retry_stop();
        if let Some(backups) = &self.backups {
            backups.flush();
        }
    }

    pub(crate) fn storage_notices(&self) -> Option<Vec<StorageNotice>> {
        let mut notices = self.notices.clone();
        if self.persistence.lock().unwrap().pending_stop {
            notices.push(StorageNotice::StopPending);
        }
        if self.backups.as_ref().is_some_and(|b| b.failed()) {
            notices.push(StorageNotice::BackupUnavailable);
        }
        (!notices.is_empty()).then_some(notices)
    }

    pub fn fonts(&self) -> &Arc<Library> {
        &self.fonts
    }

    /// 操作パネルからの変更を当てて保存する。読めない値なら何も変えずにエラー
    pub fn update_settings(&self, patch: SettingsPatch) -> Result<Settings, String> {
        let mut persistence = self.persistence.lock().unwrap();
        self.save_stop(&mut persistence)
            .map_err(|e| e.to_string())?;
        let current = self.saved();
        let mut next = current.apply(patch)?;
        if next == current {
            return Ok(next);
        }
        // ロック待ちやディスク不足で録音を止められなくならないよう、停止だけは保存より先に通知する。
        let stopping = current.transcription_enabled && !next.transcription_enabled;
        if stopping {
            self.settings
                .send_modify(|s| s.transcription_enabled = false);
        }
        let mut rejected = None;
        match persistence.save(&self.data_dir, &next) {
            Ok(true) => {
                if let Some(backups) = &self.backups {
                    backups.request();
                }
            }
            Ok(false) => (),
            Err(error) if stopping => {
                tracing::warn!("could not save microphone stop: {error}");
                persistence.pending_stop = true;
                if let Err(e) = storage::remember_stop(&self.data_dir) {
                    tracing::warn!("could not record microphone stop: {e}");
                }
                // 同時に頼まれた他の変更は失敗として返す。マイクを再開して巻き戻さない。
                let stopped = self.saved();
                if next != stopped {
                    next = stopped;
                    rejected = Some(error.to_string());
                }
            }
            Err(e) => return Err(e.to_string()),
        }
        // 字幕を止めるか、作り方を選び直したら、次は選んだ作り方で始める（まだ断られるなら、また Chrome で続ける）
        if next.engines != current.engines || !next.transcription_enabled {
            *self.fallback.lock().unwrap() = None;
        }
        let display = display(&next);
        let display_changed = display != self::display(&current);
        self.settings.send_if_modified(|current| {
            let changed = *current != next;
            *current = next.clone();
            changed
        });
        if display_changed {
            let _ = self.tx.send(display);
        }
        if next.mic_language != current.mic_language
            || next.translate_to != current.translate_to
            || next.deadlock_mode != current.deadlock_mode
        {
            self.send_sample();
        }
        persistence.revision = persistence.revision.wrapping_add(1);
        if next.ui_language != current.ui_language
            || next.obs_seen != current.obs_seen
            || next.transcription_enabled != current.transcription_enabled
        {
            let _ = self.tx.send(ServerMsg::SettingsChanged);
        } else {
            // ドックとアプリの両方を開いていても、変更した側は RPC の応答で追いつく。
            // 設定全体を WS に流さず、Chrome の音声認識にも余分な同期を求めない。
            let _ = self.tx.send(ServerMsg::SettingsSaved {
                revision: persistence.revision,
            });
        }
        rejected.map_or(Ok(next), Err)
    }

    /// 進んだ番号だけを先に取り出さないよう、設定と同じロックの中で読む。
    pub(crate) fn panel_settings(&self) -> (Settings, u32, Option<String>) {
        let state = self.persistence.lock().unwrap();
        (self.saved(), state.revision, state.unsaved.clone())
    }

    pub fn set_transcription_error(&self, error: Option<TranscriptionError>) {
        *self.transcription_error.lock().unwrap() = error.clone();
        if !self.chrome_needed() {
            self.close_chrome();
        }
        let _ = self.tx.send(self.transcription_status());
    }

    /// 字幕の処理の状態（止まった理由、準備中か、ダウンロードの進み具合）
    fn transcription_status(&self) -> ServerMsg {
        ServerMsg::TranscriptionStatus {
            error: self.transcription_error(),
            preparing: self.preparing.load(Ordering::Relaxed),
            downloading: *self.downloading.lock().unwrap(),
        }
    }

    /// 初回のダウンロード（PC の中の文字起こし）を待っている間、操作パネルに出す。
    /// 返したものを捨てると（待っている処理ごと捨てられても）、表示を戻す
    pub fn preparing(self: &Arc<Self>) -> Preparing {
        self.set_preparing(true);
        Preparing(self.clone())
    }

    /// 準備の間は Chrome を閉じ、終わったら開く
    fn set_preparing(self: &Arc<Self>, preparing: bool) {
        self.preparing.store(preparing, Ordering::Relaxed);
        *self.downloading.lock().unwrap() = None;
        self.sync_chrome();
        let _ = self.tx.send(self.transcription_status());
    }

    pub fn transcription_error(&self) -> Option<TranscriptionError> {
        self.transcription_error.lock().unwrap().clone()
    }

    /// 字幕を止めたとき、確定していない（表示時間の起点がない）字幕を消す
    pub fn discard_unsettled(&self) {
        let unsettled: Vec<Segment> = self
            .segments
            .lock()
            .unwrap()
            .iter()
            // まだ何も表示していない Segment は流す必要がない（パイプラインの取り消しと同じ）
            .filter(|s| s.settled_at.is_none() && s.stage != Stage::Discarded && !s.text.is_empty())
            .cloned()
            .collect();
        for mut segment in unsettled {
            segment.stage = Stage::Discarded;
            self.upsert_segment(segment);
        }
    }

    /// 保存やバックアップの状態を操作パネルでも取り直す。資格情報の中身は流さない。
    pub(crate) fn refresh_panel(&self) {
        let _ = self.tx.send(ServerMsg::SettingsChanged);
    }

    /// 設定は変わらないが、処理を張り直す（API キーを変えたときなど）
    pub fn restart(&self) {
        self.settings.send_modify(|_| {});
    }

    /// 確定した字幕を流し、統計に数える
    pub fn settle_segment(&self, segment: Segment) {
        self.tally.count(&segment);
        self.upsert_segment(segment);
    }

    pub fn upsert_segment(&self, segment: Segment) {
        {
            let mut segments = self.segments.lock().unwrap();
            match segments.iter_mut().find(|s| s.id == segment.id) {
                Some(s) => *s = segment.clone(),
                None => {
                    segments.push_back(segment.clone());
                    if segments.len() > KEEP_SEGMENTS {
                        segments.pop_front();
                    }
                }
            }
        }
        // 購読者がいなければ送れないだけなので無視する
        let _ = self.tx.send(ServerMsg::SegmentUpsert { segment });
    }

    /// 接続直後と取りこぼし後に送る、すべてのトピックの現在の状態
    pub fn current_state(&self) -> Vec<ServerMsg> {
        let mut msgs = vec![self.snapshot()];
        if let Some(loaded) = self.glossary() {
            msgs.push(ServerMsg::GlossaryUpdated {
                client_version: loaded.glossary.client_version,
            });
        }
        if let Some(rank) = self.rank.lock().unwrap().clone() {
            msgs.push(ServerMsg::RankUpdate { rank: Some(rank) });
        }
        msgs.push(self.transcription_status());
        msgs.push(ServerMsg::LiveStatus {
            status: self.live_status.lock().unwrap().clone(),
        });
        msgs.push(ServerMsg::ChromeStatus {
            status: self.chrome_tab.borrow().view(),
        });
        msgs.push(ServerMsg::ChromeMic {
            mic: self.chrome_tab.borrow().mic.clone(),
        });
        msgs.push(self.obs_status());
        msgs.push(ServerMsg::ScreenStatus {
            status: self.screen_status.lock().unwrap().clone(),
        });
        let settings = self.settings();
        msgs.push(display(&settings));
        msgs.push(self.sample(&settings));
        msgs.push(ServerMsg::Usage {
            usage: self.meter.watch().borrow().clone(),
        });
        msgs.push(ServerMsg::Stats {
            stats: self.tally.view(),
        });
        msgs
    }

    /// OBS の中のオーバーレイがつながった。返したものを持っている間、つながっていると数える。
    /// つながっている種類が変わったときだけ知らせる
    pub fn in_obs(self: &Arc<Self>, overlay: Overlay) -> InObs {
        let mut first = false;
        self.obs.send_modify(|counts| {
            let count = counts.entry(overlay).or_default();
            first = *count == 0;
            *count += 1;
        });
        if first {
            let _ = self.tx.send(self.obs_status());
        }
        InObs {
            store: self.clone(),
            overlay,
        }
    }

    fn obs_status(&self) -> ServerMsg {
        ServerMsg::ObsStatus {
            overlays: self.obs.borrow().keys().copied().collect(),
        }
    }

    /// OBS の中でつながっているオーバーレイ。画面を読む処理が、始めるときと止めるときを知る
    pub fn watch_obs(&self) -> watch::Receiver<BTreeMap<Overlay, u32>> {
        self.obs.subscribe()
    }

    /// 買ったアイテムの設定（画面を読む側が、読む場所を見る）
    pub fn purchase_cards(&self) -> crate::settings::PurchaseCards {
        self.settings.borrow().purchase_cards.clone()
    }

    pub fn obs_password_changes(&self) -> u64 {
        (self.obs_password_changes).load(std::sync::atomic::Ordering::Relaxed)
    }

    /// OBS のパスワードを保存し直した
    pub fn obs_password_changed(&self) {
        (self.obs_password_changes).fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    }

    /// ゲームの画面の読み取りの状態。変わったときだけ知らせる
    pub fn set_screen_status(&self, status: ScreenStatus) {
        let mut current = self.screen_status.lock().unwrap();
        if *current != status {
            current.clone_from(&status);
            let _ = self.tx.send(ServerMsg::ScreenStatus { status });
        }
    }

    /// 買ったアイテムを、オーバーレイに知らせる
    pub fn purchased(&self, purchase: Purchase) {
        let _ = self.tx.send(ServerMsg::Purchase { purchase });
    }

    /// 字幕の処理が文を受け取れるか。変わったときだけ知らせる
    pub fn set_live_status(&self, status: Option<LiveStatus>) {
        let mut current = self.live_status.lock().unwrap();
        if *current != status {
            current.clone_from(&status);
            let _ = self.tx.send(ServerMsg::LiveStatus { status });
        }
    }

    /// 変わったときだけ知らせる
    fn change_chrome_tab(&self, change: impl FnOnce(&mut ChromeTab)) {
        self.chrome_tab.send_modify(|tab| {
            let before = (tab.view(), tab.mic.clone());
            change(tab);
            let (status, mic) = (tab.view(), tab.mic.clone());
            if status != before.0 {
                let _ = self.tx.send(ServerMsg::ChromeStatus { status });
            }
            if mic != before.1 {
                let _ = self.tx.send(ServerMsg::ChromeMic { mic });
            }
        });
    }

    /// ページがつながった。聞くのは 1 つだけなので、今のページに代わる（聞いているページはこれで閉じる）。
    /// 戻り値はこのページの番号と、代わられたと分かるもの
    pub fn connect_chrome(&self) -> (u64, watch::Receiver<ChromeTab>) {
        let mut replaced = false;
        let mut id = 0;
        self.change_chrome_tab(|tab| {
            tab.id += 1;
            id = tab.id;
            replaced = tab.status.is_some();
            tab.mic = None;
            // 読み込み直されたので、落ちたという案内は要らない。ほかの案内は開き直すまで残す
            let crashed = |window: &LiveStatus| window.state == LiveState::Crashed;
            if tab.window.as_ref().is_some_and(crashed) {
                tab.window = None;
            }
        });
        if replaced {
            self.send_chrome_event(ChromeEvent::Closed);
        }
        (id, self.chrome_tab.subscribe())
    }

    /// 古いページの知らせは捨てる
    pub fn set_chrome_status(&self, id: u64, status: LiveStatus) {
        self.change_chrome_tab(|tab| {
            if tab.id == id {
                tab.status = Some(status);
            }
        });
    }

    /// 古いページの知らせは捨てる
    pub fn set_chrome_mic(&self, id: u64, mic: Option<ChromeMic>) {
        self.change_chrome_tab(|tab| {
            if tab.id == id {
                tab.mic = mic;
            }
        });
    }

    /// ページが切れた。代わられたあとの古いページなら、今のページの状態を消さない
    pub fn chrome_tab_closed(&self, id: u64) {
        self.change_chrome_tab(|tab| {
            if tab.id == id {
                tab.status = None;
                tab.mic = None;
                self.send_chrome_event(ChromeEvent::Closed);
            }
        });
    }

    /// ハイブリッドの発話を閉じた。番号は字幕の処理を作り直しても戻らないので、ページとずれない
    pub fn cut_chrome(&self) {
        let count = self.chrome_cuts.fetch_add(1, Ordering::Relaxed) + 1;
        self.send_chrome_command(ChromeCommand::Cut { count });
    }

    pub fn chrome_cuts(&self) -> u32 {
        self.chrome_cuts.load(Ordering::Relaxed)
    }

    /// 今操作パネルに出している、ページの状態
    pub fn snapshot_chrome_status(&self) -> Option<LiveStatus> {
        self.chrome_tab.borrow().view()
    }

    pub fn send_chrome_event(&self, event: ChromeEvent) {
        let _ = self.chrome_events.send(event);
    }

    pub fn subscribe_chrome(&self) -> broadcast::Receiver<ChromeEvent> {
        self.chrome_events.subscribe()
    }

    /// ページが開いていなければ false
    pub fn send_chrome_command(&self, command: ChromeCommand) -> bool {
        self.chrome_commands.send(command).is_ok()
    }

    pub fn subscribe_chrome_commands(&self) -> broadcast::Receiver<ChromeCommand> {
        self.chrome_commands.subscribe()
    }

    /// Chrome のウィンドウの問題を操作パネルに出す
    pub fn set_chrome_window(&self, problem: Option<LiveStatus>) {
        self.change_chrome_tab(|tab| tab.window = problem);
    }

    /// Chrome を開いておくか。字幕にならない音声を Google に送らない: 鍵の要る工程があるか、確定をアプリが作る
    /// （Chrome だけでは字幕にならない）のに字幕が止まっているとき（鍵がないときも）と、PC の中の文字起こしを
    /// 準備している間は開かない
    fn chrome_needed(&self) -> bool {
        let settings = self.settings();
        let plan = settings.plan();
        let engines = settings.engines;
        let stalled = (engines.paid() || engines.transcription != FinalSource::Chrome)
            && self.transcription_error().is_some();
        let preparing = self.preparing.load(Ordering::Relaxed);
        settings.transcription_enabled && plan.uses_chrome() && !stalled && !preparing
    }

    /// 字幕を始めるなら Chrome を起動し、止めるなら閉じる（DESIGN.md 9.6）。
    /// ロックを持ってから判断するので、字幕が止まるのと重なっても開いたままにならない
    pub fn sync_chrome(self: &Arc<Self>) {
        let mut browser = self.browser.lock().unwrap();
        if !self.chrome_needed() {
            drop(browser);
            self.close_chrome();
            return;
        }
        // 閉じられた Chrome も残るので、設定を変えただけでは起動し直さない
        if browser.is_some() {
            return;
        }
        match Browser::launch(self.clone()) {
            Ok(launched) => {
                *browser = Some(launched);
                drop(browser);
                self.set_chrome_window(None);
            }
            Err(e) => {
                tracing::warn!("open chrome: {e}");
                drop(browser);
                self.set_chrome_window(Some(LiveStatus {
                    state: LiveState::Missing,
                    detail: None,
                }));
            }
        }
    }

    pub fn close_chrome(&self) {
        *self.browser.lock().unwrap() = None;
        self.set_chrome_window(None);
    }

    /// 開き直す。プロセスが残っていても、ページが止まっていることがある
    pub fn reopen_chrome(self: &Arc<Self>) {
        self.close_chrome();
        self.sync_chrome();
    }

    /// Chrome を止めてプロファイルを消し、字幕が動いていれば起動し直す（DESIGN.md 9.6）。
    /// 消し終わるまで `browser` を持ち、消している間に `sync_chrome` が起動しないようにする。
    /// 消せなくても、字幕を止めたままにしない
    pub fn reset_chrome(self: &Arc<Self>) -> io::Result<()> {
        let removed = {
            let mut browser = self.browser.lock().unwrap();
            *browser = None;
            chrome::remove_profile(&self.data_dir)
        };
        self.sync_chrome();
        removed
    }

    /// OpenAI の使用量を数える
    pub fn meter(&self) -> Arc<Meter> {
        self.meter.clone()
    }

    pub fn tally(&self) -> Arc<Tally> {
        self.tally.clone()
    }

    pub fn send_level(&self, db: f32) {
        self.level.send_replace(db);
    }

    /// 購読した後の値だけが届く（あとから接続した画面には、次の値から届く）
    pub fn watch_level(&self) -> watch::Receiver<f32> {
        self.level.subscribe()
    }

    pub fn set_rank(&self, rank: RankState) {
        *self.rank.lock().unwrap() = Some(rank.clone());
        let _ = self.tx.send(ServerMsg::RankUpdate { rank: Some(rank) });
    }

    /// ランクのアカウントを外したとき。オーバーレイから消す
    pub fn clear_rank(&self) {
        if self.rank.lock().unwrap().take().is_some() {
            let _ = self.tx.send(ServerMsg::RankUpdate { rank: None });
        }
    }

    /// 取ってきたランクのアイコン（バッジごとの webp）を置く場所
    pub fn rank_images(&self) -> PathBuf {
        self.data_dir.join("rank")
    }

    pub fn snapshot(&self) -> ServerMsg {
        ServerMsg::Snapshot {
            segments: self.segments.lock().unwrap().iter().cloned().collect(),
        }
    }

    pub fn set_glossary(&self, loaded: Loaded) {
        let client_version = loaded.glossary.client_version;
        self.glossary.send_replace(Some(loaded));
        let _ = self.tx.send(ServerMsg::GlossaryUpdated { client_version });
        self.send_sample();
    }

    /// 見本は履歴、統計、配信の字幕には入れない。辞書が準備中でも組み込みの文で表示できる。
    fn sample(&self, settings: &Settings) -> ServerMsg {
        let glossary = self.glossary.borrow();
        ServerMsg::CaptionSample {
            segment: crate::demo::preview(settings, glossary.as_ref().map(|l| l.glossary.as_ref())),
        }
    }

    fn send_sample(&self) {
        let settings = self.settings.borrow();
        let _ = self.tx.send(self.sample(&settings));
    }

    pub fn set_standard_words(&self, words: Vec<crate::vocabulary::StandardWord>) {
        *self.standard_words.lock().unwrap() = Arc::new(words);
    }

    pub fn standard_words(&self) -> Arc<Vec<crate::vocabulary::StandardWord>> {
        self.standard_words.lock().unwrap().clone()
    }

    /// 辞書を作り直す。できたら `set_glossary` が知らせ、用語の表も差し替わる
    pub fn refresh_glossary(&self) {
        self.glossary_refreshes.fetch_add(1, Ordering::Relaxed);
        self.restart();
    }

    pub fn glossary_refreshes(&self) -> u64 {
        self.glossary_refreshes.load(Ordering::Relaxed)
    }

    pub fn glossary(&self) -> Option<Loaded> {
        self.glossary.borrow().clone()
    }

    pub fn watch_glossary(&self) -> watch::Receiver<Option<Loaded>> {
        self.glossary.subscribe()
    }

    /// その言語を頼んで作った辞書ができるまで待つ（言語を変えた直後の古い辞書は使わない）。
    /// 時間内にできなければ None
    pub async fn wait_glossary(&self, lang: &str, timeout: Duration) -> Option<Loaded> {
        let mut rx = self.glossary.subscribe();
        let ready = rx.wait_for(|g| {
            g.as_ref()
                .is_some_and(|l| l.requested.iter().any(|x| x == lang))
        });
        tokio::time::timeout(timeout, ready)
            .await
            .ok()?
            .ok()?
            .clone()
    }

    /// snapshot より先に呼ぶ。間に起きた更新は重複して届くが、upsert なので問題ない
    pub fn subscribe(&self) -> broadcast::Receiver<ServerMsg> {
        self.tx.subscribe()
    }
}

fn display(settings: &Settings) -> ServerMsg {
    ServerMsg::Display {
        // 翻訳先がなければ話した言葉を出す
        subtitles: SubtitleDisplay {
            show_source: !settings.plan().translation_only,
            ..settings.subtitle_display.clone()
        },
        subtitle_style: Box::new(settings.subtitle_style.clone()),
        translate_to: settings.translate_to.clone(),
        rank_language: settings.rank_language(),
        rank_content: settings.rank_content,
        rank_layout: settings.rank_layout,
        rank_align: settings.rank_align,
        rank_anchor: settings.rank_anchor,
        rank_style: Box::new(settings.rank_style.clone()),
        item_cards: ItemCardsView {
            hold_seconds: settings.item_cards.hold_seconds,
            language: crate::lang::find(&settings.item_language())
                .map_or("english", |l| l.api)
                .to_owned(),
            anchor: settings.item_cards.anchor,
        },
        purchase_cards: PurchaseCardsView {
            hold_seconds: settings.purchase_cards.hold_seconds,
            language: settings.purchase_language(),
            anchor: settings.purchase_cards.anchor,
            show_rate: settings.purchase_cards.show_rate,
        },
    }
}

/// ベータのコードで断られたあとの続け方（`Store::fall_back`）
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub enum Fallback {
    /// 同じ作り方のまま、自分の API キーで続ける
    OwnKeys,
    /// 工程を Chrome のモードにして続ける
    Chrome,
}

/// 初回のダウンロードを待っている間の印（`Store::preparing`）
pub struct Preparing(Arc<Store>);

impl Preparing {
    /// 取っているファイルの進み具合を、操作パネルに出す。1% 進むごとに知らせる
    pub fn downloaded(&self, done: u64, total: u64) {
        let percent = |d: Downloading| d.done * 100 / d.total.max(1);
        let now = Downloading { done, total };
        let before = self.0.downloading.lock().unwrap().replace(now);
        if before.is_none_or(|before| percent(before) != percent(now)) {
            let _ = self.0.tx.send(self.0.transcription_status());
        }
    }
}

impl Drop for Preparing {
    fn drop(&mut self) {
        self.0.set_preparing(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    use crate::types::Stage;

    #[test]
    fn a_refused_beta_code_continues_with_chrome_until_stopped() {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings {
            engines: Engines::BETA,
            transcription_enabled: true,
            ..Settings::default()
        };
        let store = Store::new(Ok(settings), dir.path().to_owned());
        // ほかのエラーでは続けない
        let invalid = TranscriptionError::InvalidKey {
            provider: crate::secrets::Provider::OpenAi,
        };
        assert!(!store.fall_back(&invalid, false));
        assert_eq!(store.settings().engines, Engines::BETA);
        assert!(store.fall_back(&TranscriptionError::BetaLimit, false));
        assert_eq!(store.continues_with(), Some(Fallback::Chrome));
        // 字幕は Chrome の作り方で続け、選んだモードは変えない（保存もしない）
        assert_eq!(store.settings().engines, Engines::CHROME);
        assert_eq!(store.saved().engines, Engines::BETA);
        assert_eq!(store.fallback(), Some(TranscriptionError::BetaLimit));
        // 関係のない設定を変えても続ける
        let patch = |patch| store.update_settings(patch).unwrap();
        patch(SettingsPatch {
            deadlock_mode: Some(false),
            ..Default::default()
        });
        assert_eq!(store.settings().engines, Engines::CHROME);
        assert_eq!(store.saved().engines, Engines::BETA);
        // 字幕を止めたら、次は選んだモードで始める
        patch(SettingsPatch {
            transcription_enabled: Some(false),
            ..Default::default()
        });
        assert_eq!(store.fallback(), None);
        assert_eq!(store.settings().engines, Engines::BETA);
    }

    #[test]
    fn the_free_beta_never_charges_keys_saved_for_other_modes() {
        let dir = tempfile::tempdir().unwrap();
        for engines in [
            Engines::BETA,
            Engines {
                furigana: crate::settings::RubySource::Dictionary,
                ..Engines::BETA
            },
        ] {
            let settings = Settings {
                engines,
                mic_language: "en".into(),
                translate_to: vec![],
                ..Settings::default()
            };
            let store = Store::new(Ok(settings), dir.path().to_owned());
            assert_eq!(
                store.settings().engines.terms,
                crate::settings::TermsEngine::Server
            );
            assert_eq!(
                store.settings().plan().partial.emphasis,
                Some(crate::settings::EmphasisSource::Terms)
            );
            assert_eq!(
                store.settings().plan().finals.emphasis,
                Some(crate::settings::EmphasisSource::Decisions)
            );
            assert!(store.fall_back(&TranscriptionError::BetaLimit, true));
            assert_eq!(store.continues_with(), Some(Fallback::Chrome));
            assert_eq!(store.settings().engines, Engines::CHROME);
            assert_eq!(store.saved().engines, engines);
        }
    }

    #[test]
    fn a_refused_beta_code_stops_when_chrome_is_not_in_use() {
        let settings = Settings {
            engines: Engines {
                live: crate::settings::LiveSource::QwenAudioStreaming,
                ..Engines::BETA
            },
            ..Settings::default()
        };
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(settings), dir.path().to_owned());
        for failure in [
            TranscriptionError::BetaRecovery,
            TranscriptionError::BetaStorage,
            TranscriptionError::BetaBusy,
        ] {
            assert!(!store.fall_back(&failure, true));
        }
        assert!(!store.fall_back(&TranscriptionError::BetaLimit, false));
        assert_eq!(store.fallback(), None);
        // 自分のキーがあれば、Chrome を使っていなくても、同じ作り方のまま続ける
        assert!(store.fall_back(&TranscriptionError::BetaLimit, true));
        assert_eq!(store.continues_with(), Some(Fallback::OwnKeys));
        // サーバーに頼んでいた翻訳だけ、自分のキーで頼むモデルにする
        let own = store.saved().engines.with_own_keys();
        assert_eq!(store.settings().engines, own);
        assert_eq!(own.translation, crate::settings::TranslationEngine::HyMt2);
        assert!(!own.server());
        // 自分のキーでも断られたら、もう続けない（エラーで止める）
        assert!(!store.fall_back(&TranscriptionError::BetaRefused, true));
    }

    fn seg(id: &str, text: &str) -> Segment {
        Segment {
            id: id.into(),
            started_at: 0,
            spoken_at: 0,
            stage: Stage::Partial,
            lang: "ja".into(),
            text: text.into(),
            enriched: None,
            tokens: None,
            draft: None,
            settled_at: None,
        }
    }

    fn snapshot_segments(store: &Store) -> Vec<Segment> {
        match store.snapshot() {
            ServerMsg::Snapshot { segments } => segments,
            other => panic!("unexpected {other:?}"),
        }
    }

    fn chrome_store(engines: Engines) -> (tempfile::TempDir, Arc<Store>) {
        let dir = tempfile::tempdir().unwrap();
        let settings = Settings {
            engines,
            transcription_enabled: true,
            ..Settings::default()
        };
        let store = Store::new(Ok(settings), dir.path().to_owned());
        (dir, store)
    }

    #[tokio::test]
    async fn a_stopped_hybrid_closes_chrome_and_does_not_open_it_again() {
        let (_dir, store) = chrome_store(Engines::STANDARD);
        *store.browser.lock().unwrap() = Some(Browser::exited());
        store.set_transcription_error(Some(TranscriptionError::BetaRefused));
        assert!(store.browser.lock().unwrap().is_none());
        store.sync_chrome();
        assert!(store.browser.lock().unwrap().is_none());
    }

    #[tokio::test]
    async fn a_missing_key_keeps_chrome_closed_in_hybrid() {
        let (_dir, store) = chrome_store(Engines::STANDARD);
        store.set_transcription_error(Some(TranscriptionError::MissingKey {
            provider: crate::secrets::Provider::OpenAi,
        }));
        store.sync_chrome();
        assert!(store.browser.lock().unwrap().is_none());
    }

    /// Chrome のモードは OpenAI を使わないので、ウィンドウは残す
    #[tokio::test]
    async fn an_error_leaves_chrome_open_in_chrome_mode() {
        let (_dir, store) = chrome_store(Engines::CHROME);
        *store.browser.lock().unwrap() = Some(Browser::exited());
        store.set_transcription_error(Some(TranscriptionError::Crashed {
            detail: "panic".into(),
        }));
        assert!(store.browser.lock().unwrap().is_some());
    }

    /// PC の中の文字起こしは無料でも、確定をアプリが作る。止まったら Chrome だけでは字幕にならないので閉じる
    #[tokio::test]
    async fn an_error_closes_chrome_when_the_app_makes_the_finals() {
        let local = Engines {
            transcription: FinalSource::HaasJa,
            ..Engines::CHROME
        };
        let (_dir, store) = chrome_store(local);
        *store.browser.lock().unwrap() = Some(Browser::exited());
        store.set_transcription_error(Some(TranscriptionError::Failed {
            detail: "no build".into(),
        }));
        assert!(store.browser.lock().unwrap().is_none());
    }

    /// 閉じられたままなら、起動されて `Browser` が入れ替わることもない
    #[tokio::test]
    async fn a_closed_chrome_stays_closed_when_settings_change() {
        let (_dir, store) = chrome_store(Engines::CHROME);
        let closed = Browser::exited();
        let pid = closed.pid();
        *store.browser.lock().unwrap() = Some(closed);
        store.sync_chrome();
        let browser = store.browser.lock().unwrap();
        assert_eq!(browser.as_ref().map(Browser::pid), Some(pid));
    }

    #[tokio::test]
    async fn sengine_forgets_the_closed_chrome() {
        let (_dir, store) = chrome_store(Engines::CHROME);
        *store.browser.lock().unwrap() = Some(Browser::exited());
        let stop = SettingsPatch {
            transcription_enabled: Some(false),
            ..Default::default()
        };
        store.update_settings(stop).unwrap();
        store.sync_chrome();
        assert!(store.browser.lock().unwrap().is_none());
    }

    /// OBS の字幕オーバーレイは、1 つでもつながっていれば「出ている」。変わったときだけ知らせる
    #[tokio::test]
    async fn obs_shows_subtitles_while_an_overlay_is_connected() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut messages = store.subscribe();
        let status = |overlays: &[Overlay]| ServerMsg::ObsStatus {
            overlays: overlays.to_vec(),
        };
        let shown =
            |store: &Store, overlays: &[Overlay]| store.current_state().contains(&status(overlays));
        assert!(shown(&store, &[]));
        let first = store.in_obs(Overlay::Subtitles);
        let second = store.in_obs(Overlay::Subtitles);
        assert_eq!(messages.try_recv(), Ok(status(&[Overlay::Subtitles])));
        drop(first);
        assert!(messages.try_recv().is_err());
        // 種類ごとに数える。買ったアイテムがつながっている間だけ、画面を読む
        let watching = store.watch_obs();
        let purchases = store.in_obs(Overlay::Purchases);
        let both = [Overlay::Subtitles, Overlay::Purchases];
        assert_eq!(messages.try_recv(), Ok(status(&both)));
        assert!(watching.borrow().contains_key(&Overlay::Purchases));
        drop(second);
        assert_eq!(messages.try_recv(), Ok(status(&[Overlay::Purchases])));
        drop(purchases);
        assert_eq!(messages.try_recv(), Ok(status(&[])));
        assert!(shown(&store, &[]));
        assert!(watching.borrow().is_empty());
    }

    /// 買ったアイテムは出来事なので、つないだときには送らない
    #[tokio::test]
    async fn a_purchase_is_not_sent_again_on_connecting() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut messages = store.subscribe();
        let purchase = Purchase {
            hero: None,
            clock_seconds: None,
            items: Vec::new(),
        };
        store.purchased(purchase.clone());
        assert_eq!(messages.try_recv(), Ok(ServerMsg::Purchase { purchase }));
        assert!(
            store
                .current_state()
                .iter()
                .all(|msg| msg.topic() != crate::types::Topic::Purchase)
        );
    }

    /// ページの読み込みで消えるのは落ちたという案内だけで、消えたことは操作パネルに届く
    #[tokio::test]
    async fn a_loaded_page_clears_only_the_crash_notice() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let window = |state| {
            Some(LiveStatus {
                state,
                detail: None,
            })
        };
        store.set_chrome_window(window(LiveState::Closed));
        store.connect_chrome();
        assert_eq!(store.snapshot_chrome_status(), window(LiveState::Closed));
        store.set_chrome_window(window(LiveState::Crashed));
        let mut rx = store.subscribe();
        store.connect_chrome();
        assert_eq!(store.snapshot_chrome_status(), None);
        assert_eq!(
            rx.try_recv().unwrap(),
            ServerMsg::ChromeStatus { status: None }
        );
    }

    #[test]
    fn the_microphone_chrome_opened_is_told_until_the_page_goes() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mic = || {
            Some(ChromeMic {
                label: "AirPods (Bluetooth)".into(),
                instead_of: Some("Yeti".into()),
            })
        };
        let told = |store: &Store| {
            store.current_state().into_iter().find_map(|msg| match msg {
                ServerMsg::ChromeMic { mic } => Some(mic),
                _ => None,
            })
        };
        let (old, _) = store.connect_chrome();
        let (id, _) = store.connect_chrome();
        let mut rx = store.subscribe();

        // 代わられた古いページの知らせは捨てる
        store.set_chrome_mic(old, mic());
        assert!(rx.try_recv().is_err());

        store.set_chrome_mic(id, mic());
        assert_eq!(rx.try_recv().unwrap(), ServerMsg::ChromeMic { mic: mic() });
        assert_eq!(told(&store), Some(mic()));

        store.chrome_tab_closed(id);
        assert_eq!(told(&store), Some(None));
    }

    #[test]
    fn upsert_replaces_by_id_and_broadcasts() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        store.upsert_segment(seg("a", "さあ"));
        store.upsert_segment(seg("a", "さあ始まりました"));

        assert_eq!(
            snapshot_segments(&store),
            vec![seg("a", "さあ始まりました")]
        );
        assert!(matches!(rx.try_recv(), Ok(ServerMsg::SegmentUpsert { .. })));
        assert!(matches!(rx.try_recv(), Ok(ServerMsg::SegmentUpsert { .. })));
    }

    #[test]
    fn keeps_only_recent_segments() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        for i in 0..KEEP_SEGMENTS + 5 {
            store.upsert_segment(seg(&i.to_string(), ""));
        }
        let segments = snapshot_segments(&store);
        assert_eq!(segments.len(), KEEP_SEGMENTS);
        assert_eq!(segments[0].id, "5");
    }

    #[test]
    fn changing_the_interface_notifies_the_chrome_window_without_changing_speech() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        let before = store.saved();
        let change = || SettingsPatch {
            ui_language: Some(crate::locale::UiLanguage::En),
            ..Default::default()
        };
        let after = store.update_settings(change()).unwrap();
        assert_eq!(before.mic_language, after.mic_language);
        assert_eq!(before.translate_to, after.translate_to);
        assert!(matches!(rx.try_recv(), Ok(ServerMsg::SettingsChanged)));
        store.update_settings(change()).unwrap();
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn first_obs_seen_is_announced_once_and_only_changes_are_saved() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        let seen = || crate::settings::SettingsPatch {
            obs_seen: Some(true),
            ..Default::default()
        };
        store.update_settings(seen()).unwrap();
        assert!(matches!(rx.try_recv(), Ok(ServerMsg::SettingsChanged)));
        let file = dir.path().join(crate::db::FILE);
        std::fs::remove_file(&file).unwrap();
        store.update_settings(seen()).unwrap();
        assert!(rx.try_recv().is_err());
        assert!(!file.exists());
    }

    #[test]
    fn other_panels_learn_about_an_edit_without_broadcasting_private_settings() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        let edit = || SettingsPatch {
            onboarding_closed: Some(true),
            ..Default::default()
        };
        let first = store.update_settings(edit()).unwrap();
        assert_eq!(store.panel_settings(), (first, 1, None));
        assert_eq!(rx.try_recv(), Ok(ServerMsg::SettingsSaved { revision: 1 }));
        store.update_settings(edit()).unwrap();
        let mut rules = store.saved().term_rules;
        rules.scope = crate::terms::rules::CheckScope::Local;
        let second = store
            .update_settings(SettingsPatch {
                term_rules: Some(rules),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(store.panel_settings(), (second, 2, None));
        let message = rx.try_recv().unwrap();
        assert_eq!(
            serde_json::to_value(message).unwrap(),
            json!({"type":"settings.saved","revision":2})
        );
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn previews_follow_languages_without_touching_the_broadcast_or_history() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        let initial = store
            .current_state()
            .into_iter()
            .find(|m| m.topic() == crate::types::Topic::Preview);
        assert!(matches!(initial, Some(ServerMsg::CaptionSample { .. })));
        store
            .update_settings(SettingsPatch {
                mic_language: Some("ko".into()),
                translate_to: Some(vec!["es".into(), "de".into()]),
                ..Default::default()
            })
            .unwrap();
        let mut samples = vec![];
        while let Ok(msg) = rx.try_recv() {
            assert_ne!(msg.topic(), crate::types::Topic::Subtitle);
            if let ServerMsg::CaptionSample { segment } = msg {
                samples.push(segment);
            }
        }
        assert_eq!(samples.len(), 1);
        assert_eq!(samples[0].lang, "ko");
        let output = samples[0].enriched.as_ref().unwrap();
        assert_eq!(output.translations.keys().collect::<Vec<_>>(), ["de", "es"]);
        assert!(snapshot_segments(&store).is_empty());
    }

    #[test]
    fn a_chosen_font_reaches_the_overlays() {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        store
            .update_settings(SettingsPatch {
                subtitle_style: Some(json!({ "languages": { "ja": { "font": "Hiragino Sans" } } })),
                rank_style: Some(json!({ "font": "Georgia" })),
                ..Default::default()
            })
            .unwrap();
        let ServerMsg::Display {
            subtitle_style,
            rank_style,
            ..
        } = rx.try_recv().unwrap()
        else {
            panic!("expected the display message");
        };
        assert_eq!(
            subtitle_style.languages["ja"].font.font.as_deref(),
            Some("Hiragino Sans")
        );
        assert_eq!(rank_style.font.font.as_deref(), Some("Georgia"));
    }
    /// 新しい版があることは、変わったときだけ操作パネルに知らせる。待っていない間に押された「更新する」は忘れられる
    #[tokio::test]
    async fn an_update_is_shown_and_a_stale_request_is_forgotten() {
        use futures_util::FutureExt;
        let dir = tempfile::tempdir().unwrap();
        let store = Store::new(Ok(Settings::default()), dir.path().to_owned());
        let mut rx = store.subscribe();
        assert_eq!(store.update(), None);
        store.set_update(Some("0.9.8".into()));
        store.set_update(Some("0.9.8".into()));
        assert_eq!(store.update().as_deref(), Some("0.9.8"));
        assert!(matches!(rx.try_recv(), Ok(ServerMsg::SettingsChanged)));
        assert!(rx.try_recv().is_err());
        // 押されたら、待っている側が受け取る
        store.request_update();
        assert!(store.update_requested().now_or_never().is_some());
        assert!(store.update_requested().now_or_never().is_none());
        // 聞いている間に押された分は、忘れる
        store.request_update();
        store.forget_update_request();
        assert!(store.update_requested().now_or_never().is_none());
    }
}
