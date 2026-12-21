//! Lyrics from LRCLIB.

use homebeats_core::{DomainResult, Lyrics, LyricsSuggestion, RecordingQuery};
use serde::Deserialize;

use crate::client::Client;

const MAX_SUGGESTIONS: usize = 10;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    track_name: String,
    artist_name: String,
    album_name: Option<String>,
    /// Seconds.
    duration: Option<f64>,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}

impl Record {
    fn suggestion(self) -> Option<LyricsSuggestion> {
        let text = [self.synced_lyrics, self.plain_lyrics];
        let lyrics = text
            .iter()
            .flatten()
            .find_map(|text| Lyrics::parse(text).ok())?;
        let duration = self
            .duration
            .and_then(|seconds| std::time::Duration::try_from_secs_f64(seconds).ok());
        Some(LyricsSuggestion {
            title: self.track_name,
            artist: self.artist_name,
            album: self.album_name,
            duration_ms: duration.and_then(|duration| u64::try_from(duration.as_millis()).ok()),
            lyrics,
        })
    }
}

/// Lyrics timed for a recording of the same length come first, since times only fit that one.
pub async fn lyrics(
    client: &Client,
    address: &str,
    query: &RecordingQuery,
) -> DomainResult<Vec<LyricsSuggestion>> {
    let mut words = vec![("track_name", query.title.as_str())];
    words.extend(
        query
            .artist
            .as_deref()
            .map(|artist| ("artist_name", artist)),
    );
    let records: Option<Vec<Record>> = client.json(&format!("{address}/search"), &words).await?;
    let mut found: Vec<_> = records
        .unwrap_or_default()
        .into_iter()
        .filter_map(Record::suggestion)
        .collect();
    found.sort_by_key(|suggestion| {
        let difference = suggestion
            .duration_ms
            .map_or(u64::MAX, |duration| duration.abs_diff(query.duration_ms));
        // Within two seconds counts as the same recording.
        let other_recording = difference > 2000;
        (other_recording, !suggestion.lyrics.is_synced(), difference)
    });
    found.truncate(MAX_SUGGESTIONS);
    Ok(found)
}
