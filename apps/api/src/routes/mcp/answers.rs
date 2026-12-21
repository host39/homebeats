//! What the tools answer: only what helps an assistant choose, because it reads every word.

use homebeats_core::{Album, DomainError, Genre, PaginatedResult, Playlist, PlaylistEntry, Track};
use rmcp::model::{CallToolResult, ContentBlock};
use serde::Serialize;
use serde_json::{Value, json};

pub fn answer(result: Result<Value, DomainError>) -> CallToolResult {
    match result {
        Ok(value) => CallToolResult::success(vec![ContentBlock::text(value.to_string())]),
        Err(DomainError::Internal { key, source }) => {
            tracing::error!(key, source = ?source, "api.mcp.tool.failed");
            failure("The server had a problem. Try again later.".to_owned())
        }
        Err(error) => failure(error.to_string()),
    }
}

fn failure(message: String) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(message)])
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TrackAnswer<'a> {
    id: String,
    title: &'a str,
    artist: &'a str,
    album: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    genre: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    year: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    track_number: Option<u32>,
    seconds: u64,
}

pub fn track(track: &Track) -> Value {
    json!(TrackAnswer {
        id: track.id.to_string(),
        title: &track.title,
        artist: track.tags.artist_name(),
        album: track.tags.album_title(),
        genre: track.tags.genre.as_deref(),
        year: track.tags.year,
        track_number: track.tags.track_number,
        seconds: track.properties.duration_ms / 1000,
    })
}

pub fn album(album: &Album) -> Value {
    json!({
        "id": album.id,
        "title": album.title,
        "artist": album.artist,
        "genre": album.genre,
        "year": album.year,
        "trackCount": album.track_count,
        "seconds": album.duration_ms / 1000,
    })
}

pub fn genre(genre: &Genre) -> Value {
    json!({"name": genre.name, "trackCount": genre.track_count})
}

pub fn list<T>(page: &PaginatedResult<T>, item: impl Fn(&T) -> Value) -> Value {
    let items: Vec<Value> = page.items.iter().map(item).collect();
    json!({"total": page.total, "items": items})
}

pub fn playlist(playlist: &Playlist) -> Value {
    json!({
        "id": playlist.id,
        "name": playlist.name,
        "trackCount": playlist.track_count,
        "seconds": playlist.duration_ms / 1000,
    })
}

pub fn entry(entry: &PlaylistEntry) -> Value {
    json!({"entryId": entry.id, "track": track(&entry.track)})
}
