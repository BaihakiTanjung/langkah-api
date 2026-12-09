//! Shared bootstrap for Langkah services: config, telemetry, error type, health.
//!
//! Every service is a thin shell around this crate. The point is that the four
//! crates cannot drift on how they read `PORT`, emit errors, or answer `/health`
//! — those are the things a CI matrix and a kubelet probe actually depend on.

use std::sync::Arc;

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde::Serialize;

/// Service name, injected at compile time by each binary's `main`.
pub const fn service_name() -> &'static str {
    env!("CARGO_PKG_NAME")
}

/// Structured startup error. `Box<dyn Error>` would do, but a typed error keeps
/// `main` returning `Result<(), AppError>` without `anyhow` at the boundary.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("missing required environment variable: {0}")]
    MissingEnv(&'static str),
    #[error("invalid value for {var}: {source}")]
    InvalidEnv {
        var: &'static str,
        #[source]
        source: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("bind {addr} failed: {source}")]
    Bind {
        addr: String,
        #[source]
        source: std::io::Error,
    },
    #[error("service error: {0}")]
    Upstream(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        // 5xx for infra failures, 4xx only for bad input — never leak the
        // internal message to the client; log it instead.
        let status = match self {
            AppError::MissingEnv(_) | AppError::InvalidEnv { .. } | AppError::Bind { .. } => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
            AppError::Upstream(_) => StatusCode::BAD_GATEWAY,
        };
        tracing::error!(error = %self, status = status.as_u16(), "request failed");
        (
            status,
            Json(ErrorBody {
                error: "internal error",
            }),
        )
            .into_response()
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: &'static str,
}

/// Runtime configuration, resolved once at startup.
///
/// Optional fields are optional *per service*: `catalog`/`order` need Postgres,
/// `cart` needs Redis, `web` needs neither. A service that requires one passes
/// `true` to [`Config::require_db`] / [`Config::require_redis`] so a missing
/// value fails at boot instead of at the first request.
#[derive(Debug, Clone)]
pub struct Config {
    pub service: &'static str,
    pub port: u16,
    pub database_url: Option<String>,
    pub redis_url: Option<String>,
    pub internal_token: Option<String>,
}

impl Config {
    /// `default_port` is the service's documented port (catalog 8081, cart 8082,
    /// order 8083). `PORT` overrides it — k8s manifests set it explicitly anyway.
    pub fn from_env(service: &'static str, default_port: u16) -> Result<Self, AppError> {
        let port = match std::env::var("PORT") {
            Ok(raw) => raw.parse().map_err(|source| AppError::InvalidEnv {
                var: "PORT",
                source: Box::new(source),
            })?,
            Err(_) => default_port,
        };

        Ok(Self {
            service,
            port,
            database_url: non_empty("DATABASE_URL"),
            redis_url: non_empty("REDIS_URL"),
            internal_token: non_empty("INTERNAL_TOKEN"),
        })
    }

    pub fn require_db(&self) -> Result<&str, AppError> {
        self.database_url
            .as_deref()
            .ok_or(AppError::MissingEnv("DATABASE_URL"))
    }

    pub fn require_redis(&self) -> Result<&str, AppError> {
        self.redis_url
            .as_deref()
            .ok_or(AppError::MissingEnv("REDIS_URL"))
    }

    pub fn require_internal_token(&self) -> Result<&str, AppError> {
        self.internal_token
            .as_deref()
            .ok_or(AppError::MissingEnv("INTERNAL_TOKEN"))
    }
}

fn non_empty(key: &'static str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

/// Loads `.env` (no-op in k8s, harmless locally) and installs a JSON-ish
/// `tracing` subscriber filtered by `RUST_LOG` (default `info`).
///
/// Also installs the process-wide rustls CryptoProvider. The workspace builds
/// `reqwest` with `rustls-no-provider` (to keep aws-lc-rs' cmake/asm out of the
/// image), which means no provider is compiled in by default and the *first*
/// `reqwest::Client::build()` panics. Installing it here — in the one function
/// every binary calls before it touches the network — is what keeps `order`
/// (plain HTTP to catalog today, https tomorrow) from having to remember.
pub fn init_tracing(service: &'static str) -> Result<(), AppError> {
    let _ = dotenvy::dotenv_override();

    // Err means another thread won the race, which is fine: one provider for
    // the process is exactly the requirement. ring over aws-lc-rs for the same
    // reason as services/auth (no cmake/nasm in the build image); rustls 0.23
    // deprecates ring's provider for lacking post-quantum KEX — accepted, and
    // the upgrade is a feature swap once aws-lc-sys fits the build image.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();

    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(true)
        // Order matters: `with_current_span` only exists on the JSON builder,
        // so calling it before `.json()` is an E0599 (this repo hit that in CI).
        .json()
        .with_current_span(true)
        .init();

    tracing::info!(service, version = env!("CARGO_PKG_VERSION"), "boot");
    Ok(())
}

/// `GET /health` payload. Shape is fixed: probes and dashboards read `status`,
/// humans read `service`.
#[derive(Serialize)]
pub struct Health {
    pub status: &'static str,
    pub service: &'static str,
}

pub async fn health(service: &'static str) -> Json<Health> {
    Json(Health {
        status: "ok",
        service,
    })
}

/// Builds the shared router skeleton: `/health` plus an outbound
/// `tower_http::trace` layer. Services add their own routes on top with
/// [`base_router`] then `.merge(...)`.
pub fn base_router(service: &'static str) -> axum::Router {
    axum::Router::new()
        .route("/health", axum::routing::get(move || health(service)))
        .layer(tower_http::trace::TraceLayer::new_for_http())
}

/// Binds the service port and serves `router` until SIGTERM/Ctrl-C.
///
/// Shared so all four services shut down the same way — a rolling update that
/// waits for graceful shutdown is the difference between dropped cart writes
/// and none.
pub async fn serve(service: &'static str, port: u16, router: axum::Router) -> Result<(), AppError> {
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .map_err(|source| AppError::Bind {
            addr: addr.clone(),
            source,
        })?;

    tracing::info!(service, %addr, "listening");

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .map_err(|source| AppError::Bind { addr, source })
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut sig) => {
                sig.recv().await;
            }
            Err(e) => {
                tracing::warn!(error = %e, "SIGTERM handler unavailable");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

/// `Arc`-wrapper helper so services can share state without repeating
/// `Arc::new` + clone types.
pub fn shared<T>(value: T) -> Arc<T> {
    Arc::new(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_name_is_the_crate() {
        assert_eq!(service_name(), "langkah-common");
    }

    #[test]
    fn config_defaults_come_from_argument_not_env() {
        let cfg = Config::from_env("demo", 9081).expect("config");
        assert_eq!(cfg.port, 9081);
        assert_eq!(cfg.service, "demo");
    }

    #[test]
    fn missing_db_is_a_typed_error() {
        let cfg = Config::from_env("demo", 1).expect("config");
        assert!(matches!(
            cfg.require_db(),
            Err(AppError::MissingEnv("DATABASE_URL"))
        ));
    }

    #[tokio::test]
    async fn health_reports_ok_and_service() {
        let Json(h) = health("demo").await;
        assert_eq!(h.status, "ok");
        assert_eq!(h.service, "demo");
    }
}
