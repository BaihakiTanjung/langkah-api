//! Unit test repository in-memory. Tidak butuh Postgres, tidak butuh Redis.
//! Membuktikan handler-level logic (filter, pagination, stok) benar sebelum
//! menyentuh DB.

use catalog::error::AppError;
use catalog::model::{
    FacetFilter, NewImage, NewProduct, NewVariant, ProductFilter, Sort, UpdateProduct,
};
use catalog::repo::{memory::InMemoryProductRepo, ProductRepo};

fn product(slug: &str, name: &str, price: i32, sizes: &[(&str, &str, i32)]) -> NewProduct {
    NewProduct {
        slug: slug.into(),
        name: name.into(),
        description: Some(format!("{name} kulit asli")),
        brand: "Langkah".into(),
        category_id: None,
        base_price: price,
        compare_at_price: None,
        currency: Some("IDR".into()),
        status: Some("active".into()),
        hero_image: None,
        seo_title: None,
        seo_description: None,
        variants: sizes
            .iter()
            .map(|(size, color, stock)| NewVariant {
                sku: format!("{slug}-{size}-{color}"),
                size: Some(size.to_string()),
                size_system: Some("EU".into()),
                color: Some(color.to_string()),
                price,
                stock: *stock,
                weight_gram: Some(400),
            })
            .collect(),
        images: vec![NewImage {
            url: "https://cdn.example/p.jpg".into(),
            alt: Some(name.into()),
            position: Some(0),
        }],
    }
}

async fn seeded() -> InMemoryProductRepo {
    let repo = InMemoryProductRepo::new();
    let cat = repo.seed_category("sandal", "Sandal").await;
    repo.seed_category("sepatu", "Sepatu").await;

    let mut a = product(
        "sandal-kulit-pria",
        "Sandal Kulit Pria",
        349_000,
        &[("40", "Coklat", 5), ("41", "Coklat", 0)],
    );
    a.category_id = Some(cat);
    repo.create(a).await.unwrap();

    let mut b = product(
        "sandal-slip-on",
        "Sandal Slip On",
        199_000,
        &[("42", "Hitam", 3)],
    );
    b.category_id = Some(cat);
    repo.create(b).await.unwrap();

    repo.create(product(
        "sepatu-sneakers-lokal",
        "Sepatu Sneakers Lokal",
        549_000,
        &[("43", "Putih", 2)],
    ))
    .await
    .unwrap();

    repo
}

#[tokio::test]
async fn filters_and_pagination() {
    let repo = seeded().await;

    // semua
    let page = repo.list(ProductFilter::default()).await.unwrap();
    assert_eq!(page.total, 3);

    // filter kategori
    let f = ProductFilter {
        category: Some("sandal".into()),
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.total, 2, "kategori sandal hanya 2 produk");

    // filter size
    let f = ProductFilter {
        size: Some("43".into()),
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].slug, "sepatu-sneakers-lokal");

    // filter rentang harga
    let f = ProductFilter {
        min_price: Some(200_000),
        max_price: Some(400_000),
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.total, 1);
    assert_eq!(page.items[0].slug, "sandal-kulit-pria");

    // min > max ditolak
    let f = ProductFilter {
        min_price: Some(500),
        max_price: Some(100),
        ..Default::default()
    };
    assert!(matches!(repo.list(f).await, Err(AppError::Validation(_))));

    // pagination
    let f = ProductFilter {
        per_page: 2,
        page: 1,
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.items.len(), 2);
    assert_eq!(page.total, 3);
    assert_eq!(page.per_page, 2);

    let f = ProductFilter {
        per_page: 2,
        page: 2,
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.items.len(), 1, "halaman 2 sisa 1");

    // per_page di-clamp ke 60
    let f = ProductFilter {
        per_page: 9999,
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.per_page, ProductFilter::MAX_PER_PAGE);

    // sort harga
    let f = ProductFilter {
        sort: Sort::PriceAsc,
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.items[0].base_price, 199_000);
    let f = ProductFilter {
        sort: Sort::PriceDesc,
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    assert_eq!(page.items[0].base_price, 549_000);
}

#[tokio::test]
async fn search_query() {
    let repo = seeded().await;
    let f = ProductFilter {
        q: Some("KULIT".into()),
        ..Default::default()
    };
    let page = repo.list(f).await.unwrap();
    // Ketiga produk memakai deskripsi "<nama> kulit asli", dan q memang
    // mencakup nama + deskripsi (spec: to_tsvector(name || ' ' || description)),
    // jadi 3 hasil itu benar. Yang diuji di sini: case-insensitivity.
    assert_eq!(page.total, 3, "search mencakup deskripsi, case-insensitive");

    let f = ProductFilter {
        q: Some("tidak ada".into()),
        ..Default::default()
    };
    assert_eq!(repo.list(f).await.unwrap().total, 0);
}

#[tokio::test]
async fn draft_product_tidak_muncul_di_list() {
    let repo = seeded().await;
    let mut p = product("produk-draft", "Produk Draft", 100_000, &[("40", "Abu", 1)]);
    p.status = Some("draft".into());
    repo.create(p).await.unwrap();

    let page = repo.list(ProductFilter::default()).await.unwrap();
    assert_eq!(page.total, 3, "draft tidak boleh tampil di storefront");
    assert!(
        repo.by_slug("produk-draft").await.unwrap().is_some(),
        "tapi tetap ada di DB"
    );
}

#[tokio::test]
async fn reserve_sampai_habis_lalu_menolak_oversell() {
    let repo = seeded().await;
    let sku = "sandal-slip-on-42-Hitam";

    // stok 3
    let r = repo.reserve_stock(sku, 2).await.unwrap();
    assert_eq!(r.reserved, 2);
    assert_eq!(r.remaining, 1);

    let r = repo.reserve_stock(sku, 1).await.unwrap();
    assert_eq!(r.remaining, 0);

    // oversell ditolak
    let e = repo.reserve_stock(sku, 1).await.unwrap_err();
    assert!(
        matches!(e, AppError::InsufficientStock),
        "harus InsufficientStock"
    );
    assert_eq!(e.code(), "INSUFFICIENT_STOCK");

    // release 2 dari 3 tahanan -> reserved 1; tahan 2 lagi -> penuh, sisa 0.
    repo.release_stock(sku, 2).await.unwrap();
    let r = repo.reserve_stock(sku, 2).await.unwrap();
    assert_eq!(r.reserved, 3);
    assert_eq!(r.remaining, 0);

    // release berlebih tidak membuat reserved negatif
    repo.release_stock(sku, 999).await.unwrap();
    let detail = repo.by_slug("sandal-slip-on").await.unwrap().unwrap();
    let v = detail.variants.iter().find(|v| v.sku == sku).unwrap();
    assert_eq!(v.reserved, 0);
    assert_eq!(v.available(), 3);

    // sku tidak ada
    assert!(matches!(
        repo.reserve_stock("nope", 1).await,
        Err(AppError::NotFound)
    ));
}

#[tokio::test]
async fn qty_nol_atau_negatif_ditolak() {
    let repo = seeded().await;
    for qty in [0, -1] {
        assert!(matches!(
            repo.reserve_stock("sandal-slip-on-42-Hitam", qty).await,
            Err(AppError::Validation(_))
        ));
    }
}

#[tokio::test]
async fn create_duplikat_slug_ditolak() {
    let repo = seeded().await;
    let dup = product("sandal-kulit-pria", "Duplikat", 1000, &[("40", "X", 1)]);
    let e = repo.create(dup).await.unwrap_err();
    assert!(matches!(e, AppError::Conflict(_)));
}

#[tokio::test]
async fn compare_at_price_harus_lebih_besar_dari_base_price() {
    let repo = InMemoryProductRepo::new();
    let mut p = product(
        "diskon-salah",
        "Diskon Salah",
        200_000,
        &[("40", "Hitam", 1)],
    );
    p.compare_at_price = Some(200_000);
    assert!(matches!(repo.create(p).await, Err(AppError::Validation(_))));

    let mut ok = product(
        "diskon-benar",
        "Diskon Benar",
        200_000,
        &[("40", "Hitam", 1)],
    );
    ok.compare_at_price = Some(250_000);
    let got = repo.create(ok).await.unwrap();
    assert_eq!(got.product.compare_at_price, Some(250_000));
}

#[tokio::test]
async fn update_dan_delete() {
    let repo = seeded().await;
    let p = repo.by_slug("sandal-slip-on").await.unwrap().unwrap();

    let updated = repo
        .update(
            p.product.id,
            UpdateProduct {
                name: Some("Sandal Slip On v2".into()),
                base_price: Some(249_000),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(updated.product.name, "Sandal Slip On v2");
    assert_eq!(updated.product.base_price, 249_000);
    assert_eq!(updated.variants.len(), 1, "varian tidak tersentuh patch");

    repo.delete(p.product.id).await.unwrap();
    assert!(repo.by_slug("sandal-slip-on").await.unwrap().is_none());
    assert!(matches!(
        repo.delete(p.product.id).await,
        Err(AppError::NotFound)
    ));
}

#[tokio::test]
async fn facets_mencerminkan_varian_aktif() {
    let repo = seeded().await;
    let f = repo.facets(&FacetFilter::default()).await.unwrap();
    assert_eq!(f.sizes, vec!["40", "41", "42", "43"]);
    assert_eq!(f.colors, vec!["Coklat", "Hitam", "Putih"]);
    assert_eq!(f.brands, vec!["Langkah"]);
    assert_eq!(f.min_price, 199_000);
    assert_eq!(f.max_price, 549_000);
}

/// Owner report: memilih brand harus selalu punya produk. Facet karena itu
/// kontekstual per kategori — brand yang tidak punya produk di kategori aktif
/// tidak boleh muncul.
#[tokio::test]
async fn facets_kontekstual_per_kategori() {
    let repo = InMemoryProductRepo::new();
    let running = repo.seed_category("sepatu-running", "Sepatu Running").await;
    let formal = repo.seed_category("sepatu-formal", "Sepatu Formal").await;

    let mut nike = product("nike-run", "Nike Run", 900_000, &[("40", "Hitam", 3)]);
    nike.brand = "Nike".into();
    nike.category_id = Some(running);
    repo.create(nike).await.unwrap();

    let mut hoka = product("hoka-run", "HOKA Run", 1_200_000, &[("41", "Putih", 2)]);
    hoka.brand = "HOKA".into();
    hoka.category_id = Some(running);
    repo.create(hoka).await.unwrap();

    let mut vans = product("vans-formal", "Vans Formal", 500_000, &[("42", "Abu", 1)]);
    vans.brand = "Vans".into();
    vans.category_id = Some(formal);
    repo.create(vans).await.unwrap();

    // Tanpa filter: 16 brand globally (di sini 3 brand) tetap tampil semua.
    let all = repo.facets(&FacetFilter::default()).await.unwrap();
    assert_eq!(all.brands, vec!["HOKA", "Nike", "Vans"]);

    // Kategori running: Vans TIDAK boleh muncul.
    let f = FacetFilter {
        category: Some("sepatu-running".into()),
        ..Default::default()
    };
    let run = repo.facets(&f).await.unwrap();
    assert_eq!(run.brands, vec!["HOKA", "Nike"]);
    assert!(
        !run.brands.iter().any(|b| b == "Vans"),
        "Vans bukan brand Running"
    );

    // Setiap brand yang dikembalikan punya >=1 produk pada filter yang sama.
    for b in &run.brands {
        let n = repo
            .list(ProductFilter {
                category: Some("sepatu-running".into()),
                brand: Some(b.clone()),
                ..Default::default()
            })
            .await
            .unwrap()
            .total;
        assert!(n >= 1, "brand {b} tanpa produk di kategori Running");
    }

    // Ukuran/warna juga discope kategori: 43 hanya dari produk formal.
    assert_eq!(run.sizes, vec!["40", "41"]);
    assert_eq!(run.colors, vec!["Hitam", "Putih"]);
    // Harga juga bukan global lagi: min Running 900k, bukan 500k.
    assert_eq!(run.min_price, 900_000);
    assert_eq!(run.max_price, 1_200_000);
}

/// Brand wajib: skema produksi `brand NOT NULL` + CHECK tidak kosong (migration
/// 0005). Repo in-memory harus menolak kelas input yang sama, kalau tidak
/// POST admin yang lolos di test akan jadi 500 di produksi.
#[tokio::test]
async fn brand_wajib_di_create_dan_update() {
    let repo = InMemoryProductRepo::new();
    let p = repo.create(product(
        "tanpa-brand",
        "Tanpa Brand",
        100_000,
        &[("40", "Hitam", 1)],
    ));

    let mut blank = product("brand-blank", "Brand Blank", 100_000, &[("40", "Hitam", 1)]);
    blank.brand = "   ".into();
    assert!(matches!(
        repo.create(blank).await,
        Err(AppError::Validation(_))
    ));

    let ok = p.await.unwrap();
    assert!(matches!(
        repo.update(
            ok.product.id,
            UpdateProduct {
                brand: Some("  ".into()),
                ..Default::default()
            }
        )
        .await,
        Err(AppError::Validation(_))
    ));
}
