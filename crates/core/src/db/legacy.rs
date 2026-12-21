//! 旧ファイルの取り込み。コピーと印の保存は同じトランザクション。ファイルの改名は後始末だけ。

use std::path::{Path, PathBuf};

use rusqlite::{Connection, params};

pub(crate) const STATS: &str = "stats.db";

/// 過去に退避したファイルも残す。SQLite の付属ファイルは同じ世代の本体と組になる名前にする。
pub(crate) fn archive(path: &Path, suffix: &str) -> std::io::Result<PathBuf> {
    let sidecars = ["-wal", "-shm", "-journal"];
    let append = |file: &Path, tail: &str| {
        let mut name = file.as_os_str().to_owned();
        name.push(tail);
        PathBuf::from(name)
    };
    let mut dest = append(path, suffix);
    let mut n = 0;
    while dest.try_exists()? || sidecars.iter().any(|tail| append(&dest, tail).exists()) {
        n += 1;
        dest = append(path, &format!("{suffix}.{n}"));
    }
    let mut files = vec![(path.to_owned(), dest.clone())];
    if path.extension().is_some_and(|ext| ext == "db") {
        for tail in sidecars {
            let from = append(path, tail);
            if from.try_exists()? {
                files.push((from, append(&dest, tail)));
            }
        }
    }
    for (index, (from, to)) in files.iter().enumerate() {
        if let Err(e) = std::fs::rename(from, to) {
            for (before, after) in files[..index].iter().rev() {
                if let Err(e) = std::fs::rename(after, before) {
                    tracing::warn!("could not undo database rename: {e}");
                }
            }
            return Err(e);
        }
    }
    Ok(dest)
}

/// 移行の印のなかった開発版。改名済みなら、後から旧ファイルが戻っても再度取り込まない。
pub(super) fn remember_v1(conn: &Connection, dir: &Path) -> anyhow::Result<()> {
    if dir.join("stats.db.migrated").try_exists()? {
        conn.execute("INSERT INTO legacy_imports VALUES (?1)", [STATS])?;
    } else if dir.join(STATS).try_exists()? {
        conn.execute("INSERT INTO legacy_imports VALUES ('check-v1')", [])?;
    }
    Ok(())
}

pub(crate) fn move_stats(conn: &mut Connection, dir: &Path) -> anyhow::Result<bool> {
    let old = dir.join(STATS);
    if !old.try_exists()? || imported(conn)? {
        return Ok(false);
    }
    let path = old
        .to_str()
        .ok_or_else(|| anyhow::anyhow!("invalid legacy statistics path"))?;
    conn.execute("ATTACH DATABASE ?1 AS old", params![path])?;
    let imported = import(conn);
    let detached = conn.execute("DETACH DATABASE old", []);
    imported?;
    detached?;
    if let Err(e) = archive(&old, ".migrated") {
        tracing::warn!("cannot retire stats.db after import: {e}");
    }
    Ok(true)
}

fn imported(conn: &Connection) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM legacy_imports WHERE source = ?1)",
        [STATS],
        |row| row.get(0),
    )
}

fn import(conn: &mut Connection) -> anyhow::Result<()> {
    let tx = conn.transaction()?;
    if tx.execute(
        "INSERT OR IGNORE INTO legacy_imports (source) VALUES (?1)",
        [STATS],
    )? == 0
    {
        return Ok(());
    }
    let version: i32 = tx.query_row("PRAGMA old.user_version", [], |row| row.get(0))?;
    anyhow::ensure!(
        (0..=1).contains(&version),
        "unsupported stats.db version {version}"
    );
    // JOIN が親のない統計を黙って落とさないようにする。古い DB では外部キーがない場合もある。
    let orphaned: bool = tx.query_row(
        "SELECT EXISTS(SELECT 1 FROM old.session_names n WHERE NOT EXISTS
            (SELECT 1 FROM old.sessions s WHERE s.id = n.session_id))
         OR EXISTS(SELECT 1 FROM old.utterances u WHERE NOT EXISTS
            (SELECT 1 FROM old.sessions s WHERE s.id = u.session_id))",
        [],
        |row| row.get(0),
    )?;
    anyhow::ensure!(!orphaned, "incomplete statistics in stats.db");
    tx.execute_batch(
        "CREATE TEMP TABLE moved (old_id INTEGER PRIMARY KEY, id TEXT NOT NULL);
         INSERT INTO moved SELECT id, lower(hex(randomblob(16))) FROM old.sessions;",
    )?;
    // v1 のコミット後、改名だけ失敗した場合。時刻だけでなく回全体と各内訳の一致で比較する。
    if tx.execute("DELETE FROM legacy_imports WHERE source = 'check-v1'", [])? > 0 {
        tx.execute_batch(include_str!("check-v1.sql"))?;
    }
    tx.execute_batch(
        "INSERT INTO main.sessions (id, started_at, ended_at, utterances, characters, words)
             SELECT moved.id, started_at, ended_at, utterances, characters, words
             FROM old.sessions s JOIN moved ON moved.old_id = s.id ORDER BY s.id;
         INSERT INTO main.session_names (session_id, ref, count)
             SELECT moved.id, ref, count FROM old.session_names n
             JOIN moved ON moved.old_id = n.session_id;
         INSERT INTO main.utterances (session_id, started_at, lang, characters, words)
             SELECT moved.id, started_at, lang, characters, words FROM old.utterances u
             JOIN moved ON moved.old_id = u.session_id ORDER BY u.rowid;
         DROP TABLE moved;",
    )?;
    tx.commit()?;
    Ok(())
}
