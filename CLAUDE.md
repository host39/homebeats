# Homebeats Development

Before starting a substantial task, check the current [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md) and its linked rules and skills on the default branch. Follow the guidance relevant to the task alongside the user’s latest instructions and this repository’s instructions. If DotMCP is unavailable, use the owner’s reviewed brief and local guidance, and report the access limitation.

Start with the [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md). Follow its links for the current task, including planning, review and shipping. This file maps those steps to the workspace. When private DotMCP access is unavailable, use the owner's reviewed brief and the repository's own instructions.

## Workspace

| Area | Local guidance |
| --- | --- |
| Layers and dependencies | [Architecture](.claude/skills/architecture/SKILL.md), [ADR-001](docs/adr/001-domain-driven-design.md) and [boundary checks](boundaries.config.mjs) |
| Domain features | [Add a domain](.claude/skills/add-domain/SKILL.md) in `packages/core`, implement ports in `packages/database` and wire services in `apps/api` |
| HTTP and shared types | [API response patterns](.claude/skills/api-response-patterns/SKILL.md), [contract generation](docs/adr/004-contracts-and-type-sharing.md) and [Bruno tests](.claude/skills/bruno-tests/SKILL.md) |
| Authentication | [RSAuth integration](.claude/rules/rsauth.md) in `apps/api/src/helpers/auth.rs` |
| Music library | [ADR-006](docs/adr/006-music-library.md): files are the source of truth, `packages/media` touches the folder, `packages/lookup` asks public databases, `packages/security` makes media tickets |
| Subsonic players | [ADR-009](docs/adr/009-subsonic-players.md) and [supported calls](docs/subsonic.md): the `/rest` adapter in `apps/api/src/routes/subsonic` |
| Offline downloads | [ADR-010](docs/adr/010-offline-downloads.md): `GET /changes`, and `packages/offline` for the native apps |
| Assistants | [ADR-011](docs/adr/011-mcp-server.md) and [tools](docs/mcp.md): the `/mcp` adapter in `apps/api/src/routes/mcp` |
| Imports | [ADR-012](docs/adr/012-imports.md): jobs in `packages/core`, yt-dlp in `packages/importer` |
| Sharing | [ADR-013](docs/adr/013-sharing.md): links signed by `packages/security`, opened without sign-in in `apps/api/src/routes/shares.rs` |
| Play history | [ADR-016](docs/adr/016-play-history.md): never readable for the server, never counted there. The client is `apps/web/src/history`, `packages/vault` builds its cryptography from RSAuth (`make vault`) |
| Web app | [ADR-014](docs/adr/014-web-app.md): served by the API from `WEB_DIR` (`apps/api/src/routes/web.rs`), the player in `apps/web/src/player` |
| Native apps | [ADR-015](docs/adr/015-native-apps.md): `packages/device` answers the page on the device, `apps/dca` is the desktop app, `apps/apk` the Android app, `make native-check` checks them |
| Database and runtime | [SQLx migrations](.claude/rules/migrations.md), [container deployment](docs/deployment-container.md) and [environment variables](docs/env.md) |
| Logs and errors | [Structured logging](.claude/rules/structured-logging.md) and [error messages](.claude/skills/dotted-error-messages/SKILL.md) |
| Web and assets | [Page titles](.claude/rules/document-titles.md), [shared styles](.claude/rules/shared-css-styles.md), [illustrations](.claude/skills/undraw-illustrations/SKILL.md) and [brand assets](.claude/skills/brand-kit/SKILL.md) |
| Install and offline use | [Progressive web app](docs/pwa.md): list every path the server answers in `serverPaths` |
| Maintenance | [Version files and migration hook](.claude/skills/version-bump/SKILL.md), [dependency updates](docs/dependency-updates.md) and [template conventions](https://github.com/atb00ker/template-rust-init/blob/main/docs/template/README.md) |

The [package map](README.md#package-map) describes the checkout. Read applicable [path rules](.claude/rules/) for the files you touch. The API uses port 3000 and the web dev server uses 4000 by default.

## Local Checks

Select checks using [DotMCP's verification guidance](https://github.com/atb00ker/dotmcp/blob/main/development/skills/run-checks/SKILL.md) and the repository's [CI path selection](scripts/ci-scope.sh). Run commands from the workspace root. `make tools` installs the wasm32 target and the `wasm-bindgen` CLI once.

| Change | Commands |
| --- | --- |
| Markdown, rules or skills | `pnpm check:markdown` and `pnpm exec markdownlint ".claude/**/*.md"` for hidden instructions. Verify changed links and examples. |
| Rust | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `bash scripts/lint-rust-imports.sh`, `cargo test --workspace`, `pnpm boundaries` |
| Web | `make vault`, `pnpm check:all`, `pnpm type-check`, `pnpm test`, `pnpm --filter @homebeats/web build` |
| Contracts | `make contracts` regenerates `packages/contracts/ts/generated/`. Review new files, update the Zod validators and check API and web consumers. |
| Database or API behavior | `bash scripts/with-env.sh apps/api/.env.local cargo test --workspace -- --ignored` runs PostgreSQL tests. `bash scripts/test-bruno.sh` runs API tests and can start the server. Verify that both use isolated fixtures first. |
| Integrated workspace or dependency changes | `make check` formats files, runs lint, type checks, tests and boundaries. CI regenerates TypeScript bindings to check for drift. After a dependency change, `make audit` checks advisories, licenses and sources against [`deny.toml`](deny.toml); the Security workflow runs it too. |

Use `make help` to discover optional targets in this checkout. When included, the Tauri shells use a separate Cargo workspace with platform-specific prerequisites. Consult [platform scope](https://github.com/atb00ker/dotmcp/blob/main/development/rules/PLATFORMS.md) before starting platform work.

After a Biome upgrade, run `pnpm biome migrate --write` if fields are deprecated. Keep the local schema path in `biome.json`.

## Local Safeguards

- [Claude permissions](.claude/settings.json) govern local commands. `make setup`, `make dev` and `make dev-api` start infrastructure. Setup also migrates and seeds. Starting the server can apply migrations. Keep configured database changes and resets under developer control. `make clean` deletes the database volume.
- Husky runs [staged checks](.husky/pre-commit) and the [push guard](.husky/pre-push). Refresh the cached default after a branch change with `git remote set-head origin --auto`. The [local deletion helper](scripts/delete-merged-branch) requires verified ancestry. Follow [DotMCP shipping](https://github.com/atb00ker/dotmcp/blob/main/development/skills/ship-change/SKILL.md) for rebased changes.
