use std::fs;

use serde_json::json;

use super::*;
use crate::{
    db,
    settings::{self, SettingsPatch},
    store::Store,
    types::TranscriptionError,
};

fn populated(dir: &Path) -> Connection {
    let mut conn = db::open(dir).unwrap();
    let doc = json!({"format":4, "micDevice":"USB"});
    db::write(&mut conn, doc.as_object().unwrap()).unwrap();
    save(&conn, dir).unwrap();
    conn
}

fn restored(dir: &Path) {
    let app = Store::open(dir.to_owned());
    assert_eq!(app.storage_notices(), Some(vec![StorageNotice::Restored]));
    assert_eq!(app.saved().mic_device.as_deref(), Some("USB"));
}

#[test]
fn snapshots_include_committed_wal_and_ignore_in_flight_writes() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = populated(dir.path());
    conn.execute_batch("PRAGMA wal_autocheckpoint=0; PRAGMA wal_checkpoint(TRUNCATE);")
        .unwrap();
    conn.execute("INSERT INTO sessions VALUES ('one', 10, 20, 1, 5, 1)", [])
        .unwrap();
    assert!(dir.path().join("data.db-wal").metadata().unwrap().len() > 0);
    let tx = conn.transaction().unwrap();
    tx.execute("INSERT INTO sessions VALUES ('two', 20, 30, 1, 2, 1)", [])
        .unwrap();
    save(&reader(&dir.path().join(FILE)).unwrap(), dir.path()).unwrap();
    let backup = reader(&dir.path().join(BACKUP)).unwrap();
    let ids: String = backup
        .query_row("SELECT group_concat(id) FROM sessions", [], |r| r.get(0))
        .unwrap();
    assert_eq!(ids, "one");
    let mode: String = backup
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .unwrap();
    assert_eq!(mode, "delete");
    assert!(!dir.path().join("data.db.backup-wal").exists());
}

#[test]
fn a_bad_row_does_not_replace_the_last_good_backup() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    let bytes = fs::read(dir.path().join(BACKUP)).unwrap();
    let backups = Backups::new(dir.path());
    conn.execute("INSERT INTO settings VALUES ('bad','[')", [])
        .unwrap();
    backups.refresh(&conn);
    assert!(backups.failed());
    assert_eq!(fs::read(dir.path().join(BACKUP)).unwrap(), bytes);
    conn.execute("DELETE FROM settings WHERE key='bad'", [])
        .unwrap();
    backups.refresh(&conn);
    assert!(!backups.failed());
    assert!(
        !fs::read_dir(dir.path()).unwrap().any(|e| e
            .unwrap()
            .path()
            .extension()
            .is_some_and(|e| e == "tmp"))
    );
}

#[test]
fn mismatched_dictionary_ids_cannot_replace_a_verified_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    let before = fs::read(dir.path().join(BACKUP)).unwrap();
    for table in db::LISTS {
        conn.execute(
            &format!("INSERT INTO {table} VALUES ('a',0,?1)"),
            [r#"{"id":"b"}"#],
        )
        .unwrap();
        assert!(save(&conn, dir.path()).is_err());
        assert_eq!(fs::read(dir.path().join(BACKUP)).unwrap(), before);
        conn.execute(&format!("DELETE FROM {table}"), []).unwrap();
    }
}

#[test]
fn an_exclusive_lock_is_not_a_reason_to_replace_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(FILE);
    let conn = populated(dir.path());
    conn.execute_batch("PRAGMA journal_mode=DELETE; BEGIN EXCLUSIVE;")
        .unwrap();
    let bytes = fs::read(&path).unwrap();
    let locked = reader(&path).unwrap();
    locked.busy_timeout(Duration::ZERO).unwrap();
    let error = healthy(&locked).unwrap_err();
    assert!(!damaged(&error));
    assert_eq!(
        error
            .downcast_ref::<rusqlite::Error>()
            .unwrap()
            .sqlite_error_code(),
        Some(ErrorCode::DatabaseBusy)
    );
    assert_eq!(fs::read(&path).unwrap(), bytes);
    assert!(!dir.path().join("data.db.broken").exists());
    conn.execute_batch("ROLLBACK").unwrap();
    assert!(healthy(&locked).unwrap());
}

#[test]
fn missing_truncated_and_repeatedly_damaged_database_restore_from_verified_copy() {
    let dir = tempfile::tempdir().unwrap();
    let db = dir.path().join(FILE);
    drop(populated(dir.path()));
    fs::remove_file(&db).unwrap();
    restored(dir.path());
    fs::write(&db, "").unwrap();
    restored(dir.path());
    fs::write(&db, "defective").unwrap();
    restored(dir.path());
    assert_eq!(fs::read(dir.path().join("data.db.broken")).unwrap(), b"");
    assert_eq!(
        fs::read(dir.path().join("data.db.broken.1")).unwrap(),
        b"defective"
    );
}

#[test]
fn full_wal_can_repair_a_damaged_header_without_losing_more_recent_settings() {
    let original = tempfile::tempdir().unwrap();
    let mut conn = populated(original.path());
    let current = json!({"format":4,"micDevice":"Latest","transcriptionEnabled":true});
    db::write(&mut conn, current.as_object().unwrap()).unwrap();
    conn.execute(
        "INSERT INTO sessions VALUES ('recent', 10, 20, 1, 5, 1)",
        [],
    )
    .unwrap();
    // 失敗時のファイル一式を別のディレクトリに再現し、開いた接続は複製しない。
    for (size, backup) in [(0, false), (0, true), (1, true), (33, true), (4096, false)] {
        let target = tempfile::tempdir().unwrap();
        let dir = target.path();
        fs::write(dir.join(FILE), vec![b'x'; size]).unwrap();
        fs::copy(original.path().join("data.db-wal"), dir.join("data.db-wal")).unwrap();
        if backup {
            fs::copy(original.path().join(BACKUP), dir.join(BACKUP)).unwrap();
        }
        let app = Store::open(dir.to_owned());
        assert_eq!(app.storage_notices(), Some(vec![StorageNotice::Recovered]));
        assert_eq!(app.saved().mic_device.as_deref(), Some("Latest"));
        assert!(!app.saved().transcription_enabled);
        assert_eq!(app.tally().view().sessions.len(), 1);
        assert_eq!(
            fs::read(dir.join("data.db.broken")).unwrap(),
            vec![b'x'; size]
        );
        assert_eq!(
            fs::read(dir.join("data.db.broken-wal")).unwrap(),
            fs::read(original.path().join("data.db-wal")).unwrap()
        );
        assert!(intact_header(&dir.join(FILE)).unwrap());
        drop(app);
        let clean = Store::open(dir.to_owned());
        assert_eq!(clean.storage_notices(), None);
        assert!(!clean.saved().transcription_enabled);
    }
}

#[test]
fn an_incomplete_wal_cannot_replace_the_last_good_backup() {
    let original = tempfile::tempdir().unwrap();
    let conn = populated(original.path());
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
        .unwrap();
    conn.execute(
        "UPDATE settings SET value = ?1 WHERE key = 'micDevice'",
        [r#""Unrecoverable""#],
    )
    .unwrap();
    let target = tempfile::tempdir().unwrap();
    let dir = target.path();
    fs::write(dir.join(FILE), "").unwrap();
    for name in [BACKUP, "data.db-wal"] {
        fs::copy(original.path().join(name), dir.join(name)).unwrap();
    }
    restored(dir);
    assert_eq!(fs::metadata(dir.join("data.db.broken")).unwrap().len(), 0);
    assert!(dir.join("data.db.broken-wal").is_file());
}

#[test]
fn group_of_sidecars_never_overwrites_an_older_group() {
    let dir = tempfile::tempdir().unwrap();
    fs::write(dir.path().join("data.db.broken-wal"), "previous").unwrap();
    let tails = ["", "-wal", "-shm", "-journal"];
    for tail in tails {
        fs::write(dir.path().join(format!("data.db{tail}")), tail).unwrap();
    }
    let mut notices = vec![];
    prepare(dir.path(), &mut notices).unwrap();
    assert_eq!(notices, [StorageNotice::Reset]);
    for tail in tails {
        assert_eq!(
            fs::read(dir.path().join(format!("data.db.broken.1{tail}"))).unwrap(),
            tail.as_bytes()
        );
    }
    assert_eq!(
        fs::read(dir.path().join("data.db.broken-wal")).unwrap(),
        b"previous"
    );
    fs::write(dir.path().join("data.db-wal"), "lost").unwrap();
    prepare(dir.path(), &mut vec![]).unwrap();
    assert_eq!(
        fs::read(dir.path().join("data.db-wal.broken")).unwrap(),
        b"lost"
    );
}

#[test]
fn damaged_primary_and_unusable_backup_stay_intact_even_after_editing() {
    for backup in ["broken", "newer", "newer-format", "incomplete"] {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(FILE);
        let copy = dir.path().join(BACKUP);
        drop(populated(dir.path()));
        match backup {
            "broken" => fs::write(&copy, "also broken").unwrap(),
            "newer" => Connection::open(&copy)
                .unwrap()
                .pragma_update(None, "user_version", 999)
                .unwrap(),
            "newer-format" => Connection::open(&copy)
                .unwrap()
                .execute_batch("UPDATE settings SET value='999' WHERE key='format'")
                .unwrap(),
            _ => Connection::open(&copy)
                .unwrap()
                .execute_batch("DROP TABLE utterances")
                .unwrap(),
        }
        fs::write(&path, "invalid database").unwrap();
        let original = fs::read(&copy).unwrap();
        let store = Store::open(dir.path().to_owned());
        assert!(store.panel_settings().2.is_some(), "{backup}");
        store
            .update_settings(SettingsPatch {
                mic_device: Some("Other".into()),
                ..Default::default()
            })
            .unwrap();
        store.tally().forget(None).unwrap();
        drop(store);
        assert_eq!(fs::read(&copy).unwrap(), original);
        assert_eq!(fs::read(&path).unwrap(), b"invalid database");
        assert!(!dir.path().join("data.db.broken").exists());
    }
}

#[test]
fn future_versions_never_get_replaced_by_an_older_backup() {
    for statement in [
        "PRAGMA user_version=999",
        "UPDATE settings SET value='999' WHERE key='format'",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let conn = populated(dir.path());
        conn.execute_batch(statement).unwrap();
        drop(conn);
        let path = dir.path().join(FILE);
        let bytes = fs::read(&path).unwrap();
        let app = Store::open(dir.path().to_owned());
        assert!(app.panel_settings().2.is_some());
        assert_eq!(fs::read(&path).unwrap(), bytes);
        assert!(!dir.path().join("data.db.broken").exists());
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(settings::FILE);
    fs::write(&path, r#"{"format":999}"#).unwrap();
    assert!(settings::load(dir.path(), || false).is_err());
    assert_eq!(fs::read(&path).unwrap(), br#"{"format":999}"#);
}

#[test]
fn microphone_stop_survives_a_failed_write_and_restart() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    let app = Store::open(dir.path().to_owned());
    let toggle = |on| SettingsPatch {
        transcription_enabled: Some(on),
        ..Default::default()
    };
    app.update_settings(toggle(true)).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER reject BEFORE DELETE ON settings
            WHEN old.key='transcriptionEnabled' BEGIN SELECT RAISE(ABORT,'cannot write'); END;",
    )
    .unwrap();
    let watch = app.watch_settings();
    let stopped = app.update_settings(toggle(false));
    assert!(
        !watch.borrow().transcription_enabled,
        "the capture task must be stopped"
    );
    assert!(!stopped.unwrap().transcription_enabled);
    assert_eq!(
        app.storage_notices(),
        Some(vec![StorageNotice::StopPending])
    );
    assert!(dir.path().join("stop-requested").is_file());
    assert_eq!(
        db::read(&conn).unwrap().unwrap()["transcriptionEnabled"],
        true
    );
    drop(app);

    let reopened = Store::open(dir.path().to_owned());
    assert!(!reopened.saved().transcription_enabled);
    assert_eq!(reopened.saved().mic_device.as_deref(), Some("USB"));
    assert!(reopened.update_settings(toggle(true)).is_err());
    assert!(!reopened.saved().transcription_enabled);
    assert_eq!(
        reopened.storage_notices(),
        Some(vec![StorageNotice::StopPending])
    );
    conn.execute_batch("DROP TRIGGER reject").unwrap();
    reopened.update_settings(SettingsPatch::default()).unwrap();
    assert!(
        db::read(&conn)
            .unwrap()
            .unwrap()
            .get("transcriptionEnabled")
            .is_none()
    );
    assert_eq!(reopened.storage_notices(), None);
    assert!(!dir.path().join("stop-requested").exists());
    reopened.update_settings(toggle(true)).unwrap();
    drop(reopened);
    assert!(
        Store::open(dir.path().to_owned())
            .saved()
            .transcription_enabled
    );
}

#[test]
fn pending_stop_is_retried_on_clean_exit_and_on_startup() {
    for shutdown in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let conn = populated(dir.path());
        let app = Store::open(dir.path().to_owned());
        app.update_settings(SettingsPatch {
            transcription_enabled: Some(true),
            ..Default::default()
        })
        .unwrap();
        conn.execute_batch(
            "CREATE TRIGGER reject BEFORE DELETE ON settings
            BEGIN SELECT RAISE(ABORT, 'full'); END;",
        )
        .unwrap();
        // 停止と同時に届いた他の変更は、保存に失敗したら反映しない。
        assert!(
            app.update_settings(SettingsPatch {
                transcription_enabled: Some(false),
                mic_device: Some("Other".into()),
                ..Default::default()
            })
            .is_err()
        );
        assert!(!app.saved().transcription_enabled);
        assert_eq!(app.saved().mic_device.as_deref(), Some("USB"));
        conn.execute_batch("DROP TRIGGER reject").unwrap();
        if shutdown {
            app.flush_backup();
            assert!(!dir.path().join("stop-requested").exists());
        }
        drop(app);
        let reopened = Store::open(dir.path().to_owned());
        assert!(!reopened.saved().transcription_enabled);
        assert_eq!(reopened.storage_notices(), None);
        assert!(!dir.path().join("stop-requested").exists());
        assert!(
            db::read(&conn)
                .unwrap()
                .unwrap()
                .get("transcriptionEnabled")
                .is_none()
        );
    }
}

#[test]
fn failed_save_changes_neither_active_settings_nor_the_next_diff() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    let app = Store::open(dir.path().to_owned());
    let error = TranscriptionError::BetaLimit;
    assert!(app.fall_back(&error, false));
    let previous = app.panel_settings();
    let failed = || SettingsPatch {
        mic_device: Some("Wireless".into()),
        ..Default::default()
    };
    conn.execute_batch(
        "CREATE TRIGGER reject BEFORE UPDATE ON settings
                        BEGIN SELECT RAISE(ABORT,'cannot write'); END;",
    )
    .unwrap();
    let watch = app.watch_settings();
    assert!(app.update_settings(failed()).is_err());
    assert_eq!(app.panel_settings(), previous);
    assert_eq!(app.fallback(), Some(error));
    assert!(!watch.has_changed().unwrap());
    conn.execute_batch("DROP TRIGGER reject;").unwrap();
    app.update_settings(failed()).unwrap();
    assert_eq!(app.panel_settings().1, 1);
    assert!(app.fallback().is_none());
    assert_eq!(db::read(&conn).unwrap().unwrap()["micDevice"], "Wireless");
}

#[test]
fn forgetting_aborts_if_the_previous_copy_cannot_be_retired() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    conn.execute("INSERT INTO sessions VALUES ('s', 10, 20, 1, 5, 1)", [])
        .unwrap();
    let app = Store::open(dir.path().to_owned());
    let backup = dir.path().join(BACKUP);
    fs::remove_file(&backup).unwrap();
    fs::create_dir(&backup).unwrap();
    assert!(app.tally().forget(None).is_err());
    assert_eq!(app.tally().view().sessions.len(), 1);
    fs::remove_dir(&backup).unwrap();
    app.tally().forget(None).unwrap();
    assert!(app.tally().view().sessions.is_empty());
    assert!(backup.is_file());
}

#[test]
fn shutdown_flushes_recent_changes_and_keeps_the_last_good_snapshot_on_failure() {
    let dir = tempfile::tempdir().unwrap();
    let app = Store::open(dir.path().to_owned());
    let mut failed = app.backups().unwrap().failures();
    let set = |name: &str| {
        app.update_settings(SettingsPatch {
            mic_device: Some(name.into()),
            ..Default::default()
        })
        .unwrap();
    };
    set("A");
    set("B");
    set("USB");
    assert!(!dir.path().join(BACKUP).exists());
    app.flush_backup();
    assert!(!failed.has_changed().unwrap());
    let check = || reader(&dir.path().join(BACKUP)).unwrap();
    assert_eq!(db::read(&check()).unwrap().unwrap()["micDevice"], "USB");
    let conn = db::open(dir.path()).unwrap();
    conn.execute("INSERT INTO settings VALUES ('bad','[')", [])
        .unwrap();
    set("Newest");
    app.flush_backup();
    assert!(*failed.borrow_and_update());
    assert_eq!(
        app.storage_notices(),
        Some(vec![StorageNotice::BackupUnavailable])
    );
    assert_eq!(db::read(&check()).unwrap().unwrap()["micDevice"], "USB");
    conn.execute("DELETE FROM settings WHERE key='bad'", [])
        .unwrap();
    app.flush_backup();
    assert!(!*failed.borrow_and_update());
    assert!(app.storage_notices().is_none());
    assert_eq!(db::read(&check()).unwrap().unwrap()["micDevice"], "Newest");
}

#[test]
fn a_crash_just_after_installing_a_backup_cannot_reopen_the_microphone() {
    let dir = tempfile::tempdir().unwrap();
    let conn = populated(dir.path());
    conn.execute(
        "INSERT INTO settings VALUES ('transcriptionEnabled','true')",
        [],
    )
    .unwrap();
    save(&conn, dir.path()).unwrap();
    drop(conn);
    fs::write(dir.path().join(FILE), "damaged").unwrap();
    prepare(dir.path(), &mut vec![]).unwrap();
    // ここで終了。何も読み込まないまま次の起動を迎える。
    let copy = reader(&dir.path().join(BACKUP)).unwrap();
    assert_eq!(
        db::read(&copy).unwrap().unwrap()["transcriptionEnabled"],
        true
    );
    drop(copy);
    let app = Store::open(dir.path().to_owned());
    assert!(!app.saved().transcription_enabled);
    assert_eq!(app.saved().mic_device.as_deref(), Some("USB"));
}
