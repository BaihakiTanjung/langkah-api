//! Integration test ke Postgres nyata. Di-skip (bukan gagal) kalau
//! `TEST_DATABASE_URL` tidak di-set, supaya `cargo test` tetap hijau di mesin
//! tanpa DB. Yang paling penting di sini: reserve_stock benar-benar atomik
//! di bawah request paralel.

use catalog::error::AppError;
use catalog::model::{FacetFilter, NewProduct, NewVariant, ProductFilter};
use catalog::repo::{pg::PgProductRepo, ProductRepo};
use sqlx::postgres::PgPoolOptions;

async fn setup() -> Option<PgProductRepo> {
    let url = std::env::var("TEST_DATABASE_URL").ok()?;
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .connect(&url)
        .await
        .expect("connect postgres");

    // Schema bersih per run supaya test tidak saling mewarisi data.
    sqlx::query("DROP SCHEMA IF EXISTS catalog CASCADE")
        .execute(&pool)
        .await
        .unwrap();

    let repo = PgProductRepo::new(pool);
    repo.migrate().await.expect("migrate");
    Some(repo)
}

async fn seed(repo: &PgProductRepo, stock: i32) -> String {
    let sku = format!("T-{}-{}", stock, uuid::Uuid::new_v4());
    repo.create(NewProduct {
        slug: format!("prod-{}", uuid::Uuid::new_v4()),
        name: "Produk Test".into(),
        description: Some("test".into()),
        brand: "Langkah".into(),
        category_id: None,
        base_price: 100_000,
        compare_at_price: None,
        currency: Some("IDR".into()),
        status: Some("active".into()),
        hero_image: None,
        seo_title: None,
        seo_description: None,
        variants: vec![NewVariant {
            sku: sku.clone(),
            size: Some("40".into()),
            size_system: Some("EU".into()),
            color: Some("Coklat".into()),
            price: 100_000,
            stock,
            weight_gram: Some(300),
        }],
        images: vec![],
    })
    .await
    .expect("seed produk");
    sku
}

#[tokio::test]
async fn reserve_stock_atomik_tidak_oversell() {
    let Some(repo) = setup().await else {
        eprintln!("TEST_DATABASE_URL tidak di-set, skip integration test");
        return;
    };

    let sku = seed(&repo, 3).await;

    // 8 peminta paralel, masing-masing 1 unit, stok hanya 3.
    let mut handles = Vec::new();
    for _ in 0..8 {
        let repo = repo.clone();
        let sku = sku.clone();
        handles.push(tokio::spawn(
            async move { repo.reserve_stock(&sku, 1).await },
        ));
    }

    let mut ok = 0;
    let mut insufficient = 0;
    for h in handles {
        match h.await.unwrap() {
            Ok(_) => ok += 1,
            Err(AppError::InsufficientStock) => insufficient += 1,
            Err(other) => panic!("error tak terduga: {other}"),
        }
    }
    assert_eq!(ok, 3, "tepat 3 yang boleh sukses");
    assert_eq!(insufficient, 5);

    // DB harus konsisten: reserved == stock, tidak ada yang bisa dijual lagi.
    let detail = repo.by_slug("prod-does-not-exist").await.unwrap();
    assert!(detail.is_none());

    let (stock, reserved): (i32, i32) =
        sqlx::query_as("SELECT stock, reserved FROM catalog.product_variants WHERE sku = $1")
            .bind(&sku)
            .fetch_one(repo.pool())
            .await
            .unwrap();
    assert_eq!((stock, reserved), (3, 3));

    // release 2 -> bisa jual 2 lagi
    repo.release_stock(&sku, 2).await.unwrap();
    let r = repo.reserve_stock(&sku, 2).await.unwrap();
    assert_eq!(r.remaining, 0);
}

#[tokio::test]
async fn create_list_filter_crud_di_postgres() {
    let Some(repo) = setup().await else {
        return;
    };

    let sku = seed(&repo, 5).await;

    let page = repo.list(ProductFilter::default()).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].name, "Produk Test");

    // filter size harus cocok
    let f = ProductFilter {
        size: Some("40".into()),
        ..Default::default()
    };
    assert_eq!(repo.list(f).await.unwrap().total, 1);

    let f = ProductFilter {
        size: Some("99".into()),
        ..Default::default()
    };
    assert_eq!(repo.list(f).await.unwrap().total, 0);

    // search full-text
    let f = ProductFilter {
        q: Some("test".into()),
        ..Default::default()
    };
    assert_eq!(repo.list(f).await.unwrap().total, 1);

    // facets dari varian nyata
    let facets = repo.facets(&FacetFilter::default()).await.unwrap();
    assert!(facets.sizes.contains(&"40".to_string()));
    assert_eq!(facets.min_price, 100_000);

    // sku tidak ada -> NotFound
    assert!(matches!(
        repo.reserve_stock("SKU-TIDAK-ADA", 1).await,
        Err(AppError::NotFound)
    ));

    // duplikat SKU -> Conflict
    let dup = NewProduct {
        slug: format!("dup-{}", uuid::Uuid::new_v4()),
        name: "Duplikat".into(),
        description: None,
        brand: "Langkah".into(),
        category_id: None,
        base_price: 1000,
        compare_at_price: None,
        currency: None,
        status: Some("active".into()),
        hero_image: None,
        seo_title: None,
        seo_description: None,
        variants: vec![NewVariant {
            sku,
            size: Some("41".into()),
            size_system: None,
            color: None,
            price: 1000,
            stock: 1,
            weight_gram: None,
        }],
        images: vec![],
    };
    assert!(matches!(repo.create(dup).await, Err(AppError::Conflict(_))));
}
