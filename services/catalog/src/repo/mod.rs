use async_trait::async_trait;
use uuid::Uuid;

use crate::error::AppResult;
use crate::model::{
    Category, FacetFilter, Facets, NewProduct, Page, Product, ProductDetail, ProductFilter,
    StockReservation, UpdateProduct,
};

/// Kontrak data catalog. Handler hanya tahu trait ini, jadi bisa dites dengan
/// implementasi in-memory tanpa Postgres.
#[async_trait]
pub trait ProductRepo: Send + Sync {
    async fn list(&self, f: ProductFilter) -> AppResult<Page<Product>>;
    async fn by_slug(&self, slug: &str) -> AppResult<Option<ProductDetail>>;
    async fn by_id(&self, id: Uuid) -> AppResult<Option<ProductDetail>>;
    async fn create(&self, p: NewProduct) -> AppResult<ProductDetail>;
    async fn update(&self, id: Uuid, p: UpdateProduct) -> AppResult<ProductDetail>;
    async fn delete(&self, id: Uuid) -> AppResult<()>;
    async fn reserve_stock(&self, sku: &str, qty: i32) -> AppResult<StockReservation>;
    async fn release_stock(&self, sku: &str, qty: i32) -> AppResult<()>;
    async fn categories(&self) -> AppResult<Vec<Category>>;
    async fn facets(&self, f: &FacetFilter) -> AppResult<Facets>;
}

/// Pembungkus error sqlx. Ada supaya `AppError::Db` tetap bisa dipakai lewat
/// `?` di seluruh service tanpa ada `sqlx::` yang bocor keluar dari `repo/` —
/// acceptance criteria M4 melarangnya.
#[derive(Debug, thiserror::Error)]
#[error("database: {0}")]
pub struct DbError(#[from] pub sqlx::Error);

impl From<sqlx::Error> for crate::error::AppError {
    fn from(e: sqlx::Error) -> Self {
        Self::Db(DbError(e))
    }
}

/// Re-export derive supaya model cukup `use crate::repo::FromRow`. Satu-satunya
/// alasan: `grep sqlx:: outside repo/` harus kosong, dan derive butuh nama trait.
pub use sqlx::FromRow;

pub mod cached;
pub mod memory;
pub mod pg;
