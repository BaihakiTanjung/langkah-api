-- M6: real order tables (spec.md §3, trimmed to the checkout-only surface).

CREATE SCHEMA IF NOT EXISTS orders;

-- Daily per-day counter: `INSERT ... ON CONFLICT DO UPDATE ... RETURNING last`
-- is atomic and resets by itself when the date rolls over. A bare sequence
-- would make LK-<date>-0001 unreachable after day one.
CREATE TABLE IF NOT EXISTS orders.daily_counter (
  day  date PRIMARY KEY,
  last int  NOT NULL
);

CREATE TABLE IF NOT EXISTS orders.orders (
  id              uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_no        text UNIQUE NOT NULL,
  customer_name   text NOT NULL,
  customer_phone  text NOT NULL,
  customer_email  text,
  ship_address    text NOT NULL,
  ship_city       text NOT NULL,
  ship_postal     text NOT NULL,
  note            text,
  subtotal        int  NOT NULL,
  shipping_cost   int  NOT NULL DEFAULT 0,
  total           int  NOT NULL,
  currency        text DEFAULT 'IDR',
  status          text NOT NULL DEFAULT 'pending'
    CONSTRAINT orders_status_valid CHECK (
      status IN ('pending','paid','packed','shipped','delivered','cancelled','refunded')
    ),
  payment_method  text,
  payment_ref     text,
  idempotency_key text,
  CONSTRAINT orders_idempotency_key_unique UNIQUE (idempotency_key),
  created_at      timestamptz NOT NULL DEFAULT now(),
  updated_at      timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS orders.order_items (
  id           uuid PRIMARY KEY DEFAULT gen_random_uuid(),
  order_id     uuid NOT NULL REFERENCES orders.orders(id) ON DELETE CASCADE,
  sku          text NOT NULL,
  product_slug text NOT NULL,
  name         text NOT NULL,
  size         text,
  color        text,
  unit_price   int  NOT NULL,
  qty          int  NOT NULL CONSTRAINT order_items_qty_positive CHECK (qty > 0),
  line_total   int  NOT NULL
);

CREATE TABLE IF NOT EXISTS orders.order_events (
  id          bigserial PRIMARY KEY,
  order_id    uuid NOT NULL REFERENCES orders.orders(id),
  from_status text,
  to_status   text,
  note        text,
  created_at  timestamptz NOT NULL DEFAULT now()
);

CREATE INDEX IF NOT EXISTS orders_status_created_idx
  ON orders.orders (status, created_at DESC);
CREATE INDEX IF NOT EXISTS orders_customer_phone_idx
  ON orders.orders (customer_phone);
CREATE INDEX IF NOT EXISTS order_items_order_idx
  ON orders.order_items (order_id);
