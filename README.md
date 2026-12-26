<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo/svg/beats-mark-white.svg" />
  <img src="docs/brand/logo/svg/beats-mark.svg" width="88" height="88" alt="" />
</picture>

# Homebeats

[![Status](https://img.shields.io/badge/status-in%20development-lightgrey)](https://github.com/host39/homebeats/issues)

</div>

Your music library, on a server you run. Homebeats streams your own files to web, Android and desktop clients, with offline playback, synced playlists, artwork, metadata and lyrics management, Subsonic-compatible access, and MCP tools for assistant-built playlists.

In development. The server and the web app work; the Android and desktop apps come next. The roadmap is the [GitHub issues](https://github.com/host39/homebeats/issues), and [requirements coverage](./docs/product/coverage.md) maps each requirement to one. The project started from the shared [Rust template](https://github.com/atb00ker/template-rust-init).

---

## Prerequisites

- Rust stable (see `rust-toolchain.toml`; rustup installs it on first build)
- Node.js 22 (see `.nvmrc`) and pnpm 10
- Docker (for the local Postgres database)
- The wasm32 target and the `wasm-bindgen` CLI, which `make tools` installs
- Make (optional, recommended)
- Optional: [`watchexec`](https://github.com/watchexec/watchexec) (`cargo install --locked watchexec-cli`) to restart the API on change

---

## Quick Start

```bash
make tools          # once: the wasm32 target and the wasm-bindgen CLI
make setup          # install, copy .env.local files, start Postgres, migrate + seed
make dev            # Postgres, API on :3000 + web on :4000
```

The API applies pending PostgreSQL migrations before listening. For manual deployment, see [migration settings](./docs/deployment-container.md#migrations).

Open <http://localhost:4000>. The first visit makes the administrator's account with the setup token from `apps/api/.env.local`. In `local`, the OpenAPI document is at <http://localhost:3000/doc> and Swagger UI at <http://localhost:3000/ui>.

Put music into `music/` in the repository root, or upload it in the web app.

For a single app:

```bash
make dev-api        # starts Postgres, API only on :3000
make dev-web        # web only on :4000
```

---

## Make Commands

| Command | Description |
| --- | --- |
| `make tools` | Install the wasm32 target and the `wasm-bindgen` CLI in the pinned version |
| `make install` | Install pnpm and Cargo dependencies, and build the key vault |
| `make update` | Update dependencies within semver ranges |
| `make update-latest` | Update pnpm dependencies to latest stable; bump Cargo versions in `Cargo.toml` by hand |
| `make setup` | Install, copy env, start DB, migrate, seed |
| `make dev` | Start Postgres, then run API + web in parallel |
| `make dev-api` | Start Postgres, then run the API only |
| `make dev-web` | Run the web dev server only |
| `make migrate` | Apply migrations and optional readonly grants |
| `make seed` | Apply local SQL seed files |
| `make migrations` | Scaffold a migration pair (`name=create_widgets`) |
| `make contracts` | Regenerate TypeScript bindings from the Rust contracts |
| `pnpm db:stop` / `pnpm db:reset` | Stop or reset the Postgres container |
| `make vault` | Build RSAuth's key vault for the browser |
| `make test` | Rust and TypeScript unit tests |
| `make check` | Format, lint, type-check, run unit tests, and check dependency boundaries |
| `make audit` | Dependency advisories, licenses, and sources by `deny.toml`, plus `pnpm audit --prod` (needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and the network; the Security workflow runs the same) |
| `make build` | Release binaries + production web bundle |
| `make clean` | Wipe build output, dependencies, and the database volume |

Use `make help` to list targets available in this checkout, including optional native builds when present. The individual app READMEs cover their build prerequisites.

After `make update` or `make update-latest`, run `make check` to catch breaking changes. New versions do not wait before `1.0.0`; [dependency updates](./docs/dependency-updates.md) says how the wait comes back.

See [local checks](CLAUDE.md#local-checks) for Postgres and Bruno integration tests.

---

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `homebeats-api` | axum HTTP server, composition root, OpenAPI routes and manual migration command |
| `apps/web` | `@homebeats/web` | Rsbuild and React Router SPA |
| `apps/apk` | `homebeats-apk` | [Android app](./apps/apk/README.md) |
| `apps/dca` | `homebeats-dca` | [Desktop app](./apps/dca/README.md) for Linux, Windows, and macOS |
| `packages/core` | `homebeats-core` | Domain entities, services, ports, shared errors and types |
| `packages/database` | `homebeats-database` | Postgres pool, env, migrations, seed, sqlx repositories |
| `packages/device` | `homebeats-device` | The API on the device for the native apps: forwards to the server, plays and lists the copies |
| `packages/importer` | `homebeats-importer` | Runs yt-dlp for imports from websites |
| `packages/lookup` | `homebeats-lookup` | Suggestions from MusicBrainz, the Cover Art Archive, and LRCLIB |
| `packages/media` | `homebeats-media` | The music folder: listing, reading and editing tags and covers, receiving uploads |
| `packages/middleware` | `homebeats-middleware` | CORS, deadlines, error handler, request extractors, request id, request logger |
| `packages/native` | `homebeats-native` | What the Tauri apps share, and their own Cargo workspace |
| `packages/offline` | `homebeats-offline` | Offline music for the native apps: follows changes, keeps the chosen files |
| `packages/security` | `homebeats-security` | Secret key, signed media tickets and share links, sealed player passwords |
| `packages/vault` | `homebeats-vault` | RSAuth's key vault as WebAssembly for the web app |
| `packages/logger` | `homebeats-logger` | tracing subscriber (readable locally, JSON elsewhere) |
| `packages/contracts` | `homebeats-contracts` + `@homebeats/contracts` | Shared DTOs: OpenAPI schemas, TypeScript bindings, Zod schemas |

---

## Environment Variables

See [docs/env.md](./docs/env.md) for the full reference. `make setup` copies `apps/api/.env.sample` to `apps/api/.env.local` and `apps/web/.env.example` to `apps/web/.env.local`.

---

## Documentation

- **Architecture**: [docs/adr/001-domain-driven-design.md](./docs/adr/001-domain-driven-design.md) (layering, dependency rules, adding a domain end to end)
- **Rust backend stack**: [docs/adr/003-rust-backend-stack.md](./docs/adr/003-rust-backend-stack.md)
- **Contracts shared with the web app**: [docs/adr/004-contracts-and-type-sharing.md](./docs/adr/004-contracts-and-type-sharing.md)
- **Migrations and seed**: [docs/adr/002-database-migrations-and-seed.md](./docs/adr/002-database-migrations-and-seed.md)
- **Authentication**: [docs/adr/005-authentication-with-rsauth.md](./docs/adr/005-authentication-with-rsauth.md) (use rsauth, never hand-rolled auth)
- **Music library**: [docs/adr/006-music-library.md](./docs/adr/006-music-library.md) (folder, scans, uploads, streaming)
- **Playlists and lyrics**: [docs/adr/007-playlists-and-lyrics.md](./docs/adr/007-playlists-and-lyrics.md) (sync, M3U, LRC)
- **Tags, covers, and lookups**: [docs/adr/008-tags-artwork-and-lookups.md](./docs/adr/008-tags-artwork-and-lookups.md) (edits inside the files, MusicBrainz, LRCLIB)
- **Subsonic players**: [docs/subsonic.md](./docs/subsonic.md) (connecting other players, supported calls)
- **Offline downloads**: [docs/adr/010-offline-downloads.md](./docs/adr/010-offline-downloads.md) (following changes, copies on devices)
- **Assistants (MCP)**: [docs/mcp.md](./docs/mcp.md) (connecting an assistant, tools)
- **Imports**: [docs/adr/012-imports.md](./docs/adr/012-imports.md) (yt-dlp, off until set up)
- **Sharing**: [docs/adr/013-sharing.md](./docs/adr/013-sharing.md) (links for people without an account)
- **Web app**: [docs/adr/014-web-app.md](./docs/adr/014-web-app.md) (how it is served, and what stays on the device)
- **Native apps**: [docs/adr/015-native-apps.md](./docs/adr/015-native-apps.md) (the web app in a window, music on the device)
- **Play history**: [docs/adr/016-play-history.md](./docs/adr/016-play-history.md) (encrypted end to end, and what the server can still read)
- **Environment variables**: [docs/env.md](./docs/env.md)
- **Data on the server**: [docs/server-data.md](./docs/server-data.md) (every stored field, and what encryption covers)
- **OpenAPI / Swagger**: [docs/openapi.md](./docs/openapi.md)
- [Deploy the API container](./docs/deployment-container.md) with PostgreSQL and a reverse proxy for TLS
- **Shared conventions** (what flows from this template to other repos, and how): [docs/template/README.md](https://github.com/atb00ker/template-rust-init/blob/main/docs/template/README.md)
- [Agent instructions](./CLAUDE.md) for local commands, hooks, path rules and the shared DotMCP working agreement

---

## License

[PolyForm Noncommercial License 1.0.0](./LICENSE). Noncommercial use, changes, and redistribution are allowed as long as the license terms and the `Required Notice` line travel with the code. Commercial use needs a separate license from the copyright holder.

See [BRANDING.md](BRANDING.md) for logo and icon reuse, including in forks.
