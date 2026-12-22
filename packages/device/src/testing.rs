use homebeats_contracts::TrackResponse;

/// A track in the server's folder `music/<album>`. The artist's id is `artist-<name>`.
pub fn track(id: &str, title: &str, artist: &str, album: &str) -> TrackResponse {
    TrackResponse {
        id: id.to_owned(),
        album_id: format!("album-{album}"),
        artist_id: format!("artist-{artist}"),
        title: title.to_owned(),
        artist: artist.to_owned(),
        album: album.to_owned(),
        album_artist: artist.to_owned(),
        genre: None,
        year: None,
        track_number: None,
        disc_number: None,
        duration_ms: 1000,
        content_type: "audio/wav".to_owned(),
        bitrate_kbps: None,
        sample_rate: None,
        channels: None,
        size: 0,
        path: format!("music/{album}/{title}.wav"),
        added_at: "2026-01-01T00:00:00Z".to_owned(),
        modified_at: "2026-01-01T00:00:00Z".to_owned(),
        changeable: true,
    }
}
