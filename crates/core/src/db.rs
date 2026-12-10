//! 手元のデータ（`{データディレクトリ}/data.db`。SQLite）。設定、人の辞書、自分の用語（DESIGN.md 5 章）と、
//! 統計（[`crate::stats`]）を持つ。
//!
//! 設定は項目ごとに 1 行、人と用語は 1 件ごとに 1 行。値は JSON のまま入れる（項目を足すたびに表を変えない）。
//! 行に分けるのは、PC の間で同期するとき（計画。DESIGN.md 5 章）に、やりとりする単位と保存する単位を同じにするため。

use std::path::Path;

use rusqlite::{Connection, params};
use serde_json::{Map, Value};

pub const FILE: &str = "data.db";

/// 1 件ごとに行にする項目（設定の JSON では配列）。行の `id` は、中身の `id`
const LISTS: [&str; 2] = ["people", "words"];

/// テーブルの形を変えたら上げて、`migrate` に足す
const SCHEMA: i32 = 1;

pub fn open(data_dir: &Path) -> anyhow::Result<Connection> {
    std::fs::create_dir_all(data_dir)?;
    Ok(migrate(Connection::open(data_dir.join(FILE))?)?)
}

/// メモリの中だけのデータベース（ファイルを開けないときも、統計を数え続ける）
pub fn in_memory() -> Connection {
    migrate(Connection::open_in_memory().expect("in-memory sqlite")).expect("in-memory schema")
}

fn migrate(conn: Connection) -> rusqlite::Result<Connection> {
    conn.pragma_update(None, "journal_mode", "WAL")?;
    // WAL なら、落ちても壊れない。書くたびにディスクを待たない
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    let version: i32 = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version < 1 {
        // 設定の表だけを先に作った開発中の版があるので、あるものは作らない
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS settings (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            ) STRICT;
            CREATE TABLE IF NOT EXISTS people (
                id TEXT PRIMARY KEY,
                position INTEGER NOT NULL,
                value TEXT NOT NULL
            ) STRICT;
            CREATE TABLE IF NOT EXISTS words (
                id TEXT PRIMARY KEY,
                position INTEGER NOT NULL,
                value TEXT NOT NULL
            ) STRICT;
            -- 字幕を始めてから止めるまでの 1 回。id は乱数（PC の間で合わせても重ならない）
            CREATE TABLE IF NOT EXISTS sessions (
                id TEXT PRIMARY KEY,
                started_at INTEGER NOT NULL,
                ended_at INTEGER NOT NULL,
                utterances INTEGER NOT NULL DEFAULT 0,
                characters INTEGER NOT NULL DEFAULT 0,
                words INTEGER NOT NULL DEFAULT 0
            ) STRICT;
            CREATE INDEX IF NOT EXISTS sessions_started_at ON sessions (started_at);
            CREATE TABLE IF NOT EXISTS session_names (
                session_id TEXT NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
                ref TEXT NOT NULL,
                count INTEGER NOT NULL,
                PRIMARY KEY (session_id, ref)
            ) STRICT;
            -- 確定した字幕ごとに 1 行。started_at は話し始めた時刻（epoch ms）
            CREATE TABLE IF NOT EXISTS utterances (
                session_id TEXT NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
                started_at INTEGER NOT NULL,
                lang TEXT NOT NULL,
                characters INTEGER NOT NULL,
                words INTEGER NOT NULL
            ) STRICT;
            CREATE INDEX IF NOT EXISTS utterances_session_id ON utterances (session_id, started_at);",
        )?;
    }
    // 新しい版で作った DB を古い版で開いても、版の印は戻さない（戻すと、また新しい版で移し直して失敗する）
    if version < SCHEMA {
        conn.pragma_update(None, "user_version", SCHEMA)?;
    }
    Ok(conn)
}

/// 開けないのではなく、ファイルの中身が壊れている
pub fn corrupt(e: &rusqlite::Error) -> bool {
    use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
    matches!(e.sqlite_error_code(), Some(NotADatabase | DatabaseCorrupt))
}

/// 保存してある設定を、1 つの JSON にまとめたもの。まだ何も保存していなければ None。
/// JSON として読めない行は、ない項目として扱う（読む側が既定値で埋める）
pub fn read(conn: &Connection) -> rusqlite::Result<Option<Map<String, Value>>> {
    let mut doc = Map::new();
    let mut rows = conn.prepare("SELECT key, value FROM settings")?;
    let rows = rows.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))?;
    for row in rows {
        let (key, value): (String, String) = row?;
        if let Ok(value) = serde_json::from_str(&value) {
            doc.insert(key, value);
        }
    }
    if doc.is_empty() {
        return Ok(None);
    }
    for list in LISTS {
        let mut rows = conn.prepare(&format!("SELECT value FROM {list} ORDER BY position"))?;
        let items: Vec<Value> = rows
            .query_map([], |row| row.get::<_, String>(0))?
            .filter_map(|value| {
                value
                    .map(|value| serde_json::from_str(&value).ok())
                    .transpose()
            })
            .collect::<rusqlite::Result<_>>()?;
        if !items.is_empty() {
            doc.insert(list.into(), items.into());
        }
    }
    Ok(Some(doc))
}

/// 0.14 までの統計（`stats.db`）を移す。回の id は、連番から乱数に替える。全部移せなければ、何も移さない。
/// 始めた時刻が同じ回がもうあれば移さない（移したあとでファイルの名前を変えられず、もう一度呼ばれても増えない）
pub fn import_stats(conn: &mut Connection, old: &Path) -> rusqlite::Result<()> {
    conn.execute("ATTACH DATABASE ?1 AS old", params![old.to_string_lossy()])?;
    let imported = (|| {
        let tx = conn.transaction()?;
        tx.execute_batch(
            "CREATE TEMP TABLE moved AS
                SELECT id AS old_id, lower(hex(randomblob(16))) AS id FROM old.sessions
                WHERE started_at NOT IN (SELECT started_at FROM main.sessions);
            INSERT INTO sessions (id, started_at, ended_at, utterances, characters, words)
                SELECT moved.id, started_at, ended_at, utterances, characters, words
                FROM old.sessions s JOIN moved ON moved.old_id = s.id ORDER BY s.id;
            INSERT INTO session_names (session_id, ref, count)
                SELECT moved.id, ref, count FROM old.session_names n
                JOIN moved ON moved.old_id = n.session_id;
            INSERT INTO utterances (session_id, started_at, lang, characters, words)
                SELECT moved.id, started_at, lang, characters, words FROM old.utterances u
                JOIN moved ON moved.old_id = u.session_id ORDER BY u.rowid;
            DROP TABLE moved;",
        )?;
        tx.commit()
    })();
    conn.execute("DETACH DATABASE old", [])?;
    imported
}

/// 設定を `doc` の中身に置き換える。途中で失敗したら、前のまま
pub fn write(conn: &mut Connection, doc: &Map<String, Value>) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    tx.execute_batch("DELETE FROM settings; DELETE FROM people; DELETE FROM words;")?;
    for (key, value) in doc {
        match value {
            Value::Array(items) if LISTS.contains(&key.as_str()) => {
                let mut insert = tx.prepare(&format!(
                    "INSERT OR REPLACE INTO {key} (id, position, value) VALUES (?1, ?2, ?3)"
                ))?;
                for (position, item) in items.iter().enumerate() {
                    let id = item.get("id").and_then(Value::as_str).unwrap_or_default();
                    insert.execute(params![id, position, item.to_string()])?;
                }
            }
            _ => {
                tx.execute(
                    "INSERT INTO settings (key, value) VALUES (?1, ?2)",
                    params![key, value.to_string()],
                )?;
            }
        }
    }
    tx.commit()
}

#[cfg(test)]
mod tests {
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
}
