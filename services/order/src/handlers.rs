//! HTTP surface. Handlers own no SQL and no pricing — they extract, delegate,
//! and shape responses.

use std::sync::Arc;

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::{Deserialize, Serialize};

use crate::catalog_client::CatalogClient;
use crate::checkout::Checkout;
use crate::error::ApiError;
use crate::model::{CheckoutInput, CheckoutResponse, Order, Status, StatusInput};
use crate::repo::{OrderRepo, RepoError};

pub struct AppState {
    pub checkout: Checkout,
    pub repo: Arc<dyn OrderRepo>,
    pub catalog: Arc<dyn CatalogClient>,
    pub internal_token: String,
}

pub type SharedState = Arc<AppState>;

#[derive(Serialize)]
pub struct Envelope<T> {
    pub data: T,
    pub meta: Option<serde_json::Value>,
}

impl<T> Envelope<T> {
    pub fn data(data: T) -> Self {
        Self { data, meta: None }
    }
}

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "service": "order" }))
}

/// The header is mandatory: without it a retried POST is a second order, and
/// the client has no way to tell the difference (spec.md §7.1).
pub async fn create_order(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Json(body): Json<CheckoutInput>,
) -> Result<impl IntoResponse, ApiError> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .ok_or_else(|| {
            ApiError::bad_request(
                "IDEMPOTENCY_KEY_REQUIRED",
                "Idempotency-Key header is required",
            )
        })?;
    if key.len() > 64 {
        return Err(ApiError::bad_request(
            "VALIDATION",
            "Idempotency-Key must be <= 64 chars",
        ));
    }

    let (response, created) = state.checkout.place(body, key).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((status, Json(Envelope::data(response))))
}

pub async fn get_order(
    State(state): State<SharedState>,
    Path(order_no): Path<String>,
) -> Result<Json<Envelope<Order>>, ApiError> {
    let order = state
        .repo
        .by_no(&order_no)
        .await
        .map_err(repo_err)?
        .ok_or_else(|| ApiError::not_found("ORDER_NOT_FOUND"))?;
    Ok(Json(Envelope::data(order)))
}

#[derive(Deserialize)]
pub struct HistoryParams {
    phone: String,
}

pub async fn list_orders(
    State(state): State<SharedState>,
    Query(params): Query<HistoryParams>,
) -> Result<Json<Envelope<Vec<Order>>>, ApiError> {
    if params.phone.trim().is_empty() {
        return Err(ApiError::bad_request("VALIDATION", "phone is required"));
    }
    let orders = state.repo.by_phone(&params.phone).await.map_err(repo_err)?;
    Ok(Json(Envelope::data(orders)))
}

pub async fn update_status(
    State(state): State<SharedState>,
    headers: HeaderMap,
    Path(order_no): Path<String>,
    Json(body): Json<StatusInput>,
) -> Result<Json<Envelope<Order>>, ApiError> {
    check_internal(&headers, &state.internal_token)?;

    let next = Status::parse(&body.status).ok_or_else(|| {
        ApiError::bad_request("VALIDATION", format!("unknown status {}", body.status))
    })?;

    let current = state
        .repo
        .by_no(&order_no)
        .await
        .map_err(repo_err)?
        .ok_or_else(|| ApiError::not_found("ORDER_NOT_FOUND"))?;

    if !current.status.can_transition_to(next) {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "INVALID_TRANSITION",
            format!(
                "{} cannot move from {} to {}",
                order_no,
                current.status.as_str(),
                next.as_str()
            ),
        ));
    }

    let updated = state
        .repo
        .update_status(&order_no, current.status, next)
        .await
        .map_err(repo_err)?;

    state
        .repo
        .log_event(&order_no, Some(current.status), next, body.note.as_deref())
        .await
        .map_err(repo_err)?;

    if next.releases_stock() {
        // Stock was held by catalog under this order number; give it back. A
        // failure is logged, not fatal — the state change already committed and
        // the reconciliation job will retry.
        for item in &current.items {
            if let Err(e) = state.catalog.release(&item.sku, item.qty).await {
                tracing::error!(order_no = %order_no, sku = %item.sku, error = %e, "status release failed");
            }
        }
    }

    Ok(Json(Envelope::data(updated)))
}

/// Constant-time compare so a token guess cannot be timed out of the process.
fn check_internal(headers: &HeaderMap, expected: &str) -> Result<(), ApiError> {
    let given = headers
        .get("x-internal-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if expected.is_empty() || !constant_time_eq(expected.as_bytes(), given.as_bytes()) {
        return Err(ApiError::new(
            StatusCode::UNAUTHORIZED,
            "INTERNAL_AUTH",
            "missing or invalid X-Internal-Token",
        ));
    }
    Ok(())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn repo_err(e: RepoError) -> ApiError {
    match e {
        RepoError::NotFound(_) => ApiError::not_found("ORDER_NOT_FOUND"),
        RepoError::Conflict { .. } => ApiError::new(
            StatusCode::CONFLICT,
            "INVALID_TRANSITION",
            "status changed concurrently",
        ),
        RepoError::DuplicateKey => ApiError::new(
            StatusCode::CONFLICT,
            "DUPLICATE_KEY",
            "duplicate idempotency key",
        ),
        RepoError::Db(e) => ApiError::from_internal(e),
    }
}

pub fn router(state: SharedState) -> axum::Router {
    use axum::routing::{get, post};

    axum::Router::new()
        .route("/health", get(health))
        .route("/api/v1/orders", post(create_order).get(list_orders))
        .route("/api/v1/orders/{order_no}", get(get_order))
        .route("/internal/v1/orders/{order_no}/status", post(update_status))
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}

// Re-exported for tests that assert on the body shape.
pub type CreateResponse = CheckoutResponse;
