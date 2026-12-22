//! Covers, for `<img>` elements too: these routes take a media ticket.

use std::hash::{DefaultHasher, Hash, Hasher};

use axum::extract::State;
use axum::http::header::{CACHE_CONTROL, CONTENT_TYPE, ETAG, IF_NONE_MATCH};
use axum::http::{HeaderMap, HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use homebeats_contracts::{ArtworkQuery, ErrorResponse};
use homebeats_core::{Artwork, DomainError, DomainResult};
use homebeats_media::{THUMBNAIL_SIZES, thumbnail};
use homebeats_middleware::{HttpError, PathParams, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;

/// Lists show the same covers again and again, and an edit shows up after this long at most.
const CACHE: &str = "private, max-age=300";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(track_artwork))
        .routes(routes!(album_artwork))
        .routes(routes!(release_artwork))
}

/// The cover in the track's file, or else the image in its folder.
#[utoipa::path(
    get,
    path = "/tracks/{id}/artwork",
    tag = "media",
    security(("bearerAuth" = [])),
    params(
        ("id" = String, Path),
        ArtworkQuery,
        ("ticket" = Option<String>, Query, description = "A media ticket, in place of the header")
    ),
    responses(
        (status = OK, description = "The image", content_type = "image/*"),
        (status = NOT_MODIFIED, description = "The image the client has"),
        (status = NOT_FOUND, description = "No such track, or it has no cover", body = ErrorResponse)
    )
)]
async fn track_artwork(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<ArtworkQuery>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    send_artwork(&state, id, query, &headers).await
}

/// The track's cover in the size the query asks for.
pub async fn send_artwork(
    state: &AppState,
    id: Uuid,
    query: ArtworkQuery,
    headers: &HeaderMap,
) -> Result<Response, HttpError> {
    let size = size(query)?;
    let artwork = state.edits.artwork(id).await?;
    send(id, artwork, size, headers).await
}

/// The first cover among the album's tracks.
#[utoipa::path(
    get,
    path = "/albums/{id}/artwork",
    tag = "media",
    security(("bearerAuth" = [])),
    params(
        ("id" = String, Path),
        ArtworkQuery,
        ("ticket" = Option<String>, Query, description = "A media ticket, in place of the header")
    ),
    responses(
        (status = OK, description = "The image", content_type = "image/*"),
        (status = NOT_MODIFIED, description = "The image the client has"),
        (status = NOT_FOUND, description = "No such album, or it has no cover", body = ErrorResponse)
    )
)]
async fn album_artwork(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<ArtworkQuery>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    let size = size(query)?;
    let artwork = state.edits.album_artwork(id).await?;
    send(id, artwork, size, &headers).await
}

/// The cover of a suggested release, fetched by the server. To keep it, send the image to the
/// album's or the track's artwork route.
#[utoipa::path(
    get,
    path = "/releases/{id}/artwork",
    tag = "lookups",
    security(("bearerAuth" = [])),
    params(
        ("id" = String, Path),
        ArtworkQuery,
        ("ticket" = Option<String>, Query, description = "A media ticket, in place of the header")
    ),
    responses(
        (status = OK, description = "The image", content_type = "image/*"),
        (status = NOT_FOUND, description = "The release has no cover", body = ErrorResponse),
        (status = UNPROCESSABLE_ENTITY, description = "Lookups are off or the database did not answer", body = ErrorResponse)
    )
)]
async fn release_artwork(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
    QueryParams(query): QueryParams<ArtworkQuery>,
    headers: HeaderMap,
) -> Result<Response, HttpError> {
    let size = size(query)?;
    let artwork = state.lookups.artwork(id).await?;
    send(id, Some(artwork), size, &headers).await
}

fn size(query: ArtworkQuery) -> DomainResult<Option<u32>> {
    let Some(size) = query.size else {
        return Ok(None);
    };
    if THUMBNAIL_SIZES.contains(&size) {
        return Ok(Some(size));
    }
    let (least, most) = THUMBNAIL_SIZES.into_inner();
    let message = format!("The size is {least} to {most}.");
    Err(DomainError::validation(message).with_field("size"))
}

async fn send(
    id: Uuid,
    artwork: Option<Artwork>,
    size: Option<u32>,
    headers: &HeaderMap,
) -> Result<Response, HttpError> {
    let artwork = artwork.ok_or_else(|| DomainError::not_found("Artwork", id))?;
    let mut hasher = DefaultHasher::new();
    (&artwork, size).hash(&mut hasher);
    let tag = HeaderValue::from_str(&format!("\"{:016x}\"", hasher.finish()))
        .map_err(|error| DomainError::internal("api.artwork.tag.invalid", error))?;
    let caching = [
        (CACHE_CONTROL, HeaderValue::from_static(CACHE)),
        (ETAG, tag.clone()),
    ];
    if headers.get(IF_NONE_MATCH) == Some(&tag) {
        return Ok((StatusCode::NOT_MODIFIED, caching).into_response());
    }
    let artwork = match size {
        Some(size) => thumbnail(artwork, size).await?,
        None => artwork,
    };
    let kind = [(CONTENT_TYPE, artwork.format().content_type())];
    Ok((caching, kind, artwork.into_bytes()).into_response())
}
