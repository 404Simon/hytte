# syntax=docker/dockerfile:1

FROM rust:1.100.1-bookworm@sha256:ee8a3230f0354f37138a93947f3e75893448215e160623e125340aa2da114b1d AS build
RUN apt-get update \
    && apt-get install -y --no-install-recommends cmake \
    && rm -rf /var/lib/apt/lists/*
ENV CARGO_PROFILE_RELEASE_LTO=thin CARGO_PROFILE_RELEASE_STRIP=true
WORKDIR /src
COPY Cargo.toml Cargo.lock openapi.json ./
COPY crates crates
COPY locales locales
RUN cargo build --release --locked --package hytte-cli
COPY apps/desktop apps/desktop
RUN cargo build --release --locked --manifest-path apps/desktop/Cargo.toml

FROM scratch
COPY --from=build /src/target/release/hytte /src/apps/desktop/target/release/hytte-desktop /
COPY apps/desktop/linux /
COPY apps/web/public/icon.svg /hytte.svg
