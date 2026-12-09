use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use super::{AuthRepo, Credentials, RepoError, RepoResult};
use crate::model::User;

/// All SQL for the service. Outside `repo/` the only sqlx import is `main.rs`'s
/// `PgPoolOptions`, so a handler can never sneak a query in.
#[derive(Clone)]
pub struct PgAuthRepo {
    pool: PgPool,
}

/// sqlx 0.9's `query` only accepts `&'static str` (`SqlSafeStr`), so the repeated
/// column list is spliced at compile time rather than `format!`-ed into a
/// `String`. Same SQL, no injection surface, no `AssertSqlSafe` escape hatch.
macro_rules! user_query {
    ($tail:literal) => {
        concat!(
            "SELECT u.id, u.email::text AS email, u.display_name, u.created_at ",
            "FROM auth.users u ",
            $tail
        )
    };
}

impl PgAuthRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        // auth, catalog, cart and order share one database, so the default
        // `_sqlx_migrations` table is contended: booting auth against a table
        // that already records order's version 2 fails with `VersionMissing(2)`.
        // One migration table per service ends that collision — same reason
        // `catalog` does it.
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.dangerous_set_table_name("auth_sqlx_migrations");
        migrator.run(&self.pool).await
    }

    fn row_to_user(row: &sqlx::postgres::PgRow) -> RepoResult<User> {
        Ok(User {
            id: row.try_get("id")?,
            email: row.try_get("email")?,
            display_name: row.try_get("display_name")?,
            created_at: row.try_get("created_at")?,
        })
    }
}

#[async_trait]
impl AuthRepo for PgAuthRepo {
    async fn create_user(
        &self,
        email: &str,
        password_hash: Option<&str>,
        display_name: Option<&str>,
    ) -> RepoResult<User> {
        // `citext` makes the unique index case-insensitive, so the 23505 below
        // fires for Bai@x.com vs bai@x.com too — no pre-SELECT race window.
        let row = sqlx::query(
            "INSERT INTO auth.users (email, password_hash, display_name)
             VALUES ($1, $2, $3)
             RETURNING id, email::text AS email, display_name, created_at",
        )
        .bind(email)
        .bind(password_hash)
        .bind(display_name)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db) if db.is_unique_violation() => RepoError::EmailTaken,
            _ => RepoError::from(e),
        })?;
        Self::row_to_user(&row)
    }

    async fn link_identity(
        &self,
        user_id: Uuid,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<()> {
        sqlx::query(
            "INSERT INTO auth.identities (user_id, provider, provider_subject)
             VALUES ($1, $2, $3)",
        )
        .bind(user_id)
        .bind(provider)
        .bind(provider_subject)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn user_by_identity(
        &self,
        provider: &str,
        provider_subject: &str,
    ) -> RepoResult<Option<User>> {
        let row = sqlx::query(user_query!(
            "JOIN auth.identities i ON i.user_id = u.id
             WHERE i.provider = $1 AND i.provider_subject = $2"
        ))
        .bind(provider)
        .bind(provider_subject)
        .fetch_optional(&self.pool)
        .await?;
        row.as_ref().map(Self::row_to_user).transpose()
    }

    async fn credentials_by_email(&self, email: &str) -> RepoResult<Option<Credentials>> {
        let row = sqlx::query(
            "SELECT id, email::text AS email, display_name, created_at, password_hash
             FROM auth.users WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(&self.pool)
        .await?;

        let Some(row) = row else { return Ok(None) };
        Ok(Some(Credentials {
            user: Self::row_to_user(&row)?,
            password_hash: row.try_get("password_hash")?,
        }))
    }

    async fn set_password_hash(&self, user_id: Uuid, hash: &str) -> RepoResult<()> {
        sqlx::query("UPDATE auth.users SET password_hash = $2, updated_at = now() WHERE id = $1")
            .bind(user_id)
            .bind(hash)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    async fn create_session(
        &self,
        user_id: Uuid,
        token_hash: &[u8],
        expires_at: DateTime<Utc>,
        user_agent: Option<&str>,
        ip: Option<&str>,
    ) -> RepoResult<()> {
        sqlx::query(
            "INSERT INTO auth.sessions (user_id, token_hash, expires_at, user_agent, ip)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .bind(user_agent)
        .bind(ip)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    async fn user_by_session(&self, token_hash: &[u8]) -> RepoResult<Option<User>> {
        // Expiry is part of the WHERE, not a follow-up check: an expired row can
        // never be returned even if a sweeper has not run yet.
        let row = sqlx::query(user_query!(
            "JOIN auth.sessions s ON s.user_id = u.id
             WHERE s.token_hash = $1 AND s.expires_at > now()"
        ))
        .bind(token_hash)
        .fetch_optional(&self.pool)
        .await?;
        row.as_ref().map(Self::row_to_user).transpose()
    }

    async fn delete_session(&self, token_hash: &[u8]) -> RepoResult<()> {
        sqlx::query("DELETE FROM auth.sessions WHERE token_hash = $1")
            .bind(token_hash)
            .execute(&self.pool)
            .await?;
        Ok(())
    }
}
