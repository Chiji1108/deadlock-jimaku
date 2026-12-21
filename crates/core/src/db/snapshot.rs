//! SQLite のバックアップ。稼働中の WAL も含む一貫したコピーを作り、検査が済むまで前回の控えを残す。
//! 破損の判定と復旧は、他の接続を開く前の起動時だけ行う。

use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, ErrorCode, OpenFlags};
use tempfile::TempPath;
use tokio::sync::{Notify, watch};

use super::{FILE, legacy::archive};
use crate::types::StorageNotice;

const BACKUP: &str = "data.db.backup";

fn reader(path: &Path) -> Result<Connection> {
    Ok(Connection::open_with_flags(
        path,
        OpenFlags::SQLITE_OPEN_READ_ONLY,
    )?)
}

fn healthy(conn: &Connection) -> Result<bool> {
    let version = super::version(conn)?;
    // 結果の文字列は、行の中身を含む可能性があるので記録しない。
    let check: String = conn.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if check != "ok" {
        return Ok(false);
    }
    // スキーマの違いだけで破損とみなさない。空の DB か、既知の設定を持つ DB だけを開く。
    if version == 0
        && !conn
            .prepare("SELECT 1 FROM sqlite_schema WHERE type='table'")?
            .exists([])?
    {
        return Ok(true);
    }
    let format: Option<u32> = conn.query_row(
        "SELECT max(json_extract(value, '$')) FROM settings WHERE key='format' AND json_valid(value)",
        [], |row| row.get(0),
    )?;
    ensure!(
        format.is_none_or(|f| f <= crate::settings::FORMAT),
        "unsupported settings format"
    );
    if version > 0 {
        for table in ["people", "words"] {
            conn.prepare(&format!("SELECT id, position, value FROM {table} LIMIT 0"))?;
        }
        conn.prepare(
            "SELECT id, started_at, ended_at, utterances, characters, words FROM sessions LIMIT 0",
        )?;
        conn.prepare("SELECT session_id, ref, count FROM session_names LIMIT 0")?;
        conn.prepare(
            "SELECT session_id, started_at, lang, characters, words FROM utterances LIMIT 0",
        )?;
    }
    if version >= 2 {
        conn.prepare("SELECT source FROM legacy_imports LIMIT 0")?;
    }
    Ok(true)
}

fn damaged(err: &anyhow::Error) -> bool {
    matches!(
        err.downcast_ref::<rusqlite::Error>()
            .and_then(|e| e.sqlite_error_code()),
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
    )
}

/// 置き換えの前に、元の DB と同じディレクトリで読み直す。コピー単体で開けるように WAL を残さない。
fn copy_verified(source: &Connection, dir: &Path) -> Result<TempPath> {
    let temp = tempfile::Builder::new()
        .prefix("jimaku-")
        .suffix(".db.tmp")
        .tempfile_in(dir)?
        .into_temp_path();
    source.backup(rusqlite::MAIN_DB, &temp, rusqlite::backup::NO_PROGRESS)?;
    {
        let check = Connection::open(&temp)?;
        check.pragma_update(None, "journal_mode", "DELETE")?;
        ensure!(healthy(&check)?, "inconsistent SQLite snapshot");
        ensure!(
            !check.prepare("PRAGMA foreign_key_check")?.exists([])?,
            "incomplete SQLite snapshot"
        );
        if super::version(&check)? > 0 {
            // 壊れた行を既定値に読み替えた状態で正常なバックアップを上書きしない。
            ensure!(
                !check
                    .prepare("SELECT 1 FROM settings WHERE NOT json_valid(value)")?
                    .exists([])?,
                "invalid JSON in SQLite snapshot"
            );
            for table in super::LISTS {
                let invalid = format!(
                    "SELECT 1 FROM {table} WHERE NOT json_valid(value)
                       OR id = '' OR json_extract(value, '$.id') IS NOT id"
                );
                ensure!(
                    !check.prepare(&invalid)?.exists([])?,
                    "invalid dictionary entry in SQLite snapshot"
                );
            }
        }
    }
    std::fs::OpenOptions::new()
        .write(true)
        .open(&temp)?
        .sync_all()?;
    Ok(temp)
}

fn save(conn: &Connection, dir: &Path) -> Result<()> {
    copy_verified(conn, dir)?.persist(dir.join(BACKUP))?;
    Ok(())
}

/// WAL が全ページを持っていると、本体が切り詰められていても quick_check は成功する。
/// SQLite の接続を開く前に、本体が正しい署名とページ単位の長さを持つかも確認する。
/// https://www.sqlite.org/fileformat.html#the_database_header
fn intact_header(path: &Path) -> std::io::Result<bool> {
    let mut file = std::fs::File::open(path)?;
    let len = file.metadata()?.len();
    // SQLite の最小ページは 512 バイト。ヘッダーには固定の 16 バイトの署名がある。
    if len < 512 || !len.is_multiple_of(512) {
        return Ok(false);
    }
    let mut signature = [0; 16];
    file.read_exact(&mut signature)?;
    Ok(&signature == b"SQLite format 3\0")
}

/// 本体のヘッダーが読めない場合、SQLite に開かせるだけで不完全な付属ファイルが
/// 消えることがある。退避用の原本は開かず、同じフォルダー内の複製でだけ回復を試す。
/// 共有メモリの索引 (-shm) はコピーせず、SQLite に WAL から再構築させる。
fn damaged_files(dir: &Path) -> Result<tempfile::TempDir> {
    let scratch = tempfile::Builder::new()
        .prefix("jimaku-recovery-")
        .tempdir_in(dir)?;
    for name in [FILE, "data.db-wal", "data.db-journal"] {
        let source = dir.join(name);
        if source.try_exists()? {
            let target = scratch.path().join(name);
            let size = std::fs::copy(source, &target)?;
            // SQLite は空ファイルを開くと WAL を無視する。複製だけ最小ページ長まで
            // ゼロで延ばす。WAL に先頭ページを含む全データがあれば、検査を通せる。
            if name == FILE && size < 512 && dir.join("data.db-wal").try_exists()? {
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(target)?
                    .set_len(512)?;
            }
        }
    }
    Ok(scratch)
}

/// 入れ替え直後に強制終了しても、次の起動で古い配信のマイクが開かないようにする。
/// 復旧元は変更せず、停止にしたコピーだけを復元する。
fn recovery_copy(source: &Connection, dir: &Path) -> Result<TempPath> {
    ensure!(
        super::version(source)? != 0
            || source.table_exists(Some(rusqlite::MAIN_DB), c"settings")?,
        "unrecognized database backup"
    );
    let temp = copy_verified(source, dir)?;
    let staged = Connection::open(&temp)?;
    staged.execute("DELETE FROM settings WHERE key='transcriptionEnabled'", [])?;
    Ok(temp)
}

/// 移行・復旧後と初めてのバックアップだけ、起動中に控えを作る。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum InitialBackup {
    Now,
    Background,
}

/// 別の処理がロック中、権限不足、新しい版のファイル、ディスクの空き不足の場合は何も退避しない。
pub(crate) fn prepare(dir: &Path, notices: &mut Vec<StorageNotice>) -> Result<InitialBackup> {
    let path = dir.join(FILE);
    let backup = dir.join(BACKUP);
    let exists = path.try_exists()?;
    let mut staged = None;
    if exists {
        let intact = intact_header(&path)?;
        let scratch = (!intact).then(|| damaged_files(dir)).transpose()?;
        let inspected = match &scratch {
            // 中断したトランザクションのロールバックも、複製なら書き込みを許可できる。
            Some(copy) => Connection::open_with_flags(
                copy.path().join(FILE),
                OpenFlags::SQLITE_OPEN_READ_WRITE,
            )
            .map_err(anyhow::Error::from),
            None => reader(&path),
        }
        .and_then(|conn| Ok((healthy(&conn)?, conn)));
        match inspected {
            Ok((true, conn)) if intact => {
                if super::version(&conn)? < super::SCHEMA
                    && conn.table_exists(Some(rusqlite::MAIN_DB), c"settings")?
                {
                    save(&conn, dir).context("could not back up the previous database")?;
                    return Ok(InitialBackup::Now);
                }
                return Ok(if backup.is_file() {
                    InitialBackup::Background
                } else {
                    InitialBackup::Now
                });
            }
            Ok((true, conn)) if conn.table_exists(Some(rusqlite::MAIN_DB), c"settings")? => {
                // 退避前に WAL を含む最新の確定内容を取り出せる。古い控えに巻き戻さない。
                staged = Some((recovery_copy(&conn, dir)?, StorageNotice::Recovered));
            }
            Err(e) if !damaged(&e) => return Err(e),
            _ => {}
        }
    }
    let available = backup.try_exists()?;
    let sidecars = ["data.db-wal", "data.db-shm", "data.db-journal"];
    if !exists && !available && !sidecars.iter().any(|name| dir.join(name).exists()) {
        return Ok(InitialBackup::Now);
    }
    // 復旧元が読めなければ、どちらもそのまま残す。ディスクが一杯でも次回やり直せる。
    if staged.is_none() && available {
        let temp =
            recovery_copy(&reader(&backup)?, dir).context("could not restore data.db.backup")?;
        staged = Some((temp, StorageNotice::Restored));
    }
    if exists {
        archive(&path, ".broken")?;
    } else {
        // 本体がないまま WAL だけ残っても別の DB に適用しない。
        for name in sidecars {
            let side = dir.join(name);
            if side.try_exists()? {
                archive(&side, ".broken")?;
            }
        }
    }
    if let Some((temp, notice)) = staged {
        temp.persist_noclobber(path)?;
        notices.push(notice);
    } else {
        notices.push(StorageNotice::Reset);
    }
    Ok(InitialBackup::Now)
}

/// 設定変更はまとめて控えを作る。録音や字幕処理のスレッドでファイルをコピーしない。
pub(crate) struct Backups {
    dir: PathBuf,
    guard: Mutex<()>,
    requested: Notify,
    queued: AtomicBool,
    dirty: AtomicBool,
    failed: watch::Sender<bool>,
}

impl Backups {
    pub(crate) fn new(dir: &Path) -> Self {
        Self {
            dir: dir.to_owned(),
            guard: Mutex::new(()),
            requested: Notify::new(),
            queued: AtomicBool::new(false),
            dirty: AtomicBool::new(false),
            failed: watch::Sender::new(false),
        }
    }

    pub(crate) fn failed(&self) -> bool {
        *self.failed.borrow()
    }

    pub(crate) fn failures(&self) -> watch::Receiver<bool> {
        self.failed.subscribe()
    }

    pub(crate) fn mark_changed(&self) {
        self.dirty.store(true, Ordering::Release);
    }

    pub(crate) fn request(&self) {
        self.mark_changed();
        if !self.queued.swap(true, Ordering::AcqRel) {
            self.requested.notify_one();
        }
    }

    /// アプリ終了時にも、直近の設定・統計を待ち時間なしで控えに反映する。
    pub(crate) fn flush(&self) {
        let _guard = self.guard.lock().unwrap();
        if self.dirty.swap(false, Ordering::AcqRel) || self.failed() {
            self.record(reader(&self.dir.join(FILE)).and_then(|conn| save(&conn, &self.dir)));
        }
    }

    pub(crate) fn refresh(&self, conn: &Connection) {
        let _guard = self.guard.lock().unwrap();
        self.record(save(conn, &self.dir));
    }

    fn record(&self, result: Result<()>) {
        self.failed.send_if_modified(|failed| {
            let changed = *failed != result.is_err();
            *failed = result.is_err();
            changed
        });
        if let Err(e) = result {
            tracing::warn!("could not refresh database backup: {e:#}");
        }
    }

    /// 利用者が明示的に消した統計を次の復旧で戻さない。消す前に古い控えを無効にする。
    pub(crate) fn forget<T>(
        &self,
        conn: &Connection,
        delete: impl FnOnce() -> rusqlite::Result<T>,
    ) -> Result<T> {
        let _guard = self.guard.lock().unwrap();
        match std::fs::remove_file(self.dir.join(BACKUP)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            other => other?,
        }
        let result = delete();
        self.dirty.store(false, Ordering::Release);
        self.record(save(conn, &self.dir));
        Ok(result?)
    }

    pub(crate) async fn run(self: std::sync::Arc<Self>) {
        loop {
            self.requested.notified().await;
            tokio::time::sleep(Duration::from_secs(10)).await;
            self.queued.store(false, Ordering::Release);
            let backups = self.clone();
            if let Err(error) = tokio::task::spawn_blocking(move || backups.flush()).await {
                tracing::warn!("database backup worker: {error}");
            }
        }
    }
}
#[cfg(test)]
mod tests;
