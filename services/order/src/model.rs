//! Domain types. JSON is `snake_case` everywhere (spec.md §4.3) so the Nuxt
//! BFF forwards payloads untouched.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Order lifecycle. The DB `check` constraint lists the same set; keeping it
/// here as an enum means an unknown status coming out of Postgres is a decode
/// error, not a silent string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pending,
    Paid,
    Packed,
    Shipped,
    Delivered,
    Cancelled,
    Refunded,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Paid => "paid",
            Self::Packed => "packed",
            Self::Shipped => "shipped",
            Self::Delivered => "delivered",
            Self::Cancelled => "cancelled",
            Self::Refunded => "refunded",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        Some(match raw {
            "pending" => Self::Pending,
            "paid" => Self::Paid,
            "packed" => Self::Packed,
            "shipped" => Self::Shipped,
            "delivered" => Self::Delivered,
            "cancelled" => Self::Cancelled,
            "refunded" => Self::Refunded,
            _ => return None,
        })
    }

    /// `pending→paid→packed→shipped→delivered`, plus `pending→cancelled` and
    /// `paid→refunded`. Anything else is `409 INVALID_TRANSITION`.
    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Pending, Self::Paid)
                | (Self::Pending, Self::Cancelled)
                | (Self::Paid, Self::Packed)
                | (Self::Paid, Self::Refunded)
                | (Self::Packed, Self::Shipped)
                | (Self::Shipped, Self::Delivered)
        )
    }

    /// Money is held by catalog again once the order leaves the live path.
    pub fn releases_stock(self) -> bool {
        matches!(self, Self::Cancelled | Self::Refunded)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct OrderItem {
    pub sku: String,
    pub product_slug: String,
    pub name: String,
    pub size: Option<String>,
    pub color: Option<String>,
    pub unit_price: i32,
    pub qty: i32,
    pub line_total: i32,
}

#[derive(Debug, Clone, Serialize)]
pub struct Order {
    pub id: Uuid,
    pub order_no: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: Option<String>,
    pub ship_address: String,
    pub ship_city: String,
    pub ship_postal: String,
    pub note: Option<String>,
    pub subtotal: i32,
    pub shipping_cost: i32,
    pub total: i32,
    pub currency: String,
    pub status: Status,
    pub payment_method: Option<String>,
    pub payment_ref: Option<String>,
    /// Never serialised: the client's own key, echoed back only as "same
    /// request, same order".
    #[serde(skip)]
    pub idempotency_key: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub items: Vec<OrderItem>,
}

/// What the repository persists. `order_no` is minted *before* the stock
/// reservation so the reservation is keyed by the final order number, not a
/// throwaway ref (a gap in the daily sequence is cheaper than an orphan
/// reservation).
#[derive(Debug, Clone)]
pub struct NewOrder {
    pub order_no: String,
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: Option<String>,
    pub ship_address: String,
    pub ship_city: String,
    pub ship_postal: String,
    pub note: Option<String>,
    pub subtotal: i32,
    pub shipping_cost: i32,
    pub total: i32,
    pub payment_method: Option<String>,
    pub payment_ref: Option<String>,
    pub idempotency_key: String,
    pub items: Vec<OrderItem>,
}

/// `POST /api/v1/orders` body. Only `sku` + `qty` decide what is bought;
/// `product_slug` addresses the catalog document and `unit_price` is accepted
/// but *ignored* — prices always come back from catalog (spec.md §7.1 step 3).
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckoutItem {
    pub sku: String,
    pub product_slug: String,
    pub qty: i32,
    #[serde(default)]
    pub unit_price: Option<i32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CheckoutInput {
    pub customer_name: String,
    pub customer_phone: String,
    pub customer_email: Option<String>,
    pub ship_address: String,
    pub ship_city: String,
    pub ship_postal: String,
    pub note: Option<String>,
    #[serde(default)]
    pub shipping_cost: Option<i32>,
    pub items: Vec<CheckoutItem>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StatusInput {
    pub status: String,
    pub note: Option<String>,
}

/// Mock payment block: enough for `/pesanan/[id]/sukses` to render a transfer
/// card without a Midtrans account (M9 replaces this).
#[derive(Debug, Serialize)]
pub struct PaymentInstructions {
    pub method: &'static str,
    pub bank: &'static str,
    pub account_name: &'static str,
    pub va_number: String,
    pub amount: i32,
    pub expires_in_minutes: i32,
}

#[derive(Debug, Serialize)]
pub struct CheckoutResponse {
    pub order: Order,
    pub payment_instructions: PaymentInstructions,
}
