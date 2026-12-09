//! In-memory repo: the checkout flow's own test double. No sqlx, no DB — the
//! business logic (pricing, idempotency, stock guard) is what the tests target.

use std::sync::Mutex;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{OrderRepo, RepoError, RepoResult};
use crate::model::{NewOrder, Order, OrderItem, Status};

#[derive(Default)]
pub struct InMemoryOrderRepo {
    inner: Mutex<Inner>,
}

#[derive(Default)]
struct Inner {
    orders: Vec<Order>,
    events: Vec<(String, Option<Status>, Status, Option<String>)>,
    day: String,
    counter: u32,
}

impl InMemoryOrderRepo {
    pub fn new() -> Self {
        Self::default()
    }

    /// Tests assert on these; handlers never see them.
    pub fn order_count(&self) -> usize {
        self.inner.lock().expect("lock").orders.len()
    }

    pub fn events(&self) -> Vec<(String, Option<Status>, Status, Option<String>)> {
        self.inner.lock().expect("lock").events.clone()
    }

    fn next_no(&self, inner: &mut Inner) -> String {
        let day = Utc::now().format("%Y%m%d").to_string();
        if inner.day != day {
            inner.day = day.clone();
            inner.counter = 0;
        }
        inner.counter += 1;
        format!("LK-{day}-{:04}", inner.counter)
    }
}

fn items_copy(items: &[OrderItem]) -> Vec<OrderItem> {
    items.to_vec()
}

#[async_trait]
impl OrderRepo for InMemoryOrderRepo {
    async fn create(&self, new: NewOrder) -> RepoResult<Order> {
        let mut inner = self.inner.lock().expect("lock");

        if inner
            .orders
            .iter()
            .any(|o| o.idempotency_key.as_deref() == Some(new.idempotency_key.as_str()))
        {
            return Err(RepoError::DuplicateKey);
        }

        let order_no = self.next_no(&mut inner);
        let now = Utc::now();
        let order = Order {
            id: Uuid::new_v4(),
            order_no,
            customer_name: new.customer_name,
            customer_phone: new.customer_phone,
            customer_email: new.customer_email,
            ship_address: new.ship_address,
            ship_city: new.ship_city,
            ship_postal: new.ship_postal,
            note: new.note,
            subtotal: new.subtotal,
            shipping_cost: new.shipping_cost,
            total: new.total,
            currency: "IDR".into(),
            status: Status::Pending,
            payment_method: new.payment_method,
            payment_ref: new.payment_ref,
            idempotency_key: Some(new.idempotency_key),
            created_at: now,
            updated_at: now,
            items: items_copy(&new.items),
        };
        inner.orders.push(order.clone());
        Ok(order)
    }

    async fn by_no(&self, order_no: &str) -> RepoResult<Option<Order>> {
        Ok(self
            .inner
            .lock()
            .expect("lock")
            .orders
            .iter()
            .find(|o| o.order_no == order_no)
            .cloned())
    }

    async fn by_phone(&self, phone: &str) -> RepoResult<Vec<Order>> {
        let inner = self.inner.lock().expect("lock");
        let mut out: Vec<Order> = inner
            .orders
            .iter()
            .filter(|o| o.customer_phone == phone)
            .cloned()
            .collect();
        out.sort_by_key(|o| std::cmp::Reverse(o.created_at));
        Ok(out)
    }

    async fn by_idempotency_key(&self, key: &str) -> RepoResult<Option<Order>> {
        Ok(self
            .inner
            .lock()
            .expect("lock")
            .orders
            .iter()
            .find(|o| o.idempotency_key.as_deref() == Some(key))
            .cloned())
    }

    async fn update_status(&self, order_no: &str, from: Status, to: Status) -> RepoResult<Order> {
        let mut inner = self.inner.lock().expect("lock");
        let order = inner
            .orders
            .iter_mut()
            .find(|o| o.order_no == order_no)
            .ok_or_else(|| RepoError::NotFound(order_no.to_owned()))?;

        if order.status != from {
            return Err(RepoError::Conflict {
                expected: from.as_str().to_owned(),
                found: order.status.as_str().to_owned(),
            });
        }
        order.status = to;
        order.updated_at = Utc::now();
        Ok(order.clone())
    }

    async fn log_event(
        &self,
        order_no: &str,
        from: Option<Status>,
        to: Status,
        note: Option<&str>,
    ) -> RepoResult<()> {
        self.inner.lock().expect("lock").events.push((
            order_no.to_owned(),
            from,
            to,
            note.map(str::to_owned),
        ));
        Ok(())
    }
}
