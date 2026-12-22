#!/usr/bin/env bash
# Compiles RSAuth's key vault for the browser and writes it with its JavaScript glue to
# packages/vault/pkg (git-ignored). The web app loads it only for encrypted histories. `make tools`
# installs the wasm-bindgen CLI in the version the root Cargo.toml pins.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../../.."

# wasm-bindgen reads the target_features section that `strip = true` would remove.
CARGO_PROFILE_RELEASE_STRIP=false cargo build -q --locked --release \
  --target wasm32-unknown-unknown -p homebeats-vault

out="${CARGO_TARGET_DIR:-target}/wasm32-unknown-unknown/release"
rm -rf packages/vault/pkg
# `@rsauth/vault` imports its module by this name.
wasm-bindgen --target web --out-dir packages/vault/pkg --out-name rsauth_vault_wasm \
  "$out/homebeats_vault.wasm"
