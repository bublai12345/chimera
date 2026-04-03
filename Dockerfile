# Rust Version 1.87.0

#############################################################
## Dev ##
#############################################################

FROM docker.io/library/rust:1.87.0-bookworm AS dev-base

FROM docker.io/library/debian:bookworm-slim AS dev-runtime
RUN apt update && apt install -y libssl-dev libpq-dev ca-certificates

FROM dev-base AS dev-chef
RUN cargo install --locked cargo-chef
RUN apt update && apt install -y cmake

FROM dev-chef AS dev-planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM dev-chef AS dev-cacher
COPY --from=dev-planner /recipe.json recipe.json
RUN cargo chef cook --recipe-path recipe.json

FROM dev-base AS dev-builder
COPY . .
COPY --from=dev-cacher /target target
COPY --from=dev-cacher /usr/local/cargo /usr/local/cargo

FROM dev-builder AS dev-indexer-builder
RUN cargo build --bin chimera-indexer

FROM dev-runtime AS dev-indexer
COPY --from=dev-indexer-builder /target/debug/chimera-indexer /
ENTRYPOINT ["/chimera-indexer"]

FROM dev-builder AS dev-reader-builder
RUN cargo build --bin chimera-reader

FROM dev-runtime AS dev-reader
COPY --from=dev-reader-builder /target/debug/chimera-reader /
ENTRYPOINT ["/chimera-reader"]

FROM dev-base AS tests
COPY . .
ENTRYPOINT ["tail", "-f", "/dev/null"]


#############################################################
## Prod ##
#############################################################

FROM docker.io/clux/muslrust:1.87.0-stable AS prod-base
WORKDIR /chimera

FROM gcr.io/distroless/static-debian12:latest AS prod-runtime

FROM prod-base AS prod-chef
RUN cargo install --locked cargo-chef

FROM prod-chef AS prod-planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

FROM prod-chef AS prod-cacher
COPY --from=prod-planner /chimera/recipe.json recipe.json
RUN cargo chef cook --release --target x86_64-unknown-linux-musl --recipe-path recipe.json

FROM prod-base AS prod-builder
COPY . .
COPY --from=prod-cacher /chimera/target target
COPY --from=prod-cacher /root/.cargo /root/.cargo

FROM prod-builder AS prod-indexer-builder
RUN cargo build --release --target x86_64-unknown-linux-musl --bin chimera-indexer

FROM prod-runtime AS prod-indexer
COPY --from=prod-indexer-builder /chimera/target/x86_64-unknown-linux-musl/release/chimera-indexer /
ENTRYPOINT ["/chimera-indexer"]

FROM prod-builder AS prod-reader-builder
RUN cargo build --release --target x86_64-unknown-linux-musl --bin chimera-reader

FROM prod-runtime AS prod-reader
COPY --from=prod-reader-builder /chimera/target/x86_64-unknown-linux-musl/release/chimera-reader /
ENTRYPOINT ["/chimera-reader"]
