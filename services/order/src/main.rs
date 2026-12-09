//! Order service — checkout, orders, stock reservation, payment status.

use std::sync::Arc;

use langkah_common::{init_tracing, serve, Config};
use order::catalog_client::{CatalogClient, HttpCatalog};
use order::checkout::Checkout;
use order::handlers::{self, AppState};
use order::repo::{OrderRepo, PgOrderRepo};
use sqlx::postgres::PgPoolOptions;

const DEFAULT_PORT: u16 = 8083;

#[tokio::main]
async fn main() -> Result<(), langkah_common::AppError> {
    init_tracing("order")?;

    let cfg = Config::from_env("order", DEFAULT_PORT)?;
    // Order owns schema `orders`, so Postgres is required.
    let database_url = cfg.require_db()?;

    if cfg.internal_token.is_none() {
        tracing::warn!("INTERNAL_TOKEN is empty — internal status endpoint will reject all calls");
    }
    let catalog_url = std::env::var("CATALOG_URL").unwrap_or_else(|_| "http://catalog:8081".into());

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(database_url)
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("postgres: {e}")))?;

    let pg = PgOrderRepo::new(pool);
    pg.migrate()
        .await
        .map_err(|e| langkah_common::AppError::Upstream(format!("migrate: {e}")))?;

    let repo: Arc<dyn OrderRepo> = Arc::new(pg);
    let catalog: Arc<dyn CatalogClient> = Arc::new(HttpCatalog::new(
        catalog_url,
        // Empty token is passed through: catalog fails closed on an unset token
        // rather than opening its internal API.
        cfg.internal_token.clone().unwrap_or_default(),
    ));

    let state = Arc::new(AppState {
        checkout: Checkout {
            repo: repo.clone(),
            catalog: catalog.clone(),
        },
        repo,
        catalog,
        internal_token: cfg.internal_token.clone().unwrap_or_default(),
    });

    serve("order", cfg.port, handlers::router(state)).await
}
