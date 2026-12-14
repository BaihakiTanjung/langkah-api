-- 5 sudut per produk untuk slider galeri (/produk/[slug]).
--
-- Kenapa migration, bukan seed: pod catalog hanya menjalankan sqlx migrations
-- saat boot; seeds/*.sql adalah file yang dijalankan manual dan tidak pernah
-- otomatis masuk produksi. Tanpa migration ini, deploy storefront menampilkan
-- 5 file SVG yang tak satu pun punya baris product_images.
--
-- Posisi 0..4 = nama file yang dihasilkan scripts/gen-product-svgs.py:
--   <slug>.svg (hero lama, tidak disentuh), -2..-5.svg.
-- Idempoten: WHERE NOT EXISTS per (product_id, position), jadi produk yang
-- sudah punya baris di posisi itu dilewati. Aman dijalankan ulang. Filter
-- `hero_image = /products/<slug>.svg` membatasi ke 80 produk yang memang punya
-- file -2..-5.svg; 16 produk lama ber-hero lain dilewati (file-nya tak ada).
INSERT INTO catalog.product_images (product_id, url, alt, position)
SELECT p.id, '/products/' || p.slug || v.suffix, p.name || v.alt, v.pos
FROM catalog.products p
JOIN (VALUES
    (0, '.svg',    ' tampak samping'),
    (1, '-2.svg',  ' tampak 3/4'),
    (2, '-3.svg',  ' tampak atas'),
    (3, '-4.svg',  ' sol'),
    (4, '-5.svg',  ' detail material')
) AS v(pos, suffix, alt) ON true
WHERE p.hero_image = '/products/' || p.slug || '.svg'
  AND NOT EXISTS (
    SELECT 1 FROM catalog.product_images i
    WHERE i.product_id = p.id AND i.position = v.pos
);
