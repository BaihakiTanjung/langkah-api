use std::sync::Arc;

use async_trait::async_trait;
use chrono::Utc;
use tokio::sync::RwLock;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::model::*;
use crate::repo::ProductRepo;

#[derive(Default)]
struct Store {
    products: Vec<ProductDetail>,
    categories: Vec<Category>,
}

/// Implementasi in-memory untuk test. Bukan untuk produksi: tidak ada
/// persistensi dan tidak ada transaksi.
#[derive(Clone, Default)]
pub struct InMemoryProductRepo {
    store: Arc<RwLock<Store>>,
}

impl InMemoryProductRepo {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn seed_category(&self, slug: &str, name: &str) -> Uuid {
        let c = Category {
            id: Uuid::new_v4(),
            slug: slug.into(),
            name: name.into(),
            parent_id: None,
            position: 0,
        };
        self.store.write().await.categories.push(c.clone());
        c.id
    }
}

fn matches_filter(p: &ProductDetail, f: &ProductFilter, cat_slug: Option<&str>) -> bool {
    if p.product.status != "active" {
        return false;
    }
    if let Some(c) = &f.category {
        if cat_slug != Some(c.as_str()) {
            return false;
        }
    }
    if let Some(b) = &f.brand {
        if p.product.brand.as_deref() != Some(b.as_str()) {
            return false;
        }
    }
    if let Some(q) = &f.q {
        let q = q.to_lowercase();
        let hay = format!(
            "{} {}",
            p.product.name.to_lowercase(),
            p.product
                .description
                .clone()
                .unwrap_or_default()
                .to_lowercase()
        );
        if !hay.contains(&q) {
            return false;
        }
    }
    // Filter varian: produk cocok kalau ADA varian yang memenuhi semua syarat.
    p.variants.iter().any(|v| {
        f.size
            .as_ref()
            .is_none_or(|s| v.size.as_deref() == Some(s.as_str()))
            && f.color
                .as_ref()
                .is_none_or(|c| v.color.as_deref() == Some(c.as_str()))
            && f.min_price.is_none_or(|m| v.price >= m)
            && f.max_price.is_none_or(|m| v.price <= m)
    })
}

#[async_trait]
impl ProductRepo for InMemoryProductRepo {
    async fn list(&self, f: ProductFilter) -> AppResult<Page<Product>> {
        let f = f.normalized().map_err(AppError::Validation)?;
        let store = self.store.read().await;

        let mut hits: Vec<&ProductDetail> = store
            .products
            .iter()
            .filter(|p| {
                let cat_slug = p.product.category_id.and_then(|cid| {
                    store
                        .categories
                        .iter()
                        .find(|c| c.id == cid)
                        .map(|c| c.slug.as_str())
                });
                matches_filter(p, &f, cat_slug)
            })
            .collect();

        match f.sort {
            Sort::Newest => hits.sort_by_key(|a| std::cmp::Reverse(a.product.created_at)),
            Sort::PriceAsc => hits.sort_by_key(|p| p.product.base_price),
            Sort::PriceDesc => hits.sort_by_key(|p| std::cmp::Reverse(p.product.base_price)),
        }

        let total = hits.len() as i64;
        let start = ((f.page - 1) * f.per_page).max(0) as usize;
        let items = hits
            .into_iter()
            .skip(start)
            .take(f.per_page as usize)
            .map(|p| p.product.clone())
            .collect();

        Ok(Page::new(items, f.page, f.per_page, total))
    }

    async fn by_slug(&self, slug: &str) -> AppResult<Option<ProductDetail>> {
        Ok(self
            .store
            .read()
            .await
            .products
            .iter()
            .find(|p| p.product.slug == slug)
            .cloned())
    }

    async fn by_id(&self, id: Uuid) -> AppResult<Option<ProductDetail>> {
        Ok(self
            .store
            .read()
            .await
            .products
            .iter()
            .find(|p| p.product.id == id)
            .cloned())
    }

    async fn create(&self, p: NewProduct) -> AppResult<ProductDetail> {
        if p.slug.trim().is_empty() || p.name.trim().is_empty() {
            return Err(AppError::Validation("slug dan name wajib diisi".into()));
        }
        if p.variants.is_empty() {
            return Err(AppError::Validation(
                "produk harus punya minimal satu varian".into(),
            ));
        }
        // Paritas dengan Postgres: brand NOT NULL + tidak boleh blank.
        if p.brand.trim().is_empty() {
            return Err(AppError::Validation("brand wajib diisi".into()));
        }
        if p.compare_at_price.is_some_and(|cmp| cmp <= p.base_price) {
            return Err(AppError::Validation(
                "compare_at_price harus lebih besar dari base_price".into(),
            ));
        }
        let mut store = self.store.write().await;
        if store.products.iter().any(|x| x.product.slug == p.slug) {
            return Err(AppError::Conflict(format!(
                "slug sudah dipakai: {}",
                p.slug
            )));
        }
        let now = Utc::now();
        let id = Uuid::new_v4();
        let product = Product {
            id,
            slug: p.slug.clone(),
            name: p.name.clone(),
            description: p.description.clone(),
            brand: Some(p.brand.clone()),
            category_id: p.category_id,
            base_price: p.base_price,
            compare_at_price: p.compare_at_price,
            currency: p.currency.clone().unwrap_or_else(|| "IDR".into()),
            status: p.status.clone().unwrap_or_else(|| "active".into()),
            hero_image: p.hero_image.clone(),
            seo_title: p.seo_title.clone(),
            seo_description: p.seo_description.clone(),
            created_at: now,
            updated_at: now,
        };
        let variants: Vec<Variant> = p
            .variants
            .iter()
            .map(|v| Variant {
                id: Uuid::new_v4(),
                product_id: id,
                sku: v.sku.clone(),
                size: v.size.clone(),
                size_system: v.size_system.clone(),
                color: v.color.clone(),
                price: v.price,
                stock: v.stock,
                reserved: 0,
                weight_gram: v.weight_gram,
            })
            .collect();
        let images: Vec<Image> = p
            .images
            .iter()
            .enumerate()
            .map(|(i, img)| Image {
                id: Uuid::new_v4(),
                product_id: id,
                url: img.url.clone(),
                alt: img.alt.clone(),
                position: img.position.unwrap_or(i as i32),
            })
            .collect();
        let detail = ProductDetail {
            product,
            variants,
            images,
        };
        store.products.push(detail.clone());
        Ok(detail)
    }

    async fn update(&self, id: Uuid, p: UpdateProduct) -> AppResult<ProductDetail> {
        if p.brand.as_deref().is_some_and(|b| b.trim().is_empty()) {
            return Err(AppError::Validation("brand tidak boleh kosong".into()));
        }
        let mut store = self.store.write().await;
        if let Some(slug) = &p.slug {
            if store
                .products
                .iter()
                .any(|x| x.product.slug == *slug && x.product.id != id)
            {
                return Err(AppError::Conflict(format!("slug sudah dipakai: {slug}")));
            }
        }
        // Resolve the mutable borrow only after the immutable scan above: the
        // two cannot be live at the same time.
        let target = store
            .products
            .iter_mut()
            .find(|x| x.product.id == id)
            .ok_or(AppError::NotFound)?;

        if let Some(v) = p.slug {
            target.product.slug = v;
        }
        if let Some(v) = p.name {
            target.product.name = v;
        }
        if let Some(v) = p.description {
            target.product.description = Some(v);
        }
        if let Some(v) = p.brand {
            target.product.brand = Some(v);
        }
        if let Some(v) = p.category_id {
            target.product.category_id = Some(v);
        }
        if let Some(v) = p.base_price {
            target.product.base_price = v;
        }
        if let Some(v) = p.compare_at_price {
            target.product.compare_at_price = Some(v);
        }
        if let Some(v) = p.status {
            target.product.status = v;
        }
        if let Some(v) = p.hero_image {
            target.product.hero_image = Some(v);
        }
        if let Some(v) = p.seo_title {
            target.product.seo_title = Some(v);
        }
        if let Some(v) = p.seo_description {
            target.product.seo_description = Some(v);
        }
        target.product.updated_at = Utc::now();
        Ok(target.clone())
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        let mut store = self.store.write().await;
        let before = store.products.len();
        store.products.retain(|p| p.product.id != id);
        if store.products.len() == before {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    async fn reserve_stock(&self, sku: &str, qty: i32) -> AppResult<StockReservation> {
        if qty <= 0 {
            return Err(AppError::Validation("qty harus > 0".into()));
        }
        let mut store = self.store.write().await;
        let found = store
            .products
            .iter_mut()
            .flat_map(|p| p.variants.iter_mut())
            .find(|v| v.sku == sku);

        match found {
            Some(v) => {
                let available = v.stock - v.reserved;
                if available < qty {
                    return Err(AppError::InsufficientStock);
                }
                v.reserved += qty;
                Ok(StockReservation {
                    sku: sku.to_string(),
                    reserved: v.reserved,
                    remaining: v.stock - v.reserved,
                })
            }
            None => Err(AppError::NotFound),
        }
    }

    async fn release_stock(&self, sku: &str, qty: i32) -> AppResult<()> {
        if qty <= 0 {
            return Err(AppError::Validation("qty harus > 0".into()));
        }
        let mut store = self.store.write().await;
        let found = store
            .products
            .iter_mut()
            .flat_map(|p| p.variants.iter_mut())
            .find(|v| v.sku == sku);

        match found {
            Some(v) => {
                v.reserved = (v.reserved - qty).max(0);
                Ok(())
            }
            None => Err(AppError::NotFound),
        }
    }

    async fn categories(&self) -> AppResult<Vec<Category>> {
        Ok(self.store.read().await.categories.clone())
    }

    async fn facets(&self, f: &FacetFilter) -> AppResult<Facets> {
        let store = self.store.read().await;
        let cat_slug_of = |p: &ProductDetail| -> Option<String> {
            p.product.category_id.and_then(|cid| {
                store
                    .categories
                    .iter()
                    .find(|c| c.id == cid)
                    .map(|c| c.slug.clone())
            })
        };
        // Scope yang sama dengan `list`: kategori + brand. Ukuran/warna/harga
        // tidak memfilter dirinya sendiri.
        let scoped: Vec<&ProductDetail> = store
            .products
            .iter()
            .filter(|p| {
                p.product.status == "active"
                    && f.category
                        .as_ref()
                        .is_none_or(|c| cat_slug_of(p).as_deref() == Some(c.as_str()))
                    && f.brand
                        .as_ref()
                        .is_none_or(|b| p.product.brand.as_deref() == Some(b.as_str()))
            })
            .collect();

        // Brand hanya discope kategori: brand terpilih tidak menghapus brand lain.
        let cats_with_products: Vec<&ProductDetail> = store
            .products
            .iter()
            .filter(|p| {
                p.product.status == "active"
                    && f.category
                        .as_ref()
                        .is_none_or(|c| cat_slug_of(p).as_deref() == Some(c.as_str()))
            })
            .collect();

        let mut sizes: Vec<String> = scoped
            .iter()
            .flat_map(|p| p.variants.iter().filter_map(|v| v.size.clone()))
            .collect();
        let mut colors: Vec<String> = scoped
            .iter()
            .flat_map(|p| p.variants.iter().filter_map(|v| v.color.clone()))
            .collect();
        let mut brands: Vec<String> = cats_with_products
            .iter()
            .filter_map(|p| p.product.brand.clone())
            .collect();
        sizes.sort();
        sizes.dedup();
        colors.sort();
        colors.dedup();
        brands.sort();
        brands.dedup();

        let prices: Vec<i32> = scoped
            .iter()
            .flat_map(|p| p.variants.iter().map(|v| v.price))
            .collect();

        Ok(Facets {
            sizes,
            colors,
            brands,
            min_price: prices.iter().copied().min().unwrap_or(0),
            max_price: prices.iter().copied().max().unwrap_or(0),
        })
    }
}
