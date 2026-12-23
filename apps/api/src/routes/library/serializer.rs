use homebeats_contracts::{
    AlbumResponse, ArtistResponse, ChangesResponse, EditedTracksResponse, FailedEditResponse,
    FolderResponse, GenreResponse, LibraryResponse, ListResponse, LyricLineResponse,
    LyricsMatchResponse, LyricsResponse, LyricsSuggestionResponse, ReleaseSuggestionResponse,
    ScanResponse, SearchResponse, TagSuggestionResponse, TrackResponse,
};
use homebeats_core::{
    Actor, Album, Artist, EditOutcome, Folder, Genre, LibraryChanges, LibrarySummary, Lyrics,
    LyricsSuggestion, PaginatedResult, ReleaseSuggestion, ScanStatus, SearchResults, TagSuggestion,
    Track,
};
use jiff::Timestamp;
use uuid::Uuid;

pub fn time(time: Timestamp) -> String {
    format!("{time:.3}")
}

pub fn list<T, R>(result: PaginatedResult<T>, serialize: impl Fn(T) -> R) -> ListResponse<R> {
    ListResponse {
        items: result.items.into_iter().map(serialize).collect(),
        total: result.total,
    }
}

/// A list that is always sent whole.
pub fn whole<T, R>(items: Vec<T>, serialize: impl Fn(T) -> R) -> ListResponse<R> {
    let total = u64::try_from(items.len()).unwrap_or(u64::MAX);
    list(PaginatedResult { items, total }, serialize)
}

pub fn lyrics(lyrics: &Lyrics) -> LyricsResponse {
    LyricsResponse {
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
    }
}

pub fn edited(actor: Actor, outcome: EditOutcome) -> EditedTracksResponse {
    EditedTracksResponse {
        tracks: outcome
            .tracks
            .into_iter()
            .map(|edited| track(actor, edited))
            .collect(),
        failed: outcome
            .failed
            .into_iter()
            .map(|failed| FailedEditResponse {
                track_id: failed.track_id.to_string(),
                message: failed.message,
            })
            .collect(),
    }
}

pub fn tag_suggestion(suggestion: TagSuggestion) -> TagSuggestionResponse {
    let tags = suggestion.tags;
    TagSuggestionResponse {
        title: tags.title,
        artist: tags.artist,
        album: tags.album,
        album_artist: tags.album_artist,
        genre: tags.genre,
        year: tags.year,
        track_number: tags.track_number,
        disc_number: tags.disc_number,
        compilation: tags.compilation,
        duration_ms: suggestion.duration_ms,
        release_id: suggestion.release_id.to_string(),
    }
}

pub fn release_suggestion(suggestion: ReleaseSuggestion) -> ReleaseSuggestionResponse {
    ReleaseSuggestionResponse {
        id: suggestion.id.to_string(),
        title: suggestion.title,
        artist: suggestion.artist,
        year: suggestion.year,
    }
}

pub fn lyrics_suggestion(suggestion: LyricsSuggestion) -> LyricsSuggestionResponse {
    LyricsSuggestionResponse {
        lyrics: lyrics(&suggestion.lyrics),
        title: suggestion.title,
        artist: suggestion.artist,
        album: suggestion.album,
        duration_ms: suggestion.duration_ms,
    }
}

pub fn library(
    summary: LibrarySummary,
    status: ScanStatus,
    imports_available: bool,
) -> LibraryResponse {
    LibraryResponse {
        artist_count: summary.artist_count,
        album_count: summary.album_count,
        track_count: summary.track_count,
        duration_ms: summary.duration_ms,
        size: summary.size,
        years: summary.years,
        formats: summary
            .formats
            .into_iter()
            .map(|format| format.extension().to_owned())
            .collect(),
        scan: scan(status),
        imports_available,
    }
}

pub fn scan(status: ScanStatus) -> ScanResponse {
    ScanResponse {
        running: status.running,
        finished_at: status.finished_at.map(time),
        problem: status.problem,
        added: status.report.added,
        updated: status.report.updated,
        moved: status.report.moved,
        missing: status.report.missing,
        unreadable: status.report.unreadable,
    }
}

pub fn artist(artist: Artist) -> ArtistResponse {
    ArtistResponse {
        id: artist.id.to_string(),
        name: artist.name,
        album_count: artist.album_count,
        track_count: artist.track_count,
    }
}

pub fn album(album: Album) -> AlbumResponse {
    AlbumResponse {
        id: album.id.to_string(),
        artist_id: album.artist_id.to_string(),
        title: album.title,
        artist: album.artist,
        genre: album.genre,
        year: album.year,
        track_count: album.track_count,
        duration_ms: album.duration_ms,
        added_at: time(album.added_at),
    }
}

pub fn track(actor: Actor, track: Track) -> TrackResponse {
    TrackResponse {
        id: track.id.to_string(),
        album_id: track.album_id.to_string(),
        artist_id: track.artist_id.to_string(),
        artist: track.tags.artist_name().to_owned(),
        album: track.tags.album_title().to_owned(),
        album_artist: track.tags.album_artist_name().to_owned(),
        changeable: track.changeable_by(actor),
        title: track.title,
        genre: track.tags.genre,
        year: track.tags.year,
        track_number: track.tags.track_number,
        disc_number: track.tags.disc_number,
        duration_ms: track.properties.duration_ms,
        content_type: track.properties.format.content_type().to_owned(),
        bitrate_kbps: track.properties.bitrate_kbps,
        sample_rate: track.properties.sample_rate,
        channels: track.properties.channels,
        bit_depth: track.properties.bit_depth,
        size: track.size,
        path: track.path.to_string(),
        added_at: time(track.added_at),
        modified_at: time(track.modified_at),
    }
}

pub fn changes(actor: Actor, changes: LibraryChanges) -> ChangesResponse {
    ChangesResponse {
        tracks: changes
            .tracks
            .into_iter()
            .map(|changed| track(actor, changed))
            .collect(),
        removed: changes.removed.iter().map(Uuid::to_string).collect(),
        cursor: changes.cursor.to_string(),
        more: changes.more,
        from_start: changes.from_start,
    }
}

pub fn genre(genre: Genre) -> GenreResponse {
    GenreResponse {
        name: genre.name,
        album_count: genre.album_count,
        track_count: genre.track_count,
    }
}

pub fn folder(folder: Folder) -> FolderResponse {
    FolderResponse {
        name: folder.name,
        path: folder.path,
        track_count: folder.track_count,
    }
}

pub fn search(actor: Actor, results: SearchResults) -> SearchResponse {
    SearchResponse {
        artists: results.artists.into_iter().map(artist).collect(),
        albums: results.albums.into_iter().map(album).collect(),
        tracks: results
            .tracks
            .into_iter()
            .map(|found| track(actor, found))
            .collect(),
        folders: results.folders.into_iter().map(folder).collect(),
        lyrics: results
            .lyrics
            .into_iter()
            .map(|found| LyricsMatchResponse {
                track: track(actor, found.track),
                line: found.line,
            })
            .collect(),
    }
}
