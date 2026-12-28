# syntax=docker/dockerfile:1

FROM lukemathwalker/cargo-chef:latest-rust-1.100.1-slim-trixie@sha256:155d5eaab858c31da5cb7eb8fcd7f14c9efd084c60f47b46708eb0a13a5b75fe AS rust
WORKDIR /src

FROM rust AS wasm
RUN rustup target add wasm32-unknown-unknown
ADD --checksum=sha256:2de6f571dc0dcaa5e141930310b2ac63be16d93712f74897c110399a16203adf --unpack=true \
    https://github.com/wasm-bindgen/wasm-pack/releases/download/v0.15.2/wasm-pack-v0.15.2-x86_64-unknown-linux-musl.tar.gz /opt
COPY Cargo.toml Cargo.lock ./
COPY crates crates
RUN /opt/wasm-pack-v0.15.2-x86_64-unknown-linux-musl/wasm-pack build crates/hytte-wasm --profile small --target web --out-dir /out

FROM node:26-trixie-slim@sha256:a74d637856659a6f5bb7e8e815a0c9c0be1901711ae0d0279c1e8a53e8d0c27e AS web
RUN npm install -g pnpm@10.28.0
WORKDIR /src/apps/web
COPY apps/web/package.json apps/web/pnpm-lock.yaml ./
RUN pnpm install --frozen-lockfile
COPY openapi.json /src/
COPY locales /src/locales
COPY apps/web ./
COPY --from=wasm /out src/wasm
RUN pnpm generate && pnpm build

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
COPY --from=web /src/apps/web/dist /usr/share/hytte
USER hytte
EXPOSE 4800
HEALTHCHECK --interval=30s --timeout=5s --start-period=15s --retries=3 \
    CMD ["curl", "-fsS", "http://127.0.0.1:4800/api/v1/healthz"]
CMD ["hytte-server"]
