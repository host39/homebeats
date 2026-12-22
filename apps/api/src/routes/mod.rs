//! Route modules. Each exposes `router()` with its OpenAPI-documented handlers; mount it here.

#[cfg(feature = "docs")]
pub mod docs;
pub mod health;
pub mod history;
pub mod imports;
pub mod library;
pub mod mcp;
pub mod players;
pub mod playlists;
pub mod shares;
pub mod subsonic;
pub mod web;

use axum::middleware::{from_fn, from_fn_with_state};
use homebeats_contracts::ErrorResponse;
use homebeats_middleware::deadline;
use homebeats_security::MediaTickets;
use utoipa::OpenApi;
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;
use crate::helpers::auth::{Identity, guard, media_guard};

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Homebeats API",
        version = "0.0.0",
        description = "Self-hosted music library: accounts, uploads, browsing, playlists, and streaming."
    ),
    tags(
        (name = "health", description = "Liveness and readiness checks"),
        (name = "library", description = "The shared music library"),
        (name = "playlists", description = "Playlists of the signed-in person"),
        (name = "history", description = "Play histories, encrypted on the listener's devices"),
        (name = "lookups", description = "Suggestions from public music databases"),
        (name = "imports", description = "Imports from websites"),
        (name = "players", description = "Passwords for players that speak the Subsonic protocol"),
        (name = "shares", description = "Links that open music without an account"),
        (name = "media", description = "Audio files, covers, and the tickets that open them")
    ),
    components(schemas(ErrorResponse))
)]
pub struct ApiDoc;

/// Every documented route, collected into one router plus the OpenAPI document.
pub fn router(identity: &Identity, tickets: &MediaTickets) -> OpenApiRouter<AppState> {
    let signed_in = library::router()
        .merge(library::ticket_router())
        .merge(history::router())
        .merge(imports::router())
        .merge(players::router())
        .merge(playlists::router())
        .merge(shares::router())
        .route_layer(from_fn_with_state(identity.clone(), guard));
    let media = library::media_router()
        .merge(library::artwork_router())
        .route_layer(from_fn_with_state(
            (identity.clone(), tickets.clone()),
            media_guard,
        ));
    // Outside the deadline: a large file takes longer than any other request.
    let uploads = library::upload_router().route_layer(from_fn_with_state(identity.clone(), guard));

    // utoipa fills `info.license` from the workspace `license` in Cargo.toml.
    OpenApiRouter::with_openapi(ApiDoc::openapi())
        .merge(health::router())
        .nest("/api", identity.router())
        .nest(
            "/api/v1",
            signed_in.merge(media).merge(shares::public_router()),
        )
        .nest("/rest", subsonic::router())
        .merge(mcp::router(identity))
        .layer(from_fn(deadline))
        .nest("/api/v1", uploads)
}
