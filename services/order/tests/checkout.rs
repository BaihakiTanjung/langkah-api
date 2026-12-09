//! Checkout flow against `InMemoryOrderRepo` + a fake catalog. No DB, no network
//! — everything asserted here is business logic that must hold regardless of
//! which `OrderRepo` / `CatalogClient` implementation ships.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use order::catalog_client::{CatalogClient, CatalogError, CatalogProduct, CatalogVariant};
use order::checkout::Checkout;
use order::model::{CheckoutInput, Status};
use order::repo::{InMemoryOrderRepo, OrderRepo};

/// Fake catalog with a stock ledger, so "stock was released" is observable
/// rather than an assumption about call order.
#[derive(Default)]
struct FakeCatalog {
    products: HashMap<String, CatalogProduct>,
    stock: Mutex<HashMap<String, i32>>,
    calls: Mutex<Vec<String>>,
    down: bool,
}

impl FakeCatalog {
    fn new() -> Self {
        let mut products = HashMap::new();
        products.insert(
            "sandal-kulit".into(),
            CatalogProduct {
                slug: "sandal-kulit".into(),
                name: "Sandal Kulit Bandung".into(),
                variants: vec![
                    CatalogVariant {
                        sku: "LKH-SND-BLK-42".into(),
                        size: Some("42".into()),
                        color: Some("Hitam".into()),
                        price: 249_000,
                    },
                    CatalogVariant {
                        sku: "LKH-SND-BLK-43".into(),
                        size: Some("43".into()),
                        color: Some("Hitam".into()),
                        price: 259_000,
                    },
                ],
            },
        );
        let mut stock = HashMap::new();
        stock.insert("LKH-SND-BLK-42".to_string(), 5);
        stock.insert("LKH-SND-BLK-43".to_string(), 1);
        Self {
            products,
            stock: Mutex::new(stock),
            calls: Mutex::new(Vec::new()),
            down: false,
        }
    }

    fn with_down() -> Self {
        let mut c = Self::new();
        c.down = true;
        c
    }

    fn stock_of(&self, sku: &str) -> i32 {
        *self.stock.lock().expect("lock").get(sku).unwrap_or(&0)
    }

    fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("lock").clone()
    }
}

#[async_trait]
impl CatalogClient for FakeCatalog {
    async fn product(&self, slug: &str) -> Result<CatalogProduct, CatalogError> {
        if self.down {
            return Err(CatalogError::Unavailable("down".into()));
        }
        self.products
            .get(slug)
            .cloned()
            .ok_or_else(|| CatalogError::NotFound(slug.into()))
    }

    async fn reserve(&self, sku: &str, qty: i32) -> Result<(), CatalogError> {
        if self.down {
            return Err(CatalogError::Unavailable("down".into()));
        }
        self.calls
            .lock()
            .expect("lock")
            .push(format!("reserve {sku} {qty}"));
        let mut stock = self.stock.lock().expect("lock");
        let available = stock.entry(sku.to_string()).or_insert(0);
        if *available < qty {
            return Err(CatalogError::InsufficientStock);
        }
        *available -= qty;
        Ok(())
    }

    async fn release(&self, sku: &str, qty: i32) -> Result<(), CatalogError> {
        self.calls
            .lock()
            .expect("lock")
            .push(format!("release {sku} {qty}"));
        *self
            .stock
            .lock()
            .expect("lock")
            .entry(sku.to_string())
            .or_insert(0) += qty;
        Ok(())
    }
}

fn input(items: Vec<(&str, &str, i32)>) -> CheckoutInput {
    serde_json::from_value(serde_json::json!({
        "customer_name": "Bai",
        "customer_phone": "+628123456789",
        "customer_email": "bai@example.com",
        "ship_address": "Jl. Braga 12",
        "ship_city": "Bandung",
        "ship_postal": "40111",
        "items": items
            .into_iter()
            .map(|(sku, slug, qty)| serde_json::json!({
                "sku": sku,
                "product_slug": slug,
                "qty": qty,
                // Deliberately wrong: the body price must be ignored.
                "unit_price": 1,
            }))
            .collect::<Vec<_>>(),
    }))
    .expect("checkout input")
}

fn checkout() -> (Arc<InMemoryOrderRepo>, Arc<FakeCatalog>, Checkout) {
    let repo = Arc::new(InMemoryOrderRepo::new());
    let catalog = Arc::new(FakeCatalog::new());
    let checkout = Checkout {
        repo: repo.clone(),
        catalog: catalog.clone(),
    };
    (repo, catalog, checkout)
}

#[tokio::test]
async fn totals_come_from_catalog_not_from_the_body() {
    let (repo, catalog, checkout) = checkout();

    let (response, created) = checkout
        .place(input(vec![("LKH-SND-BLK-42", "sandal-kulit", 2)]), "key-1")
        .await
        .expect("checkout");

    assert!(created);
    // Body said 1 rupiah per unit; catalog says 249000.
    assert_eq!(response.payment_instructions.amount, 498_000);
    assert_eq!(response.order.subtotal, 498_000);
    assert_eq!(response.order.total, 498_000);
    assert_eq!(response.order.items[0].unit_price, 249_000);
    assert_eq!(response.order.items[0].line_total, 498_000);
    assert_eq!(response.order.status, Status::Pending);
    assert!(response.order.order_no.starts_with("LK-"));
    assert_eq!(catalog.stock_of("LKH-SND-BLK-42"), 3);
    assert_eq!(repo.order_count(), 1);
}

#[tokio::test]
async fn shipping_cost_is_added_to_total() {
    let (_repo, _catalog, checkout) = checkout();
    let mut body = input(vec![("LKH-SND-BLK-42", "sandal-kulit", 1)]);
    body.shipping_cost = Some(22_000);

    let (response, _) = checkout.place(body, "key-ship").await.expect("checkout");

    assert_eq!(response.order.subtotal, 249_000);
    assert_eq!(response.order.shipping_cost, 22_000);
    assert_eq!(response.order.total, 271_000);
}

#[tokio::test]
async fn same_idempotency_key_yields_one_order() {
    let (repo, catalog, checkout) = checkout();
    let body = input(vec![("LKH-SND-BLK-42", "sandal-kulit", 1)]);

    let (first, created) = checkout.place(body, "key-dup").await.expect("first");
    assert!(created);

    let body = input(vec![("LKH-SND-BLK-42", "sandal-kulit", 1)]);
    let (second, created) = checkout.place(body, "key-dup").await.expect("second");

    assert!(!created, "replay must not create a second order");
    assert_eq!(first.order.order_no, second.order.order_no);
    assert_eq!(repo.order_count(), 1);
    // Replay must not reserve twice, and must not even ask catalog.
    assert_eq!(catalog.stock_of("LKH-SND-BLK-42"), 4);
    assert_eq!(catalog.calls(), vec!["reserve LKH-SND-BLK-42 1"]);
}

#[tokio::test]
async fn insufficient_stock_releases_the_lines_already_held() {
    let (repo, catalog, checkout) = checkout();

    let body = input(vec![
        ("LKH-SND-BLK-42", "sandal-kulit", 2),
        // Only 1 left: this line must fail after the first was reserved.
        ("LKH-SND-BLK-43", "sandal-kulit", 2),
    ]);
    let err = checkout
        .place(body, "key-stock")
        .await
        .expect_err("should fail");

    assert_eq!(err.status, axum::http::StatusCode::CONFLICT);
    assert_eq!(err.code, "INSUFFICIENT_STOCK");
    assert_eq!(repo.order_count(), 0);
    assert_eq!(
        catalog.stock_of("LKH-SND-BLK-42"),
        5,
        "line one must be released"
    );
    assert_eq!(catalog.stock_of("LKH-SND-BLK-43"), 1);
    assert_eq!(
        catalog.calls(),
        vec![
            "reserve LKH-SND-BLK-42 2",
            "reserve LKH-SND-BLK-43 2",
            "release LKH-SND-BLK-42 2",
        ]
    );
    let details = err.details.expect("details").to_string();
    assert!(details.contains("LKH-SND-BLK-43"), "details: {details}");
}

#[tokio::test]
async fn catalog_outage_is_503_and_creates_no_order() {
    let repo = Arc::new(InMemoryOrderRepo::new());
    let catalog = Arc::new(FakeCatalog::with_down());
    let checkout = Checkout {
        repo: repo.clone(),
        catalog,
    };

    let err = checkout
        .place(
            input(vec![("LKH-SND-BLK-42", "sandal-kulit", 1)]),
            "key-down",
        )
        .await
        .expect_err("must fail");

    assert_eq!(err.status, axum::http::StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(err.code, "CATALOG_UNAVAILABLE");
    assert_eq!(repo.order_count(), 0);
}

#[tokio::test]
async fn unknown_sku_is_rejected_before_any_reservation() {
    let (repo, catalog, checkout) = checkout();

    let err = checkout
        .place(input(vec![("NOPE-1", "sandal-kulit", 1)]), "key-sku")
        .await
        .expect_err("must fail");

    assert_eq!(err.status, axum::http::StatusCode::BAD_REQUEST);
    assert_eq!(err.code, "UNKNOWN_SKU");
    assert_eq!(repo.order_count(), 0);
    assert!(catalog.calls().is_empty());
}

#[tokio::test]
async fn illegal_status_transition_is_rejected() {
    let repo = InMemoryOrderRepo::new();

    let (response, _) = Checkout {
        repo: Arc::new(InMemoryOrderRepo::new()),
        catalog: Arc::new(FakeCatalog::new()),
    }
    .place(
        input(vec![("LKH-SND-BLK-42", "sandal-kulit", 1)]),
        "key-flow",
    )
    .await
    .expect("seed order");

    // pending -> delivered skips three steps.
    assert!(!Status::Pending.can_transition_to(Status::Delivered));
    assert!(Status::Pending.can_transition_to(Status::Paid));
    assert!(Status::Paid.can_transition_to(Status::Refunded));
    assert!(Status::Cancelled.releases_stock());

    // The repo itself refuses a move from a status it is not actually in.
    let created = repo
        .create(order::model::NewOrder {
            order_no: String::new(),
            customer_name: "Bai".into(),
            customer_phone: "+62812".into(),
            customer_email: None,
            ship_address: "Jl".into(),
            ship_city: "Bandung".into(),
            ship_postal: "40111".into(),
            note: None,
            subtotal: 1,
            shipping_cost: 0,
            total: 1,
            payment_method: None,
            payment_ref: None,
            idempotency_key: "key-2".into(),
            items: response.order.items.clone(),
        })
        .await
        .expect("create");
    let err = repo
        .update_status(&created.order_no, Status::Paid, Status::Packed)
        .await
        .expect_err("pending cannot be paid->packed");
    assert!(matches!(err, order::repo::RepoError::Conflict { .. }));
}

#[tokio::test]
async fn empty_request_is_rejected() {
    let (_repo, _catalog, checkout) = checkout();
    let err = checkout
        .place(input(vec![]), "key-empty")
        .await
        .expect_err("must fail");
    assert_eq!(err.code, "VALIDATION");
}
