-- Brand = atribut wajib produk. 0002 membuatnya nullable dan 80/80 baris hanya
-- terisi karena seed 0004, bukan karena aturan skema; owner minta brand tidak
-- boleh hilang lagi (kartu produk & link brand mengandalkan kolom ini).
--
-- Backfill dulu, baru SET NOT NULL: baris lama tanpa brand jadi "Langkah" alih-
-- alih menggagalkan migration saat boot. Di produksi saat ini 0 baris terpengaruh.
-- CHECK terpisah menolak string kosong/spasi, yang lolos NOT NULL.
-- Idempoten: UPDATE hanya menyentuh baris kosong, DROP CONSTRAINT IF EXISTS
-- sebelum ADD supaya migration aman dijalankan ulang di DB yang sudah patuh.
UPDATE catalog.products
   SET brand = 'Langkah'
 WHERE brand IS NULL OR btrim(brand) = '';

ALTER TABLE catalog.products ALTER COLUMN brand SET NOT NULL;

ALTER TABLE catalog.products DROP CONSTRAINT IF EXISTS products_brand_not_blank;
ALTER TABLE catalog.products
    ADD CONSTRAINT products_brand_not_blank CHECK (btrim(brand) <> '');
