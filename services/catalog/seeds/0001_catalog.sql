-- Seed katalog: 12 produk sandal & sepatu, 3-6 varian tiap produk.
-- Idempotent: aman dijalankan ulang (ON CONFLICT DO NOTHING).

INSERT INTO catalog.categories (slug, name, position) VALUES
    ('sandal', 'Sandal', 1),
    ('sepatu', 'Sepatu', 2),
    ('sandal-formal', 'Sandal Formal', 3),
    ('sepatu-sneakers', 'Sepatu Sneakers', 4)
ON CONFLICT (slug) DO NOTHING;

-- Sandal kulit pria
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-kulit-pria-coklat',
    'Sandal Kulit Pria Coklat',
    'Sandal kulit sapi asli dengan sol karet anti-slip. Jahitan tangan, dalaman kulit lembut yang menyesuaikan bentuk kaki setelah dipakai beberapa kali. Cocok untuk kerja maupun acara santai.',
    'Langkah', c.id, 349000, 'active', '/products/sandal-kulit-pria-coklat.svg',
    'Sandal Kulit Pria Coklat Original | Langkah',
    'Sandal kulit sapi asli, jahitan tangan, sol anti-slip. Gratis tukar ukuran.'
FROM catalog.categories c WHERE c.slug = 'sandal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 420
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKP-40-CKT', '40', 'Coklat', 349000, 12),
    ('LKH-SKP-41-CKT', '41', 'Coklat', 349000, 10),
    ('LKH-SKP-42-CKT', '42', 'Coklat', 349000, 8),
    ('LKH-SKP-43-CKT', '43', 'Coklat', 349500, 6),
    ('LKH-SKP-40-HTM', '40', 'Hitam', 349000, 9),
    ('LKH-SKP-41-HTM', '41', 'Hitam', 349000, 7)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-kulit-pria-coklat'
ON CONFLICT (sku) DO NOTHING;

-- INSERT hanya kalau produknya belum punya gambar.

INSERT INTO catalog.product_images (product_id, url, alt, position)
SELECT p.id,
       '/products/sandal-kulit-pria-coklat.svg',
       'Sandal Kulit Pria Coklat tampak samping', 0
FROM catalog.products p WHERE p.slug = 'sandal-kulit-pria-coklat'
  AND NOT EXISTS (SELECT 1 FROM catalog.product_images i WHERE i.product_id = p.id);

-- Sandal selop kulit
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-selop-kulit-pria',
    'Sandal Selop Kulit Pria',
    'Sandal selop kulit dengan tali jepit empuk. Ringan, mudah dipakai, dan tetap terlihat rapi untuk acara formal maupun jalan santai.',
    'Langkah', c.id, 269000, 'active', '/products/sandal-selop-kulit-pria.svg',
    'Sandal Selop Kulit Pria Nyaman | Langkah',
    'Sandal selop kulit ringan, tali jepit empuk. Tersedia ukuran 39-44.'
FROM catalog.categories c WHERE c.slug = 'sandal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 380
FROM catalog.products p
JOIN (VALUES
    ('LKH-SSK-39-CKT', '39', 'Coklat', 269000, 15),
    ('LKH-SSK-40-CKT', '40', 'Coklat', 269000, 14),
    ('LKH-SSK-41-CKT', '41', 'Coklat', 269000, 11),
    ('LKH-SSK-42-CKT', '42', 'Coklat', 269000, 9),
    ('LKH-SSK-40-HTM', '40', 'Hitam', 279000, 8),
    ('LKH-SSK-41-HTM', '41', 'Hitam', 279000, 5)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-selop-kulit-pria'
ON CONFLICT (sku) DO NOTHING;

-- Sandal jepit kulit wanita
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-jepit-kulit-wanita',
    'Sandal Jepit Kulit Wanita',
    'Sandal jepit kulit lembut dengan lapisan busa di dalaman. Tidak licin, tidak lecet di sela jari, cocok dipakai harian.',
    'Langkah', c.id, 189000, 'active', '/products/sandal-jepit-kulit-wanita.svg',
    'Sandal Jepit Kulit Wanita Anti Lecet | Langkah',
    'Sandal jepit kulit dengan busa lembut, tidak lecet di sela jari.'
FROM catalog.categories c WHERE c.slug = 'sandal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 280
FROM catalog.products p
JOIN (VALUES
    ('LKH-SJK-36-TN', '36', 'Tan', 189000, 20),
    ('LKH-SJK-37-TN', '37', 'Tan', 189000, 18),
    ('LKH-SJK-38-TN', '38', 'Tan', 189000, 16),
    ('LKH-SJK-39-TN', '39', 'Tan', 189000, 12),
    ('LKH-SJK-37-HTM', '37', 'Hitam', 189000, 10),
    ('LKH-SJK-38-HTM', '38', 'Hitam', 189000, 9)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-jepit-kulit-wanita'
ON CONFLICT (sku) DO NOTHING;

-- Sandal gunung
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-gunung-outdoor',
    'Sandal Gunung Outdoor',
    'Sandal gunung dengan tali webbing kuat dan sol bergerigi. Ambil jalan berbatu, tanah, dan rumput tanpa khawatir slip.',
    'Langkah', c.id, 299000, 'active', '/products/sandal-gunung-outdoor.svg',
    'Sandal Gunung Outdoor Anti Slip | Langkah',
    'Sandal gunung sol bergerigi, tali webbing kuat. Cocok untuk hiking ringan.'
FROM catalog.categories c WHERE c.slug = 'sandal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 520
FROM catalog.products p
JOIN (VALUES
    ('LKH-SGN-40-HTM', '40', 'Hitam', 299000, 10),
    ('LKH-SGN-41-HTM', '41', 'Hitam', 299000, 8),
    ('LKH-SGN-42-HTM', '42', 'Hitam', 299000, 7),
    ('LKH-SGN-41-ABU', '41', 'Abu', 309000, 6),
    ('LKH-SGN-42-ABU', '42', 'Abu', 309000, 5)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-gunung-outdoor'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu sneakers kanvas putih
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-sneakers-kanvas-putih',
    'Sepatu Sneakers Kanvas Putih',
    'Sneakers kanvas putih dengan sol vulkanisir. Desain klasik yang cocok dipadukan dengan hampir semua outfit, dari kaus sampai kemeja.',
    'Langkah', c.id, 429000, 'active', '/products/sepatu-sneakers-kanvas-putih.svg',
    'Sepatu Sneakers Kanvas Putih Klasik | Langkah',
    'Sneakers kanvas putih sol vulkanisir, desain klasik serbaguna.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 640
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKP-40-PTH', '40', 'Putih', 429000, 14),
    ('LKH-SKP-41-PTH', '41', 'Putih', 429000, 13),
    ('LKH-SKP-42-PTH', '42', 'Putih', 429000, 11),
    ('LKH-SKP-43-PTH', '43', 'Putih', 429000, 8),
    ('LKH-SKP-44-PTH', '44', 'Putih', 429000, 5)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-sneakers-kanvas-putih'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu sneakers kulit
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-sneakers-kulit-putih',
    'Sepatu Sneakers Kulit Putih',
    'Sneakers kulit sapi full-grain. Lebih formal dari kanvas, tetap nyaman untuk pemakaian sehari-hari. Insole bisa dilepas.',
    'Langkah', c.id, 749000, 'active', '/products/sepatu-sneakers-kulit-putih.svg',
    'Sepatu Sneakers Kulit Putih Full Grain | Langkah',
    'Sneakers kulit full-grain, insole bisa dilepas, cocok kerja dan santai.'
FROM catalog.categories c WHERE c.slug = 'sepatu-sneakers'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 700
FROM catalog.products p
JOIN (VALUES
    ('LKH-SKK-40-PTH', '40', 'Putih', 749000, 9),
    ('LKH-SKK-41-PTH', '41', 'Putih', 749000, 8),
    ('LKH-SKK-42-PTH', '42', 'Putih', 749000, 6),
    ('LKH-SKK-41-HTM', '41', 'Hitam', 749000, 4)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-sneakers-kulit-putih'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu running
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-running-ringan',
    'Sepatu Running Ringan',
    'Sepatu lari dengan midsole busa responsif dan upper mesh breathable. Bobot ringan membantu menjaga langkah tetap efisien di jarak 5-10 km.',
    'Langkah', c.id, 599000, 'active', '/products/sepatu-running-ringan.svg',
    'Sepatu Running Ringan Breathable | Langkah',
    'Sepatu lari midsole responsif, upper mesh breathable, bobot ringan.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 310
FROM catalog.products p
JOIN (VALUES
    ('LKH-SRN-40-BRU', '40', 'Biru', 599000, 11),
    ('LKH-SRN-41-BRU', '41', 'Biru', 599000, 10),
    ('LKH-SRN-42-BRU', '42', 'Biru', 599000, 8),
    ('LKH-SRN-41-HTM', '41', 'Hitam', 599000, 7),
    ('LKH-SRN-42-HTM', '42', 'Hitam', 599000, 6)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-running-ringan'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu formal pantofel
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-pantofel-kulit-hitam',
    'Sepatu Pantofel Kulit Hitam',
    'Pantofel kulit hitam dengan sol tipis dan jahitan rapi. Untuk wawancara, kantor, dan acara resmi. Perawatan cukup dengan wax seminggu sekali.',
    'Langkah', c.id, 899000, 'active', '/products/sepatu-pantofel-kulit-hitam.svg',
    'Sepatu Pantofel Kulit Hitam Formal | Langkah',
    'Pantofel kulit hitam sol tipis, jahitan rapi. Cocok wawancara dan kantor.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 580
FROM catalog.products p
JOIN (VALUES
    ('LKH-SPF-39-HTM', '39', 'Hitam', 899000, 6),
    ('LKH-SPF-40-HTM', '40', 'Hitam', 899000, 8),
    ('LKH-SPF-41-HTM', '41', 'Hitam', 899000, 7),
    ('LKH-SPF-42-HTM', '42', 'Hitam', 899000, 5),
    ('LKH-SPF-43-HTM', '43', 'Hitam', 899000, 3)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-pantofel-kulit-hitam'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu boot kulit
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-boot-kulit-coklat',
    'Sepatu Boot Kulit Coklat',
    'Boot kulit setinggi pergelangan dengan sol karet tebal. Tahan dipakai di musim hujan, dan makin bagus tampilannya setelah dipakai lama.',
    'Langkah', c.id, 1_199_000, 'active', '/products/sepatu-boot-kulit-coklat.svg',
    'Sepatu Boot Kulit Coklat Tahan Air | Langkah',
    'Boot kulit sol karet tebal, tahan hujan, cocok untuk pria.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 950
FROM catalog.products p
JOIN (VALUES
    ('LKH-SBT-41-CKT', '41', 'Coklat', 1199000, 5),
    ('LKH-SBT-42-CKT', '42', 'Coklat', 1199000, 4),
    ('LKH-SBT-43-CKT', '43', 'Coklat', 1199000, 3),
    ('LKH-SBT-42-HTM', '42', 'Hitam', 1199000, 2)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-boot-kulit-coklat'
ON CONFLICT (sku) DO NOTHING;

-- Sandal formal wanita
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-formal-wanita-heel',
    'Sandal Formal Wanita Heel 5cm',
    'Sandal formal dengan heel 5 cm dan strap ankle. Stabil dipakai berdiri lama, cocok untuk acara kantor dan kondangan.',
    'Langkah', c.id, 459000, 'active', '/products/sandal-formal-wanita-heel.svg',
    'Sandal Formal Wanita Heel 5cm Stabil | Langkah',
    'Sandal formal heel 5 cm, strap ankle, stabil untuk berdiri lama.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 400
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFW-36-HTM', '36', 'Hitam', 459000, 7),
    ('LKH-SFW-37-HTM', '37', 'Hitam', 459000, 6),
    ('LKH-SFW-38-HTM', '38', 'Hitam', 459000, 5),
    ('LKH-SFW-37-NUDE', '37', 'Nude', 459000, 4),
    ('LKH-SFW-38-NUDE', '38', 'Nude', 459000, 3)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-formal-wanita-heel'
ON CONFLICT (sku) DO NOTHING;

-- Sandal slide kasual
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-slide-kasual',
    'Sandal Slide Kasual',
    'Sandal slide dengan strap lebar dan busa EVA. Ringan, cepat kering, pas untuk ke pantai atau sekadar ke warung.',
    'Langkah', c.id, 149000, 'active', '/products/sandal-slide-kasual.svg',
    'Sandal Slide Kasual Ringan Cepat Kering | Langkah',
    'Sandal slide busa EVA, ringan dan cepat kering. Cocok ke pantai.'
FROM catalog.categories c WHERE c.slug = 'sandal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 220
FROM catalog.products p
JOIN (VALUES
    ('LKH-SSL-39-HTM', '39', 'Hitam', 149000, 25),
    ('LKH-SSL-40-HTM', '40', 'Hitam', 149000, 22),
    ('LKH-SSL-41-HTM', '41', 'Hitam', 149000, 18),
    ('LKH-SSL-40-BRU', '40', 'Biru', 149000, 14),
    ('LKH-SSL-41-BRU', '41', 'Biru', 149000, 12),
    ('LKH-SSL-42-BRU', '42', 'Biru', 149000, 9)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-slide-kasual'
ON CONFLICT (sku) DO NOTHING;

-- Sepatu sekolah
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-sekolah-hitam',
    'Sepatu Sekolah Hitam',
    'Sepatu sekolah hitam dengan sol karet anti-slip dan upper kulit sintetis tahan air. Sesuai aturan sekolah, mudah dibersihkan.',
    'Langkah', c.id, 259000, 'active', '/products/sepatu-sekolah-hitam.svg',
    'Sepatu Sekolah Hitam Anti Slip | Langkah',
    'Sepatu sekolah hitam tahan air, sol anti-slip, mudah dibersihkan.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 480
FROM catalog.products p
JOIN (VALUES
    ('LKH-SSH-36-HTM', '36', 'Hitam', 259000, 30),
    ('LKH-SSH-37-HTM', '37', 'Hitam', 259000, 28),
    ('LKH-SSH-38-HTM', '38', 'Hitam', 259000, 24),
    ('LKH-SSH-39-HTM', '39', 'Hitam', 259000, 20),
    ('LKH-SSH-40-HTM', '40', 'Hitam', 259000, 16)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-sekolah-hitam'
ON CONFLICT (sku) DO NOTHING;

-- Semua produk memakai ilustrasi sendiri: /products/<slug>.svg.
-- Menimpa URL lama apa pun asalnya (/img/*.jpg yang 404, atau foto Unsplash
-- yang menampilkan kaki) supaya baris yang sudah ada di DB ikut benar.
-- Idempotent: hanya menyentuh baris yang url-nya bukan SVG produk itu sendiri.
UPDATE catalog.product_images i
SET url = '/products/' || p.slug || '.svg'
FROM catalog.products p
WHERE i.product_id = p.id
  AND i.url IS DISTINCT FROM '/products/' || p.slug || '.svg';
