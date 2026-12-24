mod handlers;
mod models;

use std::collections::HashMap;
use std::env;
use std::path::PathBuf;
use std::sync::Arc;

use axum::Router;
use axum::routing::{get, post};
use sqlx::PgPool;
use tokio::net::TcpListener;
use tokio::sync::RwLock;
use tower_http::cors::CorsLayer;

use crate::handlers::AppState;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    let database_url: String =
        env::var("DATABASE_URL").expect("DATABASE_URL must be set in .env or environment");
    let server_addr: String =
        env::var("SERVER_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".to_string());
    let media_root: PathBuf = env::var("MEDIA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            if PathBuf::from("../tracks").is_dir() {
                PathBuf::from("..")
            } else {
                PathBuf::from(".")
            }
        });

    let db: PgPool = PgPool::connect(&database_url)
        .await
        .expect("Failed to connect to PostgreSQL");

    sqlx::migrate!()
        .run(&db)
        .await
        .expect("Failed to run database migrations");

    let state = AppState {
        db,
        rounds: Arc::new(RwLock::new(HashMap::new())),
        media_root: media_root.clone(),
    };

    let app: Router = Router::new()
        .route("/health", get(handlers::health))
        .route("/api/songs/search", get(handlers::search_songs))
        .route("/api/rounds", post(handlers::start_round))
        .route("/api/rounds/{round_id}", get(handlers::get_round))
        .route("/api/rounds/{round_id}/unlock", post(handlers::unlock_layer))
        .route("/api/rounds/{round_id}/guess", post(handlers::submit_guess))
        .route("/api/rounds/{round_id}/skip", post(handlers::skip_round))
        .route(
            "/api/rounds/{round_id}/layers/{layer_number}/audio",
            get(handlers::get_layer_audio),
        )
        .with_state(state)
        .layer(CorsLayer::permissive());

    let listener: TcpListener = TcpListener::bind(&server_addr)
        .await
        .expect("Failed to bind server address");

    println!(
        "Server listening on http://{server_addr} (media root: {})",
        media_root.display()
    );

    axum::serve(listener, app)
        .await
        .expect("Server crashed");
}
