# Database Architecture

PostgreSQL schema and integration contract for **GuessTheSong**.

- **Engine:** PostgreSQL 13+ (tested without Docker; uses built-in `gen_random_uuid()` and the standard trusted `pg_trgm` extension)
- **Migration location:** [0001_init_schema.sql](../database/migrations/0001_init_schema.sql) (in Rust backend: `sqlx::migrate!("../database/migrations")`)
- **Example seed & queries:** [seed_example.sql](../database/seeds/seed_example.sql)
- **Scope:** Song catalog (`songs`), 5 cumulative audio layer file paths (`song_layers`), and completed single-song round results (`game_rounds`). Active in-progress round state is handled by the backend (Redis/memory); user accounts, leaderboards, and multi-song sessions are OOS.

---

## Entity-Relationship Diagram (ERD)

![GuessTheSong Database ERD](../database/erd.png)

<details>
<summary>Mermaid source (Chen Notation)</summary>

```mermaid
flowchart TB
    S_ID([ID]) --- Song[Song]
    S_Title([Title]) --- Song
    S_Artist([Artist]) --- Song

    Song ---|1| Rel1{has}
    Rel1 ---|5| SongLayer[SongLayer]

    Song ---|1| Rel2{played in}
    Rel2 ---|N| GameRound[GameRound]

    SongLayer --- SL_ID([ID])
    SongLayer --- SL_Num([LayerNumber])
    SongLayer --- SL_Path([FilePath])

    GameRound --- GR_ID([ID])
    GameRound --- GR_Out([Outcome])
    GameRound --- GR_Lay([LayersUsed])
    GameRound --- GR_Score([Score])

    classDef entity fill:#d2e0f5,stroke:#334155,stroke-width:1.5px,color:#1e293b
    classDef relation fill:#b7dfb0,stroke:#334155,stroke-width:1.5px,color:#1e293b
    classDef attr fill:#5fa395,stroke:#1e293b,stroke-width:1.5px,color:#ffffff

    class Song,SongLayer,GameRound entity
    class Rel1,Rel2 relation
    class S_ID,S_Title,S_Artist,SL_ID,SL_Num,SL_Path,GR_ID,GR_Out,GR_Lay,GR_Score attr
```

</details>

---

## Tables & Schema Reference

### 1. `songs`
Stores metadata for songs that are ready to be played.

| Column | Type | Constraints | Description |
| --- | --- | --- | --- |
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` | Unique song identifier |
| `title` | `TEXT` | `NOT NULL`, `CHECK (btrim(title) <> '')` | Song title |
| `artist` | `TEXT` | `NOT NULL`, `CHECK (btrim(artist) <> '')` | Artist / band name |

**Indexes:**
- `idx_songs_title_artist_unique`: `UNIQUE (lower(btrim(title)), lower(btrim(artist)))` — prevents duplicate song entries regardless of case or surrounding whitespace.
- `idx_songs_title_trgm`: `GIN (title gin_trgm_ops)` — fast autocomplete matching on song title.
- `idx_songs_artist_trgm`: `GIN (artist gin_trgm_ops)` — fast autocomplete matching on artist name.

### 2. `song_layers`
Stores the 5 pre-mixed cumulative audio file paths for each song. Only songs with all 5 layers prepared on disk are inserted (in a single transaction).

| Column | Type | Constraints | Description |
| --- | --- | --- | --- |
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` | Unique layer record identifier |
| `song_id` | `UUID` | `NOT NULL`, `REFERENCES songs(id) ON DELETE CASCADE` | Parent song |
| `layer_number` | `SMALLINT` | `NOT NULL`, `CHECK (layer_number BETWEEN 1 AND 5)` | Fixed cumulative layer order (`1..5`) |
| `file_path` | `TEXT` | `NOT NULL`, `UNIQUE`, relative-path `CHECK` | Project-relative POSIX path to the MP3 file |

**Constraints:**
- `uq_song_layers_song_layer`: `UNIQUE (song_id, layer_number)` — at most one entry per layer per song.
- `chk_song_layers_relative_path`: rejects empty strings, leading `/`, backslashes `\`, and Windows drive prefixes (`C:`) so paths remain portable across team machines.

### 3. `game_rounds`
Stores the outcome of each completed single-song round. After a round ends, the player clicks **Next** to start a new independent round.

| Column | Type | Constraints | Description |
| --- | --- | --- | --- |
| `id` | `UUID` | `PRIMARY KEY DEFAULT gen_random_uuid()` | Unique round identifier |
| `song_id` | `UUID` | `NOT NULL`, `REFERENCES songs(id) ON DELETE CASCADE` | Song played in the round |
| `outcome` | `TEXT` | `NOT NULL`, `CHECK (outcome IN ('won', 'lost', 'skipped'))` | How the round ended |
| `layers_used` | `SMALLINT` | `NOT NULL`, `CHECK (layers_used BETWEEN 1 AND 5)` | Number of layers unlocked when the round ended |
| `score` | `INTEGER` | `NOT NULL`, `CHECK (score >= 0)` | Round score calculated by the backend |

**Constraints & Indexes:**
- `chk_game_rounds_score_outcome`: `CHECK (outcome = 'won' OR score = 0)` — guarantees `lost` and `skipped` rounds always have `score = 0`.
- `idx_game_rounds_song_id`: B-Tree index on `song_id` for song-level round lookups and statistics.

---

## Team Contracts

### Audio File Contract (ML Pipeline → Database)
Each song must be split and pre-mixed into **5 cumulative MP3 layers** before insertion (piano is folded into `other`, and songs with silent/empty layers are excluded):

| `layer_number` | Cumulative Audio Content | Example `file_path` |
| --- | --- | --- |
| `1` | `drums` | `tracks/separated/<song-slug>/layer_1.mp3` |
| `2` | `drums + bass` | `tracks/separated/<song-slug>/layer_2.mp3` |
| `3` | `drums + bass + guitar` | `tracks/separated/<song-slug>/layer_3.mp3` |
| `4` | `drums + bass + guitar + other` | `tracks/separated/<song-slug>/layer_4.mp3` |
| `5` | `drums + bass + guitar + other + vocals` (full song) | `tracks/separated/<song-slug>/layer_5.mp3` |

Always store relative paths with forward slashes (`/`), never machine-specific absolute paths.

### Scoring Rule & Backend Contract (Database → Rust Backend)
- **Guessing flow:** Players search via autocomplete and pick a song (`song_id`), allowing exact ID comparison (`guessed_song_id == round.song_id`).
- **Scoring (calculated in backend):** Starts at `1000` points on layer 1, `-200` per additional layer (`1000 / 800 / 600 / 400 / 200`), and `0` when `outcome` is `'lost'` or `'skipped'`.
- **Migrations in Rust (`sqlx`):** Load migrations from the top-level database directory via `sqlx::migrate!("../database/migrations")`.
- **Core queries:** Ready-to-use SQL queries for picking a random 5-layer song, fetching `file_path` by `(song_id, layer_number)`, autocomplete search, and inserting round results are provided in [seed_example.sql](../database/seeds/seed_example.sql).

---

## Architecture Decision Records (ADRs)

- **ADR-1 — `gen_random_uuid()` over `uuidv7()`:** Native `uuidv7()` requires PostgreSQL 18+. Because the team does not currently use Docker, `gen_random_uuid()` guarantees zero-setup compatibility on PostgreSQL 13–18+.
- **ADR-2 — Separate `song_layers` table (normalized 1:5):** Keeps backend layer queries parametric (`WHERE song_id = $1 AND layer_number = $2`) and avoids schema rewrites if the layer count or per-layer metadata changes later.
- **ADR-3 — Pre-mixed cumulative files & offline ingest:** Serving cumulative files prevents leaking future stems (such as vocals) early and removes client-side multi-track audio synchronization. Only fully prepared songs enter the database, avoiding pipeline status tracking overhead.
- **ADR-4 — Backend-computed `score` stored in `game_rounds`:** Storing the final computed score preserves historical accuracy if scoring rules change later, while the `CHECK` constraint enforces consistency for non-winning outcomes.

---

## Local PostgreSQL Setup (Without Docker)

1. Install PostgreSQL (13+, recommended 17 or 18) with `psql` command-line tools.
2. Create the local database:
   ```powershell
   createdb -U postgres guessthesong
   ```
3. Apply the initial migration:
   ```powershell
   psql -U postgres -d guessthesong -f database/migrations/0001_init_schema.sql
   ```
4. *(Optional)* Insert the sample song to verify the schema:
   ```powershell
   psql -U postgres -d guessthesong -f database/seeds/seed_example.sql
   ```
