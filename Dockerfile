# Stage 1: Build
# Pinned stable toolchain: a floating nightly can stop compiling a dependency overnight.
FROM rust:1.99-alpine AS builder

RUN apk update && \
    apk add --no-cache bash curl libc-dev clang openssl-dev openssl-libs-static pkgconfig

RUN cargo install topcoat-cli --locked --version 0.12.1

WORKDIR /work
COPY . .

# Builds the release binary and writes the asset bundle next to it, in target/release/assets.
RUN topcoat asset bundle --release

# Stage 2: Runtime
FROM alpine:3.22 AS runner

RUN apk add --no-cache ca-certificates

WORKDIR /app

COPY --from=builder /work/target/release/blog /app/blog
COPY --from=builder /work/target/release/assets /app/assets
COPY --from=builder /work/public /app/public

ENV RUST_LOG="info"
ENV HOST="0.0.0.0"
ENV PORT="8080"

EXPOSE 8080
ENTRYPOINT ["/app/blog"]
