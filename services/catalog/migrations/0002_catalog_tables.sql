-- Catalog tables — products, variants, categories, images (spec.md §2).
-- 0001 only created the schema + pg_trgm; this is the real DDL M4 owns.

CREATE TABLE catalog.categories (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug       text NOT NULL UNIQUE,
    name       text NOT NULL,
    parent_id  uuid REFERENCES catalog.categories(id) ON DELETE SET NULL,
    position   integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE catalog.products (
    id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug            text NOT NULL UNIQUE,
    name            text NOT NULL,
    description     text,
    brand           text,
    category_id     uuid REFERENCES catalog.categories(id) ON DELETE SET NULL,
    base_price      integer NOT NULL CHECK (base_price >= 0),
    currency        text NOT NULL DEFAULT 'IDR',
    status          text NOT NULL DEFAULT 'active'
                    CHECK (status IN ('draft', 'active', 'archived')),
    hero_image      text,
    seo_title       text,
    seo_description text,
    created_at      timestamptz NOT NULL DEFAULT now(),
    updated_at      timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX products_category_idx ON catalog.products (category_id);
CREATE INDEX products_status_idx ON catalog.products (status);
-- lower(name) is what a case-insensitive prefix search actually uses; the GIN
-- index below cannot serve LIKE 'abc%'. Two indexes, two query shapes.
CREATE INDEX products_name_lower_idx ON catalog.products (lower(name));
CREATE INDEX products_search_idx ON catalog.products
    USING gin (to_tsvector('simple', name || ' ' || coalesce(description, '')));

CREATE TABLE catalog.product_variants (
    id          uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id  uuid NOT NULL REFERENCES catalog.products(id) ON DELETE CASCADE,
    sku         text NOT NULL UNIQUE,
    size        text,
    size_system text,
    color       text,
    price       integer NOT NULL CHECK (price >= 0),
    stock       integer NOT NULL DEFAULT 0 CHECK (stock >= 0),
    reserved    integer NOT NULL DEFAULT 0 CHECK (reserved >= 0),
    weight_gram integer,
    created_at  timestamptz NOT NULL DEFAULT now(),
    -- The DB enforces the oversell invariant too, so a bug in the reserve SQL
    -- cannot leave reserved > stock. Belt and braces, one line.
    CONSTRAINT variants_reserved_within_stock CHECK (reserved <= stock)
);

CREATE INDEX variants_product_idx ON catalog.product_variants (product_id);
CREATE INDEX variants_sku_idx ON catalog.product_variants (sku);

CREATE TABLE catalog.product_images (
    id         uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    product_id uuid NOT NULL REFERENCES catalog.products(id) ON DELETE CASCADE,
    url        text NOT NULL,
    alt        text,
    position   integer NOT NULL DEFAULT 0
);

CREATE INDEX images_product_idx ON catalog.product_images (product_id);
