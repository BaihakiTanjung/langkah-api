use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use uuid::Uuid;

use crate::cache::Cache;
use crate::error::AppResult;
use crate::model::*;
use crate::repo::ProductRepo;

const TTL_PRODUCT: Duration = Duration::from_secs(300);
const TTL_LIST: Duration = Duration::from_secs(60);
const TTL_FACETS: Duration = Duration::from_secs(600);

const KEY_FACETS_PREFIX: &str = "langkah:catalog:filters:";
const KEY_LIST_PREFIX: &str = "langkah:catalog:list:";

fn key_product(slug: &str) -> String {
    format!("langkah:catalog:product:{slug}")
}

/// Decorator: baca lewat cache dulu, tulis ke DB lalu invalidate.
///
/// Cache adalah percepatan, bukan sumber kebenaran. Kalau cache mati atau
/// isinya rusak (deserialize gagal), kita jatuh ke DB dan tetap 200 — tidak
/// pernah 500 karena Redis.
pub struct CachedProductRepo {
    inner: Arc<dyn ProductRepo>,
    cache: Arc<dyn Cache>,
}

impl CachedProductRepo {
    pub fn new(inner: Arc<dyn ProductRepo>, cache: Arc<dyn Cache>) -> Self {
        Self { inner, cache }
    }

    /// Invalidasi yang benar untuk mutasi produk: key produk itu sendiri, semua
    /// key list (harga/stok/nama bisa mengubah hasil filter mana pun), dan facets.
    async fn invalidate_all(&self, slug: &str) {
        self.cache.delete(&key_product(slug)).await;
        self.cache.delete_prefix(KEY_LIST_PREFIX).await;
        // Facet kini per filter: hapus seluruh prefix, bukan satu key.
        self.cache.delete_prefix(KEY_FACETS_PREFIX).await;
        // Stok berubah juga memengaruhi halaman detail produk lain? Tidak —
        // detail hanya memuat varian produk itu sendiri.
    }
}

#[async_trait]
impl ProductRepo for CachedProductRepo {
    async fn list(&self, f: ProductFilter) -> AppResult<Page<Product>> {
        let key = f.cache_key();
        if let Some(raw) = self.cache.get(&key).await {
            if let Ok(page) = serde_json::from_str::<Page<Product>>(&raw) {
                return Ok(page);
            }
            tracing::warn!(key, "cache list tidak bisa di-deserialize, ambil dari DB");
        }
        let page = self.inner.list(f).await?;
        if let Ok(json) = serde_json::to_string(&page) {
            self.cache.set(&key, json, TTL_LIST).await;
        }
        Ok(page)
    }

    async fn by_slug(&self, slug: &str) -> AppResult<Option<ProductDetail>> {
        let key = key_product(slug);
        if let Some(raw) = self.cache.get(&key).await {
            if let Ok(Some(detail)) = serde_json::from_str::<Option<ProductDetail>>(&raw) {
                return Ok(Some(detail));
            }
        }
        let detail = self.inner.by_slug(slug).await?;
        if let Some(d) = &detail {
            if let Ok(json) = serde_json::to_string(&Some(d)) {
                self.cache.set(&key, json, TTL_PRODUCT).await;
            }
        }
        Ok(detail)
    }

    async fn by_id(&self, id: Uuid) -> AppResult<Option<ProductDetail>> {
        // by_id dipakai admin; sengaja tidak di-cache agar edit langsung terlihat.
        self.inner.by_id(id).await
    }

    async fn create(&self, p: NewProduct) -> AppResult<ProductDetail> {
        let detail = self.inner.create(p).await?;
        self.invalidate_all(&detail.product.slug).await;
        Ok(detail)
    }

    async fn update(&self, id: Uuid, p: UpdateProduct) -> AppResult<ProductDetail> {
        // Slug lama perlu diketahui untuk menghapus key cache yang lama juga.
        let old_slug = self.inner.by_id(id).await?.map(|d| d.product.slug);
        let detail = self.inner.update(id, p).await?;
        if let Some(old) = old_slug {
            self.invalidate_all(&old).await;
        }
        self.invalidate_all(&detail.product.slug).await;
        Ok(detail)
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        let old_slug = self.inner.by_id(id).await?.map(|d| d.product.slug);
        self.inner.delete(id).await?;
        if let Some(slug) = old_slug {
            self.invalidate_all(&slug).await;
        }
        Ok(())
    }

    async fn reserve_stock(&self, sku: &str, qty: i32) -> AppResult<StockReservation> {
        let res = self.inner.reserve_stock(sku, qty).await?;
        // Stok berubah: detail produk yang memuat SKU ini jadi basi.
        self.cache.delete_prefix(KEY_LIST_PREFIX).await;
        self.cache.delete_prefix(KEY_FACETS_PREFIX).await;
        self.invalidate_product_of_sku(sku).await;
        Ok(res)
    }

    async fn release_stock(&self, sku: &str, qty: i32) -> AppResult<()> {
        self.inner.release_stock(sku, qty).await?;
        self.cache.delete_prefix(KEY_LIST_PREFIX).await;
        self.cache.delete_prefix(KEY_FACETS_PREFIX).await;
        self.invalidate_product_of_sku(sku).await;
        Ok(())
    }

    async fn categories(&self) -> AppResult<Vec<Category>> {
        self.inner.categories().await
    }

    async fn facets(&self, f: &FacetFilter) -> AppResult<Facets> {
        let key = f.cache_key();
        if let Some(raw) = self.cache.get(&key).await {
            if let Ok(f) = serde_json::from_str::<Facets>(&raw) {
                return Ok(f);
            }
        }
        let facets = self.inner.facets(f).await?;
        if let Ok(json) = serde_json::to_string(&facets) {
            self.cache.set(&key, json, TTL_FACETS).await;
        }
        Ok(facets)
    }
}

impl CachedProductRepo {
    async fn invalidate_product_of_sku(&self, _sku: &str) {
        // Kita tidak tahu slug pemilik SKU tanpa query tambahan. Karena key detail
        // di-key oleh slug, dan kita tidak menyimpan indeks sku->slug, cara termurah:
        // hapus seluruh prefix produk. Jumlah produk masih ratusan; bila ribuan,
        // ganti dengan index Redis sku->slug.
        self.cache.delete_prefix("langkah:catalog:product:").await;
    }
}
