use async_trait::async_trait;
use sqlx::{PgPool, Row};

use super::{OrderRepo, RepoError, RepoResult};
use crate::model::{NewOrder, Order, OrderItem, Status};

/// All SQL for the service lives here. Outside `repo/` the only sqlx import is
/// `main.rs`'s `PgPoolOptions` — handlers talk to the trait only.
#[derive(Clone)]
pub struct PgOrderRepo {
    pool: PgPool,
}

/// `sqlx::query` takes `impl SqlSafeStr`, and in sqlx 0.9 only `&'static str`
/// implements it — so the shared column list is spliced at compile time rather
/// than `format!`-ing a `String`. Same SQL, no injection surface, no
/// `AssertSqlSafe` escape hatch.
macro_rules! order_query {
    ($tail:literal) => {
        concat!(
            "SELECT id, order_no, customer_name, customer_phone, customer_email, ",
            "ship_address, ship_city, ship_postal, note, ",
            "subtotal, shipping_cost, total, currency, status, ",
            "payment_method, payment_ref, idempotency_key, created_at, updated_at ",
            "FROM orders.orders ",
            $tail
        )
    };
}

impl PgOrderRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        sqlx::migrate!("./migrations").run(&self.pool).await
    }

    async fn load(&self, row: &sqlx::postgres::PgRow) -> RepoResult<Order> {
        let id: uuid::Uuid = row.try_get("id")?;
        let items = sqlx::query(
            "SELECT sku, product_slug, name, size, color, unit_price, qty, line_total
             FROM orders.order_items WHERE order_id = $1 ORDER BY sku",
        )
        .bind(id)
        .fetch_all(&self.pool)
        .await?
        .into_iter()
        .map(|r| -> Result<OrderItem, sqlx::Error> {
            Ok(OrderItem {
                sku: r.try_get("sku")?,
                product_slug: r.try_get("product_slug")?,
                name: r.try_get("name")?,
                size: r.try_get("size")?,
                color: r.try_get("color")?,
                unit_price: r.try_get("unit_price")?,
                qty: r.try_get("qty")?,
                line_total: r.try_get("line_total")?,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;

        let raw: String = row.try_get("status")?;
        let status =
            Status::parse(&raw).ok_or_else(|| RepoError::Db(format!("unknown status {raw}")))?;

        Ok(Order {
            id,
            order_no: row.try_get("order_no")?,
            customer_name: row.try_get("customer_name")?,
            customer_phone: row.try_get("customer_phone")?,
            customer_email: row.try_get("customer_email")?,
            ship_address: row.try_get("ship_address")?,
            ship_city: row.try_get("ship_city")?,
            ship_postal: row.try_get("ship_postal")?,
            note: row.try_get("note")?,
            subtotal: row.try_get("subtotal")?,
            shipping_cost: row.try_get("shipping_cost")?,
            total: row.try_get("total")?,
            currency: row.try_get("currency")?,
            status,
            payment_method: row.try_get("payment_method")?,
            payment_ref: row.try_get("payment_ref")?,
            idempotency_key: row.try_get("idempotency_key")?,
            created_at: row.try_get("created_at")?,
            updated_at: row.try_get("updated_at")?,
            items,
        })
    }

    async fn fetch(&self, order_no: &str) -> RepoResult<Option<Order>> {
        let row = sqlx::query(order_query!("WHERE order_no = $1"))
            .bind(order_no)
            .fetch_optional(&self.pool)
            .await?;
        match row {
            Some(r) => Ok(Some(self.load(&r).await?)),
            None => Ok(None),
        }
    }
}

#[async_trait]
impl OrderRepo for PgOrderRepo {
    async fn create(&self, new: NewOrder) -> RepoResult<Order> {
        let mut tx = self.pool.begin().await?;

        // Atomic daily counter: the row lock held by this UPDATE serialises two
        // concurrent checkouts, and the `ON CONFLICT` rollover means day one of
        // month two does not need a cleanup job. RETURNING gives the new value
        // in the same statement, so no second SELECT is needed.
        let (day, seq): (chrono::NaiveDate, i32) = sqlx::query_as(
            "INSERT INTO orders.daily_counter (day, last) VALUES (CURRENT_DATE, 1)
             ON CONFLICT (day) DO UPDATE SET last = orders.daily_counter.last + 1
             RETURNING day, last",
        )
        .fetch_one(&mut *tx)
        .await?;
        let order_no = format!("LK-{}-{seq:04}", day.format("%Y%m%d"));

        let id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO orders.orders
                (order_no, customer_name, customer_phone, customer_email,
                 ship_address, ship_city, ship_postal, note,
                 subtotal, shipping_cost, total, payment_method, payment_ref, idempotency_key)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13,$14)
             RETURNING id",
        )
        .bind(&order_no)
        .bind(&new.customer_name)
        .bind(&new.customer_phone)
        .bind(&new.customer_email)
        .bind(&new.ship_address)
        .bind(&new.ship_city)
        .bind(&new.ship_postal)
        .bind(&new.note)
        .bind(new.subtotal)
        .bind(new.shipping_cost)
        .bind(new.total)
        .bind(&new.payment_method)
        .bind(&new.payment_ref)
        .bind(&new.idempotency_key)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| match &e {
            sqlx::Error::Database(db) if db.is_unique_violation() => RepoError::DuplicateKey,
            _ => RepoError::from(e),
        })?;

        for item in &new.items {
            sqlx::query(
                "INSERT INTO orders.order_items
                    (order_id, sku, product_slug, name, size, color, unit_price, qty, line_total)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9)",
            )
            .bind(id)
            .bind(&item.sku)
            .bind(&item.product_slug)
            .bind(&item.name)
            .bind(&item.size)
            .bind(&item.color)
            .bind(item.unit_price)
            .bind(item.qty)
            .bind(item.line_total)
            .execute(&mut *tx)
            .await?;
        }

        tx.commit().await?;
        self.fetch(&order_no)
            .await?
            .ok_or_else(|| RepoError::Db("order vanished after insert".into()))
    }

    async fn by_no(&self, order_no: &str) -> RepoResult<Option<Order>> {
        self.fetch(order_no).await
    }

    async fn by_phone(&self, phone: &str) -> RepoResult<Vec<Order>> {
        let rows = sqlx::query(order_query!(
            "WHERE customer_phone = $1 ORDER BY created_at DESC"
        ))
        .bind(phone)
        .fetch_all(&self.pool)
        .await?;

        let mut out = Vec::with_capacity(rows.len());
        for r in &rows {
            out.push(self.load(r).await?);
        }
        Ok(out)
    }

    async fn by_idempotency_key(&self, key: &str) -> RepoResult<Option<Order>> {
        let row = sqlx::query(order_query!("WHERE idempotency_key = $1"))
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        match row {
            Some(r) => Ok(Some(self.load(&r).await?)),
            None => Ok(None),
        }
    }

    async fn update_status(&self, order_no: &str, from: Status, to: Status) -> RepoResult<Order> {
        let rows = sqlx::query(
            "UPDATE orders.orders SET status = $1, updated_at = now()
             WHERE order_no = $2 AND status = $3",
        )
        .bind(to.as_str())
        .bind(order_no)
        .bind(from.as_str())
        .execute(&self.pool)
        .await?
        .rows_affected();

        if rows == 0 {
            // Distinguish "no such order" from "someone else moved it first".
            return match self.fetch(order_no).await? {
                Some(order) => Err(RepoError::Conflict {
                    expected: from.as_str().to_owned(),
                    found: order.status.as_str().to_owned(),
                }),
                None => Err(RepoError::NotFound(order_no.to_owned())),
            };
        }
        self.fetch(order_no)
            .await?
            .ok_or_else(|| RepoError::NotFound(order_no.to_owned()))
    }

    async fn log_event(
        &self,
        order_no: &str,
        from: Option<Status>,
        to: Status,
        note: Option<&str>,
    ) -> RepoResult<()> {
        sqlx::query(
            "INSERT INTO orders.order_events (order_id, from_status, to_status, note)
             SELECT id, $2, $3, $4 FROM orders.orders WHERE order_no = $1",
        )
        .bind(order_no)
        .bind(from.map(Status::as_str))
        .bind(to.as_str())
        .bind(note)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}
