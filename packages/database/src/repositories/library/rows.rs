//! Database rows and their mapping to library entities.

use homebeats_core::{
    Album, Artist, AudioFormat, AudioProperties, DomainError, DomainResult, Folder, Genre,
    IndexedFile, Track, TrackPath, TrackTags, UserId,
};
use jiff_sqlx::Timestamp;
use uuid::Uuid;

/// Counts and sizes are never negative in the database.
pub fn unsigned(value: i64) -> u64 {
    u64::try_from(value).unwrap_or_default()
}

fn narrow<T: TryFrom<i32>>(value: Option<i32>) -> Option<T> {
    value.and_then(|value| T::try_from(value).ok())
}

#[derive(sqlx::FromRow)]
pub struct TrackRow {
    added_at: Timestamp,
    modified_at: Timestamp,
    duration_ms: i64,
    size: i64,
    bitrate_kbps: Option<i32>,
    sample_rate: Option<i32>,
    channels: Option<i32>,
    bit_depth: Option<i32>,
    year: Option<i32>,
    track_number: Option<i32>,
    disc_number: Option<i32>,
    id: Uuid,
    album_id: Uuid,
    artist_id: Uuid,
    uploaded_by: Option<Uuid>,
    compilation: bool,
    path: String,
    format: String,
    fingerprint: String,
    title: Option<String>,
    artist: Option<String>,
    album: Option<String>,
    album_artist: Option<String>,
    genre: Option<String>,
}

impl TryFrom<TrackRow> for Track {
    type Error = DomainError;

    fn try_from(row: TrackRow) -> DomainResult<Self> {
        let path = TrackPath::new(row.path)?;
        let format = AudioFormat::parse_extension(&row.format).ok_or_else(|| {
            DomainError::internal("database.tracks.format.unknown", row.format.clone())
        })?;
        Ok(Self {
            id: row.id,
            album_id: row.album_id,
            artist_id: row.artist_id,
            title: row.title.clone().unwrap_or_else(|| path.stem().to_owned()),
            tags: TrackTags {
                title: row.title,
                artist: row.artist,
                album: row.album,
                album_artist: row.album_artist,
                genre: row.genre,
                year: narrow(row.year),
                track_number: narrow(row.track_number),
                disc_number: narrow(row.disc_number),
                compilation: row.compilation,
            },
            properties: AudioProperties {
                format,
                duration_ms: unsigned(row.duration_ms),
                bitrate_kbps: narrow(row.bitrate_kbps),
                sample_rate: narrow(row.sample_rate),
                channels: narrow(row.channels),
                bit_depth: narrow(row.bit_depth),
            },
            path,
            fingerprint: row.fingerprint,
            size: unsigned(row.size),
            added_at: row.added_at.to_jiff(),
            modified_at: row.modified_at.to_jiff(),
            uploaded_by: row.uploaded_by.map(UserId),
        })
    }
}

#[derive(sqlx::FromRow)]
pub struct FileRow {
    added_at: Timestamp,
    modified_at: Timestamp,
    size: i64,
    id: Uuid,
    uploaded_by: Option<Uuid>,
    missing: bool,
    lyrics_modified_at: Option<Timestamp>,
    path: String,
    fingerprint: String,
}

impl TryFrom<FileRow> for IndexedFile {
    type Error = DomainError;

    fn try_from(row: FileRow) -> DomainResult<Self> {
        Ok(Self {
            id: row.id,
            path: TrackPath::new(row.path)?,
            size: unsigned(row.size),
            modified_at: row.modified_at.to_jiff(),
            lyrics_modified_at: row.lyrics_modified_at.map(Timestamp::to_jiff),
            fingerprint: row.fingerprint,
            added_at: row.added_at.to_jiff(),
            uploaded_by: row.uploaded_by.map(UserId),
            missing: row.missing,
        })
    }
}

#[derive(sqlx::FromRow)]
pub struct AlbumRow {
    added_at: Timestamp,
    track_count: i64,
    duration_ms: i64,
    year: Option<i32>,
    id: Uuid,
    artist_id: Uuid,
    title: String,
    artist: String,
    genre: Option<String>,
}

impl From<AlbumRow> for Album {
    fn from(row: AlbumRow) -> Self {
        Self {
            id: row.id,
            artist_id: row.artist_id,
            title: row.title,
            artist: row.artist,
            genre: row.genre,
            year: narrow(row.year),
            track_count: unsigned(row.track_count),
            duration_ms: unsigned(row.duration_ms),
            added_at: row.added_at.to_jiff(),
        }
    }
}

#[derive(sqlx::FromRow)]
pub struct ArtistRow {
    album_count: i64,
    track_count: i64,
    id: Uuid,
    name: String,
}

impl From<ArtistRow> for Artist {
    fn from(row: ArtistRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            album_count: unsigned(row.album_count),
            track_count: unsigned(row.track_count),
        }
    }
}

/// A track with the lines of its lyrics that were found.
#[derive(sqlx::FromRow)]
pub struct LyricsRow {
    #[sqlx(flatten)]
    pub track: TrackRow,
    pub lyrics: String,
    pub lyrics_text: String,
}

#[derive(sqlx::FromRow)]
pub struct GenreRow {
    album_count: i64,
    track_count: i64,
    name: String,
}

impl From<GenreRow> for Genre {
    fn from(row: GenreRow) -> Self {
        Self {
            name: row.name,
            album_count: unsigned(row.album_count),
            track_count: unsigned(row.track_count),
        }
    }
}

#[derive(sqlx::FromRow)]
pub struct FolderRow {
    track_count: i64,
    name: String,
}

impl FolderRow {
    pub fn below(self, parent: &str) -> Folder {
        let path = if parent.is_empty() {
            self.name.clone()
        } else {
            format!("{parent}/{}", self.name)
        };
        Folder {
            name: self.name,
            path,
            track_count: unsigned(self.track_count),
        }
    }
}
