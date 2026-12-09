use std::time::Duration;

use async_trait::async_trait;

/// Cache abstraction. Trait ada supaya `CachedProductRepo` bisa dites tanpa
/// Redis sungguhan — bukan supaya bisa ganti Redis dengan vendor lain.
#[async_trait]
pub trait Cache: Send + Sync {
    async fn get(&self, key: &str) -> Option<String>;
    async fn set(&self, key: &str, value: String, ttl: Duration);
    /// Hapus key dengan prefix. Pakai SCAN, bukan KEYS.
    async fn delete_prefix(&self, prefix: &str);
    async fn delete(&self, key: &str);
}

pub fn short_hash(s: &str) -> String {
    use sha2::{Digest, Sha256};
    let digest = Sha256::digest(s.as_bytes());
    hex::encode(&digest[..8])
}

/// Redis sungguhan. Kalau Redis mati, semua operasi mengembalikan None/no-op
/// dan hanya menulis warning — service tetap jalan dari DB.
pub struct RedisCache {
    conn: redis::aio::ConnectionManager,
}

impl RedisCache {
    pub async fn connect(url: &str) -> redis::RedisResult<Self> {
        let client = redis::Client::open(url)?;
        let conn = client.get_connection_manager().await?;
        Ok(Self { conn })
    }
}

#[async_trait]
impl Cache for RedisCache {
    async fn get(&self, key: &str) -> Option<String> {
        let mut conn = self.conn.clone();
        match redis::cmd("GET")
            .arg(key)
            .query_async::<Option<String>>(&mut conn)
            .await
        {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!(error = %e, key, "cache GET gagal, fallback DB");
                None
            }
        }
    }

    async fn set(&self, key: &str, value: String, ttl: Duration) {
        let mut conn = self.conn.clone();
        let res = redis::cmd("SETEX")
            .arg(key)
            .arg(ttl.as_secs().max(1))
            .arg(value)
            .query_async::<()>(&mut conn)
            .await;
        if let Err(e) = res {
            tracing::warn!(error = %e, key, "cache SETEX gagal");
        }
    }

    async fn delete_prefix(&self, prefix: &str) {
        let mut conn = self.conn.clone();
        let pattern = format!("{prefix}*");
        // cursor 0 = mulai. SCAN bertahap supaya Redis tidak blok.
        let mut cursor: u64 = 0;
        loop {
            let res: redis::RedisResult<(u64, Vec<String>)> = redis::cmd("SCAN")
                .arg(cursor)
                .arg("MATCH")
                .arg(&pattern)
                .arg("COUNT")
                .arg(500)
                .query_async(&mut conn)
                .await;
            let (next, keys) = match res {
                Ok(v) => v,
                Err(e) => {
                    tracing::warn!(error = %e, prefix, "cache SCAN gagal");
                    return;
                }
            };
            if !keys.is_empty() {
                let _: redis::RedisResult<()> =
                    redis::cmd("DEL").arg(&keys).query_async(&mut conn).await;
            }
            if next == 0 {
                break;
            }
            cursor = next;
        }
    }

    async fn delete(&self, key: &str) {
        let mut conn = self.conn.clone();
        let _: redis::RedisResult<()> = redis::cmd("DEL").arg(key).query_async(&mut conn).await;
    }
}
