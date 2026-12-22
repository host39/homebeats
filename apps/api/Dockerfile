# syntax=docker/dockerfile:1.21@sha256:27f9262d43452075f3c410287a2c43f5ef1bf7ec2bb06e8c9eeb1b8d453087bc
# Build from the repository root. See docs/deployment-container.md.

# The key vault for the web app, built from RSAuth's sources (packages/vault).
FROM rust:1.100.1-alpine@sha256:68c96a48cf7f805dc474b7f73379b03b79753d9894bf35d2fbdfa5c59b06e8b0 AS vault
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
RUN apk add --no-cache bash \
    && rustup target add wasm32-unknown-unknown \
    && cargo install wasm-bindgen-cli --locked \
        --version "$(sed -n 's/^wasm-bindgen = "=\(.*\)"/\1/p' Cargo.toml)"
COPY .cargo/config.toml .cargo/config.toml
COPY apps/api/ apps/api/
COPY packages/ packages/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    bash packages/vault/scripts/build.sh

FROM node:26.14.0-alpine@sha256:454d0b047f8c94058fee4e5c4c05c6ff84eb61989321c334cbb6f343f295a9eb AS web
WORKDIR /app
COPY package.json pnpm-lock.yaml pnpm-workspace.yaml tsconfig.json ./
# Node 25 and later ship no corepack: install the pnpm that `packageManager` names.
RUN npm install -g --no-fund --no-audit "$(node -p 'require("./package.json").packageManager')"
COPY apps/web/package.json apps/web/
COPY packages/contracts/package.json packages/contracts/
RUN --mount=type=cache,target=/root/.local/share/pnpm/store \
    pnpm install --frozen-lockfile --ignore-scripts
COPY apps/web/ apps/web/
COPY packages/contracts/ts/ packages/contracts/ts/
COPY --from=vault /app/packages/vault/pkg/ packages/vault/pkg/
COPY scripts/compress-web.mjs scripts/
RUN pnpm --filter @homebeats/web build && node scripts/compress-web.mjs apps/web/dist

# The pinned Rust image brings the C compiler, linker, and CA bundle, so nothing is installed here.
FROM rust:1.100.1-alpine@sha256:68c96a48cf7f805dc474b7f73379b03b79753d9894bf35d2fbdfa5c59b06e8b0 AS build
SHELL ["/bin/ash", "-eo", "pipefail", "-c"]
WORKDIR /app

COPY .cargo/config.toml .cargo/config.toml
COPY Cargo.toml Cargo.lock ./
COPY apps/api/ apps/api/
COPY packages/ packages/
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    target="$(rustc -vV | sed -n 's/^host: //p')" \
    && RUSTFLAGS="-C target-feature=+crt-static" cargo build --release --locked \
        --target "$target" -p homebeats-api --no-default-features --bin server \
    && cp "target/$target/release/server" /server \
    && readelf -l -d /server > /server.elf \
    && ! grep -Eq 'INTERP|NEEDED' /server.elf

FROM scratch
COPY --from=build --chmod=0555 /server /server
COPY --from=build /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/ca-certificates.crt
COPY --from=web /app/apps/web/dist /web

USER 10001:10001
ENV HOST=0.0.0.0 PORT=3000 WEB_DIR=/web
EXPOSE 3000
ENTRYPOINT ["/server"]
