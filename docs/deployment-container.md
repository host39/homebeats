# Container Deployment

The [API image](../apps/api/Dockerfile) runs a static Rust server as UID and GID `10001`. The `scratch` image contains only `/server`, the web app in `/web`, and a CA bundle. It needs PostgreSQL and an external reverse proxy for HTTPS.

## Build and Run

Build from the repository root after reviewing the embedded SQL in `packages/database/migrations/`.

```bash
docker build -f apps/api/Dockerfile -t homebeats-api .
```

Create the PostgreSQL database first. Store the [API environment](./env.md) outside the repository, for example in a protected `/etc/homebeats/api.env` file. Set `ENVIRONMENT=production`, `MUSIC_DIR=/music` and `AUTH_PUBLIC_URL` to the address people open, such as `https://music.example.com`, add the [generated secrets](./env.md#generate-the-secrets) and supply `DB_HOST`, `DB_PORT`, `DB_NAME`, `DB_USER` and `DB_PASSWORD`. Use a hostname reachable from the container. PostgreSQL TLS verification defaults to on in production. For a private CA, mount its certificate read-only and set `DB_SSL_ROOT_CERT` to the path inside the container.

For a reverse proxy running on the host, publish the HTTP port on loopback.

```bash
docker run -d --name homebeats-api --read-only \
  --env-file /etc/homebeats/api.env \
  -v /srv/music:/music \
  -p 127.0.0.1:3000:3000 homebeats-api
curl --fail http://127.0.0.1:3000/health/ready
```

The music folder must be writable for UID `10001`, since uploads and deletes change it. Back it up together with the database and the secrets. The folder alone brings the library back after a scan, without accounts.

Run the probe once the server logs `api.server.listening`. Terminate TLS at the proxy and forward requests to `http://127.0.0.1:3000`. For a proxy in Docker, use a shared private network and forward to `http://homebeats-api:3000` without publishing the port. Keep the API off the public network.

The server closes a connection that has not sent its request headers within 10 seconds, holds at most 1,024 connections at once (more wait to be accepted), and answers `408` with `REQUEST_TIMEOUT` when a request, including reading its body, takes longer than 30 seconds (`Limits` in `apps/api/src/helpers/serve.rs`, `REQUEST_TIMEOUT` in `packages/middleware/src/deadline.rs`). Uploads have no such limit: they end when the client sends nothing for 30 seconds or exceeds `MAX_UPLOAD_MB`. Let the proxy accept bodies of that size and pass them on without buffering, keep its own timeouts no shorter, and list its address in `AUTH_TRUSTED_PROXIES`.

The server's log names routes, such as `/api/v1/tracks/{id}/stream`, and never says which track was played. The proxy sees the full addresses, so turn its access log off or cut them, for example in nginx:

```nginx
map $uri $logged_uri {
  ~^/api/v1/(shared/)?tracks/ /api/v1/tracks;
  default                     $uri;
}
log_format homebeats '$remote_addr [$time_local] $request_method $logged_uri $status';
access_log /var/log/nginx/homebeats.log homebeats;
```

`$uri` has no query, which matters too: tickets, links, and the credentials of Subsonic players travel in it.

## Imports From Websites

[Imports](./adr/012-imports.md) need yt-dlp, FFmpeg, and for some sites a JavaScript runtime, none of which are in the image. To turn imports on, put the server into an image that has them, for example:

```dockerfile
FROM python:3.14-slim
RUN apt-get update \
  && apt-get install -y --no-install-recommends ffmpeg \
  && rm -rf /var/lib/apt/lists/* \
  && pip install --no-cache-dir "yt-dlp[default]" deno
COPY --from=homebeats-api /server /server
COPY --from=homebeats-api /web /web
ENV HOST=0.0.0.0 PORT=3000 WEB_DIR=/web IMPORT_PROGRAM=/usr/local/bin/yt-dlp
EXPOSE 3000
USER 10001:10001
ENTRYPOINT ["/server"]
```

Build it again regularly, because sites change and old versions stop working. Files being imported lie in `.homebeats/imports` in the music folder until they are added.

## Migrations

By default (`AUTO_MIGRATE=true`), startup applies pending [migrations](./adr/002-database-migrations-and-seed.md) under a PostgreSQL advisory lock before binding the HTTP port. The database account needs schema migration privileges. Back up persistent data before upgrading. Startup never seeds data or changes roles.

To use an API account without schema privileges, run a one-off command with separate migration credentials before starting each release.

```bash
docker run --rm --read-only --env-file /etc/homebeats/migrate.env homebeats-api migrate
```

This invokes `/server migrate` and exits. Supply the same database and environment settings as the API with a user allowed to apply SQL. Only set `DB_READONLY_USER` and `DB_READONLY_PASSWORD` on this command if you also want to manage the readonly role.

Set `AUTO_MIGRATE=false` in the API environment and grant the runtime user `SELECT` on `_sqlx_migrations` and `auth._sqlx_migrations` alongside its application permissions. This mode requires an exact match between successful migration records and the embedded versions and checksums. Even an empty starter needs the history table created by the manual command. Missing history, a mismatch or a database failure stops startup before the server listens.

## Health Checks

Probe the server from the host or proxy. The runtime image has no shell or HTTP client.

| Probe | Path |
| --- | --- |
| Liveness | `GET /health` |
| Readiness | `GET /health/ready` returns `503` if PostgreSQL becomes unreachable after startup |

On `SIGTERM` the server stops accepting connections, gives in-flight requests 8 seconds to finish, drops the rest and closes the pool. `docker stop` kills a container after 10 seconds, so raise its `--time` together with `Limits::shutdown` in `apps/api/src/helpers/serve.rs`.

## Web App

The image serves the web app at `/`, on the same address as the API, so it needs no further setup. The first visit asks for the setup token from the server's log and makes the administrator's account. The server sends a strict content security policy with the app; keep it when the proxy adds headers of its own.

To host the web app elsewhere, build it with the address of the API:

```bash
pnpm install --frozen-lockfile
PUBLIC_API_URL=https://api.example.com pnpm --filter @homebeats/web build
```

Serve `apps/web/dist` from a static host with a fallback to `index.html` for client-side routes. Add the web origin (`https://app.example.com`) to the API's `CORS_ALLOWED_ORIGINS`. `AUTH_PUBLIC_URL` stays the address of the API (`https://api.example.com`).
