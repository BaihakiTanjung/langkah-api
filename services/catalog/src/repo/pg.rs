use async_trait::async_trait;
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::model::*;
use crate::repo::ProductRepo;

/// Implementasi Postgres. Seluruh SQL service ini ada di file ini — acceptance
/// criteria melarang `sqlx::` muncul di luar `repo/`.
#[derive(Clone)]
pub struct PgProductRepo {
    pool: PgPool,
}

impl PgProductRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    /// Bikin pool + jalankan migrasi. Ada di sini (bukan di `main`) supaya
    /// `sqlx::` tidak muncul di luar `repo/` — acceptance M4.
    pub async fn connect(database_url: &str, max_connections: u32) -> Result<Self, sqlx::Error> {
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(database_url)
            .await?;
        Ok(Self { pool })
    }

    pub async fn migrate(&self) -> Result<(), sqlx::migrate::MigrateError> {
        // Catalog, cart and order share one database, so the default
        // `_sqlx_migrations` table is contended: the first service to boot owns
        // migration version 1 and every other service then fails with
        // "migration 1 was previously applied but has been modified". One
        // table per service namespace ends that collision.
        let mut migrator = sqlx::migrate!("./migrations");
        migrator.dangerous_set_table_name("catalog_sqlx_migrations");
        migrator.run(&self.pool).await
    }

    pub fn pool(&self) -> &PgPool {
        &self.pool
    }

    async fn load_detail(&self, product: Product) -> AppResult<ProductDetail> {
        let variants = sqlx::query_as::<_, Variant>(
            "SELECT id, product_id, sku, size, size_system, color, price, stock, reserved,
                    weight_gram
             FROM catalog.product_variants WHERE product_id = $1
             ORDER BY price, size, color",
        )
        .bind(product.id)
        .fetch_all(&self.pool)
        .await?;

        let images = sqlx::query_as::<_, Image>(
            "SELECT id, product_id, url, alt, position FROM catalog.product_images
             WHERE product_id = $1 ORDER BY position",
        )
        .bind(product.id)
        .fetch_all(&self.pool)
        .await?;

        Ok(ProductDetail {
            product,
            variants,
            images,
        })
    }
}

fn map_unique(e: sqlx::Error, what: &str) -> AppError {
    match e {
        sqlx::Error::Database(db) if db.is_unique_violation() => {
            AppError::Conflict(format!("{what} sudah dipakai"))
        }
        other => AppError::Db(crate::repo::DbError(other)),
    }
}

fn validate_new(p: &NewProduct) -> AppResult<()> {
    if p.slug.trim().is_empty() || p.name.trim().is_empty() {
        return Err(AppError::Validation("slug dan name wajib diisi".into()));
    }
    // Kolom brand NOT NULL + CHECK (migration 0005). Ditahan di sini supaya
    // klien dapat 422 dengan pesan jelas, bukan 500 dari constraint DB.
    if p.brand.trim().is_empty() {
        return Err(AppError::Validation("brand wajib diisi".into()));
    }
    if p.base_price < 0 {
        return Err(AppError::Validation(
            "base_price tidak boleh negatif".into(),
        ));
    }
    if let Some(cmp) = p.compare_at_price {
        if cmp <= p.base_price {
            return Err(AppError::Validation(
                "compare_at_price harus lebih besar dari base_price".into(),
            ));
        }
    }
    if let Some(status) = &p.status {
        if !matches!(status.as_str(), "draft" | "active" | "archived") {
            return Err(AppError::Validation(format!(
                "status tidak dikenal: {status}"
            )));
        }
    }
    for v in &p.variants {
        if v.sku.trim().is_empty() {
            return Err(AppError::Validation("sku varian wajib diisi".into()));
        }
        if v.price < 0 || v.stock < 0 {
            return Err(AppError::Validation(
                "price dan stock tidak boleh negatif".into(),
            ));
        }
    }
    Ok(())
}

#[async_trait]
impl ProductRepo for PgProductRepo {
    async fn list(&self, f: ProductFilter) -> AppResult<Page<Product>> {
        let f = f.normalized().map_err(AppError::Validation)?;

        // Filter dibuat sebagai satu WHERE dengan parameter opsional. Lebih
        // mudah diaudit daripada merangkai string SQL dinamis.
        let sql_count = r#"
            SELECT count(DISTINCT p.id)
            FROM catalog.products p
            LEFT JOIN catalog.categories c ON c.id = p.category_id
            LEFT JOIN catalog.product_variants v ON v.product_id = p.id
            WHERE p.status = 'active'
              AND ($1::text IS NULL OR c.slug = $1)
              AND ($2::text IS NULL OR p.brand = $2)
              AND ($3::text IS NULL OR v.size = $3)
              AND ($4::text IS NULL OR v.color = $4)
              AND ($5::int  IS NULL OR v.price >= $5)
              AND ($6::int  IS NULL OR v.price <= $6)
              AND ($7::text IS NULL OR to_tsvector('simple', p.name || ' ' || coalesce(p.description,''))
                                    @@ plainto_tsquery('simple', $7))
        "#;

        // `order` is Sort::as_sql(), a closed enum of &'static str, and every
        // caller value is bound as a parameter below — format! never
        // interpolates user text. AssertSqlSafe is sqlx's documented escape
        // hatch for exactly this case.
        let order = f.sort.as_sql();
        let sql_page = format!(
            r#"
            SELECT DISTINCT p.id, p.slug, p.name, p.description, p.brand, p.category_id,
                   p.base_price, p.compare_at_price, p.currency, p.status, p.hero_image, p.seo_title,
                   p.seo_description, p.created_at, p.updated_at
            FROM catalog.products p
            LEFT JOIN catalog.categories c ON c.id = p.category_id
            LEFT JOIN catalog.product_variants v ON v.product_id = p.id
            WHERE p.status = 'active'
              AND ($1::text IS NULL OR c.slug = $1)
              AND ($2::text IS NULL OR p.brand = $2)
              AND ($3::text IS NULL OR v.size = $3)
              AND ($4::text IS NULL OR v.color = $4)
              AND ($5::int  IS NULL OR v.price >= $5)
              AND ($6::int  IS NULL OR v.price <= $6)
              AND ($7::text IS NULL OR to_tsvector('simple', p.name || ' ' || coalesce(p.description,''))
                                    @@ plainto_tsquery('simple', $7))
            ORDER BY {order}
            LIMIT $8 OFFSET $9
            "#
        );

        let total: i64 = sqlx::query_scalar(sql_count)
            .bind(&f.category)
            .bind(&f.brand)
            .bind(&f.size)
            .bind(&f.color)
            .bind(f.min_price)
            .bind(f.max_price)
            .bind(&f.q)
            .fetch_one(&self.pool)
            .await?;

        let items = sqlx::query_as::<_, Product>(sqlx::AssertSqlSafe(sql_page))
            .bind(&f.category)
            .bind(&f.brand)
            .bind(&f.size)
            .bind(&f.color)
            .bind(f.min_price)
            .bind(f.max_price)
            .bind(&f.q)
            .bind(f.per_page)
            .bind((f.page - 1) * f.per_page)
            .fetch_all(&self.pool)
            .await?;

        Ok(Page::new(items, f.page, f.per_page, total))
    }

    async fn by_slug(&self, slug: &str) -> AppResult<Option<ProductDetail>> {
        let product = sqlx::query_as::<_, Product>(
            "SELECT id, slug, name, description, brand, category_id, base_price, currency,
                    compare_at_price, status, hero_image, seo_title, seo_description, created_at,
                    updated_at
             FROM catalog.products WHERE slug = $1",
        )
        .bind(slug)
        .fetch_optional(&self.pool)
        .await?;

        match product {
            Some(p) => Ok(Some(self.load_detail(p).await?)),
            None => Ok(None),
        }
    }

    async fn by_id(&self, id: Uuid) -> AppResult<Option<ProductDetail>> {
        let product = sqlx::query_as::<_, Product>(
            "SELECT id, slug, name, description, brand, category_id, base_price, currency,
                    compare_at_price, status, hero_image, seo_title, seo_description, created_at,
                    updated_at
             FROM catalog.products WHERE id = $1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await?;

        match product {
            Some(p) => Ok(Some(self.load_detail(p).await?)),
            None => Ok(None),
        }
    }

    async fn create(&self, p: NewProduct) -> AppResult<ProductDetail> {
        validate_new(&p)?;

        // Satu transaksi: produk tanpa varian setengah jadi tidak boleh ada.
        let mut tx = self.pool.begin().await?;

        let product = sqlx::query_as::<_, Product>(
            "INSERT INTO catalog.products
                (slug, name, description, brand, category_id, base_price, compare_at_price,
                 currency, status, hero_image, seo_title, seo_description)
             VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12)
             RETURNING id, slug, name, description, brand, category_id, base_price, currency,
                       compare_at_price, status, hero_image, seo_title, seo_description,
                       created_at, updated_at",
        )
        .bind(&p.slug)
        .bind(&p.name)
        .bind(&p.description)
        .bind(&p.brand)
        .bind(p.category_id)
        .bind(p.base_price)
        .bind(p.compare_at_price)
        .bind(p.currency.as_deref().unwrap_or("IDR"))
        .bind(p.status.as_deref().unwrap_or("active"))
        .bind(&p.hero_image)
        .bind(&p.seo_title)
        .bind(&p.seo_description)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| map_unique(e, "slug"))?;

        let mut variants = Vec::with_capacity(p.variants.len());
        for v in &p.variants {
            let row = sqlx::query_as::<_, Variant>(
                "INSERT INTO catalog.product_variants
                    (product_id, sku, size, size_system, color, price, stock, weight_gram)
                 VALUES ($1,$2,$3,$4,$5,$6,$7,$8)
                 RETURNING id, product_id, sku, size, size_system, color, price, stock,
                           reserved, weight_gram",
            )
            .bind(product.id)
            .bind(&v.sku)
            .bind(&v.size)
            .bind(&v.size_system)
            .bind(&v.color)
            .bind(v.price)
            .bind(v.stock)
            .bind(v.weight_gram)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| map_unique(e, "sku"))?;
            variants.push(row);
        }

        let mut images = Vec::with_capacity(p.images.len());
        for (i, img) in p.images.iter().enumerate() {
            let row = sqlx::query_as::<_, Image>(
                "INSERT INTO catalog.product_images (product_id, url, alt, position)
                 VALUES ($1,$2,$3,$4)
                 RETURNING id, product_id, url, alt, position",
            )
            .bind(product.id)
            .bind(&img.url)
            .bind(&img.alt)
            .bind(img.position.unwrap_or(i as i32))
            .fetch_one(&mut *tx)
            .await?;
            images.push(row);
        }

        tx.commit().await?;
        Ok(ProductDetail {
            product,
            variants,
            images,
        })
    }

    async fn update(&self, id: Uuid, p: UpdateProduct) -> AppResult<ProductDetail> {
        if p.brand.as_deref().is_some_and(|b| b.trim().is_empty()) {
            return Err(AppError::Validation("brand tidak boleh kosong".into()));
        }
        if let Some(price) = p.base_price {
            if price < 0 {
                return Err(AppError::Validation(
                    "base_price tidak boleh negatif".into(),
                ));
            }
        }
        if let Some(status) = &p.status {
            if !matches!(status.as_str(), "draft" | "active" | "archived") {
                return Err(AppError::Validation(format!(
                    "status tidak dikenal: {status}"
                )));
            }
        }
        // Bila kedua harga dikirim, tolak di sini. Kalau hanya salah satu, DB
        // tetap yang menjamin (CHECK compare_at_price > base_price).
        if let (Some(cmp), Some(price)) = (p.compare_at_price, p.base_price) {
            if cmp <= price {
                return Err(AppError::Validation(
                    "compare_at_price harus lebih besar dari base_price".into(),
                ));
            }
        }

        // COALESCE($n, kolom) = patch parsial tanpa merangkai SQL dinamis.
        let product = sqlx::query_as::<_, Product>(
            "UPDATE catalog.products SET
                slug            = COALESCE($2, slug),
                name            = COALESCE($3, name),
                description     = COALESCE($4, description),
                brand           = COALESCE($5, brand),
                category_id     = COALESCE($6, category_id),
                base_price      = COALESCE($7, base_price),
                status          = COALESCE($8, status),
                hero_image      = COALESCE($9, hero_image),
                seo_title       = COALESCE($10, seo_title),
                seo_description = COALESCE($11, seo_description),
                compare_at_price = COALESCE($12, compare_at_price),
                updated_at      = now()
             WHERE id = $1
             RETURNING id, slug, name, description, brand, category_id, base_price, currency,
                       compare_at_price, status, hero_image, seo_title, seo_description,
                       created_at, updated_at",
        )
        .bind(id)
        .bind(&p.slug)
        .bind(&p.name)
        .bind(&p.description)
        .bind(&p.brand)
        .bind(p.category_id)
        .bind(p.base_price)
        .bind(&p.status)
        .bind(&p.hero_image)
        .bind(&p.seo_title)
        .bind(&p.seo_description)
        .bind(p.compare_at_price)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| map_unique(e, "slug"))?
        .ok_or(AppError::NotFound)?;

        self.load_detail(product).await
    }

    async fn delete(&self, id: Uuid) -> AppResult<()> {
        let done = sqlx::query("DELETE FROM catalog.products WHERE id = $1")
            .bind(id)
            .execute(&self.pool)
            .await?;
        if done.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    async fn reserve_stock(&self, sku: &str, qty: i32) -> AppResult<StockReservation> {
        if qty <= 0 {
            return Err(AppError::Validation("qty harus > 0".into()));
        }

        // Satu UPDATE atomik: syarat stok-ditahan dicek di dalam WHERE, jadi dua
        // order paralel tidak bisa menjual unit yang sama. Tidak butuh lock aplikasi.
        let row = sqlx::query_as::<_, (i32, i32)>(
            "UPDATE catalog.product_variants
             SET reserved = reserved + $2
             WHERE sku = $1 AND stock - reserved >= $2
             RETURNING reserved, stock - reserved",
        )
        .bind(sku)
        .bind(qty)
        .fetch_optional(&self.pool)
        .await?;

        match row {
            Some((reserved, remaining)) => Ok(StockReservation {
                sku: sku.to_string(),
                reserved,
                remaining,
            }),
            None => {
                // Bedakan SKU tidak ada vs stok kurang: order butuh tahu bedanya.
                let exists: bool = sqlx::query_scalar(
                    "SELECT EXISTS (SELECT 1 FROM catalog.product_variants WHERE sku = $1)",
                )
                .bind(sku)
                .fetch_one(&self.pool)
                .await?;
                if exists {
                    Err(AppError::InsufficientStock)
                } else {
                    Err(AppError::NotFound)
                }
            }
        }
    }

    async fn release_stock(&self, sku: &str, qty: i32) -> AppResult<()> {
        if qty <= 0 {
            return Err(AppError::Validation("qty harus > 0".into()));
        }

        // GREATEST(0, ...) mencegah reserved negatif kalau release dobel.
        let done = sqlx::query(
            "UPDATE catalog.product_variants
             SET reserved = GREATEST(0, reserved - $2)
             WHERE sku = $1",
        )
        .bind(sku)
        .bind(qty)
        .execute(&self.pool)
        .await?;

        if done.rows_affected() == 0 {
            return Err(AppError::NotFound);
        }
        Ok(())
    }

    async fn categories(&self) -> AppResult<Vec<Category>> {
        let rows = sqlx::query_as::<_, Category>(
            "SELECT id, slug, name, parent_id, position FROM catalog.categories
             ORDER BY position, name",
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(rows)
    }

    async fn facets(&self, f: &FacetFilter) -> AppResult<Facets> {
        // Parametrisasi, bukan string-format: nilai user tidak pernah masuk SQL
        // sebagai teks. Setiap query memakai klausa yang sama dengan `list` jadi
        // facet selalu konsisten dengan grid yang dihasilkan filter yang sama.
        // Ukuran/warna/harga sengaja tidak memfilter dirinya sendiri (kalau
        // begitu, memilih satu warna menyusutkan daftar warna ke satu pilihan);
        // brand hanya memengaruhi sizes/colors, bukan daftar brand itu sendiri.
        let sizes: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT v.size FROM catalog.product_variants v
             JOIN catalog.products p ON p.id = v.product_id
             LEFT JOIN catalog.categories c ON c.id = p.category_id
             WHERE v.size IS NOT NULL AND p.status = 'active'
               AND ($1::text IS NULL OR c.slug = $1)
               AND ($2::text IS NULL OR p.brand = $2)
             ORDER BY v.size",
        )
        .bind(&f.category)
        .bind(&f.brand)
        .fetch_all(&self.pool)
        .await?;

        let colors: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT v.color FROM catalog.product_variants v
             JOIN catalog.products p ON p.id = v.product_id
             LEFT JOIN catalog.categories c ON c.id = p.category_id
             WHERE v.color IS NOT NULL AND p.status = 'active'
               AND ($1::text IS NULL OR c.slug = $1)
               AND ($2::text IS NULL OR p.brand = $2)
             ORDER BY v.color",
        )
        .bind(&f.category)
        .bind(&f.brand)
        .fetch_all(&self.pool)
        .await?;

        // Daftar brand discope ke kategori saja: brand yang sedang dipilih tidak
        // boleh menghapus pilihan brand lain dari sidebar.
        let brands: Vec<String> = sqlx::query_scalar(
            "SELECT DISTINCT p.brand FROM catalog.products p
             LEFT JOIN catalog.categories c ON c.id = p.category_id
             WHERE p.brand IS NOT NULL AND p.status = 'active'
               AND ($1::text IS NULL OR c.slug = $1)
             ORDER BY p.brand",
        )
        .bind(&f.category)
        .fetch_all(&self.pool)
        .await?;

        let (min_price, max_price): (i32, i32) = sqlx::query_as(
            "SELECT COALESCE(min(v.price), 0), COALESCE(max(v.price), 0)
             FROM catalog.product_variants v
             JOIN catalog.products p ON p.id = v.product_id
             LEFT JOIN catalog.categories c ON c.id = p.category_id
             WHERE p.status = 'active'
               AND ($1::text IS NULL OR c.slug = $1)
               AND ($2::text IS NULL OR p.brand = $2)",
        )
        .bind(&f.category)
        .bind(&f.brand)
        .fetch_one(&self.pool)
        .await?;

        Ok(Facets {
            sizes,
            colors,
            brands,
            min_price,
            max_price,
        })
    }
}
