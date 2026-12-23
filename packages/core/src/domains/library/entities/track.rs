use std::collections::BTreeMap;

use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::library::entities::audio::{AudioFile, AudioFormat, AudioProperties};
use crate::domains::library::entities::search_text::fold;
use crate::domains::library::entities::track_path::TrackPath;
use crate::shared::types::{Actor, UserId};

pub const UNKNOWN_ARTIST: &str = "Unknown Artist";
pub const UNKNOWN_ALBUM: &str = "Unknown Album";
pub const VARIOUS_ARTISTS: &str = "Various Artists";

/// The tags of one audio file, as they stand in the file.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct TrackTags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub compilation: bool,
}

impl TrackTags {
    pub fn artist_name(&self) -> &str {
        self.artist
            .as_deref()
            .or(self.album_artist.as_deref())
            .unwrap_or(UNKNOWN_ARTIST)
    }

    /// The artist the album is filed under.
    pub fn album_artist_name(&self) -> &str {
        match &self.album_artist {
            Some(artist) => artist,
            None if self.compilation => VARIOUS_ARTISTS,
            None => self.artist_name(),
        }
    }

    pub fn album_title(&self) -> &str {
        self.album.as_deref().unwrap_or(UNKNOWN_ALBUM)
    }
}

/// A playable track of the library.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Track {
    pub id: Uuid,
    pub album_id: Uuid,
    pub artist_id: Uuid,
    /// The title tag, or the file name without one.
    pub title: String,
    pub tags: TrackTags,
    pub properties: AudioProperties,
    pub path: TrackPath,
    pub fingerprint: String,
    pub size: u64,
    pub added_at: Timestamp,
    pub modified_at: Timestamp,
    pub uploaded_by: Option<UserId>,
}

impl Track {
    /// The index entry for `file` at `path`. The repository assigns the album and the artist.
    pub fn indexed(
        id: Uuid,
        path: TrackPath,
        file: AudioFile,
        added_at: Timestamp,
        uploaded_by: Option<UserId>,
    ) -> Self {
        let title = file.tags.title.clone();
        Self {
            id,
            album_id: Uuid::nil(),
            artist_id: Uuid::nil(),
            title: title.unwrap_or_else(|| path.stem().to_owned()),
            tags: file.tags,
            properties: file.properties,
            path,
            fingerprint: file.fingerprint,
            size: file.size,
            added_at,
            modified_at: file.modified_at,
            uploaded_by,
        }
    }

    /// Whether `actor` may change or delete the track.
    pub fn changeable_by(&self, actor: Actor) -> bool {
        actor.manages_library || self.uploaded_by == Some(actor.user_id)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Album {
    pub id: Uuid,
    pub artist_id: Uuid,
    pub title: String,
    pub artist: String,
    pub genre: Option<String>,
    pub year: Option<u16>,
    pub track_count: u64,
    pub duration_ms: u64,
    pub added_at: Timestamp,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Artist {
    pub id: Uuid,
    pub name: String,
    pub album_count: u64,
    /// Tracks on the artist's own albums.
    pub track_count: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Genre {
    pub name: String,
    pub album_count: u64,
    pub track_count: u64,
}

/// A folder below the music folder.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Folder {
    pub name: String,
    pub path: String,
    /// Tracks in the folder and everything below it.
    pub track_count: u64,
}

/// A track whose lyrics hold the words of a search, and the line they are in.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LyricsMatch {
    pub track: Track,
    pub line: String,
}

/// Folders whose own name contains every word, by name, from the track count of each folder that
/// holds tracks.
pub fn folders_named<'a>(
    counts: impl IntoIterator<Item = (&'a str, u64)>,
    terms: &[String],
    limit: usize,
) -> Vec<Folder> {
    let mut folders: BTreeMap<(String, &str), u64> = BTreeMap::new();
    for (folder, count) in counts {
        let ends = folder.match_indices('/').map(|(end, _)| end);
        for end in ends.chain([folder.len()]) {
            let path = &folder[..end];
            let name = fold(path.rsplit('/').next().unwrap_or(path));
            if !name.is_empty() && terms.iter().all(|term| name.contains(term)) {
                *folders.entry((name, path)).or_default() += count;
            }
        }
    }
    let named = folders.into_iter().take(limit);
    named
        .map(|((_, path), track_count)| Folder {
            name: path.rsplit('/').next().unwrap_or(path).to_owned(),
            path: path.to_owned(),
            track_count,
        })
        .collect()
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct LibrarySummary {
    pub artist_count: u64,
    pub album_count: u64,
    pub track_count: u64,
    pub duration_ms: u64,
    pub size: u64,
    /// Years of the albums, newest first.
    pub years: Vec<u16>,
    /// Formats of the tracks, by extension.
    pub formats: Vec<AudioFormat>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_fall_back_in_order() {
        let empty = TrackTags::default();
        assert_eq!(empty.artist_name(), UNKNOWN_ARTIST);
        assert_eq!(empty.album_artist_name(), UNKNOWN_ARTIST);
        assert_eq!(empty.album_title(), UNKNOWN_ALBUM);

        let tags = TrackTags {
            artist: Some("Guest".to_owned()),
            compilation: true,
            ..TrackTags::default()
        };
        assert_eq!(tags.artist_name(), "Guest");
        assert_eq!(tags.album_artist_name(), VARIOUS_ARTISTS);
    }

    #[test]
    fn finds_folders_by_their_own_name() {
        let counts = [
            ("Björk/Live", 2),
            ("Björk", 1),
            ("Other/Live at Home", 4),
            ("", 9),
        ];
        let find = |term: &str, limit| {
            let folders = folders_named(counts, &[term.to_owned()], limit);
            let found = folders.into_iter();
            found
                .map(|folder| (folder.path, folder.track_count))
                .collect::<Vec<_>>()
        };
        assert_eq!(find("bjork", 9), [("Björk".to_owned(), 3)]);
        let live = [
            ("Björk/Live".to_owned(), 2),
            ("Other/Live at Home".to_owned(), 4),
        ];
        assert_eq!(find("live", 9), live);
        assert_eq!(find("live", 1), live[..1]);
    }
}
