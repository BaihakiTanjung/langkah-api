//! Order persistence. Handlers only ever see `Arc<dyn OrderRepo>` — no handler
//! touches sqlx, which is what makes the checkout flow testable without a DB.

use async_trait::async_trait;

use crate::model::{NewOrder, Order, Status};

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    #[error("order not found: {0}")]
    NotFound(String),
    #[error("status changed concurrently: expected {expected}, found {found}")]
    Conflict { expected: String, found: String },
    #[error("duplicate idempotency key")]
    DuplicateKey,
    #[error("database error: {0}")]
    Db(String),
}

impl From<sqlx::Error> for RepoError {
    fn from(e: sqlx::Error) -> Self {
        RepoError::Db(e.to_string())
    }
}

pub type RepoResult<T> = Result<T, RepoError>;

#[async_trait]
pub trait OrderRepo: Send + Sync {
    /// Mints `order_no` from the daily counter and writes order + items in one
    /// transaction. A duplicate `idempotency_key` surfaces as
    /// [`RepoError::DuplicateKey`]; the caller re-reads and returns the winner.
    async fn create(&self, new: NewOrder) -> RepoResult<Order>;

    async fn by_no(&self, order_no: &str) -> RepoResult<Option<Order>>;

    async fn by_phone(&self, phone: &str) -> RepoResult<Vec<Order>>;

    async fn by_idempotency_key(&self, key: &str) -> RepoResult<Option<Order>>;

    /// Compare-and-set: only flips when the stored status still equals `from`,
    /// so a concurrent admin action cannot be silently overwritten.
    async fn update_status(&self, order_no: &str, from: Status, to: Status) -> RepoResult<Order>;

    async fn log_event(
        &self,
        order_no: &str,
        from: Option<Status>,
        to: Status,
        note: Option<&str>,
    ) -> RepoResult<()>;
}

mod memory;
mod pg;

pub use memory::InMemoryOrderRepo;
pub use pg::PgOrderRepo;
