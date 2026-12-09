# order service

Checkout, order persistence, stock reservation, status transitions. Port `8083`,
Postgres schema `orders`.

## Shape

```
src/
  main.rs            boot: pool → migrate → repo → checkout → serve
  handlers.rs        HTTP only: extract, delegate, shape
  checkout.rs        the money decisions (price, reserve, release)
  catalog_client.rs  trait CatalogClient + HttpCatalog (reqwest)
  repo/mod.rs        trait OrderRepo
  repo/pg.rs         PgOrderRepo — all SQL
  repo/memory.rs     InMemoryOrderRepo — used by tests
migrations/          0001 schema, 0002 tables
tests/               checkout.rs (no DB), pg_repo.rs (needs TEST_DATABASE_URL)
```

Handlers depend on `Arc<dyn OrderRepo>` and `Arc<dyn CatalogClient>`; no
`sqlx::` appears outside `repo/`.

## Endpoints

| Method | Path | Notes |
|---|---|---|
| GET | `/health` | `{"status":"ok","service":"order"}` |
| POST | `/api/v1/orders` | checkout; `Idempotency-Key` required → 400 without it |
| GET | `/api/v1/orders/{order_no}` | 404 `ORDER_NOT_FOUND` |
| GET | `/api/v1/orders?phone=...` | history, newest first |
| POST | `/internal/v1/orders/{order_no}/status` | `X-Internal-Token` required |

Checkout returns `201` on the first call, `200` with the same order on an
`Idempotency-Key` replay.

## Checkout order of operations

1. Validate the body.
2. Idempotency lookup — a replay never reaches catalog.
3. Fetch each product from catalog and take **its** price. `unit_price` in the
   request body is ignored: the contract only lets the client pick `sku` + `qty`.
4. Reserve each line. Any failure releases the lines already held.
5. Insert order + items in one transaction; `order_no` comes from an atomic
   per-day counter.
6. Insert failure → release everything.

No order row exists until stock is held, so a crash mid-checkout cannot leave a
phantom order with unreserved stock.

Catalog failures: 3s per attempt, 2 retries with linear backoff, network/5xx
only. Catalog unreachable → `503 CATALOG_UNAVAILABLE`, never an unreserved order.

## Status

`pending → paid → packed → shipped → delivered`, plus `pending → cancelled`
and `paid → refunded`. Anything else → `409 INVALID_TRANSITION`. A move to
`cancelled`/`refunded` releases the stock held for that order.

## Env

| Var | Required | Default |
|---|---|---|
| `DATABASE_URL` | yes | — |
| `PORT` | no | 8083 |
| `CATALOG_URL` | no | `http://catalog:8081` |
| `INTERNAL_TOKEN` | for internal endpoints | empty ⇒ fail closed |
| `RUST_LOG` | no | `info` |

## Test

```
cargo test -p order                      # business logic, no DB
TEST_DATABASE_URL=postgres://langkah:langkah@localhost:5432/langkah \
  cargo test -p order --test pg_repo      # real Postgres roundtrip
```
