//! Postgres integration test. Skips (passes trivially) when `TEST_DATABASE_URL`
//! is unset, so `cargo test -p auth` stays green on a plain CI runner while a
//! developer with a DB gets the real thing:
//!
//!   TEST_DATABASE_URL=postgres://langkah:***@localhost:5432/langkah \
//!     cargo test -p auth --test pg_repo
//!
//! What only a real database can prove: the migration creates schema `auth`,
//! `citext` makes the email unique case-insensitively, and an expired session
//! row is invisible to the lookup even before any sweeper runs.

use auth::password::{hash_password, token_hash};
use auth::repo::{AuthRepo, PgAuthRepo};
use sqlx::{postgres::PgPoolOptions, PgPool};

async fn setup() -> Option<(PgAuthRepo, PgPool)> {
    let url = std::env::var("TEST_DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())?;
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect postgres");

    // Clean schema per run so reruns do not inherit users. The migration table
    // lives outside the schema, so it needs its own drop.
    sqlx::query("DROP SCHEMA IF EXISTS auth CASCADE")
        .execute(&pool)
        .await
        .expect("drop schema");
    sqlx::query("DROP TABLE IF EXISTS auth_sqlx_migrations")
        .execute(&pool)
        .await
        .expect("drop migration table");

    let repo = PgAuthRepo::new(pool.clone());
    repo.migrate().await.expect("migrate");
    Some((repo, pool))
}

#[tokio::test]
async fn pg_migration_citext_and_session_expiry() {
    let Some((repo, pool)) = setup().await else {
        eprintln!("TEST_DATABASE_URL unset — skipping Postgres integration test");
        return;
    };

    // The migration really created the three tables.
    let tables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables
         WHERE table_schema = 'auth' AND table_name IN ('users','identities','sessions')",
    )
    .fetch_one(&pool)
    .await
    .expect("count tables");
    assert_eq!(tables, 3, "auth schema is incomplete");

    let email = format!("pg-{}@example.com", uuid::Uuid::new_v4());
    let hash = hash_password("rahasia-sekali").expect("hash");
    let user = repo
        .create_user(&email, Some(&hash), Some("Bai"))
        .await
        .expect("create");

    // citext: the same address in different case must collide.
    let dup = repo.create_user(&email.to_uppercase(), None, None).await;
    assert!(
        matches!(dup, Err(auth::repo::RepoError::EmailTaken)),
        "{dup:?}"
    );

    // The stored hash is the PHC string, and it verifies.
    let creds = repo
        .credentials_by_email(&email)
        .await
        .expect("credentials")
        .expect("exists");
    assert_eq!(creds.user.id, user.id);
    assert_eq!(
        auth::password::verify_password("rahasia-sekali", creds.password_hash.as_deref().unwrap()),
        (true, false)
    );

    let identity = user.id.to_string();
    repo.link_identity(user.id, "password", &identity)
        .await
        .expect("link");
    let found = repo
        .user_by_identity("password", &identity)
        .await
        .expect("lookup")
        .expect("identity resolves");
    assert_eq!(found.id, user.id);

    // A live session resolves; backdating the row hides it immediately.
    let token = "test-token-for-expiry";
    repo.create_session(
        user.id,
        &token_hash(token),
        chrono::Utc::now() + chrono::Duration::days(1),
        Some("test-agent"),
        Some("127.0.0.1"),
    )
    .await
    .expect("create session");
    assert!(repo
        .user_by_session(&token_hash(token))
        .await
        .expect("lookup")
        .is_some());

    sqlx::query("UPDATE auth.sessions SET expires_at = now() - interval '1 second'")
        .execute(&pool)
        .await
        .expect("expire");
    assert!(repo
        .user_by_session(&token_hash(token))
        .await
        .expect("lookup")
        .is_none());

    repo.delete_session(&token_hash(token))
        .await
        .expect("delete");
}
