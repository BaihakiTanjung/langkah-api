# Langkah API

Backend Rust untuk toko Langkah — empat service kecil di belakang satu
workspace cargo. Storefront (`langkah-storefront`, Nuxt 3) adalah satu-satunya
yang punya Ingress; service di sini ClusterIP-internal.

## Crate

| Crate (cargo `-p`) | Path | Port | Butuh |
|---|---|---|---|
| `langkah-common` | `services/common` | — | lib bersama (envelope, error, tracing) |
| `catalog` | `services/catalog` | 8081 | Postgres `catalog`, Redis cache opsional |
| `cart` | `services/cart` | 8082 | Redis (`langkah:cart:*`, tanpa tabel) |
| `order` | `services/order` | 8083 | Postgres `orders`, HTTP ke catalog |
| `auth` | `services/auth` | 8084 | Postgres `auth`, Google OAuth |

Crate sengaja tetap di bawah `services/` supaya `members` di `Cargo.toml` dan
path di Dockerfile tidak perlu berubah.

## Build & test

```bash
cargo fmt --all -- --check
cargo clippy -p catalog --all-targets -- -D warnings
cargo test -p catalog
cargo build -p catalog --release
```

`Cargo.lock` ikut di repo — CI memakai `--locked`, jadi jangan regenerate tanpa
sengaja.

## Docker

Konteks build = **root repo**, bukan direktori service (workspace perlu semua
`services/*/Cargo.toml` untuk resolve `-p <crate>`):

```bash
docker build -f services/catalog/Dockerfile .
docker build -f services/cart/Dockerfile .
docker build -f services/order/Dockerfile .
docker build -f services/auth/Dockerfile .
```

Image: `ghcr.io/baihakitanjung/langkah-<svc>:sha-<sha7>`.

## Env

Lihat [`.env.example`](.env.example): `DATABASE_URL`, `REDIS_URL`,
`CATALOG_URL`, `INTERNAL_TOKEN`, `RUST_LOG`, `PORT`.

## Deploy

`.github/workflows/release.yml` build+push keempat image, lalu pin tag di
`k3s-manifest/apps/langkah/{catalog,cart,order,auth}.yaml`. Butuh secret
`MANIFEST_SSH_KEY` di repo ini.
