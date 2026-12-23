use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use homebeats_contracts::{
    AlbumOrder, AlbumResponse, ArtistResponse, ChangesResponse, DetailsResponse, ErrorResponse,
    FolderResponse, GenreResponse, LibraryResponse, ListAlbumsQuery, ListArtistsQuery,
    ListChangesQuery, ListFoldersQuery, ListResponse, ListTracksQuery, ScanResponse, SearchQuery,
    SearchResponse, TrackOrder, TrackResponse,
};
use homebeats_core::{
    AlbumQuery, AlbumSort, ArtistQuery, AudioFormat, DomainError, MAX_PAGE_SIZE, ScanService,
    TrackQuery, TrackSort, search_terms,
};
use homebeats_middleware::{HttpError, PathParams, QueryParams};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::helpers::library::scan;
use crate::routes::library::{edit, limited, lookup, lyrics, optional_id, page, serializer};

const DEFAULT_SEARCH_RESULTS: u32 = 20;
const MAX_SEARCH_RESULTS: u32 = 100;

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(library))
        .routes(routes!(start_scan))
        .routes(routes!(artists))
        .routes(routes!(artist))
        .routes(routes!(albums))
        .routes(routes!(album))
        .routes(routes!(changes))
        .routes(routes!(tracks))
        .routes(routes!(track, delete_track))
        .routes(routes!(genres))
        .merge(edit::router())
        .merge(lookup::router())
        .merge(lyrics::router())
        .routes(routes!(folders))
        .routes(routes!(search))
}

#[utoipa::path(
    get,
    path = "/library",
    tag = "library",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Library totals and scan state", body = DetailsResponse<LibraryResponse>))
)]
async fn library(
    State(state): State<AppState>,
) -> Result<Json<DetailsResponse<LibraryResponse>>, HttpError> {
    let summary = state.library.summary().await?;
    Ok(Json(DetailsResponse {
        data: serializer::library(summary, state.scans.status(), state.imports.is_available()),
    }))
}

/// Starts a scan of the music folder. While one runs, answers with its state.
#[utoipa::path(
    post,
    path = "/library/scan",
    tag = "library",
    security(("bearerAuth" = [])),
    responses(
        (status = ACCEPTED, description = "The scan runs", body = DetailsResponse<ScanResponse>),
        (status = FORBIDDEN, description = "The caller is no manager", body = ErrorResponse)
    )
)]
async fn start_scan(
    State(state): State<AppState>,
    Caller(actor): Caller,
) -> Result<(StatusCode, Json<DetailsResponse<ScanResponse>>), HttpError> {
    ScanService::authorize(actor)?;
    let scans = Arc::clone(&state.scans);
    tokio::spawn(async move { scan(&scans).await });
    let mut data = serializer::scan(state.scans.status());
    data.running = true;
    Ok((StatusCode::ACCEPTED, Json(DetailsResponse { data })))
}

/// Album artists by name, `The` ignored.
#[utoipa::path(
    get,
    path = "/artists",
    tag = "library",
    security(("bearerAuth" = [])),
    params(ListArtistsQuery),
    responses((status = OK, description = "A page of artists", body = ListResponse<ArtistResponse>))
)]
async fn artists(
    State(state): State<AppState>,
    QueryParams(query): QueryParams<ListArtistsQuery>,
) -> Result<Json<ListResponse<ArtistResponse>>, HttpError> {
    let query = ArtistQuery {
        terms: search_terms(query.search.as_deref().unwrap_or_default()),
        page: page(query.limit, query.offset)?,
    };
    let artists = state.library.artists(&query).await?;
    Ok(Json(serializer::list(artists, serializer::artist)))
}

#[utoipa::path(
    get,
    path = "/artists/{id}",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The artist", body = DetailsResponse<ArtistResponse>),
        (status = NOT_FOUND, description = "No such artist", body = ErrorResponse)
    )
)]
async fn artist(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<ArtistResponse>>, HttpError> {
    let artist = state.library.artist(id).await?;
    Ok(Json(DetailsResponse {
        data: serializer::artist(artist),
    }))
}

#[utoipa::path(
    get,
    path = "/albums",
    tag = "library",
    security(("bearerAuth" = [])),
    params(ListAlbumsQuery),
    responses((status = OK, description = "A page of albums", body = ListResponse<AlbumResponse>))
)]
async fn albums(
    State(state): State<AppState>,
    QueryParams(query): QueryParams<ListAlbumsQuery>,
) -> Result<Json<ListResponse<AlbumResponse>>, HttpError> {
    let query = AlbumQuery {
        terms: search_terms(query.search.as_deref().unwrap_or_default()),
        artist_id: optional_id("artistId", query.artist_id.as_deref())?,
        genre: query.genre,
        years: query.year.map(|year| (year, year)),
        sort: match query.order {
            AlbumOrder::Title => AlbumSort::Title,
            AlbumOrder::Artist => AlbumSort::Artist,
            AlbumOrder::Added => AlbumSort::Added,
            AlbumOrder::Year => AlbumSort::Year,
            AlbumOrder::Random => AlbumSort::Random,
        },
        page: page(query.limit, query.offset)?,
    };
    let albums = state.library.albums(&query).await?;
    Ok(Json(serializer::list(albums, serializer::album)))
}

#[utoipa::path(
    get,
    path = "/albums/{id}",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The album", body = DetailsResponse<AlbumResponse>),
        (status = NOT_FOUND, description = "No such album", body = ErrorResponse)
    )
)]
async fn album(
    State(state): State<AppState>,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<AlbumResponse>>, HttpError> {
    let album = state.library.album(id).await?;
    Ok(Json(DetailsResponse {
        data: serializer::album(album),
    }))
}

/// For clients that keep a copy of the library.
#[utoipa::path(
    get,
    path = "/changes",
    tag = "library",
    security(("bearerAuth" = [])),
    params(ListChangesQuery),
    responses(
        (status = OK, description = "The next changes in order", body = DetailsResponse<ChangesResponse>),
        (status = BAD_REQUEST, description = "Not a cursor", body = ErrorResponse)
    )
)]
async fn changes(
    State(state): State<AppState>,
    Caller(actor): Caller,
    QueryParams(query): QueryParams<ListChangesQuery>,
) -> Result<Json<DetailsResponse<ChangesResponse>>, HttpError> {
    let since = query.since.as_deref().map(str::parse).transpose()?;
    let limit = limited(query.limit, MAX_PAGE_SIZE, MAX_PAGE_SIZE)?;
    let changes = state.library.changes(since, limit).await?;
    Ok(Json(DetailsResponse {
        data: serializer::changes(actor, changes),
    }))
}

fn format(extension: &str) -> Result<AudioFormat, DomainError> {
    AudioFormat::parse_extension(extension)
        .ok_or_else(|| DomainError::validation("No such format.").with_field("format"))
}

#[utoipa::path(
    get,
    path = "/tracks",
    tag = "library",
    security(("bearerAuth" = [])),
    params(ListTracksQuery),
    responses((status = OK, description = "A page of tracks", body = ListResponse<TrackResponse>))
)]
async fn tracks(
    State(state): State<AppState>,
    Caller(actor): Caller,
    QueryParams(query): QueryParams<ListTracksQuery>,
) -> Result<Json<ListResponse<TrackResponse>>, HttpError> {
    let query = TrackQuery {
        terms: search_terms(query.search.as_deref().unwrap_or_default()),
        album_id: optional_id("albumId", query.album_id.as_deref())?,
        artist_id: optional_id("artistId", query.artist_id.as_deref())?,
        genre: query.genre,
        years: None,
        folder: query.folder,
        format: query.format.as_deref().map(format).transpose()?,
        sort: match query.order {
            TrackOrder::Album => TrackSort::Album,
            TrackOrder::Title => TrackSort::Title,
            TrackOrder::Added => TrackSort::Added,
            TrackOrder::Random => TrackSort::Random,
        },
        page: page(query.limit, query.offset)?,
    };
    let tracks = state.library.tracks(&query).await?;
    Ok(Json(serializer::list(tracks, |track| {
        serializer::track(actor, track)
    })))
}

#[utoipa::path(
    get,
    path = "/tracks/{id}",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = OK, description = "The track", body = DetailsResponse<TrackResponse>),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn track(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<Json<DetailsResponse<TrackResponse>>, HttpError> {
    let track = state.library.track(id).await?;
    Ok(Json(DetailsResponse {
        data: serializer::track(actor, track),
    }))
}

/// Deletes the track and its file. For managers and the person who uploaded it.
#[utoipa::path(
    delete,
    path = "/tracks/{id}",
    tag = "library",
    security(("bearerAuth" = [])),
    params(("id" = String, Path)),
    responses(
        (status = NO_CONTENT, description = "Deleted"),
        (status = FORBIDDEN, description = "Not the caller's upload", body = ErrorResponse),
        (status = NOT_FOUND, description = "No such track", body = ErrorResponse)
    )
)]
async fn delete_track(
    State(state): State<AppState>,
    Caller(actor): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.library.delete(actor, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/genres",
    tag = "library",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "Every genre", body = ListResponse<GenreResponse>))
)]
async fn genres(
    State(state): State<AppState>,
) -> Result<Json<ListResponse<GenreResponse>>, HttpError> {
    let genres = state.library.genres().await?;
    Ok(Json(serializer::whole(genres, serializer::genre)))
}

#[utoipa::path(
    get,
    path = "/folders",
    tag = "library",
    security(("bearerAuth" = [])),
    params(ListFoldersQuery),
    responses((status = OK, description = "The folders below the parent", body = ListResponse<FolderResponse>))
)]
async fn folders(
    State(state): State<AppState>,
    QueryParams(query): QueryParams<ListFoldersQuery>,
) -> Result<Json<ListResponse<FolderResponse>>, HttpError> {
    let folders = state.library.folders(&query.parent).await?;
    Ok(Json(serializer::whole(folders, serializer::folder)))
}

/// Artists, albums, tracks, and folders that contain every word, and lyrics with the phrase,
/// ignoring case and accents.
#[utoipa::path(
    get,
    path = "/search",
    tag = "library",
    security(("bearerAuth" = [])),
    params(SearchQuery),
    responses((status = OK, description = "The best matches of each kind", body = DetailsResponse<SearchResponse>))
)]
async fn search(
    State(state): State<AppState>,
    Caller(actor): Caller,
    QueryParams(query): QueryParams<SearchQuery>,
) -> Result<Json<DetailsResponse<SearchResponse>>, HttpError> {
    let limit = limited(query.limit, DEFAULT_SEARCH_RESULTS, MAX_SEARCH_RESULTS)?;
    let results = state.library.search(&query.query, limit).await?;
    Ok(Json(DetailsResponse {
        data: serializer::search(actor, results),
    }))
}
