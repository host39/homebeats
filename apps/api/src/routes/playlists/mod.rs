//! Playlists of the signed-in person.

#[cfg(test)]
mod tests;

use axum::Json;
use axum::body::Bytes;
use axum::extract::State;
use axum::extract::rejection::BytesRejection;
use axum::http::header::{CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::http::{HeaderValue, StatusCode};
use axum::response::{IntoResponse, Response};
use homebeats_contracts::{
    AddPlaylistTracksRequest, CreatePlaylistRequest, DetailsResponse, ErrorResponse,
    ImportPlaylistQuery, ImportedPlaylistResponse, ListResponse, MovePlaylistEntryRequest,
    PlaylistEntryResponse, PlaylistResponse, RenamePlaylistRequest,
};
use homebeats_core::{Actor, DomainError, DomainResult, Playlist, PlaylistEntry};
use homebeats_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::helpers::download::attachment;
use crate::routes::library::serializer::{time, track, whole};

type Details<T> = Json<DetailsResponse<T>>;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(playlists, create))
        .routes(routes!(import))
        .routes(routes!(playlist, rename, delete))
        .routes(routes!(entries, append))
        .routes(routes!(move_entry, remove))
        .routes(routes!(export))
}

fn details(playlist: Playlist) -> Details<PlaylistResponse> {
    Json(DetailsResponse {
        data: response(playlist),
    })
}

fn response(playlist: Playlist) -> PlaylistResponse {
    PlaylistResponse {
        id: playlist.id.to_string(),
        name: playlist.name,
        revision: playlist.revision,
        track_count: playlist.track_count,
        duration_ms: playlist.duration_ms,
        created_at: time(playlist.created_at),
        updated_at: time(playlist.updated_at),
    }
}

fn entry(actor: Actor, entry: PlaylistEntry) -> PlaylistEntryResponse {
    PlaylistEntryResponse {
        id: entry.id.to_string(),
        track: track(actor, entry.track),
    }
}

fn parse_id(field: &str, id: &str) -> DomainResult<Uuid> {
    Uuid::parse_str(id).map_err(|_| DomainError::validation("This is no id.").with_field(field))
}

fn track_ids(ids: &[String]) -> DomainResult<Vec<Uuid>> {
    ids.iter().map(|id| parse_id("trackIds", id)).collect()
}

/// The caller's playlists by name. Compare `revision` to see which ones changed.
#[utoipa::path(
    get,
    path = "/playlists",
    tag = "playlists",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Every playlist", body = ListResponse<PlaylistResponse>))
)]
async fn playlists(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<Json<ListResponse<PlaylistResponse>>, HttpError> {
    let playlists = state.playlists.list(actor.user_id).await?;
    Ok(Json(whole(playlists, response)))
}

#[utoipa::path(
    post,
    path = "/playlists",
    tag = "playlists",
    security(("bearerAuth" = [])),
    request_body = CreatePlaylistRequest,
    responses(
        (status = CREATED, description = "The new playlist", body = DetailsResponse<PlaylistResponse>),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn create(
    State(state): State<AppState>,
    Caller(actor): Caller,
    JsonBody(input): JsonBody<CreatePlaylistRequest>,
) -> Result<(StatusCode, Details<PlaylistResponse>), HttpError> {
    let tracks = track_ids(&input.track_ids)?;
    let playlist = state
        .playlists
        .create(actor.user_id, &input.name, &tracks)
        .await?;
    Ok((StatusCode::CREATED, details(playlist)))
}

/// Creates a playlist from an M3U file, which is the request body. Paths may come from another
/// program or computer: the longest matching end of the path decides.
#[utoipa::path(
    post,
    path = "/playlists/import",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(ImportPlaylistQuery),
    request_body(content = String, content_type = "audio/x-mpegurl"),
    responses(
        (status = CREATED, description = "The new playlist", body = DetailsResponse<ImportedPlaylistResponse>),
        (status = UNPROCESSABLE_ENTITY, description = "No track of the file is in the library", body = ErrorResponse)
    )
)]
async fn import(
    State(state): State<AppState>,
    Caller(actor): Caller,
    QueryParams(query): QueryParams<ImportPlaylistQuery>,
    body: Result<Bytes, BytesRejection>,
) -> Result<(StatusCode, Details<ImportedPlaylistResponse>), HttpError> {
    let body = body.map_err(|rejection| {
        HttpError::status(
            rejection.status(),
            "This playlist file could not be read.",
            "PLAYLIST_UNREADABLE",
        )
    })?;
    let imported = state
        .playlists
        .import(
            actor.user_id,
            query.name.as_deref(),
            &String::from_utf8_lossy(&body),
        )
        .await?;
    let data = ImportedPlaylistResponse {
        playlist: response(imported.playlist),
        unmatched: imported.unmatched,
    };
    Ok((StatusCode::CREATED, Json(DetailsResponse { data })))
}

#[utoipa::path(
    get,
    path = "/playlists/{id}",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The playlist", body = DetailsResponse<PlaylistResponse>),
        (status = NOT_FOUND, description = "No such playlist of the caller", body = ErrorResponse)
    )
)]
async fn playlist(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Details<PlaylistResponse>, HttpError> {
    Ok(details(state.playlists.get(actor.user_id, id).await?))
}

#[utoipa::path(
    patch,
    path = "/playlists/{id}",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    request_body = RenamePlaylistRequest,
    responses(
        (status = OK, description = "The playlist", body = DetailsResponse<PlaylistResponse>),
        (status = NOT_FOUND, description = "No such playlist of the caller", body = ErrorResponse)
    )
)]
async fn rename(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(input): JsonBody<RenamePlaylistRequest>,
) -> Result<Details<PlaylistResponse>, HttpError> {
    let renamed = state.playlists.rename(actor.user_id, id, &input.name);
    Ok(details(renamed.await?))
}

/// Deletes the playlist. Its tracks stay in the library.
#[utoipa::path(
    delete,
    path = "/playlists/{id}",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Deleted"),
        (status = NOT_FOUND, description = "No such playlist of the caller", body = ErrorResponse)
    )
)]
async fn delete(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.playlists.delete(actor.user_id, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/playlists/{id}/entries",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "Every entry in order", body = ListResponse<PlaylistEntryResponse>),
        (status = NOT_FOUND, description = "No such playlist of the caller", body = ErrorResponse)
    )
)]
async fn entries(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<ListResponse<PlaylistEntryResponse>>, HttpError> {
    let entries = state.playlists.entries(actor.user_id, id).await?;
    Ok(Json(whole(entries, |found| entry(actor, found))))
}

/// Adds tracks at the end.
#[utoipa::path(
    post,
    path = "/playlists/{id}/entries",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    request_body = AddPlaylistTracksRequest,
    responses(
        (status = OK, description = "The playlist", body = DetailsResponse<PlaylistResponse>),
        (status = NOT_FOUND, description = "No such playlist or track", body = ErrorResponse)
    )
)]
async fn append(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
    JsonBody(input): JsonBody<AddPlaylistTracksRequest>,
) -> Result<Details<PlaylistResponse>, HttpError> {
    let tracks = track_ids(&input.track_ids)?;
    let changed = state.playlists.append(actor.user_id, id, &tracks).await?;
    Ok(details(changed))
}

#[utoipa::path(
    patch,
    path = "/playlists/{id}/entries/{entry_id}",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path), ("entry_id" = String, Path)),
    request_body = MovePlaylistEntryRequest,
    responses(
        (status = OK, description = "The playlist", body = DetailsResponse<PlaylistResponse>),
        (status = NOT_FOUND, description = "No such playlist or entry", body = ErrorResponse)
    )
)]
async fn move_entry(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams((id, entry_id)): PathParams<(Uuid, Uuid)>,
    JsonBody(input): JsonBody<MovePlaylistEntryRequest>,
) -> Result<Details<PlaylistResponse>, HttpError> {
    let before = input
        .before_entry_id
        .map(|before| parse_id("beforeEntryId", &before))
        .transpose()?;
    let moved = state
        .playlists
        .move_entry(actor.user_id, id, entry_id, before)
        .await?;
    Ok(details(moved))
}

#[utoipa::path(
    delete,
    path = "/playlists/{id}/entries/{entry_id}",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path), ("entry_id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Removed"),
        (status = NOT_FOUND, description = "No such playlist or entry", body = ErrorResponse)
    )
)]
async fn remove(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams((id, entry_id)): PathParams<(Uuid, Uuid)>,
) -> Result<StatusCode, HttpError> {
    state.playlists.remove(actor.user_id, id, entry_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The playlist as an M3U file. Its paths are relative to the music folder: saved in that
/// folder, or in a copy of it, it plays anywhere.
#[utoipa::path(
    get,
    path = "/playlists/{id}/m3u",
    tag = "playlists",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The file", content_type = "audio/x-mpegurl", body = String),
        (status = NOT_FOUND, description = "No such playlist of the caller", body = ErrorResponse)
    )
)]
async fn export(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Response, HttpError> {
    let (playlist, text) = state.playlists.export(actor.user_id, id).await?;
    let headers = [
        (
            CONTENT_TYPE,
            HeaderValue::from_static("audio/x-mpegurl; charset=utf-8"),
        ),
        (
            CONTENT_DISPOSITION,
            attachment(&format!("{}.m3u8", playlist.name))?,
        ),
    ];
    Ok((headers, text).into_response())
}
