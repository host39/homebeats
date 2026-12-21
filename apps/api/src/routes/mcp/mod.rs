//! The library as tools for AI assistants. See `docs/mcp.md`.

mod answers;
mod arguments;
mod tools;

use std::sync::Arc;

use axum::extract::{Request, State};
use axum::middleware::from_fn_with_state;
use axum::response::{IntoResponse, Response};
use axum::routing::any;
use rmcp::transport::streamable_http_server::session::never::NeverSessionManager;
use rmcp::transport::{StreamableHttpServerConfig, StreamableHttpService};
use utoipa_axum::router::OpenApiRouter;

use crate::config::AppState;
use crate::helpers::auth::{Identity, mcp_guard};
use crate::routes::mcp::tools::MusicTools;

const MAX_REQUEST_BYTES: usize = 1024 * 1024;

pub fn router(identity: &Identity) -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .route("/mcp", any(handle))
        .route_layer(from_fn_with_state(identity.clone(), mcp_guard))
}

/// Each request stands alone: it carries its token, and the server keeps no sessions.
async fn handle(State(state): State<AppState>, request: Request) -> Response {
    // Checks of `Host` and `Origin` protect servers that trust everyone who reaches them. This
    // one wants a token, which no browser adds by itself.
    let config = StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
        .with_max_request_body_bytes(MAX_REQUEST_BYTES)
        .disable_allowed_hosts();
    let sessions = Arc::new(NeverSessionManager::default());
    let service =
        StreamableHttpService::new(move || Ok(MusicTools::new(state.clone())), sessions, config);
    service.handle(request).await.into_response()
}

#[cfg(test)]
mod tests;
