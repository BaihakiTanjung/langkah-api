//! Checkout: the only place that decides money. Prices come from catalog, never
//! from the request body; stock is reserved before the order row exists, and
//! every failure path gives the stock back.

use std::sync::Arc;

use crate::catalog_client::{CatalogClient, CatalogError};
use crate::error::ApiError;
use crate::model::{
    CheckoutInput, CheckoutResponse, NewOrder, Order, OrderItem, PaymentInstructions,
};
use crate::repo::{OrderRepo, RepoError};

pub struct Checkout {
    pub repo: Arc<dyn OrderRepo>,
    pub catalog: Arc<dyn CatalogClient>,
}

impl Checkout {
    /// Returns `(order, created)`. `created == false` means the idempotency key
    /// was already used, and the caller must answer 200 with the *same* order
    /// instead of 201 with a new one.
    pub async fn place(
        &self,
        input: CheckoutInput,
        idempotency_key: &str,
    ) -> Result<(CheckoutResponse, bool), ApiError> {
        validate(&input)?;

        // 1. Idempotency first: a repeated key must not reach catalog at all.
        if let Some(existing) = self
            .repo
            .by_idempotency_key(idempotency_key)
            .await
            .map_err(repo_err)?
        {
            return Ok((CheckoutResponse::new(existing), false));
        }

        // 2. Price every line from catalog. `unit_price` in the body is ignored
        //    on purpose — a client that sends a stale price must not get it.
        let mut items = Vec::with_capacity(input.items.len());
        for line in &input.items {
            let product = self
                .catalog
                .product(&line.product_slug)
                .await
                .map_err(|e| match e {
                    CatalogError::NotFound(_) => ApiError::bad_request(
                        "UNKNOWN_PRODUCT",
                        format!("product {} not found", line.product_slug),
                    ),
                    CatalogError::Unavailable(m) => ApiError::new(
                        axum::http::StatusCode::SERVICE_UNAVAILABLE,
                        "CATALOG_UNAVAILABLE",
                        m,
                    ),
                    other => ApiError::bad_request("CATALOG_REJECTED", other.to_string()),
                })?;

            let variant = product.variant(&line.sku).ok_or_else(|| {
                ApiError::bad_request(
                    "UNKNOWN_SKU",
                    format!("sku {} not in {}", line.sku, product.slug),
                )
            })?;

            items.push(OrderItem {
                sku: variant.sku.clone(),
                product_slug: product.slug.clone(),
                name: product.name.clone(),
                size: variant.size.clone(),
                color: variant.color.clone(),
                unit_price: variant.price,
                qty: line.qty,
                line_total: variant.price.saturating_mul(line.qty),
            });
        }

        let subtotal: i32 = items.iter().map(|i| i.line_total).sum();
        let shipping_cost = input.shipping_cost.unwrap_or(0).max(0);
        let total = subtotal.saturating_add(shipping_cost);

        // 3. Reserve, then release on any later failure. No order row exists
        //    until stock is held, so a crash here leaves at worst a reservation
        //    the reaper can see — never a phantom order.
        // `(sku, qty)` pairs, not `&OrderItem`: `items` moves into `NewOrder`
        // below and a borrow of it would keep the reservation handles alive
        // past the move.
        let mut held: Vec<(String, i32)> = Vec::with_capacity(items.len());
        for item in &items {
            match self.catalog.reserve(&item.sku, item.qty).await {
                Ok(()) => held.push((item.sku.clone(), item.qty)),
                Err(CatalogError::InsufficientStock) => {
                    self.release(&held).await;
                    return Err(ApiError::insufficient_stock(vec![item.sku.clone()]));
                }
                Err(e) => {
                    self.release(&held).await;
                    return Err(catalog_err(e));
                }
            }
        }

        let new = NewOrder {
            order_no: String::new(), // minted by the repo inside its transaction
            customer_name: input.customer_name,
            customer_phone: input.customer_phone,
            customer_email: input.customer_email,
            ship_address: input.ship_address,
            ship_city: input.ship_city,
            ship_postal: input.ship_postal,
            note: input.note,
            subtotal,
            shipping_cost,
            total,
            payment_method: Some("bank_transfer".into()),
            payment_ref: None,
            idempotency_key: idempotency_key.to_owned(),
            items,
        };

        match self.repo.create(new).await {
            Ok(order) => Ok((CheckoutResponse::new(order), true)),
            Err(RepoError::DuplicateKey) => {
                // Lost a race on the same key: the winner's order is the answer.
                self.release(&held).await;
                let existing = self
                    .repo
                    .by_idempotency_key(idempotency_key)
                    .await
                    .map_err(repo_err)?
                    .ok_or_else(|| ApiError::internal("idempotency key vanished"))?;
                Ok((CheckoutResponse::new(existing), false))
            }
            Err(e) => {
                self.release(&held).await;
                Err(repo_err(e))
            }
        }
    }

    async fn release(&self, held: &[(String, i32)]) {
        for (sku, qty) in held {
            if let Err(e) = self.catalog.release(sku, *qty).await {
                // Stock that cannot be given back must be loud, not silent.
                tracing::error!(sku = %sku, qty = *qty, error = %e, "release failed");
            }
        }
    }
}

impl CheckoutResponse {
    fn new(order: Order) -> Self {
        let va_number = mock_va(&order);
        Self {
            payment_instructions: PaymentInstructions {
                method: "bank_transfer",
                bank: "BCA",
                account_name: "Langkah Indonesia",
                va_number,
                amount: order.total,
                expires_in_minutes: 30,
            },
            order,
        }
    }
}

/// Deterministic mock VA number. M9 replaces this with Midtrans.
fn mock_va(order: &Order) -> String {
    let digits: String = order
        .id
        .to_string()
        .chars()
        .filter(char::is_ascii_hexdigit)
        .take(10)
        .collect();
    format!("8808{digits}")
}

fn validate(input: &CheckoutInput) -> Result<(), ApiError> {
    let required = [
        ("customer_name", &input.customer_name),
        ("customer_phone", &input.customer_phone),
        ("ship_address", &input.ship_address),
        ("ship_city", &input.ship_city),
        ("ship_postal", &input.ship_postal),
    ];
    for (field, value) in required {
        if value.trim().is_empty() {
            return Err(ApiError::bad_request(
                "VALIDATION",
                format!("{field} is required"),
            ));
        }
    }
    if input.items.is_empty() {
        return Err(ApiError::bad_request(
            "VALIDATION",
            "items must not be empty",
        ));
    }
    if input.items.len() > 20 {
        return Err(ApiError::bad_request("VALIDATION", "at most 20 line items"));
    }
    for line in &input.items {
        if line.qty < 1 || line.qty > 10 {
            return Err(ApiError::bad_request(
                "VALIDATION",
                format!("qty for {} must be 1..=10", line.sku),
            ));
        }
    }
    Ok(())
}

fn repo_err(e: RepoError) -> ApiError {
    match e {
        RepoError::NotFound(no) => ApiError::not_found("ORDER_NOT_FOUND")
            .with_details(serde_json::json!({ "order_no": no })),
        RepoError::Conflict { .. } => ApiError::new(
            axum::http::StatusCode::CONFLICT,
            "CONFLICT",
            "order changed while updating",
        ),
        RepoError::DuplicateKey => ApiError::new(
            axum::http::StatusCode::CONFLICT,
            "DUPLICATE_KEY",
            "duplicate idempotency key",
        ),
        RepoError::Db(e) => ApiError::from_internal(e),
    }
}

fn catalog_err(e: CatalogError) -> ApiError {
    match e {
        CatalogError::Unavailable(m) => ApiError::new(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "CATALOG_UNAVAILABLE",
            m,
        ),
        other => ApiError::bad_request("CATALOG_REJECTED", other.to_string()),
    }
}
