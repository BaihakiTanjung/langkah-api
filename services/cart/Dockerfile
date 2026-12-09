# syntax=docker/dockerfile:1
# Build context is the REPO ROOT, not this directory: the cargo workspace needs
# every services/*/Cargo.toml and the `common` crate to resolve `-p cart`.
#   docker build -f services/cart/Dockerfile .

FROM rust:1-slim AS build
WORKDIR /src

RUN apt-get update \
 && apt-get install -y --no-install-recommends pkg-config \
 && rm -rf /var/lib/apt/lists/*

ENV CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse

# ponytail: whole-repo copy busts the dep layer on any source change. GHA layer
# cache (type=gha,mode=max) still makes repeat builds cheap. Upgrade path: copy
# only Cargo.toml files + generate per-crate stub sources, then rebuild.
COPY . .
RUN cargo build --release -p cart

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --uid 10001 --no-create-home --shell /usr/sbin/nologin app

COPY --from=build /src/target/release/cart /usr/local/bin/cart

ENV RUST_LOG=info \
    PORT=8082

USER 10001
EXPOSE 8082

ENTRYPOINT ["/usr/local/bin/cart"]
