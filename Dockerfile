# Pinned stable toolchain: a floating nightly can stop compiling a dependency overnight.
FROM rust:1.99-alpine AS chef

RUN apk add --no-cache bash curl libc-dev clang openssl-dev openssl-libs-static pkgconfig
RUN cargo install cargo-chef --locked --version 0.1.78 && \
    cargo install topcoat-cli --locked --version 0.12.1

WORKDIR /work

FROM chef AS planner
COPY . .
RUN cargo chef prepare --recipe-path recipe.json

# Dependencies build in their own layer, so a code-only change reuses it from the build cache.
FROM chef AS builder
COPY --from=planner /work/recipe.json recipe.json
RUN cargo chef cook --release --recipe-path recipe.json
COPY . .
# Builds the release binary and writes the asset bundle next to it, in target/release/assets.
RUN topcoat asset bundle --release

FROM alpine:3.22 AS runner

RUN apk add --no-cache ca-certificates

WORKDIR /app

COPY --from=builder /work/target/release/blog /app/blog
COPY --from=builder /work/target/release/assets /app/assets
COPY --from=builder /work/public /app/public

ENV RUST_LOG="info"
ENV HOST="0.0.0.0"
ENV PORT="8080"
# A Railway volume is mounted at /data, so the database outlives deploys.
ENV DATABASE_PATH="/data/blog.db"
# The service sees every host core; a few workers serve this traffic with less memory.
ENV TOKIO_WORKER_THREADS="4"

EXPOSE 8080
ENTRYPOINT ["/app/blog"]
