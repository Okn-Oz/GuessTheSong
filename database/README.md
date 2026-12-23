# Database

PostgreSQL schema for GuessTheSong (PostgreSQL 13+, `pg_trgm`).

- Migration: [0001_init_schema.sql](migrations/0001_init_schema.sql)
- Sample data & queries: [seed_example.sql](seeds/seed_example.sql)

## ERD

![ERD](erd.png)

## Tables

### `songs`
- `id` (`UUID`, PK) — `gen_random_uuid()`
- `title` (`TEXT`, NOT NULL)
- `artist` (`TEXT`, NOT NULL)

Case-insensitive unique index on `(title, artist)` and `pg_trgm` GIN indexes on `title` and `artist` for search.

### `song_layers`
- `id` (`UUID`, PK) — `gen_random_uuid()`
- `song_id` (`UUID`, FK -> `songs.id`, `ON DELETE CASCADE`)
- `layer_number` (`SMALLINT`, `1..5`, unique per song)
- `file_path` (`TEXT`, UNIQUE, relative path like `tracks/separated/<song>/layer_1.mp3`)

Cumulative layer order: `1` drums, `2` +bass, `3` +guitar, `4` +other (incl. piano), `5` +vocals.

### `game_rounds`
- `id` (`UUID`, PK) — `gen_random_uuid()`
- `song_id` (`UUID`, FK -> `songs.id`, `ON DELETE CASCADE`)
- `outcome` (`TEXT`: `'won'`, `'lost'`, `'skipped'`)
- `layers_used` (`SMALLINT`, `1..5`)
- `score` (`INTEGER`, `>= 0`, `0` when not won)
