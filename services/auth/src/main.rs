//! Auth service — password login, Google OAuth, session cookie.
//!
//! Bootstrap is the shared one: `langkah_common` owns tracing, config and
//! graceful shutdown. Two things are specific to this service: Postgres is
//! mandatory (it owns schema `auth`) and Google credentials are *optional* — the
//! owner has not minted them yet, and a missing client id must not stop the pod.

use std::sync::Arc;

use auth::google::GoogleConfig;
use auth::handlers::{self, AppState};
use auth::repo::PgAuthRepo;
use auth::throttle::LoginThrottle;
use langkah_common::{init_tracing, serve, Config};
use sqlx::postgres::PgPoolOptions;

const DEFAULT_PORT: u16 = 8084;

#[tokio::main]
async fn main() -> Result<(), langkah_common::AppError> {
    init_tracing("auth")?;

    let cfg = Config::from_env("auth", DEFAULT_PORT)?;
    let database_url = cfg.require_db()?;

    let google = GoogleConfig::from_env();
    if !google.configured() {
        tracing::warn!("GOOGLE_CLIENT_ID/SECRET kosong — /api/v1/auth/google/* akan membalas 503");
    }

    let session_ttl_days = std::env::var("SESSION_TTL_DAYS")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(30);

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("postgres: {e}")))?;

    let pg = PgAuthRepo::new(pool);
    pg.migrate()
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("migrate: {e}")))?;

    let state = Arc::new(AppState {
        repo: Arc::new(pg),
        throttle: LoginThrottle::new(),
        google,
        session_ttl_days,
        http: handlers::http_client(),
    });

    serve("auth", cfg.port, handlers::router(state)).await
}
