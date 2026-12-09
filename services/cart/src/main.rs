//! Cart service — cart state in Redis, no Postgres tables.
//!
//! Handlers never see a Redis type: they talk to `Arc<dyn CartRepo>`, so the
//! test suite runs against `InMemoryCartRepo` with no server.

mod handlers;
mod model;
mod repo;

#[cfg(test)]
mod tests;

use std::sync::Arc;

use langkah_common::{base_router, init_tracing, serve, Config};

use crate::handlers::AppState;
use crate::repo::RedisCartRepo;

const DEFAULT_PORT: u16 = 8082;

#[tokio::main]
async fn main() -> Result<(), langkah_common::AppError> {
    init_tracing("cart")?;

    let cfg = Config::from_env("cart", DEFAULT_PORT)?;
    // Cart has no database; Redis is its source of truth, so REDIS_URL is
    // mandatory here (secret `langkah-cache` in k8s).
    let redis_url = cfg.require_redis()?;

    let repo = RedisCartRepo::connect(redis_url)
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("redis: {e:?}")))?;

    let state = Arc::new(AppState {
        repo: Arc::new(repo),
    });
    let router = base_router("cart").merge(handlers::router(state));

    serve("cart", cfg.port, router).await
}
