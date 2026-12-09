//! Cart domain: the JSON snapshot stored in Redis, plus the rules that mutate it.
//!
//! Price and name are copied at add-to-cart time. They are an estimate only —
//! `order` reprices at checkout. Keeping the snapshot lets the cart render
//! without calling `catalog` on every read.

use serde::{Deserialize, Serialize};

/// Hard per-item ceiling. Mirrors the `orders.order_items` CHECK so a cart that
/// cannot be checked out can never be built.
pub const MAX_QTY: i32 = 10;
/// Distinct SKUs per cart. Bounds the Redis value size (~20 × item JSON).
pub const MAX_SKUS: usize = 20;
/// 30 days. Redis TTL is the only expiry mechanism — no cron.
pub const CART_TTL_SECONDS: u64 = 30 * 24 * 3600;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CartItem {
    pub sku: String,
    pub product_slug: String,
    pub name: String,
    /// Integer rupiah. Never a float — rupiah has no cents.
    pub price: i64,
    pub qty: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
}

impl CartItem {
    pub fn line_total(&self) -> i64 {
        self.price * i64::from(self.qty)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cart {
    pub id: String,
    pub items: Vec<CartItem>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl Cart {
    pub fn new(id: impl Into<String>) -> Self {
        let now = now_epoch();
        Self {
            id: id.into(),
            items: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    pub fn subtotal(&self) -> i64 {
        self.items.iter().map(CartItem::line_total).sum()
    }

    pub fn item_count(&self) -> i32 {
        self.items.iter().map(|i| i.qty).sum()
    }

    /// Inserts the item or adds its qty to the existing line (same SKU = same
    /// variant; size/color only differ across SKUs).
    pub fn add_item(&mut self, item: CartItem) -> Result<(), CartError> {
        if !(1..=MAX_QTY).contains(&item.qty) {
            return Err(CartError::QuantityLimit);
        }
        match self.items.iter_mut().find(|i| i.sku == item.sku) {
            Some(existing) => {
                let qty = existing.qty + item.qty;
                if qty > MAX_QTY {
                    return Err(CartError::QuantityLimit);
                }
                // Refresh the snapshot: latest add wins for name/price.
                existing.qty = qty;
                existing.price = item.price;
                existing.name = item.name;
                existing.product_slug = item.product_slug;
                existing.size = item.size;
                existing.color = item.color;
                existing.image = item.image;
            }
            None => {
                if self.items.len() >= MAX_SKUS {
                    return Err(CartError::Full);
                }
                self.items.push(item);
            }
        }
        self.touch();
        Ok(())
    }

    /// `qty == 0` removes the line. Anything outside `0..=MAX_QTY` is rejected
    /// rather than clamped: a negative qty is a client bug, not a silent delete.
    pub fn set_qty(&mut self, sku: &str, qty: i32) -> Result<(), CartError> {
        if !(0..=MAX_QTY).contains(&qty) {
            return Err(CartError::QuantityLimit);
        }
        let Some(idx) = self.items.iter().position(|i| i.sku == sku) else {
            return Err(CartError::NotFound);
        };
        if qty == 0 {
            self.items.remove(idx);
        } else {
            self.items[idx].qty = qty;
        }
        self.touch();
        Ok(())
    }

    pub fn remove_item(&mut self, sku: &str) -> Result<(), CartError> {
        let Some(idx) = self.items.iter().position(|i| i.sku == sku) else {
            return Err(CartError::NotFound);
        };
        self.items.remove(idx);
        self.touch();
        Ok(())
    }

    fn touch(&mut self) {
        self.updated_at = now_epoch();
    }

    /// Folds a guest cart's items into `self`. Same SKU sums (clamped to
    /// [`MAX_QTY`]), new SKUs are appended while the [`MAX_SKUS`] ceiling holds.
    ///
    /// ponytail: overflow past MAX_SKUS is dropped rather than reported. Ceiling:
    /// a guest with 20+ distinct SKUs loses the tail on login. Upgrade path: return
    /// a warnings list and surface it through `/carts/merge`.
    pub fn absorb(&mut self, guest: Cart) {
        for item in guest.items {
            // `position` first, then index: `iter_mut().find()` would hold the
            // mutable borrow across the `len()` check in the other arm.
            match self.items.iter().position(|i| i.sku == item.sku) {
                Some(idx) => {
                    let existing = &mut self.items[idx];
                    existing.qty = (existing.qty + item.qty).min(MAX_QTY);
                }
                None if self.items.len() < MAX_SKUS => self.items.push(item),
                None => {}
            }
        }
        self.touch();
    }
}

/// Wire view: the stored cart plus the two derived numbers the UI needs. Both
/// are computed server-side; a client-supplied subtotal is never trusted.
#[derive(Debug, Clone, Serialize)]
pub struct CartView {
    #[serde(flatten)]
    pub cart: Cart,
    pub subtotal: i64,
    pub item_count: i32,
}

impl From<Cart> for CartView {
    fn from(cart: Cart) -> Self {
        Self {
            subtotal: cart.subtotal(),
            item_count: cart.item_count(),
            cart,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CartError {
    /// Malformed body: empty/oversized field, empty user_id.
    BadRequest,
    /// Unknown SKU / unknown cart.
    NotFound,
    /// `qty` outside `1..=MAX_QTY` (or the sum would be).
    QuantityLimit,
    /// [`MAX_SKUS`] distinct SKUs already in the cart.
    Full,
    /// Another request holds the per-cart lock.
    Busy,
    /// Redis unreachable / bad payload.
    Storage,
}

impl CartError {
    pub fn code(self) -> &'static str {
        match self {
            Self::BadRequest => "BAD_REQUEST",
            Self::NotFound => "NOT_FOUND",
            Self::QuantityLimit => "QUANTITY_LIMIT",
            Self::Full => "CART_FULL",
            Self::Busy => "CART_BUSY",
            Self::Storage => "STORAGE_ERROR",
        }
    }

    pub fn status(self) -> u16 {
        match self {
            Self::BadRequest | Self::QuantityLimit => 400,
            Self::NotFound => 404,
            Self::Full | Self::Busy => 409,
            Self::Storage => 500,
        }
    }

    pub fn message(self) -> &'static str {
        match self {
            Self::BadRequest => "invalid request body",
            Self::NotFound => "cart or item not found",
            Self::QuantityLimit => "quantity must be 1..=10",
            Self::Full => "cart holds at most 20 distinct skus",
            Self::Busy => "cart is locked by another request, retry",
            Self::Storage => "cart storage unavailable",
        }
    }
}

fn now_epoch() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or_default()
}
