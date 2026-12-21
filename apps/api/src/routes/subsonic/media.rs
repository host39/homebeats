use axum::extract::Request;
use axum::http::header::{CACHE_CONTROL, CONTENT_DISPOSITION, CONTENT_TYPE};
use axum::response::{IntoResponse, Response};
use homebeats_core::{AlbumQuery, PaginationOptions, Track};
use homebeats_media::{THUMBNAIL_SIZES, thumbnail};

use crate::helpers::download::attachment;
use crate::routes::library::send;
use crate::routes::subsonic::Call;
use crate::routes::subsonic::answer::Failure;
use crate::routes::subsonic::parameters::Item;

/// Sends the original file. The server does not transcode, so a wanted format or bit rate is
/// left unanswered, which the protocol allows.
pub async fn stream(call: &Call, request: Request) -> Result<Response, Failure> {
    let track = track(call).await?;
    file(call, &track, request).await
}

pub async fn download(call: &Call, request: Request) -> Result<Response, Failure> {
    let track = track(call).await?;
    let mut response = file(call, &track, request).await?;
    let disposition = attachment(track.path.file_name())?;
    response
        .headers_mut()
        .insert(CONTENT_DISPOSITION, disposition);
    Ok(response)
}

async fn track(call: &Call) -> Result<Track, Failure> {
    let id = call.parameters.track("id")?;
    Ok(call.state.library.track(id).await?)
}

async fn file(call: &Call, track: &Track, request: Request) -> Result<Response, Failure> {
    Ok(send(&call.state, track, request).await?)
}

pub async fn cover_art(call: &Call) -> Result<Response, Failure> {
    let edits = &call.state.edits;
    let artwork = match call.parameters.item("id")? {
        Item::Track(id) => edits.artwork(id).await?,
        Item::Album(id) => edits.album_artwork(id).await?,
        Item::Artist(id) => {
            let query = AlbumQuery {
                artist_id: Some(id),
                page: PaginationOptions {
                    limit: 1,
                    offset: 0,
                },
                ..AlbumQuery::default()
            };
            match call.state.library.albums(&query).await?.items.first() {
                Some(album) => edits.album_artwork(album.id).await?,
                None => None,
            }
        }
        Item::Playlist(id) => {
            let owner = call.actor.user_id;
            let entries = call.state.playlists.entries(owner, id).await?;
            match entries.first() {
                Some(entry) => edits.artwork(entry.track.id).await?,
                None => None,
            }
        }
    };
    let mut artwork = artwork.ok_or_else(Failure::not_found)?;
    if call.parameters.get("size").is_some() {
        let (least, most) = THUMBNAIL_SIZES.into_inner();
        let size = call.parameters.number("size", most)?.clamp(least, most);
        artwork = thumbnail(artwork, size).await?;
    }
    let headers = [
        (CONTENT_TYPE, artwork.format().content_type()),
        (CACHE_CONTROL, "private, max-age=300"),
    ];
    Ok((headers, artwork.into_bytes()).into_response())
}
