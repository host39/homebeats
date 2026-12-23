# The Tauri apps are a Cargo workspace of their own (`packages/native/README.md`).
.PHONY: desktop apk ipa native-check dev-desktop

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

apk:
	pnpm --filter @homebeats/apk tauri android build --debug --apk --target aarch64

# An unsigned .ipa for AltStore, which signs it on the phone's behalf; no Apple developer team.
# `tauri ios init` writes the Xcode project with Tauri's icon, so the app's icons go in after it.
ipa:
	test -d apps/ios/gen/apple || pnpm --filter @homebeats/ios tauri ios init --ci --skip-targets-install
	cp apps/ios/icons/ios/*.png apps/ios/gen/apple/Assets.xcassets/AppIcon.appiconset/
	pnpm --filter @homebeats/ios tauri ios build --no-sign --ci --target aarch64
