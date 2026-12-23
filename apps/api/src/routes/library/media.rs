//! The audio files, in their original format, with range requests for seeking and resuming.

use std::io::ErrorKind;

use axum::Json;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use homebeats_contracts::{DetailsResponse, ErrorResponse, MediaTicketResponse};
use homebeats_core::{DomainError, DomainResult, Track};
use homebeats_middleware::{HttpError, PathParams};
use jiff::Timestamp;
use tower_http::services::ServeFile;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Token;
use crate::helpers::download::attachment;
use crate::routes::library::serializer;

/// Routes that also take a media ticket. Creating one is not among them, so a ticket that
/// leaks cannot renew itself.
pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(stream))
        .routes(routes!(download))
}

pub fn ticket_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(create_ticket))
}

/// A ticket for players that load an address without headers, such as an `<audio>` element. It
/// opens only the stream, download, and artwork routes, for 12 hours at most and never longer than
/// the session or access token it was made with.
#[utoipa::path(
    post,
    path = "/media-tickets",
    tag = "media",
    security(("bearerAuth" = [])),
    responses((status = CREATED, description = "The ticket", body = DetailsResponse<MediaTicketResponse>))
)]
async fn create_ticket(
    State(state): State<AppState>,
    Token(token): Token,
) -> Result<(StatusCode, Json<DetailsResponse<MediaTicketResponse>>), HttpError> {
    let ticket = state.tickets.issue(&token, Timestamp::now())?;
    let data = MediaTicketResponse {
        ticket: ticket.text,
        expires_at: serializer::time(ticket.expires_at),
    };
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

#[utoipa::path(
    get,
    path = "/tracks/{id}/stream",
    tag = "media",
    security(("bearerAuth" = [])),
    params(
        ("id" = String, Path),
        ("ticket" = Option<String>, Query, description = "A media ticket, in place of the header"),
        ("Range" = Option<String>, Header, description = "Part of the file")
    ),
    responses(
        (status = OK, description = "The file", content_type = "audio/*"),
        (status = PARTIAL_CONTENT, description = "The requested part", content_type = "audio/*"),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse),
        (status = RANGE_NOT_SATISFIABLE, description = "The range lies outside the file")
    )
)]
async fn stream(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
    request: Request,
) -> Result<Response, HttpError> {
    let track = state.library.track(id).await?;
    Ok(send(&state, &track, request).await?)
}

/// The same file, named for saving.
#[utoipa::path(
    get,
    path = "/tracks/{id}/download",
    tag = "media",
    security(("bearerAuth" = [])),
    params(
        ("id" = String, Path),
        ("ticket" = Option<String>, Query, description = "A media ticket, in place of the header"),
        ("Range" = Option<String>, Header, description = "Part of the file")
    ),
    responses(
        (status = OK, description = "The file", content_type = "audio/*"),
        (status = PARTIAL_CONTENT, description = "The requested part", content_type = "audio/*"),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse),
        (status = RANGE_NOT_SATISFIABLE, description = "The range lies outside the file")
    )
)]
async fn download(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
    request: Request,
) -> Result<Response, HttpError> {
    let track = state.library.track(id).await?;
    Ok(send_download(&state, &track, request).await?)
}

/// [`send`], named for saving.
pub async fn send_download(
    state: &AppState,
    track: &Track,
    request: Request,
) -> DomainResult<Response> {
    let mut response = send(state, track, request).await?;
    let disposition = attachment(track.path.file_name())?;
    response
        .headers_mut()
        .insert(CONTENT_DISPOSITION, disposition);
    Ok(response)
}

/// The track's file, or the part of it the request asks for.
pub async fn send(state: &AppState, track: &Track, request: Request) -> DomainResult<Response> {
    let content_type = track
        .properties
        .format
        .content_type()
        .parse()
        .map_err(|error| DomainError::internal("api.media.content-type.invalid", error))?;
    let response = ServeFile::new_with_mime(state.music.locate(&track.path), &content_type)
        .try_call(request)
        .await
        .map_err(|error| match error.kind() {
            // The file left the folder after the last scan.
            ErrorKind::NotFound => DomainError::not_found("Track", track.id),
            _ => DomainError::internal("api.media.file.open.failed", error),
        })?;
    let mut response = response.map(Body::new).into_response();
    // Kept by the caller's own player only, and checked again before it is reused.
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("private, no-cache"));
    Ok(response)
}
