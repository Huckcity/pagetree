# Multi-stage build for pagetree-api (Hosted Remediation & Batch API)

FROM rust:1.90-bookworm AS builder

WORKDIR /app

# Copy workspace manifest, lockfile, and all workspace member crates cleanly.
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates

RUN cargo build --release --locked --bin pagetree-api

FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home --shell /usr/sbin/nologin pagetree

COPY --from=builder /app/target/release/pagetree-api /usr/local/bin/pagetree-api

ENV PAGETREE_BIND=0.0.0.0:8080
EXPOSE 8080

USER pagetree
CMD ["pagetree-api"]
