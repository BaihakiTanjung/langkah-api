//! HTTP layer. Handlers depend on `Arc<dyn CartRepo>` — no Redis type leaks here.

use std::sync::Arc;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, patch, post},
    Json, Router,
};
use serde::{Deserialize, Serialize};

use crate::model::{Cart, CartError, CartItem, CartView, MAX_QTY};
use crate::repo::CartRepo;

pub struct AppState {
    pub repo: Arc<dyn CartRepo>,
}

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/v1/carts", post(create_cart))
        .route("/api/v1/carts/merge", post(merge))
        .route("/api/v1/carts/{cart_id}", get(get_cart))
        .route("/api/v1/carts/{cart_id}", delete(delete_cart))
        .route("/api/v1/carts/{cart_id}/items", post(add_item))
        .route("/api/v1/carts/{cart_id}/items/{sku}", patch(set_qty))
        .route("/api/v1/carts/{cart_id}/items/{sku}", delete(remove_item))
        .with_state(state)
}

/// Success envelope from spec §4.3. Single object → `meta: null`.
#[derive(Serialize)]
struct Envelope<T> {
    data: T,
    meta: Option<()>,
}

impl<T> Envelope<T> {
    fn new(data: T) -> Json<Self> {
        Json(Self { data, meta: None })
    }
}

#[derive(Serialize)]
struct CreatedCart {
    cart_id: String,
    guest_token: String,
}

#[derive(Deserialize)]
struct AddItemBody {
    sku: String,
    product_slug: String,
    name: String,
    /// Integer rupiah, snapshot only. `order` reprices at checkout.
    price: i64,
    qty: i32,
    #[serde(default)]
    size: Option<String>,
    #[serde(default)]
    color: Option<String>,
    #[serde(default)]
    image: Option<String>,
}

#[derive(Deserialize)]
struct SetQtyBody {
    qty: i32,
}

#[derive(Deserialize)]
struct MergeBody {
    guest_token: String,
    user_id: String,
}

async fn create_cart(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Envelope<CreatedCart>>, CartError> {
    let cart_id = uuid::Uuid::new_v4().to_string();
    let guest_token = uuid::Uuid::new_v4().simple().to_string();

    let cart = Cart::new(&cart_id);
    state.repo.put(&cart).await?;
    state.repo.put_guest(&guest_token, &cart_id).await?;

    Ok(Envelope::new(CreatedCart {
        cart_id,
        guest_token,
    }))
}

async fn get_cart(
    State(state): State<Arc<AppState>>,
    Path(cart_id): Path<String>,
) -> Result<Json<Envelope<CartView>>, CartError> {
    let cart = load(&*state.repo, &cart_id).await?;
    Ok(Envelope::new(CartView::from(cart)))
}

async fn delete_cart(
    State(state): State<Arc<AppState>>,
    Path(cart_id): Path<String>,
) -> Result<StatusCode, CartError> {
    let _guard = state.repo.lock(&cart_id).await?;
    state.repo.delete(&cart_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_item(
    State(state): State<Arc<AppState>>,
    Path(cart_id): Path<String>,
    Json(body): Json<AddItemBody>,
) -> Result<Json<Envelope<CartView>>, CartError> {
    validate_item(&body)?;

    let _guard = state.repo.lock(&cart_id).await?;
    let mut cart = load(&*state.repo, &cart_id).await?;
    cart.add_item(CartItem {
        sku: body.sku,
        product_slug: body.product_slug,
        name: body.name,
        price: body.price,
        qty: body.qty,
        size: body.size,
        color: body.color,
        image: body.image,
    })?;
    state.repo.put(&cart).await?;
    Ok(Envelope::new(CartView::from(cart)))
}

async fn set_qty(
    State(state): State<Arc<AppState>>,
    Path((cart_id, sku)): Path<(String, String)>,
    Json(body): Json<SetQtyBody>,
) -> Result<Json<Envelope<CartView>>, CartError> {
    let _guard = state.repo.lock(&cart_id).await?;
    let mut cart = load(&*state.repo, &cart_id).await?;
    cart.set_qty(&sku, body.qty)?;
    // A cart emptied by qty=0 is kept (id preserved) so the client's cookie
    // stays valid; only an explicit DELETE removes the key.
    state.repo.put(&cart).await?;
    Ok(Envelope::new(CartView::from(cart)))
}

async fn remove_item(
    State(state): State<Arc<AppState>>,
    Path((cart_id, sku)): Path<(String, String)>,
) -> Result<Json<Envelope<CartView>>, CartError> {
    let _guard = state.repo.lock(&cart_id).await?;
    let mut cart = load(&*state.repo, &cart_id).await?;
    cart.remove_item(&sku)?;
    state.repo.put(&cart).await?;
    Ok(Envelope::new(CartView::from(cart)))
}

async fn merge(
    State(state): State<Arc<AppState>>,
    Json(body): Json<MergeBody>,
) -> Result<Json<Envelope<CartView>>, CartError> {
    if body.user_id.trim().is_empty() {
        return Err(CartError::BadRequest);
    }
    let cart = state.repo.merge(&body.guest_token, &body.user_id).await?;
    Ok(Envelope::new(CartView::from(cart)))
}

async fn load(repo: &dyn CartRepo, cart_id: &str) -> Result<Cart, CartError> {
    repo.get(cart_id).await?.ok_or(CartError::NotFound)
}

/// Input checks at the trust boundary. Fields are stored verbatim (price/name
/// are only a snapshot), so length caps are the only defence against a 20-SKU
/// cart becoming a megabyte Redis value.
fn validate_item(body: &AddItemBody) -> Result<(), CartError> {
    // A negative snapshot price is a malformed body, not a quantity problem;
    // keeping the codes distinct lets the client tell the two apart.
    if body.price < 0 {
        return Err(CartError::BadRequest);
    }
    if !(1..=MAX_QTY).contains(&body.qty) {
        return Err(CartError::QuantityLimit);
    }
    for (value, max) in [
        (Some(body.sku.as_str()), 64),
        (Some(body.product_slug.as_str()), 128),
        (Some(body.name.as_str()), 200),
        (body.size.as_deref(), 32),
        (body.color.as_deref(), 32),
        (body.image.as_deref(), 512),
    ] {
        if let Some(v) = value {
            if v.trim().is_empty() || v.chars().count() > max {
                return Err(CartError::BadRequest);
            }
        }
    }
    Ok(())
}

impl IntoResponse for CartError {
    fn into_response(self) -> Response {
        let status =
            StatusCode::from_u16(self.status()).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
        if status.is_server_error() {
            tracing::error!(code = self.code(), "cart request failed");
        }
        let body = Json(serde_json::json!({
            "error": { "code": self.code(), "message": self.message() }
        }));
        (status, body).into_response()
    }
}
