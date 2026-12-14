-- auto-generated oleh scripts/gen-seed-catalog.py — jangan edit tangan.
-- 8 kategori, 80 produk, 304 varian, 80 gambar. Idempoten.
-- Urutan: kategori -> produk (upsert) -> varian -> gambar -> hapus kategori lama.
-- 'sandal'/'sepatu' dihapus BELAKANGAN: category_id ON DELETE SET NULL, jadi
-- menghapus lebih dulu akan mengosongkan kategori 16 produk lama tanpa error.

-- 1. Kategori (upsert nama + posisi).
INSERT INTO catalog.categories (slug, name, position) VALUES
    ('sepatu-sneakers', 'Sneakers', 10),
    ('sepatu-running', 'Running', 20),
    ('sepatu-formal', 'Formal & Kantor', 30),
    ('sepatu-boots', 'Boots', 40),
    ('sandal-kasual', 'Sandal Kasual', 50),
    ('sandal-formal', 'Sandal Formal', 60),
    ('sandal-outdoor', 'Sandal Outdoor', 70),
    ('perawatan', 'Perawatan', 80)
ON CONFLICT (slug) DO UPDATE
    SET name = EXCLUDED.name, position = EXCLUDED.position;

-- 2. Produk (upsert per slug; slug lama tidak berubah -> URL tetap hidup).
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-sneakers-kanvas-putih', 'Sepatu Sneakers Kanvas Putih', 'Sepatu Sneakers Kanvas Putih dari Adidas. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Adidas', c.id, 429000, NULL,
    'active', '/products/sepatu-sneakers-kanvas-putih.svg', 'Sepatu Sneakers Kanvas Putih | Langkah', 'Sepatu Sneakers Kanvas Putih pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-sneakers-kulit-putih', 'Sepatu Sneakers Kulit Putih', 'Sepatu Sneakers Kulit Putih dari Adidas. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Adidas', c.id, 749000, NULL,
    'active', '/products/sepatu-sneakers-kulit-putih.svg', 'Sepatu Sneakers Kulit Putih | Langkah', 'Sepatu Sneakers Kulit Putih pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-running-ringan', 'Sepatu Running Ringan Mesh', 'Sepatu Running Ringan Mesh dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 599000, NULL,
    'active', '/products/sepatu-running-ringan.svg', 'Sepatu Running Ringan Mesh | Langkah', 'Sepatu Running Ringan Mesh pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-running-trail-hijau', 'Sepatu Running Trail Hijau', 'Sepatu Running Trail Hijau dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 649000, NULL,
    'active', '/products/sepatu-running-trail-hijau.svg', 'Sepatu Running Trail Hijau | Langkah', 'Sepatu Running Trail Hijau pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-pantofel-kulit-hitam', 'Sepatu Pantofel Kulit Hitam', 'Sepatu Pantofel Kulit Hitam dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 899000, NULL,
    'active', '/products/sepatu-pantofel-kulit-hitam.svg', 'Sepatu Pantofel Kulit Hitam | Langkah', 'Sepatu Pantofel Kulit Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-oxford-kerja-hitam', 'Sepatu Oxford Kerja Hitam', 'Sepatu Oxford Kerja Hitam dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 849000, NULL,
    'active', '/products/sepatu-oxford-kerja-hitam.svg', 'Sepatu Oxford Kerja Hitam | Langkah', 'Sepatu Oxford Kerja Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-loafer-suede-coklat', 'Sepatu Loafer Suede Coklat', 'Sepatu Loafer Suede Coklat dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 689000, NULL,
    'active', '/products/sepatu-loafer-suede-coklat.svg', 'Sepatu Loafer Suede Coklat | Langkah', 'Sepatu Loafer Suede Coklat pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-sekolah-hitam', 'Sepatu Sekolah Hitam', 'Sepatu Sekolah Hitam dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 259000, NULL,
    'active', '/products/sepatu-sekolah-hitam.svg', 'Sepatu Sekolah Hitam | Langkah', 'Sepatu Sekolah Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sepatu-boot-kulit-coklat', 'Sepatu Boot Kulit Coklat', 'Sepatu Boot Kulit Coklat dari Converse. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Converse', c.id, 1199000, NULL,
    'active', '/products/sepatu-boot-kulit-coklat.svg', 'Sepatu Boot Kulit Coklat | Langkah', 'Sepatu Boot Kulit Coklat pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-gunung-outdoor', 'Sandal Gunung Outdoor', 'Sandal Gunung Outdoor dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 299000, NULL,
    'active', '/products/sandal-gunung-outdoor.svg', 'Sandal Gunung Outdoor | Langkah', 'Sandal Gunung Outdoor pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-slide-kasual', 'Sandal Slide Kasual', 'Sandal Slide Kasual dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 149000, NULL,
    'active', '/products/sandal-slide-kasual.svg', 'Sandal Slide Kasual | Langkah', 'Sandal Slide Kasual pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-jepit-kulit-wanita', 'Sandal Jepit Kulit Wanita', 'Sandal Jepit Kulit Wanita dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 189000, NULL,
    'active', '/products/sandal-jepit-kulit-wanita.svg', 'Sandal Jepit Kulit Wanita | Langkah', 'Sandal Jepit Kulit Wanita pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-selop-kulit-pria', 'Sandal Selop Kulit Pria', 'Sandal Selop Kulit Pria dari Converse. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Converse', c.id, 269000, NULL,
    'active', '/products/sandal-selop-kulit-pria.svg', 'Sandal Selop Kulit Pria | Langkah', 'Sandal Selop Kulit Pria pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-kulit-pria-coklat', 'Sandal Kulit Pria Coklat', 'Sandal Kulit Pria Coklat dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 349000, NULL,
    'active', '/products/sandal-kulit-pria-coklat.svg', 'Sandal Kulit Pria Coklat | Langkah', 'Sandal Kulit Pria Coklat pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-formal-wanita-heel', 'Sandal Formal Wanita Heel 5cm', 'Sandal Formal Wanita Heel 5cm dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 459000, NULL,
    'active', '/products/sandal-formal-wanita-heel.svg', 'Sandal Formal Wanita Heel 5cm | Langkah', 'Sandal Formal Wanita Heel 5cm pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-flat-formal-wanita', 'Sandal Flat Formal Wanita', 'Sandal Flat Formal Wanita dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 329000, NULL,
    'active', '/products/sandal-flat-formal-wanita.svg', 'Sandal Flat Formal Wanita | Langkah', 'Sandal Flat Formal Wanita pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-retro-high-og-chicago', 'Sneakers Retro High OG Chicago Merah Putih', 'Sneakers Retro High OG Chicago Merah Putih dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 1899000, 2299000,
    'active', '/products/sneakers-retro-high-og-chicago.svg', 'Sneakers Retro High OG Chicago Merah Putih | Langkah', 'Sneakers Retro High OG Chicago Merah Putih pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-low-og-sp-traviss-olive', 'Sneakers Low OG SP Travis Medium Olive', 'Sneakers Low OG SP Travis Medium Olive dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 2450000, NULL,
    'active', '/products/sneakers-low-og-sp-traviss-olive.svg', 'Sneakers Low OG SP Travis Medium Olive | Langkah', 'Sneakers Low OG SP Travis Medium Olive pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-9060-black-castlerock', 'Sneakers 9060 Black Castlerock Grey', 'Sneakers 9060 Black Castlerock Grey dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 1749000, 1999000,
    'active', '/products/sneakers-9060-black-castlerock.svg', 'Sneakers 9060 Black Castlerock Grey | Langkah', 'Sneakers 9060 Black Castlerock Grey pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-530-white-silver-navy', 'Sneakers 530 White Silver Navy', 'Sneakers 530 White Silver Navy dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 1249000, NULL,
    'active', '/products/sneakers-530-white-silver-navy.svg', 'Sneakers 530 White Silver Navy | Langkah', 'Sneakers 530 White Silver Navy pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-speedcat-og-silver-black', 'Sneakers Speedcat OG Metallic Silver Black', 'Sneakers Speedcat OG Metallic Silver Black dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 1399000, NULL,
    'active', '/products/sneakers-speedcat-og-silver-black.svg', 'Sneakers Speedcat OG Metallic Silver Black | Langkah', 'Sneakers Speedcat OG Metallic Silver Black pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-suede-classic-white-green', 'Sneakers Suede Classic White Green', 'Sneakers Suede Classic White Green dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 899000, 1099000,
    'active', '/products/sneakers-suede-classic-white-green.svg', 'Sneakers Suede Classic White Green | Langkah', 'Sneakers Suede Classic White Green pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-old-skool-hitam-putih', 'Sneakers Old Skool Hitam Putih', 'Sneakers Old Skool Hitam Putih dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 799000, NULL,
    'active', '/products/sneakers-old-skool-hitam-putih.svg', 'Sneakers Old Skool Hitam Putih | Langkah', 'Sneakers Old Skool Hitam Putih pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-knu-skool-suede-tan', 'Sneakers Knu Skool Suede Tan', 'Sneakers Knu Skool Suede Tan dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 949000, NULL,
    'active', '/products/sneakers-knu-skool-suede-tan.svg', 'Sneakers Knu Skool Suede Tan | Langkah', 'Sneakers Knu Skool Suede Tan pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-chuck-70-high-hitam', 'Sneakers Chuck 70 High Hitam', 'Sneakers Chuck 70 High Hitam dari Converse. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Converse', c.id, 849000, NULL,
    'active', '/products/sneakers-chuck-70-high-hitam.svg', 'Sneakers Chuck 70 High Hitam | Langkah', 'Sneakers Chuck 70 High Hitam pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-mexico-66-putih-biru', 'Sneakers Mexico 66 Putih Biru', 'Sneakers Mexico 66 Putih Biru dari Onitsuka Tiger. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Onitsuka Tiger', c.id, 1299000, 1499000,
    'active', '/products/sneakers-mexico-66-putih-biru.svg', 'Sneakers Mexico 66 Putih Biru | Langkah', 'Sneakers Mexico 66 Putih Biru pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-gel-kayano-14-white-silver', 'Sneakers Gel-Kayano 14 White Pure Silver Slate Grey', 'Sneakers Gel-Kayano 14 White Pure Silver Slate Grey dari ASICS. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'ASICS', c.id, 1649000, NULL,
    'active', '/products/sneakers-gel-kayano-14-white-silver.svg', 'Sneakers Gel-Kayano 14 White Pure Silver Slate Grey | Langkah', 'Sneakers Gel-Kayano 14 White Pure Silver Slate Grey pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sneakers-club-c85-putih-hijau', 'Sneakers Club C 85 Putih Hijau', 'Sneakers Club C 85 Putih Hijau dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 749000, NULL,
    'active', '/products/sneakers-club-c85-putih-hijau.svg', 'Sneakers Club C 85 Putih Hijau | Langkah', 'Sneakers Club C 85 Putih Hijau pilihan di kategori sepatu sneakers. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-gel-nimbus-26-putih', 'Sepatu Running Gel-Nimbus 26 Putih', 'Sepatu Running Gel-Nimbus 26 Putih dari ASICS. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'ASICS', c.id, 2099000, NULL,
    'active', '/products/running-gel-nimbus-26-putih.svg', 'Sepatu Running Gel-Nimbus 26 Putih | Langkah', 'Sepatu Running Gel-Nimbus 26 Putih pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-gel-cumulus-25-hitam', 'Sepatu Running Gel-Cumulus 25 Hitam', 'Sepatu Running Gel-Cumulus 25 Hitam dari ASICS. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'ASICS', c.id, 1599000, 1799000,
    'active', '/products/running-gel-cumulus-25-hitam.svg', 'Sepatu Running Gel-Cumulus 25 Hitam | Langkah', 'Sepatu Running Gel-Cumulus 25 Hitam pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-pegasus-41-biru', 'Sepatu Running Pegasus 41 Biru', 'Sepatu Running Pegasus 41 Biru dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 1749000, NULL,
    'active', '/products/running-pegasus-41-biru.svg', 'Sepatu Running Pegasus 41 Biru | Langkah', 'Sepatu Running Pegasus 41 Biru pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-vaporfly-3-volt', 'Sepatu Running Vaporfly 3 Volt', 'Sepatu Running Vaporfly 3 Volt dari Nike. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Nike', c.id, 3299000, NULL,
    'active', '/products/running-vaporfly-3-volt.svg', 'Sepatu Running Vaporfly 3 Volt | Langkah', 'Sepatu Running Vaporfly 3 Volt pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-clifton-9-abu', 'Sepatu Running Clifton 9 Abu', 'Sepatu Running Clifton 9 Abu dari HOKA. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'HOKA', c.id, 2299000, NULL,
    'active', '/products/running-clifton-9-abu.svg', 'Sepatu Running Clifton 9 Abu | Langkah', 'Sepatu Running Clifton 9 Abu pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-speedgoat-5-putih', 'Sepatu Running Speedgoat 5 Putih', 'Sepatu Running Speedgoat 5 Putih dari HOKA. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'HOKA', c.id, 2899000, 3199000,
    'active', '/products/running-speedgoat-5-putih.svg', 'Sepatu Running Speedgoat 5 Putih | Langkah', 'Sepatu Running Speedgoat 5 Putih pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-sense-ride-5-hitam', 'Sepatu Running Sense Ride 5 Hitam', 'Sepatu Running Sense Ride 5 Hitam dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 1899000, 2099000,
    'active', '/products/running-sense-ride-5-hitam.svg', 'Sepatu Running Sense Ride 5 Hitam | Langkah', 'Sepatu Running Sense Ride 5 Hitam pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'running-1080v13-biru', 'Sepatu Running 1080v13 Biru', 'Sepatu Running 1080v13 Biru dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 1949000, NULL,
    'active', '/products/running-1080v13-biru.svg', 'Sepatu Running 1080v13 Biru | Langkah', 'Sepatu Running 1080v13 Biru pilihan di kategori sepatu running. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-running'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-derby-kulit-hitam', 'Sepatu Formal Derby Kulit Hitam', 'Sepatu Formal Derby Kulit Hitam dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 1049000, NULL,
    'active', '/products/formal-derby-kulit-hitam.svg', 'Sepatu Formal Derby Kulit Hitam | Langkah', 'Sepatu Formal Derby Kulit Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-monk-strap-coklat', 'Sepatu Formal Monk Strap Coklat', 'Sepatu Formal Monk Strap Coklat dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 1149000, 1299000,
    'active', '/products/formal-monk-strap-coklat.svg', 'Sepatu Formal Monk Strap Coklat | Langkah', 'Sepatu Formal Monk Strap Coklat pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-loafer-penny-hitam', 'Sepatu Formal Loafer Penny Hitam', 'Sepatu Formal Loafer Penny Hitam dari New Balance. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'New Balance', c.id, 969000, NULL,
    'active', '/products/formal-loafer-penny-hitam.svg', 'Sepatu Formal Loafer Penny Hitam | Langkah', 'Sepatu Formal Loafer Penny Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-oxford-cap-toe-coklat', 'Sepatu Formal Oxford Cap Toe Coklat', 'Sepatu Formal Oxford Cap Toe Coklat dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 1249000, NULL,
    'active', '/products/formal-oxford-cap-toe-coklat.svg', 'Sepatu Formal Oxford Cap Toe Coklat | Langkah', 'Sepatu Formal Oxford Cap Toe Coklat pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-chelsea-kulit-hitam', 'Sepatu Formal Chelsea Kulit Hitam', 'Sepatu Formal Chelsea Kulit Hitam dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 1899000, 2199000,
    'active', '/products/formal-chelsea-kulit-hitam.svg', 'Sepatu Formal Chelsea Kulit Hitam | Langkah', 'Sepatu Formal Chelsea Kulit Hitam pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'formal-slip-on-kulit-navy', 'Sepatu Formal Slip-On Kulit Navy', 'Sepatu Formal Slip-On Kulit Navy dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 899000, NULL,
    'active', '/products/formal-slip-on-kulit-navy.svg', 'Sepatu Formal Slip-On Kulit Navy | Langkah', 'Sepatu Formal Slip-On Kulit Navy pilihan di kategori sepatu formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-1460-kulit-hitam', 'Boots 1460 Kulit Hitam 8 Eye', 'Boots 1460 Kulit Hitam 8 Eye dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 2499000, NULL,
    'active', '/products/boots-1460-kulit-hitam.svg', 'Boots 1460 Kulit Hitam 8 Eye | Langkah', 'Boots 1460 Kulit Hitam 8 Eye pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-1460-pascal-coklat', 'Boots 1460 Pascal Coklat', 'Boots 1460 Pascal Coklat dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 2299000, 2599000,
    'active', '/products/boots-1460-pascal-coklat.svg', 'Boots 1460 Pascal Coklat | Langkah', 'Boots 1460 Pascal Coklat pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-chelsea-suede-tan', 'Boots Chelsea Suede Tan', 'Boots Chelsea Suede Tan dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 2199000, NULL,
    'active', '/products/boots-chelsea-suede-tan.svg', 'Boots Chelsea Suede Tan | Langkah', 'Boots Chelsea Suede Tan pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-hiking-gtx-coklat', 'Boots Hiking GTX Coklat', 'Boots Hiking GTX Coklat dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 2749000, NULL,
    'active', '/products/boots-hiking-gtx-coklat.svg', 'Boots Hiking GTX Coklat | Langkah', 'Boots Hiking GTX Coklat pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-hiking-mid-abu', 'Boots Hiking Mid Abu', 'Boots Hiking Mid Abu dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 1999000, 2299000,
    'active', '/products/boots-hiking-mid-abu.svg', 'Boots Hiking Mid Abu | Langkah', 'Boots Hiking Mid Abu pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-engineer-kulit-hitam', 'Boots Engineer Kulit Hitam', 'Boots Engineer Kulit Hitam dari Converse. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Converse', c.id, 1799000, NULL,
    'active', '/products/boots-engineer-kulit-hitam.svg', 'Boots Engineer Kulit Hitam | Langkah', 'Boots Engineer Kulit Hitam pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'boots-chukka-suede-coklat', 'Boots Chukka Suede Coklat', 'Boots Chukka Suede Coklat dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 1449000, NULL,
    'active', '/products/boots-chukka-suede-coklat.svg', 'Boots Chukka Suede Coklat | Langkah', 'Boots Chukka Suede Coklat pilihan di kategori sepatu boots. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sepatu-boots'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-slide-eva-hitam', 'Sandal Slide EVA Hitam', 'Sandal Slide EVA Hitam dari Crocs. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Crocs', c.id, 349000, NULL,
    'active', '/products/sandal-slide-eva-hitam.svg', 'Sandal Slide EVA Hitam | Langkah', 'Sandal Slide EVA Hitam pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-clog-classic-navy', 'Sandal Clog Classic Navy', 'Sandal Clog Classic Navy dari Crocs. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Crocs', c.id, 749000, NULL,
    'active', '/products/sandal-clog-classic-navy.svg', 'Sandal Clog Classic Navy | Langkah', 'Sandal Clog Classic Navy pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-arizona-suede-tan', 'Sandal Arizona Suede Tan', 'Sandal Arizona Suede Tan dari Birkenstock. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Birkenstock', c.id, 1299000, NULL,
    'active', '/products/sandal-arizona-suede-tan.svg', 'Sandal Arizona Suede Tan | Langkah', 'Sandal Arizona Suede Tan pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-gizeh-kulit-coklat', 'Sandal Gizeh Kulit Coklat', 'Sandal Gizeh Kulit Coklat dari Birkenstock. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Birkenstock', c.id, 1099000, 1299000,
    'active', '/products/sandal-gizeh-kulit-coklat.svg', 'Sandal Gizeh Kulit Coklat | Langkah', 'Sandal Gizeh Kulit Coklat pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-jepit-eva-hitam', 'Sandal Jepit EVA Hitam', 'Sandal Jepit EVA Hitam dari Crocs. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Crocs', c.id, 229000, NULL,
    'active', '/products/sandal-jepit-eva-hitam.svg', 'Sandal Jepit EVA Hitam | Langkah', 'Sandal Jepit EVA Hitam pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-selop-tenun-navy', 'Sandal Selop Tenun Navy', 'Sandal Selop Tenun Navy dari Vans. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Vans', c.id, 319000, NULL,
    'active', '/products/sandal-selop-tenun-navy.svg', 'Sandal Selop Tenun Navy | Langkah', 'Sandal Selop Tenun Navy pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-slide-sport-biru', 'Sandal Slide Sport Biru', 'Sandal Slide Sport Biru dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 399000, NULL,
    'active', '/products/sandal-slide-sport-biru.svg', 'Sandal Slide Sport Biru | Langkah', 'Sandal Slide Sport Biru pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-kulit-wanita-nude', 'Sandal Kulit Wanita Nude', 'Sandal Kulit Wanita Nude dari Birkenstock. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Birkenstock', c.id, 899000, NULL,
    'active', '/products/sandal-kulit-wanita-nude.svg', 'Sandal Kulit Wanita Nude | Langkah', 'Sandal Kulit Wanita Nude pilihan di kategori sandal kasual. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-kasual'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-heel-strap-hitam-7cm', 'Sandal Heel Strap Hitam 7cm', 'Sandal Heel Strap Hitam 7cm dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 599000, NULL,
    'active', '/products/sandal-heel-strap-hitam-7cm.svg', 'Sandal Heel Strap Hitam 7cm | Langkah', 'Sandal Heel Strap Hitam 7cm pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-heel-block-nude-5cm', 'Sandal Heel Block Nude 5cm', 'Sandal Heel Block Nude 5cm dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 549000, 649000,
    'active', '/products/sandal-heel-block-nude-5cm.svg', 'Sandal Heel Block Nude 5cm | Langkah', 'Sandal Heel Block Nude 5cm pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-flat-strap-kulit-hitam', 'Sandal Flat Strap Kulit Hitam', 'Sandal Flat Strap Kulit Hitam dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 429000, NULL,
    'active', '/products/sandal-flat-strap-kulit-hitam.svg', 'Sandal Flat Strap Kulit Hitam | Langkah', 'Sandal Flat Strap Kulit Hitam pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-flat-bandol-nude', 'Sandal Flat Bandol Nude', 'Sandal Flat Bandol Nude dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 389000, NULL,
    'active', '/products/sandal-flat-bandol-nude.svg', 'Sandal Flat Bandol Nude | Langkah', 'Sandal Flat Bandol Nude pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-wedge-kulit-coklat', 'Sandal Wedge Kulit Coklat', 'Sandal Wedge Kulit Coklat dari Skechers. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Skechers', c.id, 679000, NULL,
    'active', '/products/sandal-wedge-kulit-coklat.svg', 'Sandal Wedge Kulit Coklat | Langkah', 'Sandal Wedge Kulit Coklat pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-mule-heel-hitam', 'Sandal Mule Heel Hitam', 'Sandal Mule Heel Hitam dari Reebok. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Reebok', c.id, 519000, NULL,
    'active', '/products/sandal-mule-heel-hitam.svg', 'Sandal Mule Heel Hitam | Langkah', 'Sandal Mule Heel Hitam pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-formal-pria-selop-hitam', 'Sandal Formal Pria Selop Hitam', 'Sandal Formal Pria Selop Hitam dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 899000, NULL,
    'active', '/products/sandal-formal-pria-selop-hitam.svg', 'Sandal Formal Pria Selop Hitam | Langkah', 'Sandal Formal Pria Selop Hitam pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-formal-pria-monk-coklat', 'Sandal Formal Pria Monk Coklat', 'Sandal Formal Pria Monk Coklat dari Dr. Martens. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Dr. Martens', c.id, 1049000, 1149000,
    'active', '/products/sandal-formal-pria-monk-coklat.svg', 'Sandal Formal Pria Monk Coklat | Langkah', 'Sandal Formal Pria Monk Coklat pilihan di kategori sandal formal. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-gunung-ct-quantum-hitam', 'Sandal Gunung CT Quantum Hitam', 'Sandal Gunung CT Quantum Hitam dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 1399000, NULL,
    'active', '/products/sandal-gunung-ct-quantum-hitam.svg', 'Sandal Gunung CT Quantum Hitam | Langkah', 'Sandal Gunung CT Quantum Hitam pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-gunung-webbing-abu', 'Sandal Gunung Webbing Abu', 'Sandal Gunung Webbing Abu dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 899000, NULL,
    'active', '/products/sandal-gunung-webbing-abu.svg', 'Sandal Gunung Webbing Abu | Langkah', 'Sandal Gunung Webbing Abu pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-trekking-kulit-coklat', 'Sandal Trekking Kulit Coklat', 'Sandal Trekking Kulit Coklat dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 749000, 849000,
    'active', '/products/sandal-trekking-kulit-coklat.svg', 'Sandal Trekking Kulit Coklat | Langkah', 'Sandal Trekking Kulit Coklat pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-trail-strap-hitam', 'Sandal Trail Strap Hitam', 'Sandal Trail Strap Hitam dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 559000, NULL,
    'active', '/products/sandal-trail-strap-hitam.svg', 'Sandal Trail Strap Hitam | Langkah', 'Sandal Trail Strap Hitam pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-gunung-wanita-hijau', 'Sandal Gunung Wanita Hijau', 'Sandal Gunung Wanita Hijau dari Salomon. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Salomon', c.id, 799000, NULL,
    'active', '/products/sandal-gunung-wanita-hijau.svg', 'Sandal Gunung Wanita Hijau | Langkah', 'Sandal Gunung Wanita Hijau pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-hiking-waterproof-coklat', 'Sandal Hiking Waterproof Coklat', 'Sandal Hiking Waterproof Coklat dari Puma. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Puma', c.id, 649000, NULL,
    'active', '/products/sandal-hiking-waterproof-coklat.svg', 'Sandal Hiking Waterproof Coklat | Langkah', 'Sandal Hiking Waterproof Coklat pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'sandal-camp-slide-hitam', 'Sandal Camp Slide Hitam', 'Sandal Camp Slide Hitam dari HOKA. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'HOKA', c.id, 699000, NULL,
    'active', '/products/sandal-camp-slide-hitam.svg', 'Sandal Camp Slide Hitam | Langkah', 'Sandal Camp Slide Hitam pilihan di kategori sandal outdoor. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal-outdoor'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-kit-pembersih-sneakers', 'Kit Pembersih Sneakers 5-in-1', 'Kit Pembersih Sneakers 5-in-1 dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 149000, NULL,
    'active', '/products/perawatan-kit-pembersih-sneakers.svg', 'Kit Pembersih Sneakers 5-in-1 | Langkah', 'Kit Pembersih Sneakers 5-in-1 pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-sikat-sepatu', 'Sikat Sepatu Bulu Lembut', 'Sikat Sepatu Bulu Lembut dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 149000, NULL,
    'active', '/products/perawatan-sikat-sepatu.svg', 'Sikat Sepatu Bulu Lembut | Langkah', 'Sikat Sepatu Bulu Lembut pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-wax-kulit-100ml', 'Wax Perawatan Kulit 100ml', 'Wax Perawatan Kulit 100ml dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 179000, NULL,
    'active', '/products/perawatan-wax-kulit-100ml.svg', 'Wax Perawatan Kulit 100ml | Langkah', 'Wax Perawatan Kulit 100ml pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-spray-anti-air-300ml', 'Spray Anti Air 300ml', 'Spray Anti Air 300ml dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 199000, NULL,
    'active', '/products/perawatan-spray-anti-air-300ml.svg', 'Spray Anti Air 300ml | Langkah', 'Spray Anti Air 300ml pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-cleaner-suede-250ml', 'Cleaner Suede 250ml', 'Cleaner Suede 250ml dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 189000, NULL,
    'active', '/products/perawatan-cleaner-suede-250ml.svg', 'Cleaner Suede 250ml | Langkah', 'Cleaner Suede 250ml pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-deodorizer-spray', 'Deodorizer Spray 150ml', 'Deodorizer Spray 150ml dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 159000, NULL,
    'active', '/products/perawatan-deodorizer-spray.svg', 'Deodorizer Spray 150ml | Langkah', 'Deodorizer Spray 150ml pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-insole-ortho', 'Insole Ortho Support', 'Insole Ortho Support dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 249000, NULL,
    'active', '/products/perawatan-insole-ortho.svg', 'Insole Ortho Support | Langkah', 'Insole Ortho Support pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, compare_at_price,
     status, hero_image, seo_title, seo_description)
SELECT
    'perawatan-dustbag-sepatu', 'Dustbag Sepatu Bahan Flanel', 'Dustbag Sepatu Bahan Flanel dari Langkah. Ilustrasi katalog Langkah; warna dan kombinasi dibuat sendiri, bukan SKU resmi merek mana pun.', 'Langkah', c.id, 169000, NULL,
    'active', '/products/perawatan-dustbag-sepatu.svg', 'Dustbag Sepatu Bahan Flanel | Langkah', 'Dustbag Sepatu Bahan Flanel pilihan di kategori perawatan. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'perawatan'
ON CONFLICT (slug) DO UPDATE SET
    name = EXCLUDED.name, brand = EXCLUDED.brand, category_id = EXCLUDED.category_id,
    base_price = EXCLUDED.base_price, compare_at_price = EXCLUDED.compare_at_price,
    hero_image = EXCLUDED.hero_image, status = 'active';

-- 3. Varian (stok deterministik; SKU unik -> re-run tidak menimpa stok terjual).
INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-ADI-E3-40-PTH', '40', 'EU', 'Putih', 429000, 3, 355),
    ('LKH-SNK-ADI-E3-41-PTH', '41', 'EU', 'Putih', 429000, 16, 339),
    ('LKH-SNK-ADI-E3-42-PTH', '42', 'EU', 'Putih', 429000, 15, 398)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-sneakers-kanvas-putih'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-ADI-5D-40-PTH', '40', 'EU', 'Putih', 749000, 18, 312),
    ('LKH-SNK-ADI-5D-41-PTH', '41', 'EU', 'Putih', 749000, 17, 325),
    ('LKH-SNK-ADI-5D-42-PTH', '42', 'EU', 'Putih', 749000, 18, 307),
    ('LKH-SNK-ADI-5D-43-PTH', '43', 'EU', 'Putih', 749000, 4, 398),
    ('LKH-SNK-ADI-5D-41-TAN', '41', 'EU', 'Tan', 749000, 10, 322)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-sneakers-kulit-putih'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-NIK-A5-40-TAN', '40', 'EU', 'Tan', 599000, 5, 318),
    ('LKH-RUN-NIK-A5-41-TAN', '41', 'EU', 'Tan', 599000, 9, 342),
    ('LKH-RUN-NIK-A5-42-TAN', '42', 'EU', 'Tan', 599000, 4, 339),
    ('LKH-RUN-NIK-A5-41-BRU', '41', 'EU', 'Biru', 599000, 11, 383)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-running-ringan'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-NIK-D2-40-HIJ', '40', 'EU', 'Hijau', 649000, 16, 370),
    ('LKH-RUN-NIK-D2-41-HIJ', '41', 'EU', 'Hijau', 649000, 2, 394),
    ('LKH-RUN-NIK-D2-42-HIJ', '42', 'EU', 'Hijau', 649000, 14, 384),
    ('LKH-RUN-NIK-D2-41-NUD', '41', 'EU', 'Nude', 649000, 10, 392)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-running-trail-hijau'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-SKE-A2-39-HTM', '39', 'EU', 'Hitam', 899000, 16, 325),
    ('LKH-FRM-SKE-A2-40-HTM', '40', 'EU', 'Hitam', 899000, 9, 408),
    ('LKH-FRM-SKE-A2-41-HTM', '41', 'EU', 'Hitam', 899000, 7, 408)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-pantofel-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-REE-09-39-HTM', '39', 'EU', 'Hitam', 849000, 5, 385),
    ('LKH-FRM-REE-09-40-HTM', '40', 'EU', 'Hitam', 849000, 20, 413),
    ('LKH-FRM-REE-09-41-HTM', '41', 'EU', 'Hitam', 849000, 10, 393)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-oxford-kerja-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-NBL-9F-39-CKT', '39', 'EU', 'Coklat', 689000, 10, 303),
    ('LKH-FRM-NBL-9F-40-CKT', '40', 'EU', 'Coklat', 689000, 19, 365),
    ('LKH-FRM-NBL-9F-41-CKT', '41', 'EU', 'Coklat', 689000, 14, 363),
    ('LKH-FRM-NBL-9F-42-CKT', '42', 'EU', 'Coklat', 689000, 7, 372)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-loafer-suede-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-NBL-6A-40-HTM', '40', 'EU', 'Hitam', 259000, 7, 412),
    ('LKH-FRM-NBL-6A-41-HTM', '41', 'EU', 'Hitam', 259000, 5, 392),
    ('LKH-FRM-NBL-6A-42-HTM', '42', 'EU', 'Hitam', 259000, 3, 397),
    ('LKH-FRM-NBL-6A-41-PTH', '41', 'EU', 'Putih', 259000, 4, 364)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-sekolah-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-CON-0E-39-CKT', '39', 'EU', 'Coklat', 1199000, 17, 381),
    ('LKH-BOT-CON-0E-40-CKT', '40', 'EU', 'Coklat', 1199000, 16, 352),
    ('LKH-BOT-CON-0E-41-CKT', '41', 'EU', 'Coklat', 1199000, 8, 329)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sepatu-boot-kulit-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-PUM-4F-38-MER', '38', 'EU', 'Merah', 299000, 5, 227),
    ('LKH-SOD-PUM-4F-39-MER', '39', 'EU', 'Merah', 299000, 2, 263),
    ('LKH-SOD-PUM-4F-40-MER', '40', 'EU', 'Merah', 299000, 18, 238),
    ('LKH-SOD-PUM-4F-39-NUD', '39', 'EU', 'Nude', 299000, 4, 339)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-gunung-outdoor'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-PUM-C6-38-CKT', '38', 'EU', 'Coklat', 149000, 7, 300),
    ('LKH-SKL-PUM-C6-39-CKT', '39', 'EU', 'Coklat', 149000, 19, 267),
    ('LKH-SKL-PUM-C6-40-CKT', '40', 'EU', 'Coklat', 149000, 2, 246),
    ('LKH-SKL-PUM-C6-39-PTH', '39', 'EU', 'Putih', 149000, 7, 234)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-slide-kasual'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-VAN-9B-38-PTH', '38', 'EU', 'Putih', 189000, 8, 335),
    ('LKH-SKL-VAN-9B-39-PTH', '39', 'EU', 'Putih', 189000, 2, 256),
    ('LKH-SKL-VAN-9B-40-PTH', '40', 'EU', 'Putih', 189000, 4, 335)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-jepit-kulit-wanita'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-CON-49-38-ABU', '38', 'EU', 'Abu', 269000, 7, 238),
    ('LKH-SKL-CON-49-39-ABU', '39', 'EU', 'Abu', 269000, 12, 278),
    ('LKH-SKL-CON-49-40-ABU', '40', 'EU', 'Abu', 269000, 11, 225),
    ('LKH-SKL-CON-49-41-ABU', '41', 'EU', 'Abu', 269000, 5, 264),
    ('LKH-SKL-CON-49-39-NVY', '39', 'EU', 'Navy', 269000, 12, 230)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-selop-kulit-pria'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-VAN-1D-38-CKT', '38', 'EU', 'Coklat', 349000, 12, 321),
    ('LKH-SKL-VAN-1D-39-CKT', '39', 'EU', 'Coklat', 349000, 10, 301),
    ('LKH-SKL-VAN-1D-40-CKT', '40', 'EU', 'Coklat', 349000, 16, 320),
    ('LKH-SKL-VAN-1D-41-CKT', '41', 'EU', 'Coklat', 349000, 10, 253),
    ('LKH-SKL-VAN-1D-39-NVY', '39', 'EU', 'Navy', 349000, 12, 252)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-kulit-pria-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-REE-48-37-HIJ', '37', 'EU', 'Hijau', 459000, 9, 277),
    ('LKH-SFL-REE-48-38-HIJ', '38', 'EU', 'Hijau', 459000, 6, 280),
    ('LKH-SFL-REE-48-39-HIJ', '39', 'EU', 'Hijau', 459000, 18, 265),
    ('LKH-SFL-REE-48-38-CKT', '38', 'EU', 'Coklat', 459000, 10, 251)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-formal-wanita-heel'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-SKE-AF-36-TAN', '36', 'EU', 'Tan', 329000, 6, 226),
    ('LKH-SFL-SKE-AF-37-TAN', '37', 'EU', 'Tan', 329000, 10, 288),
    ('LKH-SFL-SKE-AF-38-TAN', '38', 'EU', 'Tan', 329000, 19, 263),
    ('LKH-SFL-SKE-AF-39-TAN', '39', 'EU', 'Tan', 329000, 9, 323),
    ('LKH-SFL-SKE-AF-37-PTH', '37', 'EU', 'Putih', 329000, 6, 272)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-flat-formal-wanita'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-NIK-FF-40-PTH', '40', 'EU', 'Putih', 1899000, 14, 374),
    ('LKH-SNK-NIK-FF-41-PTH', '41', 'EU', 'Putih', 1899000, 7, 325),
    ('LKH-SNK-NIK-FF-42-PTH', '42', 'EU', 'Putih', 1899000, 20, 306),
    ('LKH-SNK-NIK-FF-43-PTH', '43', 'EU', 'Putih', 1899000, 3, 414),
    ('LKH-SNK-NIK-FF-41-HIJ', '41', 'EU', 'Hijau', 1899000, 2, 319)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-retro-high-og-chicago'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-NIK-75-40-HIJ', '40', 'EU', 'Hijau', 2450000, 11, 310),
    ('LKH-SNK-NIK-75-41-HIJ', '41', 'EU', 'Hijau', 2450000, 11, 400),
    ('LKH-SNK-NIK-75-42-HIJ', '42', 'EU', 'Hijau', 2450000, 6, 336),
    ('LKH-SNK-NIK-75-43-HIJ', '43', 'EU', 'Hijau', 2450000, 3, 398),
    ('LKH-SNK-NIK-75-41-NVY', '41', 'EU', 'Navy', 2450000, 6, 346)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-low-og-sp-traviss-olive'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-NBL-6F-40-HTM', '40', 'EU', 'Hitam', 1749000, 5, 388),
    ('LKH-SNK-NBL-6F-41-HTM', '41', 'EU', 'Hitam', 1749000, 16, 382),
    ('LKH-SNK-NBL-6F-42-HTM', '42', 'EU', 'Hitam', 1749000, 6, 332),
    ('LKH-SNK-NBL-6F-43-HTM', '43', 'EU', 'Hitam', 1749000, 4, 326),
    ('LKH-SNK-NBL-6F-41-NUD', '41', 'EU', 'Nude', 1749000, 2, 304)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-9060-black-castlerock'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-NBL-E4-40-PTH', '40', 'EU', 'Putih', 1249000, 10, 407),
    ('LKH-SNK-NBL-E4-41-PTH', '41', 'EU', 'Putih', 1249000, 12, 376),
    ('LKH-SNK-NBL-E4-42-PTH', '42', 'EU', 'Putih', 1249000, 17, 334),
    ('LKH-SNK-NBL-E4-41-ABU', '41', 'EU', 'Abu', 1249000, 9, 399)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-530-white-silver-navy'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-PUM-16-39-HTM', '39', 'EU', 'Hitam', 1399000, 9, 316),
    ('LKH-SNK-PUM-16-40-HTM', '40', 'EU', 'Hitam', 1399000, 10, 411),
    ('LKH-SNK-PUM-16-41-HTM', '41', 'EU', 'Hitam', 1399000, 18, 374),
    ('LKH-SNK-PUM-16-42-HTM', '42', 'EU', 'Hitam', 1399000, 2, 307)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-speedcat-og-silver-black'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-PUM-2D-40-PTH', '40', 'EU', 'Putih', 899000, 10, 377),
    ('LKH-SNK-PUM-2D-41-PTH', '41', 'EU', 'Putih', 899000, 11, 385),
    ('LKH-SNK-PUM-2D-42-PTH', '42', 'EU', 'Putih', 899000, 12, 381),
    ('LKH-SNK-PUM-2D-43-PTH', '43', 'EU', 'Putih', 899000, 14, 388),
    ('LKH-SNK-PUM-2D-41-NVY', '41', 'EU', 'Navy', 899000, 13, 373)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-suede-classic-white-green'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-VAN-DC-39-HTM', '39', 'EU', 'Hitam', 799000, 13, 337),
    ('LKH-SNK-VAN-DC-40-HTM', '40', 'EU', 'Hitam', 799000, 15, 317),
    ('LKH-SNK-VAN-DC-41-HTM', '41', 'EU', 'Hitam', 799000, 15, 388),
    ('LKH-SNK-VAN-DC-42-HTM', '42', 'EU', 'Hitam', 799000, 7, 318),
    ('LKH-SNK-VAN-DC-40-NVY', '40', 'EU', 'Navy', 799000, 10, 377)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-old-skool-hitam-putih'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-VAN-CE-40-TAN', '40', 'EU', 'Tan', 949000, 16, 411),
    ('LKH-SNK-VAN-CE-41-TAN', '41', 'EU', 'Tan', 949000, 7, 347),
    ('LKH-SNK-VAN-CE-42-TAN', '42', 'EU', 'Tan', 949000, 6, 306),
    ('LKH-SNK-VAN-CE-41-MER', '41', 'EU', 'Merah', 949000, 11, 377)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-knu-skool-suede-tan'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-CON-4B-39-HTM', '39', 'EU', 'Hitam', 849000, 13, 339),
    ('LKH-SNK-CON-4B-40-HTM', '40', 'EU', 'Hitam', 849000, 11, 398),
    ('LKH-SNK-CON-4B-41-HTM', '41', 'EU', 'Hitam', 849000, 3, 380),
    ('LKH-SNK-CON-4B-40-CKT', '40', 'EU', 'Coklat', 849000, 8, 316)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-chuck-70-high-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-ONT-D5-40-PTH', '40', 'EU', 'Putih', 1299000, 9, 382),
    ('LKH-SNK-ONT-D5-41-PTH', '41', 'EU', 'Putih', 1299000, 19, 388),
    ('LKH-SNK-ONT-D5-42-PTH', '42', 'EU', 'Putih', 1299000, 5, 412),
    ('LKH-SNK-ONT-D5-43-PTH', '43', 'EU', 'Putih', 1299000, 6, 381),
    ('LKH-SNK-ONT-D5-41-MER', '41', 'EU', 'Merah', 1299000, 12, 360)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-mexico-66-putih-biru'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-ASC-C9-39-PTH', '39', 'EU', 'Putih', 1649000, 5, 351),
    ('LKH-SNK-ASC-C9-40-PTH', '40', 'EU', 'Putih', 1649000, 16, 405),
    ('LKH-SNK-ASC-C9-41-PTH', '41', 'EU', 'Putih', 1649000, 13, 306),
    ('LKH-SNK-ASC-C9-40-TAN', '40', 'EU', 'Tan', 1649000, 2, 389)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-gel-kayano-14-white-silver'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SNK-REE-15-39-PTH', '39', 'EU', 'Putih', 749000, 12, 345),
    ('LKH-SNK-REE-15-40-PTH', '40', 'EU', 'Putih', 749000, 6, 332),
    ('LKH-SNK-REE-15-41-PTH', '41', 'EU', 'Putih', 749000, 7, 314),
    ('LKH-SNK-REE-15-40-HTM', '40', 'EU', 'Hitam', 749000, 12, 378)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sneakers-club-c85-putih-hijau'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-ASC-C5-39-PTH', '39', 'EU', 'Putih', 2099000, 3, 318),
    ('LKH-RUN-ASC-C5-40-PTH', '40', 'EU', 'Putih', 2099000, 14, 317),
    ('LKH-RUN-ASC-C5-41-PTH', '41', 'EU', 'Putih', 2099000, 15, 326),
    ('LKH-RUN-ASC-C5-40-BRU', '40', 'EU', 'Biru', 2099000, 14, 401)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-gel-nimbus-26-putih'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-ASC-12-40-HTM', '40', 'EU', 'Hitam', 1599000, 7, 342),
    ('LKH-RUN-ASC-12-41-HTM', '41', 'EU', 'Hitam', 1599000, 17, 311),
    ('LKH-RUN-ASC-12-42-HTM', '42', 'EU', 'Hitam', 1599000, 19, 300),
    ('LKH-RUN-ASC-12-43-HTM', '43', 'EU', 'Hitam', 1599000, 8, 317)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-gel-cumulus-25-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-NIK-EA-40-BRU', '40', 'EU', 'Biru', 1749000, 16, 384),
    ('LKH-RUN-NIK-EA-41-BRU', '41', 'EU', 'Biru', 1749000, 15, 302),
    ('LKH-RUN-NIK-EA-42-BRU', '42', 'EU', 'Biru', 1749000, 9, 318),
    ('LKH-RUN-NIK-EA-41-PTH', '41', 'EU', 'Putih', 1749000, 11, 327)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-pegasus-41-biru'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-NIK-5D-40-HIJ', '40', 'EU', 'Hijau', 3299000, 7, 304),
    ('LKH-RUN-NIK-5D-41-HIJ', '41', 'EU', 'Hijau', 3299000, 17, 357),
    ('LKH-RUN-NIK-5D-42-HIJ', '42', 'EU', 'Hijau', 3299000, 19, 323),
    ('LKH-RUN-NIK-5D-43-HIJ', '43', 'EU', 'Hijau', 3299000, 19, 331)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-vaporfly-3-volt'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-HOK-B8-39-ABU', '39', 'EU', 'Abu', 2299000, 12, 359),
    ('LKH-RUN-HOK-B8-40-ABU', '40', 'EU', 'Abu', 2299000, 7, 325),
    ('LKH-RUN-HOK-B8-41-ABU', '41', 'EU', 'Abu', 2299000, 5, 358),
    ('LKH-RUN-HOK-B8-42-ABU', '42', 'EU', 'Abu', 2299000, 11, 360),
    ('LKH-RUN-HOK-B8-40-PTH', '40', 'EU', 'Putih', 2299000, 3, 403)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-clifton-9-abu'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-HOK-79-39-PTH', '39', 'EU', 'Putih', 2899000, 18, 365),
    ('LKH-RUN-HOK-79-40-PTH', '40', 'EU', 'Putih', 2899000, 5, 324),
    ('LKH-RUN-HOK-79-41-PTH', '41', 'EU', 'Putih', 2899000, 14, 378)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-speedgoat-5-putih'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-SAL-F5-40-HTM', '40', 'EU', 'Hitam', 1899000, 5, 398),
    ('LKH-RUN-SAL-F5-41-HTM', '41', 'EU', 'Hitam', 1899000, 17, 408),
    ('LKH-RUN-SAL-F5-42-HTM', '42', 'EU', 'Hitam', 1899000, 17, 308),
    ('LKH-RUN-SAL-F5-41-PTH', '41', 'EU', 'Putih', 1899000, 14, 372)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-sense-ride-5-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-RUN-NBL-47-40-BRU', '40', 'EU', 'Biru', 1949000, 12, 370),
    ('LKH-RUN-NBL-47-41-BRU', '41', 'EU', 'Biru', 1949000, 13, 386),
    ('LKH-RUN-NBL-47-42-BRU', '42', 'EU', 'Biru', 1949000, 2, 419),
    ('LKH-RUN-NBL-47-43-BRU', '43', 'EU', 'Biru', 1949000, 18, 308)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'running-1080v13-biru'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-SKE-B0-39-HTM', '39', 'EU', 'Hitam', 1049000, 20, 410),
    ('LKH-FRM-SKE-B0-40-HTM', '40', 'EU', 'Hitam', 1049000, 5, 304),
    ('LKH-FRM-SKE-B0-41-HTM', '41', 'EU', 'Hitam', 1049000, 14, 302),
    ('LKH-FRM-SKE-B0-42-HTM', '42', 'EU', 'Hitam', 1049000, 16, 302),
    ('LKH-FRM-SKE-B0-40-HIJ', '40', 'EU', 'Hijau', 1049000, 11, 315)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-derby-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-REE-BF-39-CKT', '39', 'EU', 'Coklat', 1149000, 9, 318),
    ('LKH-FRM-REE-BF-40-CKT', '40', 'EU', 'Coklat', 1149000, 5, 342),
    ('LKH-FRM-REE-BF-41-CKT', '41', 'EU', 'Coklat', 1149000, 9, 364),
    ('LKH-FRM-REE-BF-40-MER', '40', 'EU', 'Merah', 1149000, 8, 370)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-monk-strap-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-NBL-4C-40-HTM', '40', 'EU', 'Hitam', 969000, 2, 346),
    ('LKH-FRM-NBL-4C-41-HTM', '41', 'EU', 'Hitam', 969000, 12, 331),
    ('LKH-FRM-NBL-4C-42-HTM', '42', 'EU', 'Hitam', 969000, 11, 388),
    ('LKH-FRM-NBL-4C-43-HTM', '43', 'EU', 'Hitam', 969000, 16, 381),
    ('LKH-FRM-NBL-4C-41-TAN', '41', 'EU', 'Tan', 969000, 6, 399)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-loafer-penny-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-SKE-20-39-CKT', '39', 'EU', 'Coklat', 1249000, 20, 349),
    ('LKH-FRM-SKE-20-40-CKT', '40', 'EU', 'Coklat', 1249000, 6, 358),
    ('LKH-FRM-SKE-20-41-CKT', '41', 'EU', 'Coklat', 1249000, 15, 337),
    ('LKH-FRM-SKE-20-40-NVY', '40', 'EU', 'Navy', 1249000, 2, 350)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-oxford-cap-toe-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-DMT-7B-39-HTM', '39', 'EU', 'Hitam', 1899000, 17, 399),
    ('LKH-FRM-DMT-7B-40-HTM', '40', 'EU', 'Hitam', 1899000, 18, 325),
    ('LKH-FRM-DMT-7B-41-HTM', '41', 'EU', 'Hitam', 1899000, 4, 382),
    ('LKH-FRM-DMT-7B-42-HTM', '42', 'EU', 'Hitam', 1899000, 3, 312)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-chelsea-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-FRM-REE-1F-40-NVY', '40', 'EU', 'Navy', 899000, 11, 385),
    ('LKH-FRM-REE-1F-41-NVY', '41', 'EU', 'Navy', 899000, 15, 409),
    ('LKH-FRM-REE-1F-42-NVY', '42', 'EU', 'Navy', 899000, 10, 357),
    ('LKH-FRM-REE-1F-43-NVY', '43', 'EU', 'Navy', 899000, 10, 353),
    ('LKH-FRM-REE-1F-41-HTM', '41', 'EU', 'Hitam', 899000, 8, 407)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'formal-slip-on-kulit-navy'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-DMT-C8-40-HTM', '40', 'EU', 'Hitam', 2499000, 19, 301),
    ('LKH-BOT-DMT-C8-41-HTM', '41', 'EU', 'Hitam', 2499000, 10, 333),
    ('LKH-BOT-DMT-C8-42-HTM', '42', 'EU', 'Hitam', 2499000, 2, 301),
    ('LKH-BOT-DMT-C8-43-HTM', '43', 'EU', 'Hitam', 2499000, 10, 388),
    ('LKH-BOT-DMT-C8-41-ABU', '41', 'EU', 'Abu', 2499000, 5, 403)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-1460-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-DMT-2C-39-CKT', '39', 'EU', 'Coklat', 2299000, 9, 412),
    ('LKH-BOT-DMT-2C-40-CKT', '40', 'EU', 'Coklat', 2299000, 19, 313),
    ('LKH-BOT-DMT-2C-41-CKT', '41', 'EU', 'Coklat', 2299000, 15, 412),
    ('LKH-BOT-DMT-2C-42-CKT', '42', 'EU', 'Coklat', 2299000, 9, 368)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-1460-pascal-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-DMT-BF-40-TAN', '40', 'EU', 'Tan', 2199000, 15, 311),
    ('LKH-BOT-DMT-BF-41-TAN', '41', 'EU', 'Tan', 2199000, 8, 356),
    ('LKH-BOT-DMT-BF-42-TAN', '42', 'EU', 'Tan', 2199000, 16, 345)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-chelsea-suede-tan'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-SAL-BC-40-CKT', '40', 'EU', 'Coklat', 2749000, 15, 395),
    ('LKH-BOT-SAL-BC-41-CKT', '41', 'EU', 'Coklat', 2749000, 19, 394),
    ('LKH-BOT-SAL-BC-42-CKT', '42', 'EU', 'Coklat', 2749000, 7, 300),
    ('LKH-BOT-SAL-BC-43-CKT', '43', 'EU', 'Coklat', 2749000, 19, 361),
    ('LKH-BOT-SAL-BC-41-TAN', '41', 'EU', 'Tan', 2749000, 6, 380)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-hiking-gtx-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-SAL-E0-40-ABU', '40', 'EU', 'Abu', 1999000, 2, 413),
    ('LKH-BOT-SAL-E0-41-ABU', '41', 'EU', 'Abu', 1999000, 9, 392),
    ('LKH-BOT-SAL-E0-42-ABU', '42', 'EU', 'Abu', 1999000, 2, 408),
    ('LKH-BOT-SAL-E0-43-ABU', '43', 'EU', 'Abu', 1999000, 7, 341),
    ('LKH-BOT-SAL-E0-41-TAN', '41', 'EU', 'Tan', 1999000, 15, 385)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-hiking-mid-abu'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-CON-B7-39-HTM', '39', 'EU', 'Hitam', 1799000, 13, 393),
    ('LKH-BOT-CON-B7-40-HTM', '40', 'EU', 'Hitam', 1799000, 9, 388),
    ('LKH-BOT-CON-B7-41-HTM', '41', 'EU', 'Hitam', 1799000, 5, 400),
    ('LKH-BOT-CON-B7-40-ABU', '40', 'EU', 'Abu', 1799000, 16, 376)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-engineer-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-BOT-VAN-14-39-CKT', '39', 'EU', 'Coklat', 1449000, 14, 408),
    ('LKH-BOT-VAN-14-40-CKT', '40', 'EU', 'Coklat', 1449000, 8, 313),
    ('LKH-BOT-VAN-14-41-CKT', '41', 'EU', 'Coklat', 1449000, 12, 414),
    ('LKH-BOT-VAN-14-40-PTH', '40', 'EU', 'Putih', 1449000, 5, 409)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'boots-chukka-suede-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-CRO-4D-39-HTM', '39', 'EU', 'Hitam', 349000, 4, 328),
    ('LKH-SKL-CRO-4D-40-HTM', '40', 'EU', 'Hitam', 349000, 5, 278),
    ('LKH-SKL-CRO-4D-41-HTM', '41', 'EU', 'Hitam', 349000, 9, 324)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-slide-eva-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-CRO-55-38-NVY', '38', 'EU', 'Navy', 749000, 20, 339),
    ('LKH-SKL-CRO-55-39-NVY', '39', 'EU', 'Navy', 749000, 15, 241),
    ('LKH-SKL-CRO-55-40-NVY', '40', 'EU', 'Navy', 749000, 8, 284),
    ('LKH-SKL-CRO-55-39-ABU', '39', 'EU', 'Abu', 749000, 12, 221)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-clog-classic-navy'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-BIR-D8-39-TAN', '39', 'EU', 'Tan', 1299000, 15, 311),
    ('LKH-SKL-BIR-D8-40-TAN', '40', 'EU', 'Tan', 1299000, 7, 314),
    ('LKH-SKL-BIR-D8-41-TAN', '41', 'EU', 'Tan', 1299000, 19, 260),
    ('LKH-SKL-BIR-D8-42-TAN', '42', 'EU', 'Tan', 1299000, 8, 314),
    ('LKH-SKL-BIR-D8-40-BRU', '40', 'EU', 'Biru', 1299000, 13, 274)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-arizona-suede-tan'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-BIR-3F-38-CKT', '38', 'EU', 'Coklat', 1099000, 6, 296),
    ('LKH-SKL-BIR-3F-39-CKT', '39', 'EU', 'Coklat', 1099000, 13, 333),
    ('LKH-SKL-BIR-3F-40-CKT', '40', 'EU', 'Coklat', 1099000, 16, 220),
    ('LKH-SKL-BIR-3F-41-CKT', '41', 'EU', 'Coklat', 1099000, 15, 234)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-gizeh-kulit-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-CRO-5B-39-HTM', '39', 'EU', 'Hitam', 229000, 6, 239),
    ('LKH-SKL-CRO-5B-40-HTM', '40', 'EU', 'Hitam', 229000, 6, 266),
    ('LKH-SKL-CRO-5B-41-HTM', '41', 'EU', 'Hitam', 229000, 17, 306)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-jepit-eva-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-VAN-48-38-NVY', '38', 'EU', 'Navy', 319000, 5, 318),
    ('LKH-SKL-VAN-48-39-NVY', '39', 'EU', 'Navy', 319000, 12, 290),
    ('LKH-SKL-VAN-48-40-NVY', '40', 'EU', 'Navy', 319000, 17, 266),
    ('LKH-SKL-VAN-48-41-NVY', '41', 'EU', 'Navy', 319000, 17, 294),
    ('LKH-SKL-VAN-48-39-CKT', '39', 'EU', 'Coklat', 319000, 11, 224)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-selop-tenun-navy'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-PUM-CC-39-BRU', '39', 'EU', 'Biru', 399000, 3, 256),
    ('LKH-SKL-PUM-CC-40-BRU', '40', 'EU', 'Biru', 399000, 4, 278),
    ('LKH-SKL-PUM-CC-41-BRU', '41', 'EU', 'Biru', 399000, 7, 307)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-slide-sport-biru'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKL-BIR-59-38-NUD', '38', 'EU', 'Nude', 899000, 10, 310),
    ('LKH-SKL-BIR-59-39-NUD', '39', 'EU', 'Nude', 899000, 8, 260),
    ('LKH-SKL-BIR-59-40-NUD', '40', 'EU', 'Nude', 899000, 13, 289),
    ('LKH-SKL-BIR-59-41-NUD', '41', 'EU', 'Nude', 899000, 17, 230)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-kulit-wanita-nude'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-SKE-2B-36-HTM', '36', 'EU', 'Hitam', 599000, 14, 249),
    ('LKH-SFL-SKE-2B-37-HTM', '37', 'EU', 'Hitam', 599000, 19, 223),
    ('LKH-SFL-SKE-2B-38-HTM', '38', 'EU', 'Hitam', 599000, 15, 337),
    ('LKH-SFL-SKE-2B-39-HTM', '39', 'EU', 'Hitam', 599000, 10, 327)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-heel-strap-hitam-7cm'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-REE-27-37-NUD', '37', 'EU', 'Nude', 549000, 20, 298),
    ('LKH-SFL-REE-27-38-NUD', '38', 'EU', 'Nude', 549000, 12, 318),
    ('LKH-SFL-REE-27-39-NUD', '39', 'EU', 'Nude', 549000, 13, 292),
    ('LKH-SFL-REE-27-40-NUD', '40', 'EU', 'Nude', 549000, 13, 337),
    ('LKH-SFL-REE-27-38-PTH', '38', 'EU', 'Putih', 549000, 13, 224)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-heel-block-nude-5cm'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-SKE-43-37-HTM', '37', 'EU', 'Hitam', 429000, 14, 318),
    ('LKH-SFL-SKE-43-38-HTM', '38', 'EU', 'Hitam', 429000, 12, 223),
    ('LKH-SFL-SKE-43-39-HTM', '39', 'EU', 'Hitam', 429000, 10, 322),
    ('LKH-SFL-SKE-43-38-HIJ', '38', 'EU', 'Hijau', 429000, 3, 270)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-flat-strap-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-REE-04-36-NUD', '36', 'EU', 'Nude', 389000, 12, 327),
    ('LKH-SFL-REE-04-37-NUD', '37', 'EU', 'Nude', 389000, 17, 263),
    ('LKH-SFL-REE-04-38-NUD', '38', 'EU', 'Nude', 389000, 5, 325)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-flat-bandol-nude'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-SKE-6C-37-CKT', '37', 'EU', 'Coklat', 679000, 12, 333),
    ('LKH-SFL-SKE-6C-38-CKT', '38', 'EU', 'Coklat', 679000, 2, 232),
    ('LKH-SFL-SKE-6C-39-CKT', '39', 'EU', 'Coklat', 679000, 11, 320),
    ('LKH-SFL-SKE-6C-38-HIJ', '38', 'EU', 'Hijau', 679000, 5, 329)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-wedge-kulit-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-REE-B5-37-HTM', '37', 'EU', 'Hitam', 519000, 13, 297),
    ('LKH-SFL-REE-B5-38-HTM', '38', 'EU', 'Hitam', 519000, 12, 289),
    ('LKH-SFL-REE-B5-39-HTM', '39', 'EU', 'Hitam', 519000, 11, 305),
    ('LKH-SFL-REE-B5-40-HTM', '40', 'EU', 'Hitam', 519000, 7, 232),
    ('LKH-SFL-REE-B5-38-TAN', '38', 'EU', 'Tan', 519000, 3, 221)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-mule-heel-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-DMT-C2-36-HTM', '36', 'EU', 'Hitam', 899000, 6, 269),
    ('LKH-SFL-DMT-C2-37-HTM', '37', 'EU', 'Hitam', 899000, 9, 226),
    ('LKH-SFL-DMT-C2-38-HTM', '38', 'EU', 'Hitam', 899000, 10, 306),
    ('LKH-SFL-DMT-C2-39-HTM', '39', 'EU', 'Hitam', 899000, 2, 288),
    ('LKH-SFL-DMT-C2-37-HIJ', '37', 'EU', 'Hijau', 899000, 16, 268)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-formal-pria-selop-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFL-DMT-80-36-CKT', '36', 'EU', 'Coklat', 1049000, 4, 322),
    ('LKH-SFL-DMT-80-37-CKT', '37', 'EU', 'Coklat', 1049000, 3, 251),
    ('LKH-SFL-DMT-80-38-CKT', '38', 'EU', 'Coklat', 1049000, 17, 276)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-formal-pria-monk-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-SAL-5E-39-HTM', '39', 'EU', 'Hitam', 1399000, 14, 231),
    ('LKH-SOD-SAL-5E-40-HTM', '40', 'EU', 'Hitam', 1399000, 4, 274),
    ('LKH-SOD-SAL-5E-41-HTM', '41', 'EU', 'Hitam', 1399000, 16, 316)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-gunung-ct-quantum-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-SAL-E2-38-ABU', '38', 'EU', 'Abu', 899000, 5, 318),
    ('LKH-SOD-SAL-E2-39-ABU', '39', 'EU', 'Abu', 899000, 17, 310),
    ('LKH-SOD-SAL-E2-40-ABU', '40', 'EU', 'Abu', 899000, 14, 307)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-gunung-webbing-abu'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-PUM-E0-38-CKT', '38', 'EU', 'Coklat', 749000, 3, 263),
    ('LKH-SOD-PUM-E0-39-CKT', '39', 'EU', 'Coklat', 749000, 12, 324),
    ('LKH-SOD-PUM-E0-40-CKT', '40', 'EU', 'Coklat', 749000, 10, 248)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-trekking-kulit-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-PUM-19-39-HTM', '39', 'EU', 'Hitam', 559000, 17, 306),
    ('LKH-SOD-PUM-19-40-HTM', '40', 'EU', 'Hitam', 559000, 13, 303),
    ('LKH-SOD-PUM-19-41-HTM', '41', 'EU', 'Hitam', 559000, 3, 303),
    ('LKH-SOD-PUM-19-40-ABU', '40', 'EU', 'Abu', 559000, 11, 311)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-trail-strap-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-SAL-75-38-HIJ', '38', 'EU', 'Hijau', 799000, 14, 333),
    ('LKH-SOD-SAL-75-39-HIJ', '39', 'EU', 'Hijau', 799000, 18, 320),
    ('LKH-SOD-SAL-75-40-HIJ', '40', 'EU', 'Hijau', 799000, 19, 273),
    ('LKH-SOD-SAL-75-41-HIJ', '41', 'EU', 'Hijau', 799000, 19, 220)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-gunung-wanita-hijau'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-PUM-7E-39-CKT', '39', 'EU', 'Coklat', 649000, 4, 250),
    ('LKH-SOD-PUM-7E-40-CKT', '40', 'EU', 'Coklat', 649000, 10, 307),
    ('LKH-SOD-PUM-7E-41-CKT', '41', 'EU', 'Coklat', 649000, 12, 259),
    ('LKH-SOD-PUM-7E-40-MER', '40', 'EU', 'Merah', 649000, 12, 244)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-hiking-waterproof-coklat'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-SOD-HOK-3A-38-HTM', '38', 'EU', 'Hitam', 699000, 13, 325),
    ('LKH-SOD-HOK-3A-39-HTM', '39', 'EU', 'Hitam', 699000, 3, 258),
    ('LKH-SOD-HOK-3A-40-HTM', '40', 'EU', 'Hitam', 699000, 8, 222),
    ('LKH-SOD-HOK-3A-41-HTM', '41', 'EU', 'Hitam', 699000, 12, 235),
    ('LKH-SOD-HOK-3A-39-NUD', '39', 'EU', 'Nude', 699000, 9, 227)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'sandal-camp-slide-hitam'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-B6-ONE-NVY', NULL, NULL, 'Navy', 149000, 17, 197)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-kit-pembersih-sneakers'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-55-ONE-HTM', NULL, NULL, 'Hitam', 149000, 4, 362)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-sikat-sepatu'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-90-ONE-TAN', NULL, NULL, 'Tan', 179000, 12, 258)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-wax-kulit-100ml'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-72-ONE-ABU', NULL, NULL, 'Abu', 199000, 3, 349)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-spray-anti-air-300ml'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-EE-ONE-HTM', NULL, NULL, 'Hitam', 189000, 17, 249)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-cleaner-suede-250ml'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-FF-ONE-ABU', NULL, NULL, 'Abu', 159000, 11, 215)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-deodorizer-spray'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-92-ONE-NVY', NULL, NULL, 'Navy', 249000, 13, 191)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-insole-ortho'
ON CONFLICT (sku) DO NOTHING;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, v.size_system, v.color, v.price, v.stock, v.weight_gram
FROM catalog.products p
JOIN (VALUES
    ('LKH-PRW-LKH-85-ONE-HTM', NULL, NULL, 'Hitam', 169000, 9, 289)
) AS v(sku, size, size_system, color, price, stock, weight_gram) ON true
WHERE p.slug = 'perawatan-dustbag-sepatu'
ON CONFLICT (sku) DO NOTHING;

-- 4. Gambar: 5 sudut per produk (samping, 3/4, atas, sol, detail).
INSERT INTO catalog.product_images (product_id, url, alt, position)
SELECT p.id, '/products/' || p.slug || v.suffix, p.name || v.alt, v.pos
FROM catalog.products p
JOIN (VALUES
    (0, '.svg', ' tampak samping'),
    (1, '-2.svg', ' tampak 3/4'),
    (2, '-3.svg', ' tampak atas'),
    (3, '-4.svg', ' sol'),
    (4, '-5.svg', ' detail material')
) AS v(pos, suffix, alt) ON true
WHERE NOT EXISTS (SELECT 1 FROM catalog.product_images i WHERE i.product_id = p.id AND i.position = v.pos);

-- 5. Kategori lama dihapus terakhir, dan hanya bila sudah kosong.
DELETE FROM catalog.categories WHERE slug IN ('sandal', 'sepatu')
  AND NOT EXISTS (SELECT 1 FROM catalog.products p WHERE p.category_id = catalog.categories.id);
