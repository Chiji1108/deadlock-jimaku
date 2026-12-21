CREATE TABLE IF NOT EXISTS settings (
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
CREATE INDEX IF NOT EXISTS utterances_session_id ON utterances (session_id, started_at);
