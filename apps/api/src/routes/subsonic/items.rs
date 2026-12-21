//! Artists, albums, and tracks as the protocol describes them.

use homebeats_core::{Album, Artist, Track};

use crate::routes::library::serializer::time;
use crate::routes::subsonic::answer::Element;
use crate::routes::subsonic::parameters::Item;

/// The protocol counts whole seconds. Rounding up keeps players from stopping early.
pub fn seconds(duration_ms: u64) -> u64 {
    duration_ms.div_ceil(1000)
}

pub fn artist(artist: &Artist) -> Element {
    let id = Item::Artist(artist.id).text();
    Element::new()
        .set("id", id.as_str())
        .set("name", artist.name.as_str())
        .set("coverArt", id.as_str())
        .set("albumCount", artist.album_count)
}

pub fn album(album: &Album) -> Element {
    let id = Item::Album(album.id).text();
    Element::new()
        .set("id", id.as_str())
        .set("name", album.title.as_str())
        .set("artist", album.artist.as_str())
        .set("artistId", Item::Artist(album.artist_id).text())
        .set("coverArt", id.as_str())
        .set("songCount", album.track_count)
        .set("duration", seconds(album.duration_ms))
        .set("created", time(album.added_at))
        .maybe("year", album.year)
        .maybe("genre", album.genre.as_deref())
}

/// An album as a folder, for the calls that browse folders.
pub fn album_folder(folder: &Album) -> Element {
    album(folder)
        .set("parent", Item::Artist(folder.artist_id).text())
        .set("isDir", true)
        .set("title", folder.title.as_str())
        .set("album", folder.title.as_str())
}

pub fn song(track: &Track) -> Element {
    let album = Item::Album(track.album_id).text();
    let properties = &track.properties;
    Element::new()
        .set("id", Item::Track(track.id).text())
        .set("parent", album.as_str())
        .set("isDir", false)
        .set("title", track.title.as_str())
        .set("album", track.tags.album_title())
        .set("artist", track.tags.artist_name())
        .maybe("track", track.tags.track_number)
        .maybe("year", track.tags.year)
        .maybe("genre", track.tags.genre.as_deref())
        // Players keep one image for each id, so a whole album shares its cover.
        .set("coverArt", album.as_str())
        .set("size", track.size)
        .set("contentType", properties.format.content_type())
        .set(
            "suffix",
            track
                .path
                .file_name()
                .rsplit_once('.')
                .map_or("", |(_, suffix)| suffix),
        )
        .set("duration", seconds(properties.duration_ms))
        .maybe("bitRate", properties.bitrate_kbps)
        .maybe("samplingRate", properties.sample_rate)
        .maybe("channelCount", properties.channels)
        .set("path", track.path.as_str())
        .maybe("discNumber", track.tags.disc_number)
        .set("created", time(track.added_at))
        .set("albumId", album.as_str())
        .set("artistId", Item::Artist(track.artist_id).text())
        .set("type", "music")
        .set("mediaType", "song")
        .set("isVideo", false)
}
