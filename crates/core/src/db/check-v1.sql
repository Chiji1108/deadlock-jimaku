-- v1 では移行の印がない。内容が同じ回が複数あれば、すでにある件数の分だけ外す。
WITH previous AS (
    SELECT s.*,
        (SELECT json_group_array(json_array(ref, count) ORDER BY ref)
            FROM old.session_names WHERE session_id = s.id) AS names,
        (SELECT json_group_array(json_array(started_at, lang, characters, words) ORDER BY rowid)
            FROM old.utterances WHERE session_id = s.id) AS segments
    FROM old.sessions s
), present AS (
    SELECT s.*,
        (SELECT json_group_array(json_array(ref, count) ORDER BY ref)
            FROM main.session_names WHERE session_id = s.id) AS names,
        (SELECT json_group_array(json_array(started_at, lang, characters, words) ORDER BY rowid)
            FROM main.utterances WHERE session_id = s.id) AS segments
    FROM main.sessions s
    WHERE s.started_at IN (SELECT started_at FROM old.sessions)
), numbered AS (
    SELECT id, started_at, ended_at, utterances, characters, words, names, segments,
        row_number() OVER (PARTITION BY started_at, ended_at, utterances, characters, words, names, segments ORDER BY id) AS n
    FROM previous
), existing AS (
    SELECT started_at, ended_at, utterances, characters, words, names, segments, count(*) AS copies
    FROM present GROUP BY started_at, ended_at, utterances, characters, words, names, segments
)
DELETE FROM moved WHERE old_id IN (
    SELECT id FROM numbered JOIN existing USING (started_at, ended_at, utterances, characters, words, names, segments)
    WHERE n <= copies
);
