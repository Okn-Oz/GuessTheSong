-- Example seed script for inserting a ready song and its 5 cumulative layers atomically.
-- Run manually against a local database (kept outside backend/src/migrations so sqlx does not treat it as a migration):
--   psql -U postgres -d guessthesong -f backend/scripts/seed_example.sql

BEGIN;

WITH inserted_song AS (
    INSERT INTO songs (title, artist)
    VALUES ('Bohemian Rhapsody', 'Queen')
    ON CONFLICT (lower(btrim(title)), lower(btrim(artist))) DO NOTHING
    RETURNING id
)
INSERT INTO song_layers (song_id, layer_number, file_path)
SELECT inserted_song.id, v.layer_number, v.file_path
FROM inserted_song
CROSS JOIN (
    VALUES
        (1::smallint, 'tracks/separated/bohemian-rhapsody/layer_1.mp3'),
        (2::smallint, 'tracks/separated/bohemian-rhapsody/layer_2.mp3'),
        (3::smallint, 'tracks/separated/bohemian-rhapsody/layer_3.mp3'),
        (4::smallint, 'tracks/separated/bohemian-rhapsody/layer_4.mp3'),
        (5::smallint, 'tracks/separated/bohemian-rhapsody/layer_5.mp3')
) AS v(layer_number, file_path);

COMMIT;

/*
===============================================================================
Backend Query Reference (for sqlx / Rust backend)
===============================================================================

-- 1. Pick a random playable song (ensures all 5 layers exist)
SELECT s.id, s.title, s.artist
FROM songs s
WHERE (
    SELECT COUNT(*)
    FROM song_layers sl
    WHERE sl.song_id = s.id
) = 5
ORDER BY random()
LIMIT 1;

-- 2. Get the audio file path for a specific song and layer (1..5)
SELECT file_path
FROM song_layers
WHERE song_id = $1 AND layer_number = $2;

-- 3. Autocomplete search by title or artist
SELECT id, title, artist
FROM songs
WHERE title ILIKE '%' || $1 || '%'
   OR artist ILIKE '%' || $1 || '%'
ORDER BY GREATEST(similarity(title, $1), similarity(artist, $1)) DESC, title ASC
LIMIT 10;

-- 4. Save a completed round result (score computed by backend)
INSERT INTO game_rounds (song_id, outcome, layers_used, score)
VALUES ($1, $2, $3, $4)
RETURNING id, song_id, outcome, layers_used, score;

-- 5. Per-song round summary (optional analytics)
SELECT
    s.id,
    s.title,
    s.artist,
    COUNT(gr.id) AS total_rounds,
    COUNT(*) FILTER (WHERE gr.outcome = 'won') AS wins,
    ROUND(AVG(gr.layers_used), 2) AS avg_layers_used,
    ROUND(AVG(gr.score), 2) AS avg_score
FROM songs s
LEFT JOIN game_rounds gr ON gr.song_id = s.id
GROUP BY s.id, s.title, s.artist
ORDER BY total_rounds DESC;
*/
