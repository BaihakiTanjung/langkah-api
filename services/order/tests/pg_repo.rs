//! Postgres integration test. Skips (passes trivially) when `TEST_DATABASE_URL`
//! is unset, so `cargo test -p order` stays green on a plain CI runner while a
//! developer with a DB gets the real thing:
//!
//!   TEST_DATABASE_URL=postgres://langkah:langkah@localhost:5432/langkah \
//!     cargo test -p order --test pg_repo
//!
//! Each run uses its own schema-free unique idempotency keys, so reruns do not
//! collide and no truncation is needed.

use std::sync::Arc;

use async_trait::async_trait;
use order::catalog_client::{CatalogClient, CatalogError, CatalogProduct};
use order::checkout::Checkout;
use order::model::{NewOrder, OrderItem, Status};
use order::repo::{OrderRepo, PgOrderRepo, RepoError};
use sqlx::postgres::PgPoolOptions;

fn database_url() -> Option<String> {
    std::env::var("TEST_DATABASE_URL")
        .ok()
        .filter(|v| !v.is_empty())
}

struct NoCatalog;

#[async_trait]
impl CatalogClient for NoCatalog {
    async fn product(&self, _slug: &str) -> Result<CatalogProduct, CatalogError> {
        Err(CatalogError::Unavailable("not used".into()))
    }
    async fn reserve(&self, _sku: &str, _qty: i32) -> Result<(), CatalogError> {
        Ok(())
    }
    async fn release(&self, _sku: &str, _qty: i32) -> Result<(), CatalogError> {
        Ok(())
    }
}

fn sample(key: &str) -> NewOrder {
    NewOrder {
        order_no: String::new(),
        customer_name: "Bai".into(),
        customer_phone: "+628123456789".into(),
        customer_email: Some("bai@example.com".into()),
        ship_address: "Jl. Braga 12".into(),
        ship_city: "Bandung".into(),
        ship_postal: "40111".into(),
        note: None,
        subtotal: 498_000,
        shipping_cost: 0,
        total: 498_000,
        payment_method: Some("bank_transfer".into()),
        payment_ref: None,
        idempotency_key: key.into(),
        items: vec![OrderItem {
            sku: "LKH-SND-BLK-42".into(),
            product_slug: "sandal-kulit".into(),
            name: "Sandal Kulit Bandung".into(),
            size: Some("42".into()),
            color: Some("Hitam".into()),
            unit_price: 249_000,
            qty: 2,
            line_total: 498_000,
        }],
    }
}

#[tokio::test]
async fn pg_roundtrip_order_no_idempotency_and_transitions() {
    let Some(url) = database_url() else {
        eprintln!("TEST_DATABASE_URL unset — skipping Postgres integration test");
        return;
    };

    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect");
    let repo = PgOrderRepo::new(pool);
    repo.migrate().await.expect("migrate");
    let repo = Arc::new(repo);

    let key = format!("pgtest-{}", uuid::Uuid::new_v4());

    let order = repo.create(sample(&key)).await.expect("create");
    assert!(
        order.order_no.starts_with("LK-"),
        "order_no: {}",
        order.order_no
    );
    assert_eq!(order.total, 498_000);
    assert_eq!(order.items.len(), 1);
    assert_eq!(order.status, Status::Pending);

    // Duplicate idempotency key is a typed error, not a second row.
    let dup = repo.create(sample(&key)).await;
    assert!(matches!(dup, Err(RepoError::DuplicateKey)), "got {dup:?}");

    // The unique index also blocks it at the SQL level.
    let found = repo.by_idempotency_key(&key).await.expect("lookup");
    assert_eq!(found.expect("found").order_no, order.order_no);

    // Legal transition, then an illegal one against the real UPDATE ... WHERE.
    let paid = repo
        .update_status(&order.order_no, Status::Pending, Status::Paid)
        .await
        .expect("pending->paid");
    assert_eq!(paid.status, Status::Paid);
    repo.log_event(
        &order.order_no,
        Some(Status::Pending),
        Status::Paid,
        Some("test"),
    )
    .await
    .expect("log");

    let bad = repo
        .update_status(&order.order_no, Status::Pending, Status::Cancelled)
        .await;
    assert!(
        matches!(bad, Err(RepoError::Conflict { .. })),
        "got {bad:?}"
    );

    // History by phone returns it.
    let history = repo.by_phone("+628123456789").await.expect("history");
    assert!(history.iter().any(|o| o.order_no == order.order_no));

    // Checkout wiring with a live repo but a catalog that is not consulted
    // (empty item list is rejected before any call).
    let _ = Checkout {
        repo: repo.clone(),
        catalog: Arc::new(NoCatalog),
    };
}

#[tokio::test]
async fn pg_counter_mints_distinct_daily_numbers() {
    let Some(url) = database_url() else {
        eprintln!("TEST_DATABASE_URL unset — skipping counter test");
        return;
    };
    let pool = PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("connect");
    let repo = PgOrderRepo::new(pool);
    repo.migrate().await.expect("migrate");

    let today = chrono::Utc::now().format("%Y%m%d").to_string();
    let mut seen = std::collections::HashSet::new();
    for _ in 0..3 {
        let key = format!("pgseq-{}", uuid::Uuid::new_v4());
        let order = repo.create(sample(&key)).await.expect("create");
        assert!(
            order.order_no.starts_with(&format!("LK-{today}-")),
            "{}",
            order.order_no
        );
        assert!(
            seen.insert(order.order_no.clone()),
            "duplicate {}",
            order.order_no
        );
    }
}
