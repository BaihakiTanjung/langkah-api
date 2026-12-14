use std::sync::Arc;

use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::Json;
use serde::Deserialize;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::model::*;
use crate::repo::ProductRepo;

/// Handler hanya tahu `Arc<dyn ProductRepo>`. Tidak ada sqlx di sini — itu yang
/// membuat decorator cache dan mock in-memory bisa dipakai tanpa mengubah handler.
pub type AppState = Arc<dyn ProductRepo>;

pub async fn health() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "status": "ok", "service": "catalog" }))
}

#[derive(Debug, Deserialize)]
pub struct ListParams {
    category: Option<String>,
    brand: Option<String>,
    size: Option<String>,
    color: Option<String>,
    min_price: Option<i32>,
    max_price: Option<i32>,
    q: Option<String>,
    sort: Option<String>,
    page: Option<i64>,
    per_page: Option<i64>,
}

impl ListParams {
    fn into_filter(self) -> AppResult<ProductFilter> {
        let sort =
            Sort::parse(self.sort.as_deref().unwrap_or("newest")).map_err(AppError::Validation)?;
        Ok(ProductFilter {
            category: self.category,
            brand: self.brand,
            size: self.size,
            color: self.color,
            min_price: self.min_price,
            max_price: self.max_price,
            q: self.q,
            sort,
            page: self.page.unwrap_or(1),
            per_page: self.per_page.unwrap_or(24),
        })
    }
}

pub async fn list_products(
    State(repo): State<AppState>,
    Query(params): Query<ListParams>,
) -> AppResult<Json<Envelope<Vec<Product>>>> {
    let filter = params.into_filter()?;
    let page = repo.list(filter).await?;
    Ok(Json(Envelope::paged(
        page.items,
        page.page,
        page.per_page,
        page.total,
    )))
}

pub async fn get_product(
    State(repo): State<AppState>,
    Path(slug): Path<String>,
) -> AppResult<Json<Envelope<ProductDetail>>> {
    let detail = repo.by_slug(&slug).await?.ok_or(AppError::NotFound)?;
    Ok(Json(Envelope::data(detail)))
}

pub async fn list_categories(
    State(repo): State<AppState>,
) -> AppResult<Json<Envelope<Vec<Category>>>> {
    Ok(Json(Envelope::data(repo.categories().await?)))
}

#[derive(Debug, Deserialize)]
pub struct FacetParams {
    category: Option<String>,
    brand: Option<String>,
    // Diterima tapi diabaikan: facet tidak boleh menyusut oleh nilainya sendiri.
    #[allow(dead_code)]
    size: Option<String>,
    #[allow(dead_code)]
    color: Option<String>,
    #[allow(dead_code)]
    q: Option<String>,
    #[allow(dead_code)]
    min_price: Option<i32>,
    #[allow(dead_code)]
    max_price: Option<i32>,
}

impl FacetParams {
    fn into_filter(self) -> FacetFilter {
        FacetFilter {
            category: self.category.filter(|s| !s.is_empty()),
            brand: self.brand.filter(|s| !s.is_empty()),
        }
    }
}

pub async fn get_filters(
    State(repo): State<AppState>,
    Query(params): Query<FacetParams>,
) -> AppResult<Json<Envelope<Facets>>> {
    Ok(Json(Envelope::data(
        repo.facets(&params.into_filter()).await?,
    )))
}

/// Token internal dibaca dari env. Kosong = semua request internal ditolak,
/// jadi salah konfigurasi gagal tertutup (fail closed), bukan terbuka.
fn check_internal(headers: &HeaderMap) -> AppResult<()> {
    let expected = std::env::var("INTERNAL_TOKEN").unwrap_or_default();
    let given = headers
        .get("x-internal-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if expected.is_empty() || !constant_time_eq(expected.as_bytes(), given.as_bytes()) {
        return Err(AppError::Unauthorized);
    }
    Ok(())
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

pub async fn reserve(
    State(repo): State<AppState>,
    headers: HeaderMap,
    Path(sku): Path<String>,
    Json(body): Json<QtyRequest>,
) -> AppResult<Json<Envelope<StockReservation>>> {
    check_internal(&headers)?;
    Ok(Json(Envelope::data(
        repo.reserve_stock(&sku, body.qty).await?,
    )))
}

pub async fn release(
    State(repo): State<AppState>,
    headers: HeaderMap,
    Path(sku): Path<String>,
    Json(body): Json<QtyRequest>,
) -> AppResult<Json<Envelope<serde_json::Value>>> {
    check_internal(&headers)?;
    repo.release_stock(&sku, body.qty).await?;
    Ok(Json(Envelope::data(
        serde_json::json!({ "sku": sku, "released": body.qty }),
    )))
}

pub async fn admin_create(
    State(repo): State<AppState>,
    headers: HeaderMap,
    Json(body): Json<NewProduct>,
) -> AppResult<Json<Envelope<ProductDetail>>> {
    check_internal(&headers)?;
    Ok(Json(Envelope::data(repo.create(body).await?)))
}

pub async fn admin_update(
    State(repo): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateProduct>,
) -> AppResult<Json<Envelope<ProductDetail>>> {
    check_internal(&headers)?;
    Ok(Json(Envelope::data(repo.update(id, body).await?)))
}

pub async fn admin_delete(
    State(repo): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> AppResult<Json<Envelope<serde_json::Value>>> {
    check_internal(&headers)?;
    repo.delete(id).await?;
    Ok(Json(Envelope::data(serde_json::json!({ "deleted": id }))))
}

pub fn router(state: AppState) -> axum::Router {
    use axum::routing::{get, post, put};

    axum::Router::new()
        .route("/health", get(health))
        .route("/api/v1/products", get(list_products))
        .route("/api/v1/products/{slug}", get(get_product))
        .route("/api/v1/categories", get(list_categories))
        .route("/api/v1/filters", get(get_filters))
        .route("/internal/v1/variants/{sku}/reserve", post(reserve))
        .route("/internal/v1/variants/{sku}/release", post(release))
        .route("/api/v1/admin/products", post(admin_create))
        .route(
            "/api/v1/admin/products/{id}",
            put(admin_update).delete(admin_delete),
        )
        .layer(tower_http::trace::TraceLayer::new_for_http())
        .with_state(state)
}
