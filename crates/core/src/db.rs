//! 手元のデータ（`{データディレクトリ}/data.db`。SQLite）。設定、人の辞書、自分の用語（DESIGN.md 5 章）と、
//! 統計（[`crate::stats`]）を持つ。
//!
//! 設定は項目ごとに 1 行、人と用語は 1 件ごとに 1 行。値は JSON のまま入れる（項目を足すたびに表を変えない）。
//! 行に分けるのは、PC の間で同期するとき（計画。DESIGN.md 5 章）に、やりとりする単位と保存する単位を同じにするため。

use std::path::Path;

use rusqlite::{Connection, TransactionBehavior, params};
use serde_json::{Map, Value};

pub const FILE: &str = "data.db";

mod legacy;
pub(crate) mod snapshot;
#[cfg(test)]
mod tests;

pub(crate) use legacy::{archive, move_stats};

const LISTS: [&str; 2] = ["people", "words"];
const SCHEMA: i32 = 2;
pub(crate) type Document = Map<String, Value>;

pub fn open(data_dir: &Path) -> anyhow::Result<Connection> {
    std::fs::create_dir_all(data_dir)?;
    migrate(Connection::open(data_dir.join(FILE))?, Some(data_dir))
}

pub fn in_memory() -> Connection {
    migrate(
        Connection::open_in_memory().expect("in-memory sqlite"),
        None,
    )
    .expect("in-memory schema")
}

// 未来の版は開くだけでも記録方式やスキーマを変えない。ファイル破損とも区別する。
fn version(conn: &Connection) -> anyhow::Result<i32> {
    let v = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    anyhow::ensure!((0..=SCHEMA).contains(&v), "unsupported data.db version {v}");
    Ok(v)
}

fn migrate(mut conn: Connection, dir: Option<&Path>) -> anyhow::Result<Connection> {
    let v = version(&conn)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "foreign_keys", true)?;
    if v < SCHEMA {
        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let v = version(&tx)?;
        if v == 0 {
            // 開発版に設定の表だけある場合も引き継ぐ。
            tx.execute_batch(include_str!("db/v1.sql"))?;
        }
        if v < 2 {
            tx.execute_batch("CREATE TABLE legacy_imports (source TEXT PRIMARY KEY) STRICT;")?;
            if v == 1
                && let Some(dir) = dir
            {
                legacy::remember_v1(&tx, dir)?;
            }
        }
        tx.pragma_update(None, "user_version", SCHEMA)?;
        tx.commit()?;
    }
    Ok(conn)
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
    Ok((!doc.is_empty()).then_some(doc))
}

/// 初回の引き継ぎや明示的な置き換え。比較と変更を同じトランザクションで行う。
pub fn write(conn: &mut Connection, doc: &Document) -> anyhow::Result<()> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let before = read(&tx)?.unwrap_or_default();
    apply(&tx, &before, doc)?;
    tx.commit()?;
    Ok(())
}

/// 通常の保存では、最後に保存できた設定との差だけを書き込む。
/// 古い画面が知らない設定、読み込み時に取り除かれた項目、無関係な辞書の行には触れない。
pub(crate) fn update(
    conn: &mut Connection,
    before: &Document,
    after: &Document,
) -> anyhow::Result<()> {
    if before == after {
        return Ok(());
    }
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    apply(&tx, before, after)?;
    tx.commit()?;
    Ok(())
}

fn apply(tx: &Connection, before: &Document, after: &Document) -> anyhow::Result<()> {
    for key in before.keys().filter(|key| !after.contains_key(*key)) {
        if !LISTS.contains(&key.as_str()) || !before[key].is_array() {
            tx.execute("DELETE FROM settings WHERE key = ?1", [key])?;
        }
    }
    for (key, value) in after {
        if before.get(key) == Some(value) {
            continue;
        }
        if LISTS.contains(&key.as_str()) && value.is_array() {
            if before.get(key).is_some_and(|old| !old.is_array()) {
                tx.execute("DELETE FROM settings WHERE key = ?1", [key])?;
            }
            continue;
        }
        tx.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value
             WHERE settings.value != excluded.value",
            params![key, value.to_string()],
        )?;
    }
    for table in LISTS {
        if before.get(table) == after.get(table) {
            continue;
        }
        let old = indexed(before.get(table))?;
        let new = indexed(after.get(table))?;
        let mut remove = tx.prepare_cached(&format!("DELETE FROM {table} WHERE id = ?1"))?;
        for id in old.keys().filter(|id| !new.contains_key(**id)) {
            remove.execute([id])?;
        }
        let mut save = tx.prepare_cached(&format!(
            "INSERT INTO {table} (id, position, value) VALUES (?1, ?2, ?3)
             ON CONFLICT(id) DO UPDATE SET position = excluded.position, value = excluded.value"
        ))?;
        for (id, entry) in new {
            if old.get(id) != Some(&entry) {
                save.execute(params![id, entry.0, entry.1.to_string()])?;
            }
        }
    }
    Ok(())
}

fn indexed(
    value: Option<&Value>,
) -> anyhow::Result<std::collections::HashMap<&str, (usize, &Value)>> {
    let mut result = std::collections::HashMap::new();
    if let Some(Value::Array(items)) = value {
        for (index, item) in items.iter().enumerate() {
            let Some(id) = item
                .get("id")
                .and_then(Value::as_str)
                .filter(|v| !v.is_empty())
            else {
                anyhow::bail!("missing dictionary entry ID");
            };
            anyhow::ensure!(
                result.insert(id, (index, item)).is_none(),
                "duplicate dictionary entry ID"
            );
        }
    }
    Ok(result)
}
