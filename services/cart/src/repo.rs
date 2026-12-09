//! Storage: one trait, two backends. Redis is production; memory is for tests.

#[cfg(test)]
use std::collections::{HashMap, HashSet};
#[cfg(test)]
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use redis::aio::ConnectionManager;

use crate::model::{Cart, CartError, CART_TTL_SECONDS};

const DATA_FIELD: &str = "data";
/// Lock lifetime. Short enough that a crashed request frees the cart quickly,
/// long enough to cover a few Redis round-trips.
const LOCK_MS: u64 = 3_000;

fn data_key(id: &str) -> String {
    format!("langkah:cart:{id}")
}

fn guest_key(token: &str) -> String {
    format!("langkah:cart:guest:{token}")
}

fn lock_key(id: &str) -> String {
    format!("langkah:cart:lock:{id}")
}

fn map_redis(e: redis::RedisError) -> CartError {
    tracing::warn!(error = %e, "redis error");
    CartError::Storage
}

#[cfg(test)]
fn poison<T>(e: std::sync::PoisonError<T>) -> T {
    e.into_inner()
}

/// Per-cart mutex. Dropping it releases the lock — for Redis that means spawning
/// a `DEL`, since `Drop` cannot await.
pub struct CartLock(LockGuard);

enum LockGuard {
    Redis {
        conn: ConnectionManager,
        key: String,
    },
    #[cfg(test)]
    Memory {
        held: Arc<Mutex<HashSet<String>>>,
        id: String,
    },
}

impl Drop for CartLock {
    fn drop(&mut self) {
        match &self.0 {
            LockGuard::Redis { conn, key } => {
                let (mut conn, key) = (conn.clone(), key.clone());
                tokio::spawn(async move {
                    let _ = redis::cmd("DEL")
                        .arg(key)
                        .query_async::<i64>(&mut conn)
                        .await;
                });
            }
            #[cfg(test)]
            LockGuard::Memory { held, id } => {
                held.lock().unwrap_or_else(poison).remove(id);
            }
        }
    }
}

#[async_trait]
pub trait CartRepo: Send + Sync {
    async fn get(&self, id: &str) -> Result<Option<Cart>, CartError>;
    async fn put(&self, cart: &Cart) -> Result<(), CartError>;
    async fn delete(&self, id: &str) -> Result<(), CartError>;
    /// Folds the guest cart into `user:{user_id}` and drops the guest copy.
    async fn merge(&self, guest_token: &str, user_id: &str) -> Result<Cart, CartError>;
    /// Takes the per-cart lock or fails with [`CartError::Busy`].
    async fn lock(&self, id: &str) -> Result<CartLock, CartError>;
    /// Records a guest token → cart id mapping (Redis key, 30-day TTL).
    async fn put_guest(&self, token: &str, cart_id: &str) -> Result<(), CartError>;
}

// --- Redis ----------------------------------------------------------------

pub struct RedisCartRepo {
    conn: ConnectionManager,
}

impl RedisCartRepo {
    pub async fn connect(url: &str) -> Result<Self, CartError> {
        let client = redis::Client::open(url).map_err(map_redis)?;
        let conn = client.get_connection_manager().await.map_err(map_redis)?;
        Ok(Self { conn })
    }

    fn conn(&self) -> ConnectionManager {
        self.conn.clone()
    }
}

#[async_trait]
impl CartRepo for RedisCartRepo {
    async fn get(&self, id: &str) -> Result<Option<Cart>, CartError> {
        let mut conn = self.conn();
        let raw: Option<String> = redis::cmd("HGET")
            .arg(data_key(id))
            .arg(DATA_FIELD)
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        let Some(raw) = raw else { return Ok(None) };
        // Sliding TTL: a cart in active use never expires under its owner.
        let _: bool = redis::cmd("EXPIRE")
            .arg(data_key(id))
            .arg(CART_TTL_SECONDS)
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        let cart = serde_json::from_str(&raw).map_err(|e| {
            tracing::error!(error = %e, cart_id = id, "corrupt cart payload");
            CartError::Storage
        })?;
        Ok(Some(cart))
    }

    async fn put(&self, cart: &Cart) -> Result<(), CartError> {
        let mut conn = self.conn();
        let json = serde_json::to_string(cart).map_err(|e| {
            tracing::error!(error = %e, "serialize cart");
            CartError::Storage
        })?;
        let _: () = redis::pipe()
            .cmd("HSET")
            .arg(data_key(&cart.id))
            .arg(DATA_FIELD)
            .arg(json)
            .cmd("EXPIRE")
            .arg(data_key(&cart.id))
            .arg(CART_TTL_SECONDS)
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<(), CartError> {
        let mut conn = self.conn();
        let _: usize = redis::cmd("DEL")
            .arg(data_key(id))
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        Ok(())
    }

    async fn merge(&self, guest_token: &str, user_id: &str) -> Result<Cart, CartError> {
        let mut conn = self.conn();
        let guest_cart_id: Option<String> = redis::cmd("GET")
            .arg(guest_key(guest_token))
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        let Some(guest_cart_id) = guest_cart_id else {
            return Err(CartError::NotFound);
        };

        let user_cart_id = format!("user:{user_id}");
        let _guard = self.lock(&user_cart_id).await?;

        let guest = self.get(&guest_cart_id).await?.ok_or(CartError::NotFound)?;
        let mut user = self
            .get(&user_cart_id)
            .await?
            .unwrap_or_else(|| Cart::new(&user_cart_id));
        user.absorb(guest);
        self.put(&user).await?;

        // Gone once folded in, so a repeated merge is a clean 404.
        let _: usize = redis::cmd("DEL")
            .arg(data_key(&guest_cart_id))
            .arg(guest_key(guest_token))
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        Ok(user)
    }

    async fn lock(&self, id: &str) -> Result<CartLock, CartError> {
        let mut conn = self.conn();
        let got: Option<String> = redis::cmd("SET")
            .arg(lock_key(id))
            .arg("1")
            .arg("NX")
            .arg("PX")
            .arg(LOCK_MS)
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        if got.is_none() {
            return Err(CartError::Busy);
        }
        Ok(CartLock(LockGuard::Redis {
            conn: self.conn(),
            key: lock_key(id),
        }))
    }

    async fn put_guest(&self, token: &str, cart_id: &str) -> Result<(), CartError> {
        let mut conn = self.conn();
        let _: () = redis::cmd("SET")
            .arg(guest_key(token))
            .arg(cart_id)
            .arg("EX")
            .arg(CART_TTL_SECONDS)
            .query_async(&mut conn)
            .await
            .map_err(map_redis)?;
        Ok(())
    }
}

// --- In-memory -------------------------------------------------------------

/// Test double. Stores serialized carts so tests go through the same JSON path as
/// Redis, and models the per-cart lock so `CART_BUSY` is reproducible.
#[cfg(test)]
#[derive(Default, Clone)]
pub struct InMemoryCartRepo {
    carts: Arc<Mutex<HashMap<String, String>>>,
    guests: Arc<Mutex<HashMap<String, String>>>,
    locks: Arc<Mutex<HashSet<String>>>,
}

#[cfg(test)]
#[async_trait]
impl CartRepo for InMemoryCartRepo {
    async fn get(&self, id: &str) -> Result<Option<Cart>, CartError> {
        let raw = self.carts.lock().unwrap_or_else(poison).get(id).cloned();
        raw.map(|raw| serde_json::from_str(&raw).map_err(|_| CartError::Storage))
            .transpose()
    }

    async fn put(&self, cart: &Cart) -> Result<(), CartError> {
        let json = serde_json::to_string(cart).map_err(|_| CartError::Storage)?;
        self.carts
            .lock()
            .unwrap_or_else(poison)
            .insert(cart.id.clone(), json);
        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<(), CartError> {
        self.carts.lock().unwrap_or_else(poison).remove(id);
        Ok(())
    }

    async fn merge(&self, guest_token: &str, user_id: &str) -> Result<Cart, CartError> {
        let guest_cart_id = self
            .guests
            .lock()
            .unwrap_or_else(poison)
            .get(guest_token)
            .cloned()
            .ok_or(CartError::NotFound)?;
        let user_cart_id = format!("user:{user_id}");
        let _guard = self.lock(&user_cart_id).await?;

        let guest = self.get(&guest_cart_id).await?.ok_or(CartError::NotFound)?;
        let mut user = self
            .get(&user_cart_id)
            .await?
            .unwrap_or_else(|| Cart::new(&user_cart_id));
        user.absorb(guest);
        self.put(&user).await?;

        self.delete(&guest_cart_id).await?;
        self.guests
            .lock()
            .unwrap_or_else(poison)
            .remove(guest_token);
        Ok(user)
    }

    async fn lock(&self, id: &str) -> Result<CartLock, CartError> {
        let mut held = self.locks.lock().unwrap_or_else(poison);
        if !held.insert(id.to_string()) {
            return Err(CartError::Busy);
        }
        drop(held);
        Ok(CartLock(LockGuard::Memory {
            held: self.locks.clone(),
            id: id.to_string(),
        }))
    }

    async fn put_guest(&self, token: &str, cart_id: &str) -> Result<(), CartError> {
        self.guests
            .lock()
            .unwrap_or_else(poison)
            .insert(token.to_string(), cart_id.to_string());
        Ok(())
    }
}
