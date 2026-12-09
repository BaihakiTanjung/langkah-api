# catalog service

Products, variants, categories, stock reservation, search. Port `8081`,
Postgres schema `catalog`, optional Redis read cache.

## Shape

```
src/
  main.rs           boot: pool → migrate → repo → cache decorator → serve
  handlers.rs       HTTP only: extract, delegate, shape
  cache.rs          trait Cache + RedisCache (SCAN-based invalidation)
  model.rs          DTOs, ProductFilter, envelope
  error.rs          AppError → stable code + status
  repo/mod.rs       trait ProductRepo (the contract handlers see)
  repo/pg.rs        PgProductRepo — all SQL in the service lives here
  repo/cached.rs    CachedProductRepo — decorator over any ProductRepo
  repo/memory.rs    InMemoryProductRepo — tests, no DB
migrations/         0001 schema+pg_trgm, 0002 tables
seeds/              0001_catalog.sql — 12 products, 85 variants
tests/              repo_memory.rs, repo_cached.rs (no DB);
                    pg_integration.rs (needs TEST_DATABASE_URL)
```

Handlers depend on `Arc<dyn ProductRepo>` and never touch `sqlx::`. That is what
makes the cache decorator and the in-memory repo drop-in: swapping the
implementation changes no handler code.

```
PgProductRepo ──wrapped by──> CachedProductRepo ──injected as──> Arc<dyn ProductRepo>
```

## Endpoints

| Method | Path | Notes |
|---|---|---|
| GET | `/health` | `{"status":"ok","service":"catalog"}` |
| GET | `/api/v1/products` | `category`, `brand`, `size`, `color`, `min_price`, `max_price`, `q`, `sort`(newest/price_asc/price_desc), `page`, `per_page` (max 60) |
| GET | `/api/v1/products/{slug}` | detail + variants + images |
| GET | `/api/v1/categories` | category tree (flat list with `parent_id`) |
| GET | `/api/v1/filters` | facet sidebar: sizes, colors, brands, price range |
| POST | `/internal/v1/variants/{sku}/reserve` | `{qty}` → `{reserved, remaining}`, `X-Internal-Token` |
| POST | `/internal/v1/variants/{sku}/release` | `{qty}`, `X-Internal-Token` |
| POST | `/api/v1/admin/products` | create, `X-Internal-Token` |
| PUT/DELETE | `/api/v1/admin/products/{id}` | update / delete, `X-Internal-Token` |

Envelope: `{"data":..., "meta":{"page":1,"per_page":24,"total":N}}`.
Error: `{"error":{"code":"INSUFFICIENT_STOCK","message":"..."}}`.

## Stock

`stock` is physical, `reserved` is held by open orders; sellable is
`stock - reserved`. Reservation is one statement:

```sql
UPDATE catalog.product_variants
SET reserved = reserved + $2
WHERE sku = $1 AND stock - reserved >= $2
RETURNING reserved, stock - reserved
```

Zero rows means `InsufficientStock` (or `NotFound` if the SKU does not exist).
The check and the write are the same statement, so two concurrent orders cannot
sell the same unit and no application lock is needed. A `CHECK (reserved <=
stock)` constraint backs it up in the schema.

## Cache

| Key | TTL |
|---|---|
| `langkah:catalog:product:{slug}` | 300s |
| `langkah:catalog:list:{hash(filter)}` | 60s |
| `langkah:catalog:filters` | 600s |

Writes go to Postgres first, then invalidate. Any mutation drops the affected
product key, every `list:*` key, and `filters` — a price or name change can
reorder any filtered page. Prefix deletion uses `SCAN` + `DEL`, never `KEYS`.

Redis is a speed-up, not a source of truth: a failed `GET`/`SET`/`SCAN` logs a
warning and falls through to Postgres. Redis down at boot means the service
starts uncached instead of refusing to start.

## Env

| Var | Required | Default |
|---|---|---|
| `DATABASE_URL` | yes | — |
| `PORT` | no | 8081 |
| `REDIS_URL` | no | unset ⇒ no cache |
| `INTERNAL_TOKEN` | for internal/admin routes | empty ⇒ fail closed |
| `RUST_LOG` | no | `info` |

## Migrations table

SQLx tracks applied migrations in one table, and all three services share the
same database, so the default `_sqlx_migrations` is contended (whichever
service boots first owns version 1 and the others fail with "migration 1 was
previously applied but has been modified"). Catalog therefore runs its
migrations against `catalog_sqlx_migrations` (`repo/pg.rs: migrate()`).

## Test

```
cargo test -p catalog                      # in-memory + cache decorator, no DB
psql "$TEST_DATABASE_URL" -f services/catalog/migrations/0001_catalog_init.sql
TEST_DATABASE_URL=postgres://langkah:***@localhost:5432/langkah \
  cargo test -p catalog --test pg_integration   # atomic reserve under 8 parallel callers
```

The integration test is skipped, not failed, when `TEST_DATABASE_URL` is unset.

## Seed

```
psql "$DATABASE_URL" -f services/catalog/seeds/0001_catalog.sql
```

Idempotent (`ON CONFLICT DO NOTHING`). In the cluster there is no host-level DB
access, so the seed runs as a one-shot Job instead:

```
python3 scripts/seed-catalog.py     # ConfigMap + Job, waits for success
python3 scripts/probe-catalog.py    # proves the route answers with data
```

A freshly created database is empty until this runs; the service serves an
empty catalog (not an error) in the meantime.
