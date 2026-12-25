# Environment Variables

`make setup` copies the samples when the targets are missing:

| App | Sample | Target |
| --- | --- | --- |
| API | `apps/api/.env.sample` | `apps/api/.env.local` |
| Web | `apps/web/.env.example` | `apps/web/.env.local` |

Rust binaries read the process environment only. `scripts/with-env.sh <file> <command>` loads a file first (variables already set in the shell win), which is how `make dev`, `make migrate`, `make seed`, and the [Postgres tests](../CLAUDE.md#local-checks) use `apps/api/.env.local`.

Invalid or missing variables stop the process with a dotted key and every offending name, for example `api.config.env.invalid ENVIRONMENT, PORT`.

## API (`apps/api/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `local`, `development`, `staging`, or `production` |
| `HOST` | No | `127.0.0.1` | Bind address (`0.0.0.0` in containers) |
| `PORT` | No | `3000` | HTTP port |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn`, or `error` |
| `MUSIC_DIR` | Yes | none | Folder with the music files, shared by every account. The server creates it when it is missing and needs write access for uploads and deletes. An absolute path outside `local` |
| `WEB_DIR` | No | none | Folder with the built web app (`apps/web/dist`), which the server then serves at `/`. The image sets it. Without it the server answers the API only |
| `SCAN_INTERVAL_MINUTES` | No | `15` | Minutes between scans of `MUSIC_DIR` for files added, changed, or removed by hand. `0` scans at startup only |
| `MAX_UPLOAD_MB` | No | `1024` | Largest file an upload may have |
| `MUSIC_LOOKUPS` | No | `true` | Lets people look up tags, covers, and lyrics in MusicBrainz, the Cover Art Archive, and LRCLIB ([ADR-008](./adr/008-tags-artwork-and-lookups.md)). `false` keeps the server from contacting them |
| `MUSIC_LOOKUPS_CONTACT` | No | none | Your address or web page, sent to these databases with every lookup. MusicBrainz asks for one, to write before it blocks a server |
| `IMPORT_PROGRAM` | No | none | The full path of an installed [yt-dlp](https://github.com/yt-dlp/yt-dlp), which turns on [imports from websites](./adr/012-imports.md). See [the deployment guide](./deployment-container.md#imports-from-websites) |
| `SECRET_KEY` | Yes | none | Signs [shared links](./adr/013-sharing.md), and seals [media tickets](./adr/006-music-library.md#streaming-and-media-tickets) and [player passwords](./adr/009-subsonic-players.md#sign-in). 32 random bytes as base64url. A new value ends all three. The sample's value is refused outside `local` |
| `CORS_ALLOWED_ORIGINS` | No | none | Comma-separated origins browsers may call from, each exactly as the browser sends it: scheme, host, and a port unless it is the default (`https://app.example.com`, `tauri://localhost`). No wildcards, paths, trailing slashes, or default ports (`:443` for `https`); an entry in another form stops the server at startup. `http://localhost` and `http://127.0.0.1` on any port are always allowed in `local` |
| `AUTO_MIGRATE` | No | `true` | Apply pending migrations before listening. `false` requires [manually applied migrations](./deployment-container.md#migrations) and only verifies their history |
| `DB_HOST` | Yes | none | Postgres host |
| `DB_PORT` | Yes | none | Postgres port |
| `DB_NAME` | Yes | none | Postgres database name |
| `DB_USER` | Yes | none | Postgres username |
| `DB_PASSWORD` | Yes | none | Postgres password (inject from your secret store outside `local`) |
| `DB_SSL` | No | off for `local`, on elsewhere | `true` or `false`; overrides the default |
| `DB_SSL_ROOT_CERT` | No | bundled Mozilla roots | PEM file with the CA that signed the server certificate (for example a cloud provider bundle) |
| `DB_READONLY_USER` | No | none | Set to `readonly` for `make migrate` or `server migrate` to manage the role |
| `DB_READONLY_PASSWORD` | No | none | Set together with `DB_READONLY_USER`. Omit both to skip role management |

With SSL on, connections use `verify-full`: the certificate must chain to a trusted root and match `DB_HOST`.

## Migrate and Seed Binaries

The local `migrate` binary and `server migrate` apply migrations even when `AUTO_MIGRATE=false`. Only these manual commands use the optional `DB_READONLY_*` pair. Avoid passing those credentials to the running API.

The manual commands and `seed` use the database connection settings above. Only `seed` reads `SEED_*` variables.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `seed` refuses to run in `production` |
| `LOG_LEVEL` | No | `info` | Log level |
| `SEED_DIR` | No | `packages/database/seed` | Root folder that holds seed folders |
| `SEED_SKIP_IF_POPULATED` | No | none | `1` enables `SEED_SKIP_QUERY` |
| `SEED_SKIP_QUERY` | No | none | SQL returning one boolean; `true` skips seed |

## Authentication

Accounts, sessions, and roles come from rsauth ([ADR-005](./adr/005-authentication-with-rsauth.md)). Its routes are under `/api/auth` and `/api/admin`. The server does not start with an `AUTH_*` variable that does nothing, such as one of a sign-in method that is off or one with a typing mistake.

| Variable | Default | Description |
| --- | --- | --- |
| `AUTH_PUBLIC_URL` | required | The address the apps reach the API at, such as `https://music.example.com`, without a path. It needs `https`, except for this computer (`http://localhost:3000`). A sign-in is made for this address, so a dishonest server cannot pass it on, and nobody can sign in at another one |
| `AUTH_ENCRYPTION_KEY` | required | Seals display names in the database. 32 random bytes as base64url. Losing it makes the stored names unreadable |
| `AUTH_OPAQUE_SETUP` | required while `password` is in `AUTH_METHODS` | Server half of every password record. Losing or replacing it makes every password fail, so back it up |
| `AUTH_METHODS` | `password` | Sign-in methods, comma-separated: `password`, `oidc` |
| `AUTH_SETUP_TOKEN` | random, logged once at startup (`rsauth.setup.token-issued`) | Token that makes the first account the administrator, 16 or more characters. The sample's value is refused outside `local` |
| `AUTH_REGISTRATION` | `off` | Registration after the first account: `off`, `pending` (an administrator approves each), or `open`. The sample sets `open` |
| `AUTH_ACCESS_TOKENS` | `true` | Personal access tokens, which scripts and assistants sign in with |
| `AUTH_VAULT` | `true` | Lets people encrypt their [play history](./adr/016-play-history.md) end to end. With `false` it stays on each device |
| `AUTH_TRUSTED_PROXIES` | none | Addresses or CIDRs whose `X-Forwarded-For` is trusted. List the reverse proxy, or every client shares one address in the sign-in limits |
| `AUTH_OIDC_ISSUER`, `AUTH_OIDC_CLIENT_ID` | none | OpenID Connect provider such as Authelia, required while `oidc` is in `AUTH_METHODS`. The apps sign in with passwords only. A client of your own gives the provider a nonce made for `AUTH_PUBLIC_URL` ([how](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md#the-servers-address)) |

The remaining `AUTH_*` settings are in the [rsauth reference](https://github.com/atb00ker/rsauth/blob/main/docs/reference.md).

Roles decide who may change the library: everyone who is signed in can listen and upload, people edit and delete their own uploads, and managers and administrators edit and delete any track and start scans.

### Generate the Secrets

`server secrets` prints new values for `SECRET_KEY`, `AUTH_ENCRYPTION_KEY`, and `AUTH_OPAQUE_SETUP`. Run it once per deployment and keep the result in the secret store.

```bash
docker run --rm homebeats-api secrets
```

Public routes (no token required): `/`, `/health`, `/health/ready`. In `local`, `/doc` and `/ui` are open too; elsewhere they do not exist ([OpenAPI](./openapi.md)).

## Web (`apps/web/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PUBLIC_API_URL` | No | `http://localhost:3000` | Base URL for API requests from the browser (inlined at build time). The same address as `AUTH_PUBLIC_URL` |
