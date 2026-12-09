//! Outbound calls to `catalog`. A trait rather than a bare `reqwest::Client`
//! so the checkout flow can be exercised against a fake without a second
//! service running.

use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;
use serde_json::json;

/// What `order` needs to know about a variant. Price is the only field that
/// matters for money; `name` is the cart-line snapshot in `order_items`.
#[derive(Debug, Clone, Deserialize)]
pub struct CatalogVariant {
    pub sku: String,
    pub size: Option<String>,
    pub color: Option<String>,
    pub price: i32,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CatalogProduct {
    pub slug: String,
    pub name: String,
    pub variants: Vec<CatalogVariant>,
}

impl CatalogProduct {
    pub fn variant(&self, sku: &str) -> Option<&CatalogVariant> {
        self.variants.iter().find(|v| v.sku == sku)
    }
}

#[derive(Debug, thiserror::Error, PartialEq)]
pub enum CatalogError {
    /// Network failure, timeout, or 5xx. The only retryable class.
    #[error("catalog unavailable: {0}")]
    Unavailable(String),
    #[error("insufficient stock")]
    InsufficientStock,
    #[error("not found: {0}")]
    NotFound(String),
    #[error("catalog rejected the request: {0}")]
    Rejected(String),
}

#[async_trait]
pub trait CatalogClient: Send + Sync {
    async fn product(&self, slug: &str) -> Result<CatalogProduct, CatalogError>;
    /// Takes stock. `catalog` is all-or-nothing per call, so a failure here
    /// means nothing was taken for that sku.
    async fn reserve(&self, sku: &str, qty: i32) -> Result<(), CatalogError>;
    /// Gives stock back. Best effort: a failure here is logged, never fatal.
    async fn release(&self, sku: &str, qty: i32) -> Result<(), CatalogError>;
}

pub struct HttpCatalog {
    base: String,
    token: String,
    http: reqwest::Client,
}

/// 3s per attempt (spec: a slow catalog must not hold a checkout open), 2
/// retries with linear backoff, and only for network/5xx — retrying a 409 just
/// re-asks a question that already has an answer.
const TIMEOUT: Duration = Duration::from_secs(3);
const ATTEMPTS: u32 = 3;

impl HttpCatalog {
    pub fn new(base: impl Into<String>, token: impl Into<String>) -> Self {
        let http = reqwest::Client::builder()
            .timeout(TIMEOUT)
            .build()
            .unwrap_or_default();
        Self {
            base: base.into().trim_end_matches('/').to_owned(),
            token: token.into(),
            http,
        }
    }

    async fn send<T: for<'de> Deserialize<'de>>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<serde_json::Value>,
        idempotent: bool,
    ) -> Result<T, CatalogError> {
        let url = format!("{}{path}", self.base);
        let mut last_err = String::new();

        for attempt in 0..ATTEMPTS {
            if attempt > 0 {
                tokio::time::sleep(Duration::from_millis(100 * u64::from(attempt))).await;
            }

            let mut req = self.http.request(method.clone(), &url);
            if !matches!(method, reqwest::Method::GET) {
                req = req.header("X-Internal-Token", &self.token);
            }
            if let Some(b) = &body {
                req = req.json(b);
            }

            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) => {
                    // A transport error is only safe to retry when the request
                    // provably never left: `is_connect()` means we never got a
                    // socket. Retrying a POST after a timeout can reserve the
                    // same stock twice, and catalog has no dedupe key.
                    if idempotent || e.is_connect() {
                        last_err = e.to_string();
                        continue;
                    }
                    return Err(CatalogError::Unavailable(e.to_string()));
                }
            };

            let status = resp.status();
            if status.is_server_error() {
                last_err = format!("{status}");
                continue;
            }
            if status == reqwest::StatusCode::CONFLICT {
                return Err(CatalogError::InsufficientStock);
            }
            if status == reqwest::StatusCode::NOT_FOUND {
                return Err(CatalogError::NotFound(url));
            }
            if !status.is_success() {
                return Err(CatalogError::Rejected(format!(
                    "{status}: {}",
                    resp.text().await.unwrap_or_default()
                )));
            }
            return resp
                .json::<ApiEnvelope<T>>()
                .await
                .map(|e| e.data)
                .map_err(|e| CatalogError::Rejected(format!("bad payload: {e}")));
        }

        Err(CatalogError::Unavailable(last_err))
    }
}

#[derive(Deserialize)]
struct ApiEnvelope<T> {
    data: T,
}

#[async_trait]
impl CatalogClient for HttpCatalog {
    async fn product(&self, slug: &str) -> Result<CatalogProduct, CatalogError> {
        self.send(
            reqwest::Method::GET,
            &format!("/api/v1/products/{slug}"),
            None,
            true,
        )
        .await
    }

    async fn reserve(&self, sku: &str, qty: i32) -> Result<(), CatalogError> {
        // Not idempotent: a retried reserve after a timeout could take stock
        // twice, and catalog keys reservations by nothing. Only socket errors
        // that provably never left get retried (see `send`).
        let _: serde_json::Value = self
            .send(
                reqwest::Method::POST,
                &format!("/internal/v1/variants/{sku}/reserve"),
                Some(json!({ "qty": qty })),
                false,
            )
            .await?;
        Ok(())
    }

    async fn release(&self, sku: &str, qty: i32) -> Result<(), CatalogError> {
        let _: serde_json::Value = self
            .send(
                reqwest::Method::POST,
                &format!("/internal/v1/variants/{sku}/release"),
                Some(json!({ "qty": qty })),
                false,
            )
            .await?;
        Ok(())
    }
}
