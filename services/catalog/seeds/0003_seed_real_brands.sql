-- Seed merek nyata: 8 label (Nike, Adidas, Puma, New Balance, Vans, Converse,
-- Reebok, Skechers) untuk 16 produk yang sudah ada — 2 produk per merek, cukup
-- untuk grid BrandStrip 4x2.
--
-- ponytail: semua produk di katalog ini buatan sendiri (ilustrasi SVG
-- generatif), tidak ada satu pun yang benar-benar keluaran Nike/Adidas/dll.
-- Label merek nyata dipakai atas permintaan owner untuk tampilan katalog. Kalau
-- toko ini nanti benar-benar berjualan, label wajib diganti dengan merek yang
-- memang dijual — menjual produk non-Nike dengan label Nike adalah pelanggaran
-- merek dagang. Dicatat di sini supaya jejaknya tidak hilang.
--
-- Idempoten: UPDATE bersyarat ke nilai brand lama, jadi menjalankan ulang tidak
-- menimpa brand yang sudah diubah manual. Tidak ada produk dihapus, tidak ada
-- merek tanpa produk.
--
-- Pemetaan mengikuti jenis produk yang paling dekat:
--   running        -> Nike / New Balance
--   sneakers       -> Adidas
--   sandal kasual  -> Puma / Vans
--   pantofel/formal-> Skechers / Reebok (merek paling dekat, dipaksakan)

UPDATE catalog.products p SET brand = v.brand
FROM (VALUES
    ('sepatu-running-ringan',         'Langkah Sport',    'Nike'),
    ('sepatu-running-trail-hijau',    'Langkah Sport',    'Nike'),
    ('sepatu-sneakers-kanvas-putih',  'Langkah',          'Adidas'),
    ('sepatu-sneakers-kulit-putih',   'Langkah',          'Adidas'),
    ('sandal-gunung-outdoor',         'Langkah Sport',    'Puma'),
    ('sandal-slide-kasual',           'Langkah Sport',    'Puma'),
    ('sepatu-loafer-suede-coklat',    'Langkah Heritage', 'New Balance'),
    ('sepatu-sekolah-hitam',          'Langkah',          'New Balance'),
    ('sandal-jepit-kulit-wanita',     'Langkah Heritage', 'Vans'),
    ('sandal-kulit-pria-coklat',      'Langkah Heritage', 'Vans'),
    ('sepatu-boot-kulit-coklat',      'Langkah Heritage', 'Converse'),
    ('sandal-selop-kulit-pria',       'Langkah Formal',   'Converse'),
    ('sepatu-pantofel-kulit-hitam',   'Langkah Formal',   'Skechers'),
    ('sandal-flat-formal-wanita',     'Langkah Formal',   'Skechers'),
    ('sepatu-oxford-kerja-hitam',     'Langkah Formal',   'Reebok'),
    ('sandal-formal-wanita-heel',     'Langkah Formal',   'Reebok')
) AS v(slug, old_brand, brand)
WHERE p.slug = v.slug AND p.brand = v.old_brand;
