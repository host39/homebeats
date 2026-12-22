//! RSAuth's vault bindings, built here because `@rsauth/vault` installs from git without its
//! WebAssembly module (`scripts/build.sh`). Homebeats has no cryptography of its own.

pub use rsauth_vault_wasm::*;
