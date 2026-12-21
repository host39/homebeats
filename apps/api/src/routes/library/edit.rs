use std::sync::Arc;

use axum::Json;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use homebeats_contracts::{
    DetailsResponse, EditTracksRequest, EditedTracksResponse, ErrorResponse, TagChangesRequest,
};
use homebeats_core::{Artwork, DomainResult, MAX_ARTWORK_BYTES, TagChanges};
use homebeats_middleware::{HttpError, JsonBody, PathParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::library::{finish, serializer, track_ids};

type Edited = Result<Json<DetailsResponse<EditedTracksResponse>>, HttpError>;

pub fn router() -> OpenApiRouter<AppState> {
    // One byte more than an image may have, so that a larger one gets the domain's answer.
    let artwork_limit = DefaultBodyLimit::max(MAX_ARTWORK_BYTES + 1);
    OpenApiRouter::new().routes(routes!(edit_tracks)).merge(
        OpenApiRouter::new()
            .routes(routes!(set_track_artwork, delete_track_artwork))
            .routes(routes!(set_album_artwork, delete_album_artwork))
            .layer(artwork_limit),
    )
}

/// Changes tags inside the music files. Nothing changes unless the caller may edit every track.
/// A file that refuses the change is listed under `failed`.
#[utoipa::path(
    patch,
    path = "/tracks",
    tag = "library",
    security(("bearerAuth" = [])),
    request_body = EditTracksRequest,
    responses(
        (status = OK, description = "The edited tracks", body = DetailsResponse<EditedTracksResponse>),
        (status = BAD_REQUEST, description = "Invalid tags or too many tracks", body = ErrorResponse),
        (status = FORBIDDEN, description = "Not all are the caller's uploads", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn edit_tracks(
    State(state): State<AppState>,
    Caller(actor): Caller,
    JsonBody(input): JsonBody<EditTracksRequest>,
) -> Edited {
    let ids = track_ids(&input.track_ids)?;
    let changes = tag_changes(input.changes);
    let edits = Arc::clone(&state.edits);
    let outcome = finish(async move { edits.edit_tags(actor, &ids, changes).await }).await?;
    Ok(Json(DetailsResponse {
        data: serializer::edited(actor, outcome),
    }))
}

/// Puts a JPEG or PNG cover of up to 5 MB into the track's file: the image is the request body.
#[utoipa::path(
    put,
    path = "/tracks/{id}/artwork",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    request_body(content = Vec<u8>, content_type = "image/*"),
    responses(
        (status = OK, description = "The edited track", body = DetailsResponse<EditedTracksResponse>),
        (status = BAD_REQUEST, description = "No usable image", body = ErrorResponse),
        (status = FORBIDDEN, description = "Not the caller's upload", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn set_track_artwork(
    State(state): State<AppState>,
    caller: Caller,
    PathParams(id): PathParams<Uuid>,
    body: Bytes,
) -> Edited {
    change_track(&state, caller, id, Some(image(&body)?)).await
}

/// Removes the cover from the track's file. An image in its folder stays.
#[utoipa::path(
    delete,
    path = "/tracks/{id}/artwork",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The edited track", body = DetailsResponse<EditedTracksResponse>),
        (status = FORBIDDEN, description = "Not the caller's upload", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn delete_track_artwork(
    State(state): State<AppState>,
    caller: Caller,
    PathParams(id): PathParams<Uuid>,
) -> Edited {
    change_track(&state, caller, id, None).await
}

/// Puts a JPEG or PNG cover of up to 5 MB into the files of an album of up to 100 tracks.
#[utoipa::path(
    put,
    path = "/albums/{id}/artwork",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    request_body(content = Vec<u8>, content_type = "image/*"),
    responses(
        (status = OK, description = "The edited tracks", body = DetailsResponse<EditedTracksResponse>),
        (status = BAD_REQUEST, description = "No usable image", body = ErrorResponse),
        (status = FORBIDDEN, description = "Not all are the caller's uploads", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such album", body = ErrorResponse)
    )
)]
async fn set_album_artwork(
    State(state): State<AppState>,
    caller: Caller,
    PathParams(id): PathParams<Uuid>,
    body: Bytes,
) -> Edited {
    change_album(&state, caller, id, Some(image(&body)?)).await
}

/// Removes the cover from the album's files. An image in their folder stays.
#[utoipa::path(
    delete,
    path = "/albums/{id}/artwork",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The edited tracks", body = DetailsResponse<EditedTracksResponse>),
        (status = FORBIDDEN, description = "Not all are the caller's uploads", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such album", body = ErrorResponse)
    )
)]
async fn delete_album_artwork(
    State(state): State<AppState>,
    caller: Caller,
    PathParams(id): PathParams<Uuid>,
) -> Edited {
    change_album(&state, caller, id, None).await
}

fn image(body: &Bytes) -> DomainResult<Artwork> {
    Artwork::new(body.to_vec())
}

async fn change_track(
    state: &AppState,
    Caller(actor): Caller,
    id: Uuid,
    artwork: Option<Artwork>,
) -> Edited {
    let edits = Arc::clone(&state.edits);
    let outcome = finish(async move { edits.set_artwork(actor, &[id], artwork).await }).await?;
    Ok(Json(DetailsResponse {
        data: serializer::edited(actor, outcome),
    }))
}

async fn change_album(
    state: &AppState,
    Caller(actor): Caller,
    id: Uuid,
    artwork: Option<Artwork>,
) -> Edited {
    let edits = Arc::clone(&state.edits);
    let outcome = finish(async move { edits.set_album_artwork(actor, id, artwork).await }).await?;
    Ok(Json(DetailsResponse {
        data: serializer::edited(actor, outcome),
    }))
}

fn tag_changes(changes: TagChangesRequest) -> TagChanges {
    TagChanges {
        title: changes.title,
        artist: changes.artist,
        album: changes.album,
        album_artist: changes.album_artist,
        genre: changes.genre,
        year: changes.year,
        track_number: changes.track_number,
        disc_number: changes.disc_number,
        compilation: changes.compilation,
    }
}
