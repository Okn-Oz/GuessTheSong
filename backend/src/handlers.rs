use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use sqlx::PgPool;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::models::{
    ErrorResponse, GuessRequest, GuessResponse, MAX_LAYERS, Round, RoundResponse, RoundStatus,
    SearchQuery, Song, matches_song_text,
};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub rounds: Arc<RwLock<HashMap<Uuid, Round>>>,
    pub media_root: PathBuf,
}

type ApiError = (StatusCode, Json<ErrorResponse>);
type ApiResult<T> = Result<T, ApiError>;

fn err(status: StatusCode, message: impl Into<String>) -> ApiError {
    (
        status,
        Json(ErrorResponse {
            error: message.into(),
        }),
    )
}

fn db_err(e: sqlx::Error) -> ApiError {
    eprintln!("Database error: {e}");
    err(StatusCode::INTERNAL_SERVER_ERROR, "Database error")
}

pub async fn health(State(state): State<AppState>) -> ApiResult<&'static str> {
    sqlx::query("SELECT 1")
        .execute(&state.db)
        .await
        .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "Database unavailable"))?;

    Ok("ok")
}

pub async fn search_songs(
    State(state): State<AppState>,
    Query(params): Query<SearchQuery>,
) -> ApiResult<Json<Vec<Song>>> {
    let q: &str = params.q.as_deref().unwrap_or("").trim();

    let songs: Vec<Song> = if q.is_empty() {
        sqlx::query_as::<_, Song>(
            "SELECT id, title, artist FROM songs ORDER BY title ASC LIMIT 10",
        )
        .fetch_all(&state.db)
        .await
        .map_err(db_err)?
    } else {
        sqlx::query_as::<_, Song>(
            r#"
            SELECT id, title, artist
            FROM songs
            WHERE title ILIKE '%' || $1 || '%'
               OR artist ILIKE '%' || $1 || '%'
            ORDER BY GREATEST(similarity(title, $1), similarity(artist, $1)) DESC, title ASC
            LIMIT 10pub async fn search_songs(

            "#,
        )
        .bind(q)
        .fetch_all(&state.db)
        .await
        .map_err(db_err)?
    };

    Ok(Json(songs))
}

pub async fn start_round(
    State(state): State<AppState>,
) -> ApiResult<(StatusCode, Json<RoundResponse>)> {
    let song: Song = sqlx::query_as::<_, Song>(
        r#"
        SELECT s.id, s.title, s.artist
        FROM songs s
        WHERE (SELECT COUNT(*) FROM song_layers sl WHERE sl.song_id = s.id) = 5
        ORDER BY random()
        LIMIT 1
        "#,
    )
    .fetch_optional(&state.db)
    .await
    .map_err(db_err)?
    .ok_or_else(|| err(StatusCode::NOT_FOUND, "No playable songs with 5 layers found"))?;

    let round: Round = Round::new(song);
    let response: RoundResponse = round.to_response();

    let mut rounds = state.rounds.write().await;
    rounds.retain(|_, r| !r.is_expired());
    rounds.insert(round.id, round);

    Ok((StatusCode::CREATED, Json(response)))
}

pub async fn get_round(
    State(state): State<AppState>,
    Path(round_id): Path<Uuid>,
) -> ApiResult<Json<RoundResponse>> {
    let rounds = state.rounds.read().await;
    let round: &Round = rounds
        .get(&round_id)
        .filter(|r| !r.is_expired())
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Round not found"))?;

    Ok(Json(round.to_response()))
}

pub async fn unlock_layer(
    State(state): State<AppState>,
    Path(round_id): Path<Uuid>,
) -> ApiResult<Json<RoundResponse>> {
    let mut rounds = state.rounds.write().await;
    let round: &mut Round = rounds
        .get_mut(&round_id)
        .filter(|r| !r.is_expired())
        .ok_or_else(|| err(StatusCode::NOT_FOUND, "Round not found"))?;

    if round.status != RoundStatus::Active {
        return Err(err(StatusCode::CONFLICT, "Round is already finished"));
    }
    if round.unlocked_layer >= MAX_LAYERS {
        return Err(err(StatusCode::CONFLICT, "All 5 layers are already unlocked"));
    }

    round.unlocked_layer += 1;
    Ok(Json(round.to_response()))
}

pub async fn submit_guess(
    State(state): State<AppState>,
    Path(round_id): Path<Uuid>,
    Json(body): Json<GuessRequest>,
) -> ApiResult<Json<GuessResponse>> {
    let (correct, finished_round, response): (bool, Option<Round>, RoundResponse) = {
        let mut rounds = state.rounds.write().await;
        let round: &mut Round = rounds
            .get_mut(&round_id)
            .filter(|r| !r.is_expired())
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "Round not found"))?;

        if round.status != RoundStatus::Active {
            return Err(err(StatusCode::CONFLICT, "Round is already finished"));
        }

        let correct: bool = if let Some(song_id) = body.song_id {
            song_id == round.song.id
        } else if let Some(text) = body.text.as_deref().map(str::trim).filter(|t| !t.is_empty()) {
            matches_song_text(&round.song, text)
        } else {
            return Err(err(
                StatusCode::BAD_REQUEST,
                "Send either song_id or text",
            ));
        };

        if correct {
            round.status = RoundStatus::Won;
            round.score = round.potential_score();
        } else {
            round.guesses_left -= 1;
            if round.guesses_left == 0 {
                round.status = RoundStatus::Lost;
                round.score = 0;
            }
        }

        let finished: Option<Round> = (round.status != RoundStatus::Active).then(|| round.clone());
        (correct, finished, round.to_response())
    };

    if let Some(round) = finished_round {
        save_round(&state.db, &round).await?;
    }

    Ok(Json(GuessResponse {
        correct,
        round: response,
    }))
}

pub async fn skip_round(
    State(state): State<AppState>,
    Path(round_id): Path<Uuid>,
) -> ApiResult<Json<RoundResponse>> {
    let round: Round = {
        let mut rounds = state.rounds.write().await;
        let round: &mut Round = rounds
            .get_mut(&round_id)
            .filter(|r| !r.is_expired())
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "Round not found"))?;

        if round.status != RoundStatus::Active {
            return Err(err(StatusCode::CONFLICT, "Round is already finished"));
        }

        round.status = RoundStatus::Skipped;
        round.score = 0;
        round.clone()
    };

    save_round(&state.db, &round).await?;
    Ok(Json(round.to_response()))
}

pub async fn get_layer_audio(
    State(state): State<AppState>,
    Path((round_id, layer_number)): Path<(Uuid, i16)>,
) -> ApiResult<impl IntoResponse> {
    if !(1..=MAX_LAYERS).contains(&layer_number) {
        return Err(err(StatusCode::BAD_REQUEST, "layer_number must be 1..5"));
    }

    let song_id: Uuid = {
        let rounds = state.rounds.read().await;
        let round: &Round = rounds
            .get(&round_id)
            .filter(|r| !r.is_expired())
            .ok_or_else(|| err(StatusCode::NOT_FOUND, "Round not found"))?;

        if round.status == RoundStatus::Active && layer_number > round.unlocked_layer {
            return Err(err(StatusCode::FORBIDDEN, "Layer is still locked"));
        }

        round.song.id
    };

    let file_path: String = sqlx::query_scalar::<_, String>(
        "SELECT file_path FROM song_layers WHERE song_id = $1 AND layer_number = $2",
    )
    .bind(song_id)
    .bind(layer_number)
    .fetch_optional(&state.db)
    .await
    .map_err(db_err)?
    .ok_or_else(|| err(StatusCode::NOT_FOUND, "Audio layer not found in database"))?;

    if file_path.starts_with('/') || file_path.contains("..") || file_path.contains('\\') {
        return Err(err(StatusCode::FORBIDDEN, "Invalid audio path"));
    }

    let full_path: PathBuf = state.media_root.join(&file_path);
    let bytes: Vec<u8> = tokio::fs::read(&full_path)
        .await
        .map_err(|_| err(StatusCode::NOT_FOUND, "Audio file not found on disk"))?;

    Ok(([(header::CONTENT_TYPE, "audio/mpeg")], bytes))
}

async fn save_round(db: &PgPool, round: &Round) -> ApiResult<()> {
    sqlx::query(
        r#"
        INSERT INTO game_rounds (song_id, outcome, layers_used, score)
        VALUES ($1, $2, $3, $4)
        "#,
    )
    .bind(round.song.id)
    .bind(round.status.as_db_str())
    .bind(round.unlocked_layer)
    .bind(round.score)
    .execute(db)
    .await
    .map_err(db_err)?;

    Ok(())
}
