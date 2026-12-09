//! Integration-style tests: real router + `InMemoryCartRepo`. Testing the HTTP
//! surface matters because the BFF depends on envelope, status codes, and the
//! lock's `CART_BUSY` behaviour, not just the model.

use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use crate::handlers::{router, AppState};
use crate::model::{Cart, CartError, CartItem, MAX_QTY, MAX_SKUS};
use crate::repo::{CartRepo, InMemoryCartRepo};

fn item(sku: &str, price: i64, qty: i32) -> CartItem {
    CartItem {
        sku: sku.into(),
        product_slug: "sandal-kulit-bandung-01".into(),
        name: "Sandal Kulit Bandung 01".into(),
        price,
        qty,
        size: Some("42".into()),
        color: Some("Hitam".into()),
        image: None,
    }
}

fn app(repo: Arc<dyn CartRepo>) -> axum::Router {
    router(Arc::new(AppState { repo }))
}

async fn call(
    app: &axum::Router,
    method: &str,
    path: &str,
    body: Option<Value>,
) -> (StatusCode, Value) {
    let mut req = Request::builder().method(method).uri(path);
    let body = match body {
        Some(v) => {
            req = req.header("content-type", "application/json");
            Body::from(serde_json::to_vec(&v).unwrap())
        }
        None => Body::empty(),
    };
    let res = app.clone().oneshot(req.body(body).unwrap()).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

fn add_body(sku: &str, price: i64, qty: i32) -> Value {
    json!({
        "sku": sku, "product_slug": "sandal-kulit-bandung-01",
        "name": "Sandal Kulit Bandung 01", "price": price, "qty": qty,
        "size": "42", "color": "Hitam"
    })
}

/// Creates a cart through the API and returns `(cart_id, guest_token)`.
async fn new_cart(app: &axum::Router) -> (String, String) {
    let (status, body) = call(app, "POST", "/api/v1/carts", None).await;
    assert_eq!(status, StatusCode::OK);
    (
        body["data"]["cart_id"].as_str().unwrap().to_string(),
        body["data"]["guest_token"].as_str().unwrap().to_string(),
    )
}

#[tokio::test]
async fn create_cart_returns_id_and_guest_token() {
    let repo = Arc::new(InMemoryCartRepo::default());
    let app = app(repo.clone());

    let (cart_id, guest_token) = new_cart(&app).await;
    assert!(!guest_token.is_empty());
    assert!(
        repo.get(&cart_id).await.unwrap().is_some(),
        "cart persisted"
    );
}

#[tokio::test]
async fn add_item_then_get_reports_subtotal_and_count() {
    let app = app(Arc::new(InMemoryCartRepo::default()));
    let (cart_id, _) = new_cart(&app).await;

    let (status, body) = call(
        &app,
        "POST",
        &format!("/api/v1/carts/{cart_id}/items"),
        Some(add_body("LKH-SND-BLK-42", 249_000, 2)),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["item_count"], 2);
    assert_eq!(body["data"]["subtotal"], 498_000);
    assert_eq!(body["data"]["items"][0]["sku"], "LKH-SND-BLK-42");
    assert_eq!(body["data"]["meta"], Value::Null);

    let (status, got) = call(&app, "GET", &format!("/api/v1/carts/{cart_id}"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(got["data"]["subtotal"], 498_000);
}

#[tokio::test]
async fn qty_limits_are_400_and_cart_full_is_409() {
    let app = app(Arc::new(InMemoryCartRepo::default()));
    let (cart_id, _) = new_cart(&app).await;
    let path = format!("/api/v1/carts/{cart_id}/items");

    let (status, body) = call(
        &app,
        "POST",
        &path,
        Some(add_body("SKU-A", 100, MAX_QTY + 1)),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "QUANTITY_LIMIT");

    for n in 0..MAX_SKUS {
        let (status, _) = call(
            &app,
            "POST",
            &path,
            Some(add_body(&format!("SKU-{n}"), 100, 1)),
        )
        .await;
        assert_eq!(status, StatusCode::OK, "sku {n} fits");
    }

    let (status, body) = call(&app, "POST", &path, Some(add_body("SKU-OVER", 100, 1))).await;
    assert_eq!(status, StatusCode::CONFLICT);
    assert_eq!(body["error"]["code"], "CART_FULL");
}

#[tokio::test]
async fn patch_qty_zero_and_delete_last_item_empty_the_cart() {
    let app = app(Arc::new(InMemoryCartRepo::default()));
    let (cart_id, _) = new_cart(&app).await;
    let path = format!("/api/v1/carts/{cart_id}/items");

    call(&app, "POST", &path, Some(add_body("SKU-A", 1000, 3))).await;
    let (status, body) = call(
        &app,
        "PATCH",
        &format!("{path}/SKU-A"),
        Some(json!({"qty": 0})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["item_count"], 0);
    assert_eq!(body["data"]["subtotal"], 0);
    assert_eq!(body["data"]["items"].as_array().unwrap().len(), 0);

    call(&app, "POST", &path, Some(add_body("SKU-B", 500, 2))).await;
    let (status, body) = call(&app, "DELETE", &format!("{path}/SKU-B"), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["item_count"], 0);
    assert_eq!(body["data"]["subtotal"], 0);
}

#[tokio::test]
async fn price_snapshot_is_stable_across_reads() {
    // The cart stores the price it saw at add time; `order` reprices at checkout.
    let app = app(Arc::new(InMemoryCartRepo::default()));
    let (cart_id, _) = new_cart(&app).await;
    call(
        &app,
        "POST",
        &format!("/api/v1/carts/{cart_id}/items"),
        Some(add_body("SKU-A", 249_000, 1)),
    )
    .await;

    let (_, first) = call(&app, "GET", &format!("/api/v1/carts/{cart_id}"), None).await;
    let (_, second) = call(&app, "GET", &format!("/api/v1/carts/{cart_id}"), None).await;
    assert_eq!(first["data"]["items"][0]["price"], 249_000);
    assert_eq!(second["data"]["subtotal"], first["data"]["subtotal"]);
}

#[tokio::test]
async fn merge_sums_same_sku_and_keeps_distinct_lines() {
    let repo = Arc::new(InMemoryCartRepo::default());
    let app = app(repo.clone());

    let (guest_id, guest_token) = new_cart(&app).await;
    for (sku, qty) in [("SKU-A", 3), ("SKU-B", 1)] {
        call(
            &app,
            "POST",
            &format!("/api/v1/carts/{guest_id}/items"),
            Some(add_body(sku, 1000, qty)),
        )
        .await;
    }

    // The user's cart already holds SKU-A ×2.
    let mut user = Cart::new("user:42");
    user.add_item(item("SKU-A", 1000, 2)).unwrap();
    repo.put(&user).await.unwrap();

    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/carts/merge",
        Some(json!({"guest_token": guest_token, "user_id": "42"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let items = body["data"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 2, "SKU-A merged, not duplicated");
    let a = items.iter().find(|i| i["sku"] == "SKU-A").unwrap();
    assert_eq!(a["qty"], 5, "3 + 2");
    assert_eq!(
        items.iter().find(|i| i["sku"] == "SKU-B").unwrap()["qty"],
        1
    );

    // Guest state was dropped: a repeated merge is a clean 404.
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/carts/merge",
        Some(json!({"guest_token": guest_token, "user_id": "42"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn second_concurrent_mutation_gets_cart_busy() {
    let repo = Arc::new(InMemoryCartRepo::default());
    let app = app(repo.clone());
    repo.put(&Cart::new("c_lock")).await.unwrap();

    let guard = repo.lock("c_lock").await.expect("first lock wins");
    let (status, body) = call(
        &app,
        "POST",
        "/api/v1/carts/c_lock/items",
        Some(add_body("SKU-A", 100, 1)),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "locked cart is busy");
    assert_eq!(body["error"]["code"], "CART_BUSY");

    drop(guard);
    let (status, _) = call(
        &app,
        "POST",
        "/api/v1/carts/c_lock/items",
        Some(add_body("SKU-A", 100, 1)),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "drop releases the lock");
}

#[tokio::test]
async fn delete_cart_is_204_and_then_404() {
    let app = app(Arc::new(InMemoryCartRepo::default()));
    let (cart_id, _) = new_cart(&app).await;

    let (status, body) = call(&app, "DELETE", &format!("/api/v1/carts/{cart_id}"), None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    assert_eq!(body, Value::Null);

    let (status, _) = call(&app, "GET", &format!("/api/v1/carts/{cart_id}"), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[test]
fn model_enforces_limits_without_http() {
    let mut cart = Cart::new("c");
    cart.add_item(item("SKU-A", 100, MAX_QTY)).unwrap();
    assert_eq!(cart.subtotal(), 100 * i64::from(MAX_QTY));
    assert_eq!(
        cart.add_item(item("SKU-A", 100, 1)),
        Err(CartError::QuantityLimit)
    );
    assert_eq!(cart.set_qty("SKU-Z", 1), Err(CartError::NotFound));
    assert_eq!(cart.set_qty("SKU-A", -1), Err(CartError::QuantityLimit));
    assert!(cart.remove_item("SKU-A").is_ok());
    assert_eq!(cart.item_count(), 0);
}
