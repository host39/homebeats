//! Answers the server's reading routes from the device, with what plays without a connection.

use std::fs;
use std::sync::Arc;

use axum::extract::State;
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use homebeats_contracts::{
    AlbumResponse, ArtistResponse, ArtworkQuery, DetailsResponse, FolderResponse, LibraryResponse,
    ListAlbumsQuery, ListArtistsQuery, ListFoldersQuery, ListResponse, ListTracksQuery,
    LyricLineResponse, LyricsMatchResponse, LyricsResponse, PlaylistEntryResponse,
    PlaylistResponse, ScanResponse, SearchQuery, SearchResponse, TrackOrder, TrackResponse,
};
use homebeats_core::{DEFAULT_PAGE_SIZE, DomainError, Lyrics, fold};
use homebeats_media::{read_artwork, thumbnail};
use homebeats_middleware::{HttpError, PathParams, QueryParams};
use homebeats_offline::{OfflineLibrary, StoredPlaylist};
use tokio::task::spawn_blocking;

use crate::catalog::Catalog;

type Library = State<Arc<OfflineLibrary>>;
type Details<T> = Result<Json<DetailsResponse<T>>, HttpError>;

const DEFAULT_SEARCH_LIMIT: u32 = 20;

pub fn router(library: Arc<OfflineLibrary>) -> Router {
    Router::new()
        .route("/library", get(summary))
        .route("/tracks", get(tracks))
        .route("/tracks/{id}", get(track))
        .route("/tracks/{id}/lyrics", get(lyrics))
        .route("/tracks/{id}/artwork", get(track_artwork))
        .route("/albums", get(albums))
        .route("/albums/{id}", get(album))
        .route("/albums/{id}/artwork", get(album_artwork))
        .route("/artists", get(artists))
        .route("/artists/{id}", get(artist))
        .route("/folders", get(folders))
        .route("/search", get(search))
        .route("/playlists", get(playlists))
        .route("/playlists/{id}", get(playlist))
        .route("/playlists/{id}/entries", get(entries))
        .fallback(|| async { crate::proxy::offline() })
        .with_state(library)
}

fn catalog(library: &OfflineLibrary) -> Catalog {
    let mut tracks = library.ready();
    for track in &mut tracks {
        // Edits need the server.
        track.changeable = false;
    }
    Catalog::new(tracks)
}

fn page<T>(items: Vec<T>, limit: Option<u32>, offset: Option<u32>) -> Json<ListResponse<T>> {
    let total = items.len() as u64;
    let items = items
        .into_iter()
        .skip(offset.unwrap_or_default() as usize)
        .take(limit.unwrap_or(DEFAULT_PAGE_SIZE) as usize)
        .collect();
    Json(ListResponse { items, total })
}

fn all<T>(items: Vec<T>) -> Json<ListResponse<T>> {
    let total = items.len() as u64;
    Json(ListResponse { items, total })
}

fn found<T>(data: Option<T>, kind: &'static str, id: &str) -> Details<T> {
    let data = data.ok_or_else(|| DomainError::not_found(kind, id))?;
    Ok(Json(DetailsResponse { data }))
}

async fn summary(State(library): Library) -> Json<DetailsResponse<LibraryResponse>> {
    let catalog = catalog(&library);
    let tracks = catalog.tracks(&ListTracksQuery::default());
    let data = LibraryResponse {
        artist_count: catalog.artists(&ListArtistsQuery::default()).len() as u64,
        album_count: catalog.albums(&ListAlbumsQuery::default()).len() as u64,
        track_count: tracks.len() as u64,
        duration_ms: tracks.iter().map(|track| track.duration_ms).sum(),
        size: tracks.iter().map(|track| track.size).sum(),
        years: catalog.years(),
        formats: catalog.formats(),
        scan: ScanResponse {
            running: false,
            finished_at: None,
            problem: None,
            added: 0,
            updated: 0,
            moved: 0,
            missing: 0,
            unreadable: 0,
        },
        imports_available: false,
    };
    Json(DetailsResponse { data })
}

async fn tracks(
    State(library): Library,
    QueryParams(query): QueryParams<ListTracksQuery>,
) -> Json<ListResponse<TrackResponse>> {
    page(catalog(&library).tracks(&query), query.limit, query.offset)
}

async fn track(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Details<TrackResponse> {
    found(library.track(&id), "Track", &id)
}

async fn albums(
    State(library): Library,
    QueryParams(query): QueryParams<ListAlbumsQuery>,
) -> Json<ListResponse<AlbumResponse>> {
    page(catalog(&library).albums(&query), query.limit, query.offset)
}

async fn album(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Details<AlbumResponse> {
    let mut albums = catalog(&library)
        .albums(&ListAlbumsQuery::default())
        .into_iter();
    found(albums.find(|album| album.id == id), "Album", &id)
}

async fn artists(
    State(library): Library,
    QueryParams(query): QueryParams<ListArtistsQuery>,
) -> Json<ListResponse<ArtistResponse>> {
    page(catalog(&library).artists(&query), query.limit, query.offset)
}

async fn artist(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Details<ArtistResponse> {
    found(catalog(&library).artist(&id), "Artist", &id)
}

async fn folders(
    State(library): Library,
    QueryParams(query): QueryParams<ListFoldersQuery>,
) -> Json<ListResponse<FolderResponse>> {
    all(catalog(&library).folders(&query.parent))
}

async fn search(
    State(library): Library,
    QueryParams(query): QueryParams<SearchQuery>,
) -> Json<DetailsResponse<SearchResponse>> {
    let limit = query.limit.unwrap_or(DEFAULT_SEARCH_LIMIT) as usize;
    let mut data = catalog(&library).search(&query.query, limit);
    let phrase = fold(&query.query);
    let found = spawn_blocking(move || lyrics_with(&library, &phrase, limit));
    data.lyrics = found.await.unwrap_or_default();
    Json(DetailsResponse { data })
}

/// Tracks whose lyrics file here holds the folded `phrase` within one line.
fn lyrics_with(library: &OfflineLibrary, phrase: &str, limit: usize) -> Vec<LyricsMatchResponse> {
    let tracks = catalog(library).tracks(&ListTracksQuery {
        order: TrackOrder::Title,
        ..ListTracksQuery::default()
    });
    let matches = tracks.into_iter().filter_map(|track| {
        let file = library.file(&track.id)?.with_extension("lrc");
        let lyrics = Lyrics::parse(&fs::read_to_string(file).ok()?).ok()?;
        let mut lines = lyrics.lines().iter();
        let line = lines.find(|line| fold(&line.text).contains(phrase))?;
        let line = line.text.clone();
        Some(LyricsMatchResponse { track, line })
    });
    matches.take(limit).collect()
}

/// The playlist with the tracks that are here.
fn playable(
    library: &OfflineLibrary,
    playlist: StoredPlaylist,
) -> (PlaylistResponse, Vec<PlaylistEntryResponse>) {
    let entries: Vec<_> = playlist
        .entries
        .into_iter()
        .filter(|entry| library.file(&entry.track_id).is_some())
        .filter_map(|entry| {
            let track = library.track(&entry.track_id)?;
            Some(PlaylistEntryResponse {
                id: entry.id,
                track,
            })
        })
        .collect();
    let about = PlaylistResponse {
        track_count: entries.len() as u64,
        duration_ms: entries.iter().map(|entry| entry.track.duration_ms).sum(),
        ..playlist.about
    };
    (about, entries)
}

fn find(library: &OfflineLibrary, id: &str) -> Result<StoredPlaylist, HttpError> {
    let mut playlists = library.playlists().into_iter();
    let playlist = playlists.find(|playlist| playlist.about.id == id);
    Ok(playlist.ok_or_else(|| DomainError::not_found("Playlist", id))?)
}

async fn playlists(State(library): Library) -> Json<ListResponse<PlaylistResponse>> {
    let stored = library.playlists().into_iter();
    all(stored
        .map(|playlist| playable(&library, playlist).0)
        .collect())
}

async fn playlist(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Details<PlaylistResponse> {
    let data = playable(&library, find(&library, &id)?).0;
    Ok(Json(DetailsResponse { data }))
}

async fn entries(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Result<Json<ListResponse<PlaylistEntryResponse>>, HttpError> {
    Ok(all(playable(&library, find(&library, &id)?).1))
}

async fn lyrics(
    State(library): Library,
    PathParams(id): PathParams<String>,
) -> Details<Option<LyricsResponse>> {
    let file = library.file(&id).map(|file| file.with_extension("lrc"));
    let text = match file {
        Some(file) => tokio::fs::read_to_string(file).await.ok(),
        None => None,
    };
    let lyrics = text.and_then(|text| Lyrics::parse(&text).ok());
    let data = lyrics.map(|lyrics| LyricsResponse {
        synced: lyrics.is_synced(),
        lines: lyrics
            .lines()
            .iter()
            .map(|line| LyricLineResponse {
                start_ms: line.start_ms,
                text: line.text.clone(),
            })
            .collect(),
        text: lyrics.text().to_owned(),
    });
    Ok(Json(DetailsResponse { data }))
}

async fn track_artwork(
    State(library): Library,
    PathParams(id): PathParams<String>,
    QueryParams(query): QueryParams<ArtworkQuery>,
) -> Result<Response, HttpError> {
    artwork(&library, &[id], query).await
}

async fn album_artwork(
    State(library): Library,
    PathParams(id): PathParams<String>,
    QueryParams(query): QueryParams<ArtworkQuery>,
) -> Result<Response, HttpError> {
    let tracks = catalog(&library).tracks(&ListTracksQuery {
        album_id: Some(id),
        ..ListTracksQuery::default()
    });
    let ids: Vec<String> = tracks.into_iter().map(|track| track.id).collect();
    artwork(&library, &ids, query).await
}

/// The first cover in the files of `tracks`.
async fn artwork(
    library: &OfflineLibrary,
    tracks: &[String],
    query: ArtworkQuery,
) -> Result<Response, HttpError> {
    for id in tracks {
        let Some(file) = library.file(id) else {
            continue;
        };
        let Ok(Some(mut artwork)) = read_artwork(file, true).await else {
            continue;
        };
        if let Some(size) = query.size {
            artwork = thumbnail(artwork, size).await?;
        }
        let content_type = artwork.format().content_type();
        return Ok(([(CONTENT_TYPE, content_type)], artwork.into_bytes()).into_response());
    }
    Err(DomainError::not_found("Artwork", tracks.join(", ")).into())
}
