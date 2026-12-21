use serde_json::json;

use super::*;

fn doc(value: Value) -> Map<String, Value> {
    serde_json::from_value(value).unwrap()
}

#[test]
fn nothing_is_saved_at_first() {
    let dir = tempfile::tempdir().unwrap();
    let conn = open(&dir.path().join("first-run")).unwrap();
    assert_eq!(read(&conn).unwrap(), None);
}

#[test]
fn settings_come_back_as_they_were_saved() {
    let dir = tempfile::tempdir().unwrap();
    let saved = doc(json!({
        "format": 4,
        "micLanguage": "en",
        "subtitleDisplay": { "fontSize": 40 },
        "people": [{ "id": "b", "names": { "ja": "び" } }, { "id": "a", "names": { "ja": "あ" } }],
        "words": [{ "id": "w1", "names": { "en": "gank" } }],
    }));
    write(&mut open(dir.path()).unwrap(), &saved).unwrap();
    // 開き直しても同じ。人と用語は、並べた順のまま
    assert_eq!(read(&open(dir.path()).unwrap()).unwrap(), Some(saved));
}

#[test]
fn saving_again_replaces_everything() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(dir.path()).unwrap();
    let before = doc(json!({ "format": 4, "micLanguage": "en", "people": [{ "id": "a" }] }));
    write(&mut conn, &before).unwrap();
    // 既定値に戻した項目と、消した人は残らない
    let after = doc(json!({ "format": 4 }));
    write(&mut conn, &after).unwrap();
    assert_eq!(read(&conn).unwrap(), Some(after));
}

#[test]
fn people_are_one_row_each() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(dir.path()).unwrap();
    let saved = doc(json!({ "format": 4, "people": [{ "id": "a" }, { "id": "b" }] }));
    write(&mut conn, &saved).unwrap();
    let ids: Vec<String> = conn
        .prepare("SELECT id FROM people ORDER BY position")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(ids, ["a", "b"]);
    let keys: i64 =
        (conn.query_row("SELECT COUNT(*) FROM settings", [], |row| row.get(0))).unwrap();
    assert_eq!(keys, 1);
}

use std::fs;

use crate::{
    settings::{self, SettingsPatch},
    store::Store,
    types::StorageNotice,
};

fn legacy(dir: &Path) -> Connection {
    let old = Connection::open(dir.join("stats.db")).unwrap();
    old.execute_batch(include_str!("test-0.14.sql")).unwrap();
    old.execute_batch(
        "INSERT INTO sessions VALUES (2, 100, 500, 1, 9, 2), (4, 100, 500, 1, 9, 2);
         INSERT INTO session_names VALUES (2, 'hero:7', 1), (4, 'hero:7', 1);
         INSERT INTO utterances VALUES (2, 101, 'ja', 9, 2), (4, 101, 'en', 9, 2);",
    )
    .unwrap();
    old
}

fn insert_v1(dir: &Path) {
    let conn = Connection::open(dir.join(FILE)).unwrap();
    conn.execute_batch(include_str!("v1.sql")).unwrap();
    conn.execute_batch(
        "PRAGMA user_version = 1;
         INSERT INTO settings VALUES ('format', '4');
         INSERT INTO sessions VALUES ('prev', 100, 500, 1, 9, 2);
         INSERT INTO session_names VALUES ('prev', 'hero:7', 1);
         INSERT INTO utterances VALUES ('prev', 101, 'ja', 9, 2);",
    )
    .unwrap();
}

#[test]
fn one_change_to_a_full_dictionary_only_writes_one_row() {
    let mut conn = in_memory();
    let mut saved = doc(json!({
        "format":4,
        "people":(0..50).map(|id| json!({"id":format!("p{id}")})).collect::<Vec<_>>(),
        "words":(0..100).map(|id| json!({"id":format!("w{id}"), "names":{"en":"Area"}})).collect::<Vec<_>>(),
    }));
    write(&mut conn, &saved).unwrap();
    let initial = conn.total_changes();
    assert_eq!(initial, 151);
    let mut after = saved.clone();
    after.insert("micLanguage".into(), "en".into());
    update(&mut conn, &saved, &after).unwrap();
    assert_eq!(conn.total_changes() - initial, 1);
    update(&mut conn, &after, &after).unwrap();
    assert_eq!(conn.total_changes() - initial, 1);
    saved = after.clone();
    after["words"][44]["names"]["en"] = "Lane".into();
    update(&mut conn, &saved, &after).unwrap();
    assert_eq!(conn.total_changes() - initial, 2);
    saved = after.clone();
    after["people"].as_array_mut().unwrap().swap(0, 1);
    after["words"].as_array_mut().unwrap().pop();
    after.remove("micLanguage");
    update(&mut conn, &saved, &after).unwrap();
    assert_eq!(conn.total_changes() - initial, 6);
    assert_eq!(read(&conn).unwrap(), Some(after));
}

#[test]
fn invalid_dictionary_edits_roll_back_the_whole_patch() {
    let mut conn = in_memory();
    let saved = doc(json!({"format":4,"people":[{"id":"p"}],"words":[{"id":"abc"}]}));
    write(&mut conn, &saved).unwrap();
    for words in [json!([{}]), json!([{"id":"a"},{"id":"a"}])] {
        let invalid = doc(json!({"format":4,"micLanguage":"en","words":words}));
        assert!(update(&mut conn, &saved, &invalid).is_err());
        assert_eq!(read(&conn).unwrap(), Some(saved.clone()));
    }
}

#[test]
fn version_one_renames_were_not_required_to_succeed() {
    let dir = tempfile::tempdir().unwrap();
    insert_v1(dir.path());
    let old = legacy(dir.path());
    // v1 にあるのは 1 回だけ。同時刻かつ同じ集計でも言語が違う回と、同じ内容の 2 回目は別。
    old.execute_batch(
        "INSERT INTO sessions VALUES (9, 100, 500, 1, 9, 2);
         INSERT INTO session_names VALUES (9, 'hero:7', 1);
         INSERT INTO utterances VALUES (9, 101, 'ja', 9, 2);",
    )
    .unwrap();
    drop(old);
    let data = settings::storage::open(dir.path(), || false).unwrap();
    assert!(data.notices.is_empty(), "{:?}", data.notices);
    assert_eq!(version(&data.conn).unwrap(), 2);
    assert_eq!(count(&data.conn, "sessions"), 3);
    assert_eq!(count(&data.conn, "utterances WHERE lang = 'en'"), 1);
    assert_eq!(count(&data.conn, "utterances WHERE lang = 'ja'"), 2);
    assert_eq!(count(&data.conn, "session_names"), 3);
}

fn count(conn: &Connection, source: &str) -> u32 {
    conn.query_row(&format!("SELECT count(*) FROM {source}"), [], |row| {
        row.get(0)
    })
    .unwrap()
}

#[test]
fn version_one_does_not_reimport_an_archived_file_after_its_return() {
    let dir = tempfile::tempdir().unwrap();
    insert_v1(dir.path());
    drop(legacy(dir.path()));
    fs::rename(
        dir.path().join("stats.db"),
        dir.path().join("stats.db.migrated"),
    )
    .unwrap();
    let mut conn = open(dir.path()).unwrap();
    fs::rename(
        dir.path().join("stats.db.migrated"),
        dir.path().join("stats.db"),
    )
    .unwrap();
    assert!(!move_stats(&mut conn, dir.path()).unwrap());
    assert_eq!(count(&conn, "sessions"), 1);
}

#[test]
fn an_interrupted_migration_leaves_the_previous_schema_and_all_data() {
    let dir = tempfile::tempdir().unwrap();
    insert_v1(dir.path());
    let path = dir.path().join(FILE);
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("CREATE TABLE legacy_imports (source TEXT);")
        .unwrap();
    drop(conn);
    assert!(settings::storage::open(dir.path(), || false).is_err());
    for name in [FILE, "data.db.backup"] {
        let conn = Connection::open(dir.path().join(name)).unwrap();
        assert_eq!(version(&conn).unwrap(), 1);
        assert_eq!(count(&conn, "sessions"), 1);
    }
    assert!(!dir.path().join("data.db.broken").exists());
    let conn = Connection::open(&path).unwrap();
    conn.execute_batch("DROP TABLE legacy_imports;").unwrap();
    drop(conn);
    let conn = settings::storage::open(dir.path(), || false).unwrap().conn;
    assert_eq!(version(&conn).unwrap(), SCHEMA);
    assert_eq!(count(&conn, "sessions"), 1);
}

#[test]
fn incomplete_statistics_stay_in_place_until_a_complete_retry() {
    let dir = tempfile::tempdir().unwrap();
    let old = legacy(dir.path());
    old.execute_batch(
        "PRAGMA foreign_keys = OFF; INSERT INTO utterances VALUES (5, 200, 'ja', 3, 1);",
    )
    .unwrap();
    drop(old);
    let mut first = settings::storage::open(dir.path(), || false).unwrap();
    assert_eq!(first.notices, [StorageNotice::StatisticsPending]);
    assert_eq!(count(&first.conn, "sessions"), 0);
    assert_eq!(count(&first.conn, "legacy_imports"), 0);
    let file = dir.path().join("stats.db");
    assert!(file.exists());
    let old = Connection::open(file).unwrap();
    old.execute_batch("INSERT INTO sessions VALUES (5, 200, 250, 1, 3, 1);")
        .unwrap();
    drop(old);
    assert!(move_stats(&mut first.conn, dir.path()).unwrap());
    assert_eq!(count(&first.conn, "sessions"), 3);
    assert_eq!(count(&first.conn, "utterances"), 3);
    assert_eq!(count(&first.conn, "legacy_imports"), 1);
}

#[test]
fn importing_same_time_sessions_and_restarting_never_undoes_a_deletion() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("配信 'Δ' 🎤");
    fs::create_dir(&dir).unwrap();
    drop(legacy(&dir));
    let month: String = Connection::open_in_memory()
        .unwrap()
        .query_row("SELECT strftime('%Y-%m','now')", [], |r| r.get(0))
        .unwrap();
    let usage = json!({"months":{(month):{"batch":{"seconds":67.5,"usd":0.37}}}})
        .to_string()
        .into_bytes();
    fs::write(dir.join("usage.json"), &usage).unwrap();
    fs::write(
        dir.join("settings.json"),
        json!({
            "format":4, "micLanguage":"en", "translateTo":["ja","ko"], "transcriptionEnabled":true,
            "people":[{"id":"ivy","me":true,"names":{"ja":"あい","en":"Ivy"},"aliases":["Ives"]}],
            "words":[{"id":"g","names":{"en":"Green","ja":"緑"}}],
        })
        .to_string(),
    )
    .unwrap();
    let store = Store::open(dir.clone());
    assert!(store.storage_notices().is_none());
    let settings = store.saved();
    assert!(settings.transcription_enabled);
    assert_eq!(settings.people[0].aliases, ["Ives"]);
    assert_eq!(settings.words[0].names["ja"], "緑");
    assert_eq!(settings.translate_to, ["ja", "ko"]);
    assert_eq!(store.tally().view().sessions.len(), 2);
    assert_eq!(
        store.meter().watch().borrow().month[&crate::usage::Use::Batch].usd,
        0.37
    );
    assert_eq!(fs::read(dir.join("usage.json")).unwrap(), usage);
    for name in [
        "stats.db.migrated",
        "settings.json.migrated",
        "data.db.backup",
    ] {
        assert!(dir.join(name).exists());
    }
    fs::copy(dir.join("stats.db.migrated"), dir.join("stats.db")).unwrap();
    store.tally().forget(None).unwrap();
    assert!(store.tally().view().sessions.is_empty());
    drop(store);
    fs::write(dir.join(FILE), "truncated").unwrap();
    let restored = Store::open(dir.clone());
    assert_eq!(
        restored.storage_notices(),
        Some(vec![StorageNotice::Restored])
    );
    let mut stopped = settings.clone();
    stopped.transcription_enabled = false;
    assert_eq!(restored.saved(), stopped);
    assert!(restored.tally().view().sessions.is_empty());
    drop(restored);
    assert_eq!(Store::open(dir).saved(), stopped);
}

#[test]
fn unrelated_changes_preserve_newer_fields_and_unreadable_rows() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = open(dir.path()).unwrap();
    write(&mut conn, &doc(json!({"format":4,"futureOption":34}))).unwrap();
    conn.execute("INSERT INTO people VALUES ('broken',0,'{')", [])
        .unwrap();
    let app = Store::open(dir.path().to_owned());
    assert_eq!(
        app.storage_notices(),
        Some(vec![StorageNotice::BackupUnavailable])
    );
    app.update_settings(SettingsPatch {
        mic_device: Some("USB".into()),
        ..Default::default()
    })
    .unwrap();
    let doc = read(&conn).unwrap().unwrap();
    assert_eq!(doc["futureOption"], 34);
    assert_eq!(doc["micDevice"], "USB");
    assert_eq!(count(&conn, "people WHERE value = '{'"), 1);
}
