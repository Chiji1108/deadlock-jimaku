//! 設定と統計を起動時に一度だけまとめて開く。復旧の途中で別の接続が DB を作り直さないようにする。

use std::{io, path::Path, sync::Arc};

use anyhow::{Result, ensure};
use rusqlite::Connection;
use serde_json::Value;

use super::{FILE, FORMAT, Settings, UiLanguage, document, parse_value};
use crate::{
    db::{
        self, Document,
        snapshot::{self, Backups, InitialBackup},
    },
    types::StorageNotice,
};

/// DB に停止状態を書けなかった場合だけ残す。内容を持たず、存在すればマイクを開かない。
const STOP_FILE: &str = "stop-requested";

pub(crate) fn remember_stop(dir: &Path) -> io::Result<()> {
    match std::fs::File::create_new(dir.join(STOP_FILE)) {
        Ok(file) => file.sync_all(),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e),
    }
}

pub(crate) fn clear_stop(dir: &Path) -> io::Result<()> {
    match std::fs::remove_file(dir.join(STOP_FILE)) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        result => result,
    }
}

pub(crate) struct Local {
    pub settings: Settings,
    pub baseline: Option<Document>,
    pub pending_stop: bool,
    pub conn: Connection,
    pub notices: Vec<StorageNotice>,
    pub backups: Option<Arc<Backups>>,
}

pub(crate) fn open(dir: &Path, has_code: impl Fn() -> bool) -> Result<Local> {
    let mut notices = Vec::new();
    let mut initial = snapshot::prepare(dir, &mut notices)?;
    let mut conn = db::open(dir)?;
    let mut settings;
    let mut baseline = None;
    if let Some(doc) = db::read(&conn)? {
        ensure!(supported(doc.get("format")), "unsupported settings format");
        let old = doc.get("format") != Some(&FORMAT.into());
        settings = parse_value(Value::Object(doc), &has_code)?.sanitized();
        let current = document(&settings)?;
        if old {
            initial = InitialBackup::Now;
            db::write(&mut conn, &current)?;
        }
        baseline = Some(current);
    } else {
        let legacy = dir.join(FILE);
        let found = legacy.try_exists()?;
        settings = from_file(&legacy, &has_code, &mut notices)?;
        if found {
            initial = InitialBackup::Now;
            let doc = document(&settings)?;
            db::write(&mut conn, &doc)?;
            baseline = Some(doc);
            // 移行が完了していれば、改名に失敗しても次から DB を読む。
            if legacy.exists()
                && let Err(e) = db::archive(&legacy, ".migrated")
            {
                tracing::warn!("cannot retire settings.json after import: {e}");
            }
        }
    }
    match db::move_stats(&mut conn, dir) {
        Ok(true) => initial = InitialBackup::Now,
        Ok(false) => (),
        Err(e) => {
            tracing::warn!("legacy statistics are still in stats.db: {e:#}");
            notices.push(StorageNotice::StatisticsPending);
        }
    }
    let backups = Arc::new(Backups::new(dir));
    if baseline.is_some() || conn.prepare("SELECT 1 FROM sessions")?.exists([])? {
        match initial {
            InitialBackup::Now => backups.refresh(&conn),
            InitialBackup::Background => backups.request(),
        }
    }
    // DB に残った開始状態は差分の基準にだけ残す。停止の再保存は Store が担当する。
    let pending_stop = dir.join(STOP_FILE).try_exists()?;
    if pending_stop {
        settings.transcription_enabled = false;
    }
    Ok(Local {
        settings,
        baseline,
        pending_stop,
        conn,
        notices,
        backups: Some(backups),
    })
}

pub(crate) fn supported(value: Option<&Value>) -> bool {
    value
        .and_then(Value::as_u64)
        .is_none_or(|v| v <= u64::from(FORMAT))
}

/// 0.14 までの設定ファイルを読む。権限や将来の形式が理由で読めないときは書き換えない。
pub(super) fn from_file(
    path: &Path,
    has_code: &dyn Fn() -> bool,
    notices: &mut Vec<StorageNotice>,
) -> io::Result<Settings> {
    let bytes = match std::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            return Ok(Settings::fresh(UiLanguage::System.resolve()));
        }
        Err(e) => return Err(e),
    };
    if let Ok(json) = serde_json::from_slice::<Value>(&bytes) {
        if !supported(json.get("format")) {
            return Err(io::Error::other("unsupported settings format"));
        }
        if let Ok(settings) = parse_value(json, has_code) {
            return Ok(settings.sanitized());
        }
    }
    db::archive(path, ".broken")?;
    notices.push(StorageNotice::SettingsReset);
    Ok(Settings::default())
}
