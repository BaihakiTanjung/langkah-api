use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::repo::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Category {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub parent_id: Option<Uuid>,
    pub position: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Variant {
    pub id: Uuid,
    pub product_id: Uuid,
    pub sku: String,
    pub size: Option<String>,
    pub size_system: Option<String>,
    pub color: Option<String>,
    pub price: i32,
    pub stock: i32,
    pub reserved: i32,
    pub weight_gram: Option<i32>,
}

impl Variant {
    /// Yang boleh dijual = stok fisik dikurangi yang sudah ditahan order.
    pub fn available(&self) -> i32 {
        self.stock - self.reserved
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Product {
    pub id: Uuid,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub category_id: Option<Uuid>,
    pub base_price: i32,
    /// Harga coret (dekoratif). NULL = tidak diskon. DB menjamin
    /// `compare_at_price > base_price`; cart/order tidak membacanya.
    pub compare_at_price: Option<i32>,
    pub currency: String,
    pub status: String,
    pub hero_image: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProductDetail {
    #[serde(flatten)]
    pub product: Product,
    pub variants: Vec<Variant>,
    pub images: Vec<Image>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow, PartialEq)]
pub struct Image {
    pub id: Uuid,
    pub product_id: Uuid,
    pub url: String,
    pub alt: Option<String>,
    pub position: i32,
}

/// Filter list. Semua field opsional; yang kosong diabaikan.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ProductFilter {
    pub category: Option<String>,
    pub brand: Option<String>,
    pub size: Option<String>,
    pub color: Option<String>,
    pub min_price: Option<i32>,
    pub max_price: Option<i32>,
    pub q: Option<String>,
    pub sort: Sort,
    pub page: i64,
    pub per_page: i64,
}

impl ProductFilter {
    pub const MAX_PER_PAGE: i64 = 60;

    /// Normalisasi dari query string mentah: page >= 1, per_page 1..=60,
    /// dan min_price > max_price ditolak supaya tidak balik hasil kosong
    /// tanpa penjelasan.
    pub fn normalized(&self) -> Result<Self, String> {
        let mut f = self.clone();
        f.page = f.page.max(1);
        f.per_page = f.per_page.clamp(1, Self::MAX_PER_PAGE);
        if let (Some(min), Some(max)) = (f.min_price, f.max_price) {
            if min > max {
                return Err("min_price tidak boleh lebih besar dari max_price".into());
            }
        }
        Ok(f)
    }

    /// Kunci cache: filter yang beda tapi hasilnya sama (mis. urutan field)
    /// harus hash sama. Karena itu di-serialize ke JSON ternormalisasi.
    pub fn cache_key(&self) -> String {
        let mut f = self.clone();
        f.q = f.q.as_ref().map(|s| s.trim().to_lowercase());
        let json = serde_json::to_string(&f).unwrap_or_default();
        format!("langkah:catalog:list:{}", crate::cache::short_hash(&json))
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    Newest,
    PriceAsc,
    PriceDesc,
}

impl Sort {
    pub fn parse(s: &str) -> Result<Self, String> {
        Ok(match s {
            "newest" | "" => Self::Newest,
            "price_asc" => Self::PriceAsc,
            "price_desc" => Self::PriceDesc,
            other => return Err(format!("sort tidak dikenal: {other}")),
        })
    }

    pub fn as_sql(&self) -> &'static str {
        match self {
            Self::Newest => "p.created_at DESC",
            Self::PriceAsc => "p.base_price ASC",
            Self::PriceDesc => "p.base_price DESC",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, page: i64, per_page: i64, total: i64) -> Self {
        Self {
            items,
            page,
            per_page,
            total,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewVariant {
    pub sku: String,
    pub size: Option<String>,
    pub size_system: Option<String>,
    pub color: Option<String>,
    pub price: i32,
    pub stock: i32,
    pub weight_gram: Option<i32>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewProduct {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    /// Wajib: kolom `brand` NOT NULL sejak migration 0005, jadi produk tanpa
    /// brand ditolak 422 di sini (bukan 500 dari DB).
    pub brand: String,
    pub category_id: Option<Uuid>,
    pub base_price: i32,
    pub compare_at_price: Option<i32>,
    pub currency: Option<String>,
    pub status: Option<String>,
    pub hero_image: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
    #[serde(default)]
    pub variants: Vec<NewVariant>,
    #[serde(default)]
    pub images: Vec<NewImage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct NewImage {
    pub url: String,
    pub alt: Option<String>,
    pub position: Option<i32>,
}

/// Semua field opsional: hanya yang dikirim yang diubah.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct UpdateProduct {
    pub slug: Option<String>,
    pub name: Option<String>,
    pub description: Option<String>,
    pub brand: Option<String>,
    pub category_id: Option<Uuid>,
    pub base_price: Option<i32>,
    pub compare_at_price: Option<i32>,
    pub status: Option<String>,
    pub hero_image: Option<String>,
    pub seo_title: Option<String>,
    pub seo_description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct StockReservation {
    pub sku: String,
    pub reserved: i32,
    pub remaining: i32,
}

#[derive(Debug, Deserialize)]
pub struct QtyRequest {
    pub qty: i32,
}

/// Facet sidebar. Dihitung dari varian yang benar-benar ada di DB.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Facets {
    pub sizes: Vec<String>,
    pub colors: Vec<String>,
    pub brands: Vec<String>,
    pub min_price: i32,
    pub max_price: i32,
}

/// Konteks facet. Sengaja subset minimal dari `ProductFilter`: hanya dimensi
/// yang membuat pilihan brand/ukuran/warna jadi tidak valid kalau diabaikan
/// (category + brand). Ukuran/warna/harga sengaja TIDAK dipakai — memfilter
/// facet dengan nilainya sendiri akan menyusutkan sidebar ke satu pilihan.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct FacetFilter {
    pub category: Option<String>,
    pub brand: Option<String>,
}

impl FacetFilter {
    /// Kunci cache: facet berbeda per filter, jadi filter WAJIB masuk key.
    /// Tanpa ini facet kategori A tersaji untuk kategori B.
    pub fn cache_key(&self) -> String {
        let json = serde_json::to_string(self).unwrap_or_default();
        format!(
            "langkah:catalog:filters:{}",
            crate::cache::short_hash(&json)
        )
    }
}

#[derive(Serialize)]
pub struct Meta {
    pub page: i64,
    pub per_page: i64,
    pub total: i64,
}

#[derive(Serialize)]
pub struct Envelope<T> {
    pub data: T,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<Meta>,
}

impl<T> Envelope<T> {
    pub fn data(data: T) -> Self {
        Self { data, meta: None }
    }

    pub fn paged(data: T, page: i64, per_page: i64, total: i64) -> Self {
        Self {
            data,
            meta: Some(Meta {
                page,
                per_page,
                total,
            }),
        }
    }
}
