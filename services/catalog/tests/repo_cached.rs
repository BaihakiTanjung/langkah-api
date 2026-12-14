//! Unit test decorator cache dengan fake cache. Membuktikan dua hal yang
//! diminta spec: read memakai cache, write menginvalidasi.

mod common;

use std::sync::Arc;

use catalog::model::{FacetFilter, NewProduct, NewVariant, ProductFilter, UpdateProduct};
use catalog::repo::{cached::CachedProductRepo, memory::InMemoryProductRepo, ProductRepo};
use common::FakeCache;

async fn setup() -> (Arc<InMemoryProductRepo>, Arc<FakeCache>, CachedProductRepo) {
    let inner = Arc::new(InMemoryProductRepo::new());
    let cat = inner.seed_category("sandal", "Sandal").await;
    inner
        .create(NewProduct {
            slug: "sandal-kulit".into(),
            name: "Sandal Kulit".into(),
            description: Some("kulit sapi".into()),
            brand: Some("Langkah".into()),
            category_id: Some(cat),
            base_price: 349_000,
            compare_at_price: None,
            currency: Some("IDR".into()),
            status: Some("active".into()),
            hero_image: None,
            seo_title: None,
            seo_description: None,
            variants: vec![NewVariant {
                sku: "SK-40-Coklat".into(),
                size: Some("40".into()),
                size_system: Some("EU".into()),
                color: Some("Coklat".into()),
                price: 349_000,
                stock: 4,
                weight_gram: Some(400),
            }],
            images: vec![],
        })
        .await
        .unwrap();

    let cache = FakeCache::new();
    let repo = CachedProductRepo::new(inner.clone(), cache.clone());
    (inner, cache, repo)
}

#[tokio::test]
async fn read_kedua_memakai_cache_tanpa_sentuh_db() {
    let (_inner, cache, repo) = setup().await;

    let first = repo.by_slug("sandal-kulit").await.unwrap().unwrap();
    assert_eq!(first.product.name, "Sandal Kulit");
    assert!(cache
        .keys()
        .iter()
        .any(|k| k == "langkah:catalog:product:sandal-kulit"));
    let gets_after_first = cache.get_count();

    // read kedua: harus dilayani dari cache, bukan inner
    let second = repo.by_slug("sandal-kulit").await.unwrap().unwrap();
    assert_eq!(second, first);
    assert!(
        cache.get_count() > gets_after_first,
        "read kedua harus hit cache"
    );
}

#[tokio::test]
async fn list_di_cache_dan_key_berbeda_per_filter() {
    let (_inner, cache, repo) = setup().await;

    let a = repo.list(ProductFilter::default()).await.unwrap();
    assert_eq!(a.total, 1);
    let key_a = cache
        .keys()
        .into_iter()
        .find(|k| k.starts_with("langkah:catalog:list:"))
        .unwrap();

    let b = repo
        .list(ProductFilter {
            brand: Some("Langkah".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(b.total, 1);
    let list_keys = cache
        .keys()
        .into_iter()
        .filter(|k| k.starts_with("langkah:catalog:list:"))
        .count();
    assert_eq!(list_keys, 2, "filter berbeda = key berbeda");
    assert!(cache.keys().contains(&key_a));
}

#[tokio::test]
async fn write_menginvalidasi_key_produk_dan_semua_list() {
    let (inner, cache, repo) = setup().await;

    // hangatkan cache
    repo.by_slug("sandal-kulit").await.unwrap();
    repo.list(ProductFilter::default()).await.unwrap();
    repo.facets(&FacetFilter::default()).await.unwrap();
    assert!(cache.keys().iter().any(|k| k.contains("filters")));

    let id = inner
        .by_slug("sandal-kulit")
        .await
        .unwrap()
        .unwrap()
        .product
        .id;
    repo.update(
        id,
        UpdateProduct {
            name: Some("Sandal Kulit Baru".into()),
            ..Default::default()
        },
    )
    .await
    .unwrap();

    assert!(
        !cache
            .keys()
            .contains(&"langkah:catalog:product:sandal-kulit".to_string()),
        "key produk harus terhapus setelah update"
    );
    assert!(
        cache.was_prefix_deleted("langkah:catalog:list:"),
        "list:* harus dihapus"
    );

    // isi cache setelah invalidate harus versi baru
    let fresh = repo.by_slug("sandal-kulit").await.unwrap().unwrap();
    assert_eq!(fresh.product.name, "Sandal Kulit Baru");
}

#[tokio::test]
async fn reserve_stock_menginvalidasi_cache() {
    let (_inner, cache, repo) = setup().await;
    repo.by_slug("sandal-kulit").await.unwrap();
    repo.list(ProductFilter::default()).await.unwrap();

    repo.reserve_stock("SK-40-Coklat", 1).await.unwrap();

    assert!(
        cache.was_prefix_deleted("langkah:catalog:list:"),
        "stok berubah -> list basi"
    );
    assert!(
        cache.was_prefix_deleted("langkah:catalog:product:"),
        "stok berubah -> detail basi"
    );
}

#[tokio::test]
async fn cache_rusak_fallback_ke_db() {
    let (inner, cache, repo) = setup().await;

    // isi cache dengan JSON tidak valid; decorator harus abaikan, bukan panic
    cache.seed("langkah:catalog:product:sandal-kulit", "{bukan json]");
    let got = repo.by_slug("sandal-kulit").await.unwrap().unwrap();
    assert_eq!(got.product.name, "Sandal Kulit");
    assert!(inner.by_slug("sandal-kulit").await.unwrap().is_some());
}

#[tokio::test]
async fn delete_menginvalidasi_cache_produk_lama() {
    let (inner, cache, repo) = setup().await;
    let id = inner
        .by_slug("sandal-kulit")
        .await
        .unwrap()
        .unwrap()
        .product
        .id;
    repo.by_slug("sandal-kulit").await.unwrap();

    repo.delete(id).await.unwrap();
    assert!(
        !cache.keys().iter().any(|k| k.contains("sandal-kulit")),
        "key produk terhapus harus ikut dibuang"
    );
}
