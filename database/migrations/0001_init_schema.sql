-- Initial PostgreSQL schema for GuessTheSong
-- Compatible with PostgreSQL 13+ (uses built-in gen_random_uuid() and trusted pg_trgm extension)

CREATE EXTENSION IF NOT EXISTS pg_trgm;

-- 1. Songs catalog
CREATE TABLE songs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    title TEXT NOT NULL CHECK (btrim(title) <> ''),
    artist TEXT NOT NULL CHECK (btrim(artist) <> '')
);

-- Prevent duplicate (title, artist) pairs regardless of casing or surrounding spaces
CREATE UNIQUE INDEX idx_songs_title_artist_unique
    ON songs (lower(btrim(title)), lower(btrim(artist)));

-- Fast case-insensitive substring and typo-tolerant autocomplete search
CREATE INDEX idx_songs_title_trgm
    ON songs USING GIN (title gin_trgm_ops);

CREATE INDEX idx_songs_artist_trgm
    ON songs USING GIN (artist gin_trgm_ops);

-- 2. Cumulative audio layers (5 fixed layers per song)
-- Layer order:
--   1: drums
--   2: drums + bass
--   3: drums + bass + guitar
--   4: drums + bass + guitar + other (piano folded into other)
--   5: drums + bass + guitar + other + vocals (full song)
CREATE TABLE song_layers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    song_id UUID NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    layer_number SMALLINT NOT NULL CHECK (layer_number BETWEEN 1 AND 5),
    file_path TEXT NOT NULL UNIQUE,
    CONSTRAINT uq_song_layers_song_layer UNIQUE (song_id, layer_number),
    CONSTRAINT chk_song_layers_relative_path CHECK (
        btrim(file_path) <> ''
        AND left(file_path, 1) <> '/'
        AND position('\' in file_path) = 0
        AND file_path !~ '^[A-Za-z]:'
    )
);

-- 3. Completed single-song round results
CREATE TABLE game_rounds (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    song_id UUID NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
    outcome TEXT NOT NULL CHECK (outcome IN ('won', 'lost', 'skipped')),
    layers_used SMALLINT NOT NULL CHECK (layers_used BETWEEN 1 AND 5),
    score INTEGER NOT NULL CHECK (score >= 0),
    CONSTRAINT chk_game_rounds_score_outcome CHECK (outcome = 'won' OR score = 0)
);

CREATE INDEX idx_game_rounds_song_id
    ON game_rounds (song_id);
