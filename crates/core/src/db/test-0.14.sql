-- v0.14.3 crates/core/src/stats.rs の migrate から。引き継ぎテスト専用。
PRAGMA journal_mode = WAL;
PRAGMA user_version = 1;
CREATE TABLE sessions (
    -- 消した回の id を使い回さない（消すのを確かめている間に、新しい回が同じ id にならないように）
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at INTEGER NOT NULL,
    ended_at INTEGER NOT NULL,
    utterances INTEGER NOT NULL DEFAULT 0,
    characters INTEGER NOT NULL DEFAULT 0,
    words INTEGER NOT NULL DEFAULT 0
);
CREATE INDEX sessions_started_at ON sessions (started_at);
CREATE TABLE session_names (
    session_id INTEGER NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    ref TEXT NOT NULL,
    count INTEGER NOT NULL,
    PRIMARY KEY (session_id, ref)
);
-- 確定した字幕ごとに 1 行。started_at は話し始めた時刻（epoch ms）
CREATE TABLE utterances (
    session_id INTEGER NOT NULL REFERENCES sessions (id) ON DELETE CASCADE,
    started_at INTEGER NOT NULL,
    lang TEXT NOT NULL,
    characters INTEGER NOT NULL,
    words INTEGER NOT NULL
);
CREATE INDEX utterances_session_id ON utterances (session_id, started_at);
