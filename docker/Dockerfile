# syntax=docker/dockerfile:1

FROM lukemathwalker/cargo-chef:latest-rust-1.100.1-slim-trixie@sha256:155d5eaab858c31da5cb7eb8fcd7f14c9efd084c60f47b46708eb0a13a5b75fe AS rust
WORKDIR /src

FROM rust AS recipe
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN cargo chef prepare

FROM rust AS server
ENV CARGO_PROFILE_RELEASE_STRIP=true SQLX_OFFLINE=true
COPY --from=recipe /src/recipe.json ./
RUN cargo chef cook --release --locked --package hytte-server
COPY Cargo.toml Cargo.lock ./
COPY .sqlx .sqlx
COPY crates crates
COPY locales locales
RUN cargo build --release --locked --package hytte-server

FROM debian:trixie-slim@sha256:faa19aad47c2bab02ff384beff2e98af8a452d6a089015a639b502e123d48979
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --uid 1000 --shell /usr/sbin/nologin hytte \
    && install -d -o hytte -g hytte /data
COPY --from=server /src/target/release/hytte-server /usr/local/bin/
USER hytte
EXPOSE 4800
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD ["curl", "-fsS", "http://127.0.0.1:4800/api/v1/healthz"]
CMD ["hytte-server"]
