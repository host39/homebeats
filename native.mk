# The Tauri apps are a Cargo workspace of their own (`packages/native/README.md`).
.PHONY: desktop native-check dev-desktop

NATIVE := packages/native

desktop:
	pnpm --filter @homebeats/dap tauri build

native-check:
	mkdir -p apps/web/dist
	cargo fmt --manifest-path $(NATIVE)/Cargo.toml --all -- --check
	cargo clippy --manifest-path $(NATIVE)/Cargo.toml --workspace --all-targets -- -D warnings
	cargo test --manifest-path $(NATIVE)/Cargo.toml --workspace

dev-desktop:
	pnpm --filter @homebeats/dap tauri dev
