-- Seed lini brand Langkah: 4 lini produk resmi (Langkah, Heritage, Sport,
-- Formal) supaya BrandStrip di home jadi grid nyata, bukan satu badge.
--
-- Kenapa lini sendiri, bukan merek pihak ketiga: toko ini hanya punya data
-- produk buatan Langkah. Menulis "Nike"/"Adidas" di katalog = klaim distributor
-- resmi palsu.
--
-- Idempotent: INSERT ... ON CONFLICT DO NOTHING untuk baris baru, UPDATE
-- bersyarat untuk label brand produk lama.

-- 1. Produk lama dipetakan ke lininya. Syaratnya brand masih 'Langkah' (nilai
--    seed lama): menjalankan ulang tidak menimpa brand yang sudah diubah manual.
UPDATE catalog.products p SET brand = v.brand
FROM (VALUES
    ('sandal-kulit-pria-coklat',      'Langkah Heritage'),
    ('sepatu-boot-kulit-coklat',      'Langkah Heritage'),
    ('sandal-jepit-kulit-wanita',     'Langkah Heritage'),
    ('sandal-gunung-outdoor',         'Langkah Sport'),
    ('sepatu-running-ringan',         'Langkah Sport'),
    ('sandal-slide-kasual',           'Langkah Sport'),
    ('sandal-selop-kulit-pria',       'Langkah Formal'),
    ('sepatu-pantofel-kulit-hitam',   'Langkah Formal'),
    ('sandal-formal-wanita-heel',     'Langkah Formal')
) AS v(slug, brand)
WHERE p.slug = v.slug AND p.brand = 'Langkah';

-- 2. Empat produk baru: satu per lini yang belum punya rumah di katalog.

-- Loafer suede (Heritage)
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-loafer-suede-coklat',
    'Sepatu Loafer Suede Coklat',
    'Loafer suede dengan penny strap di atas vamp. Tanpa tali, jadi cepat dipakai dan tetap rapi untuk kantor maupun jalan malam.',
    'Langkah Heritage', c.id, 689000, 'active', '/products/sepatu-loafer-suede-coklat.svg',
    'Sepatu Loafer Suede Coklat Tanpa Tali | Langkah',
    'Loafer suede penny strap, tanpa tali, rapi untuk kantor dan jalan malam.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 620
FROM catalog.products p
JOIN (VALUES
    ('LKH-LFR-40-CKT', '40', 'Coklat', 689000, 9),
    ('LKH-LFR-41-CKT', '41', 'Coklat', 689000, 8),
    ('LKH-LFR-42-CKT', '42', 'Coklat', 689000, 6),
    ('LKH-LFR-41-TN',  '41', 'Tan',    689000, 5)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-loafer-suede-coklat'
ON CONFLICT (sku) DO NOTHING;

-- Running trail (Sport)
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-running-trail-hijau',
    'Sepatu Running Trail Hijau',
    'Sepatu lari trail dengan outsole karet bergerigi dan upper mesh bertulang. Cengkeraman tetap kuat di tanah lembek dan jalan berbatu.',
    'Langkah Sport', c.id, 649000, 'active', '/products/sepatu-running-trail-hijau.svg',
    'Sepatu Running Trail Hijau Cengkeram Kuat | Langkah',
    'Sepatu trail outsole bergerigi, upper mesh bertulang, kuat di jalan berbatu.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 340
FROM catalog.products p
JOIN (VALUES
    ('LKH-RTR-40-HJU', '40', 'Hijau', 649000, 10),
    ('LKH-RTR-41-HJU', '41', 'Hijau', 649000, 9),
    ('LKH-RTR-42-HJU', '42', 'Hijau', 649000, 7),
    ('LKH-RTR-41-HTM', '41', 'Hitam', 649000, 6)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-running-trail-hijau'
ON CONFLICT (sku) DO NOTHING;

-- Flat formal wanita (Formal)
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sandal-flat-formal-wanita',
    'Sandal Flat Formal Wanita',
    'Sandal formal tanpa heel dengan strap tipis. Ringan dipakai sepanjang hari, tetap pantas untuk acara kantor dan undangan.',
    'Langkah Formal', c.id, 329000, 'active', '/products/sandal-flat-formal-wanita.svg',
    'Sandal Flat Formal Wanita Tanpa Heel | Langkah',
    'Sandal flat formal strap tipis, ringan dipakai sepanjang hari.'
FROM catalog.categories c WHERE c.slug = 'sandal-formal'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 300
FROM catalog.products p
JOIN (VALUES
    ('LKH-SFF-36-HTM', '36', 'Hitam', 329000, 8),
    ('LKH-SFF-37-HTM', '37', 'Hitam', 329000, 7),
    ('LKH-SFF-38-HTM', '38', 'Hitam', 329000, 6),
    ('LKH-SFF-37-NUDE', '37', 'Nude', 329000, 5)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sandal-flat-formal-wanita'
ON CONFLICT (sku) DO NOTHING;

-- Oxford kerja (Formal)
INSERT INTO catalog.products
    (slug, name, description, brand, category_id, base_price, status, hero_image,
     seo_title, seo_description)
SELECT
    'sepatu-oxford-kerja-hitam',
    'Sepatu Oxford Kerja Hitam',
    'Oxford kulit hitam dengan toe cap jahitan dan sol tipis. Bentuk paling netral untuk kerja kantoran, wawancara, dan acara resmi.',
    'Langkah Formal', c.id, 849000, 'active', '/products/sepatu-oxford-kerja-hitam.svg',
    'Sepatu Oxford Kerja Hitam Kulit | Langkah',
    'Oxford kulit hitam toe cap, sol tipis. Netral untuk kerja dan wawancara.'
FROM catalog.categories c WHERE c.slug = 'sepatu'
ON CONFLICT (slug) DO UPDATE SET hero_image = EXCLUDED.hero_image;

INSERT INTO catalog.product_variants
    (product_id, sku, size, size_system, color, price, stock, weight_gram)
SELECT p.id, v.sku, v.size, 'EU', v.color, v.price, v.stock, 600
FROM catalog.products p
JOIN (VALUES
    ('LKH-OXF-39-HTM', '39', 'Hitam', 849000, 7),
    ('LKH-OXF-40-HTM', '40', 'Hitam', 849000, 8),
    ('LKH-OXF-41-HTM', '41', 'Hitam', 849000, 6),
    ('LKH-OXF-42-HTM', '42', 'Hitam', 849000, 4)
) AS v(sku, size, color, price, stock) ON true
WHERE p.slug = 'sepatu-oxford-kerja-hitam'
ON CONFLICT (sku) DO NOTHING;

-- 3. Gambar: satu ilustrasi per slug baru (tanpa kaki), pola sama seperti 0001.
INSERT INTO catalog.product_images (product_id, url, alt, position)
SELECT p.id, '/products/' || p.slug || '.svg', p.name || ' tampak samping', 0
FROM catalog.products p
WHERE p.slug IN (
    'sepatu-loafer-suede-coklat',
    'sepatu-running-trail-hijau',
    'sandal-flat-formal-wanita',
    'sepatu-oxford-kerja-hitam'
)
  AND NOT EXISTS (SELECT 1 FROM catalog.product_images i WHERE i.product_id = p.id);
