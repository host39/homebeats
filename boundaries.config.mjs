// Dependency boundaries between workspace crates, checked by `pnpm boundaries`
// (scripts/boundaries.mjs). Cargo already limits a crate to what its Cargo.toml lists; these
// rules stop the wrong entries from being added there.
//
// `from` is a crate name; `to` lists crates it must not depend on directly (normal or build
// dependencies; dev-dependencies are only compiled for tests and are not checked).
// `only` lists everything a crate may depend on, so a new dependency fails until it is approved.

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to?: string[], only?: string[], optional?: boolean }[] }} */
export default {
  forbidden: [
    {
      name: "core-approved-only",
      severity: "error",
      comment:
        "packages/core may depend on these crates only. Put IO, frameworks and SDKs behind a port in an adapter crate; only the owner approves a new one (DotMCP domain-driven-design skill)",
      from: "homebeats-core",
      only: [
        "async-trait",
        "jiff",
        "serde_json",
        "thiserror",
        "tokio",
        "unicode-normalization",
        "uuid",
      ],
    },
    {
      name: "native-no-apps",
      severity: "error",
      comment:
        "packages/native is shared by the Tauri apps: it must not depend on an app (apps/dca, apps/apk, apps/api)",
      from: "homebeats-native",
      to: ["homebeats-dca", "homebeats-apk", "homebeats-api"],
      optional: true,
    },
    {
      name: "core-no-infrastructure",
      severity: "error",
      comment:
        "packages/core must not depend on database, apps, contracts, or HTTP/database/logging implementations",
      from: "homebeats-core",
      to: [
        "homebeats-api",
        "homebeats-contracts",
        "homebeats-database",
        "homebeats-importer",
        "homebeats-logger",
        "homebeats-lookup",
        "homebeats-media",
        "homebeats-middleware",
        "homebeats-security",
        "axum",
        "hyper",
        "lofty",
        "reqwest",
        "rsauth",
        "sqlx",
        "tower",
        "tower-http",
        "tracing-subscriber",
        "utoipa",
      ],
    },
    {
      name: "database-no-apps",
      severity: "error",
      comment: "packages/database must not depend on apps or HTTP crates",
      from: "homebeats-database",
      to: [
        "homebeats-api",
        "homebeats-media",
        "homebeats-middleware",
        "homebeats-security",
        "axum",
        "tower-http",
        "utoipa",
      ],
    },
    {
      name: "middleware-no-database",
      severity: "error",
      comment: "packages/middleware must not depend on packages/database or rsauth",
      from: "homebeats-middleware",
      to: ["homebeats-database", "rsauth", "sqlx"],
    },
    {
      name: "media-files-only",
      severity: "error",
      comment: "packages/media reads and writes the music folder: no database, HTTP, or accounts",
      from: "homebeats-media",
      to: ["homebeats-api", "homebeats-contracts", "homebeats-database", "axum", "rsauth", "sqlx"],
    },
    {
      name: "importer-program-only",
      severity: "error",
      comment: "packages/importer runs yt-dlp: no database, accounts, or music folder",
      from: "homebeats-importer",
      to: [
        "homebeats-api",
        "homebeats-contracts",
        "homebeats-database",
        "homebeats-media",
        "axum",
        "reqwest",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "lookup-network-only",
      severity: "error",
      comment: "packages/lookup asks public databases: no files, database, or accounts",
      from: "homebeats-lookup",
      to: [
        "homebeats-api",
        "homebeats-contracts",
        "homebeats-database",
        "homebeats-media",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "offline-client-only",
      severity: "error",
      comment:
        "packages/offline runs in the native apps: it talks to the API and never contains the server",
      from: "homebeats-offline",
      to: [
        "homebeats-api",
        "homebeats-database",
        "homebeats-lookup",
        "homebeats-media",
        "homebeats-middleware",
        "homebeats-security",
        "axum",
        "rsauth",
        "sqlx",
      ],
    },
    {
      name: "device-client-only",
      severity: "error",
      comment:
        "packages/device runs in the native apps: it talks to the API and never contains the server",
      from: "homebeats-device",
      to: ["homebeats-api", "homebeats-database", "homebeats-lookup", "rsauth", "sqlx", "tauri"],
    },
    {
      name: "security-no-infrastructure",
      severity: "error",
      comment: "packages/security is pure cryptography: no database, HTTP, or accounts",
      from: "homebeats-security",
      to: ["homebeats-api", "homebeats-contracts", "homebeats-database", "axum", "rsauth", "sqlx"],
    },
    {
      name: "vault-rsauth-only",
      severity: "error",
      comment: "packages/vault only builds RSAuth's key vault for the browser",
      from: "homebeats-vault",
      to: ["homebeats-api", "homebeats-core", "homebeats-database", "homebeats-security", "rsauth"],
    },
    {
      name: "logger-no-database",
      severity: "error",
      comment: "packages/logger must not depend on packages/database",
      from: "homebeats-logger",
      to: ["homebeats-database", "sqlx"],
    },
    {
      name: "contracts-no-infrastructure",
      severity: "error",
      comment: "packages/contracts must stay transport-agnostic (no database, apps, axum, or sqlx)",
      from: "homebeats-contracts",
      to: ["homebeats-api", "homebeats-database", "axum", "sqlx"],
    },
  ],
};
