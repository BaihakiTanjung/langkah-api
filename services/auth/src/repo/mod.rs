//! Persistence. Handlers only ever see `Arc<dyn AuthRepo>` — that is what makes
//! the whole HTTP flow testable without a Postgres.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use uuid::Uuid;

use crate::model::User;

#[derive(Debug, thiserror::Error)]
pub enum RepoError {
    /// The email unique index fired. Callers turn this into 409.
    #[error("email already registered")]
    EmailTaken,
    #[error("database error: {0}")]
    Db(String),
}

impl From<sqlx::Error> for RepoError {
    fn from(e: sqlx::Error) -> Self {
        RepoError::Db(e.to_string())
    }
}

pub type RepoResult<T> = Result<T, RepoError>;

/// Credentials for the password provider. `password_hash` is `None` for an
/// account created through Google that never set one.
#[derive(Debug, Clone)]
pub struct Credentials {
    pub user: User,
    pub password_hash: Option<String>,
}

#[async_trait]
pub trait AuthRepo: Send + Sync {
    async fn create_user(
        &self,
        email: &str,
        password_hash: Option<&str>,
        display_name: Option<&str>,
    ) -> RepoResult<User>;

    /// Attaches a provider identity to a user. `(provider, provider_subject)`
    /// is unique, so this is what stops one Google account becoming two.
    async fn link_identity(
        &self,
        user_id: Uuid,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<()>;

    async fn user_by_identity(
        &self,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<Option<User>>;

    async fn credentials_by_email(&self, email: &str) -> RepoResult<Option<Credentials>>;

    async fn set_password_hash(&self, user_id: Uuid, hash: &str) -> RepoResult<()>;

    /// `token_hash` is the sha256 of the cookie value, never the value itself.
    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        expires_at: DateTime<Utc>,
        user_agent: Option<&str>,
        ip: Option<&str>,
    ) -> RepoResult<()>;

    /// `None` for unknown *and* expired tokens: the caller answers 401 either
    /// way, so the two cases do not need to be distinguishable.
    async fn user_by_session(&self, token_hash: &[u8]) -> RepoResult<Option<User>>;

    async fn delete_session(&self, token_hash: &[u8]) -> RepoResult<()>;
}

mod memory;
mod pg;

pub use memory::InMemoryAuthRepo;
pub use pg::PgAuthRepo;
