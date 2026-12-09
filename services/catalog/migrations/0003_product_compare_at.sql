-- Harga coret (dekoratif). NULL = tidak diskon, dan itu state normal.
-- CHECK menjaga DB: harga coret lebih murah dari harga jual = bug data.
ALTER TABLE catalog.products
    ADD COLUMN IF NOT EXISTS compare_at_price integer;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1 FROM pg_constraint
        WHERE conname = 'products_compare_at_price_check'
          AND conrelid = 'catalog.products'::regclass
    ) THEN
        ALTER TABLE catalog.products
            ADD CONSTRAINT products_compare_at_price_check
            CHECK (compare_at_price IS NULL OR compare_at_price > base_price);
    END IF;
END $$;
