//! Catalog service — products, variants, categories, stock, search.
//!
//! Bootstrap follows every other Langkah service: `langkah_common` owns tracing,
//! config, and graceful shutdown. The only extra step is wiring the repository
//! decorator, and the only thing this binary knows about the repo is the trait.

use std::sync::Arc;

use catalog::cache::RedisCache;
use catalog::handlers;
use catalog::repo::{cached::CachedProductRepo, pg::PgProductRepo, ProductRepo};
use langkah_common::{init_tracing, serve, Config};

const DEFAULT_PORT: u16 = 8081;

#[tokio::main]
async fn main() -> Result<(), langkah_common::AppError> {
    init_tracing("catalog")?;

    let cfg = Config::from_env("catalog", DEFAULT_PORT)?;
    let database_url = cfg.require_db()?;

    if cfg.internal_token.is_none() {
        tracing::warn!("INTERNAL_TOKEN kosong — semua endpoint internal akan menolak request");
    }

    let pg = PgProductRepo::connect(database_url, 10)
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("postgres: {e}")))?;
    pg.migrate()
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("migrate: {e}")))?;

    let pg: Arc<dyn ProductRepo> = Arc::new(pg);

    // Redis mati bukan alasan gagal start — jalan dari DB, log warning.
    let repo: Arc<dyn ProductRepo> = match &cfg.redis_url {
        Some(url) => match RedisCache::connect(url).await {
            Ok(cache) => {
                tracing::info!("cache redis aktif");
                Arc::new(CachedProductRepo::new(pg, Arc::new(cache)))
            }
            Err(e) => {
                tracing::warn!(error = %e, "redis tidak bisa dihubungi, berjalan tanpa cache");
                pg
            }
        },
        None => {
            tracing::warn!("REDIS_URL kosong — berjalan tanpa cache");
            pg
        }
    };

    serve("catalog", cfg.port, handlers::router(repo)).await
}
