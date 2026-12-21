//! Tags from MusicBrainz and covers from its Cover Art Archive.

use std::collections::HashSet;
use std::time::Duration;

use homebeats_core::{
    Artwork, DomainResult, MAX_ARTWORK_BYTES, RecordingQuery, ReleaseSuggestion, TagSuggestion,
    TrackTags, VARIOUS_ARTISTS, fold,
};
use serde::Deserialize;
use tokio::sync::Mutex;
use tokio::time::Instant;
use uuid::Uuid;

use crate::client::Client;

const MAX_SUGGESTIONS: usize = 10;
/// Releases suggested for one recording. Popular songs are on hundreds of samplers.
const RELEASES_EACH: usize = 3;

/// MusicBrainz allows one request a second from each address.
#[derive(Default)]
pub struct Pace(Mutex<Option<Instant>>);

impl Pace {
    pub async fn wait(&self) {
        let mut last = self.0.lock().await;
        if let Some(last) = *last {
            tokio::time::sleep_until(last + Duration::from_secs(1)).await;
        }
        *last = Some(Instant::now());
    }
}

#[derive(Deserialize)]
struct Recordings {
    #[serde(default)]
    recordings: Vec<Recording>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Recording {
    title: String,
    length: Option<u64>,
    #[serde(default)]
    artist_credit: Vec<Credit>,
    #[serde(default)]
    releases: Vec<Release>,
    #[serde(default)]
    tags: Vec<Tag>,
}

#[derive(Deserialize)]
struct Credit {
    name: String,
    #[serde(default)]
    joinphrase: String,
}

#[derive(Deserialize)]
struct Tag {
    name: String,
    #[serde(default)]
    count: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Release {
    title: String,
    status: Option<String>,
    date: Option<String>,
    #[serde(default)]
    artist_credit: Vec<Credit>,
    release_group: ReleaseGroup,
    #[serde(default)]
    media: Vec<Medium>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ReleaseGroup {
    id: Uuid,
    #[serde(default)]
    title: String,
    primary_type: Option<String>,
    #[serde(default)]
    secondary_types: Vec<String>,
    first_release_date: Option<String>,
    #[serde(default)]
    artist_credit: Vec<Credit>,
}

#[derive(Deserialize)]
struct Medium {
    position: Option<u32>,
    #[serde(default)]
    track: Vec<MediumTrack>,
}

#[derive(Deserialize)]
struct MediumTrack {
    /// Printed on the record, such as `7` or `A2`.
    number: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct ReleaseGroups {
    #[serde(default)]
    release_groups: Vec<ReleaseGroup>,
}

pub async fn recordings(
    client: &Client,
    address: &str,
    query: &RecordingQuery,
) -> DomainResult<Vec<TagSuggestion>> {
    let words = search(&[
        ("recording", Some(&query.title)),
        ("artist", query.artist.as_deref()),
    ]);
    let answer: Option<Recordings> = client
        .json(
            &format!("{address}/recording"),
            &[("query", &words), ("fmt", "json"), ("limit", "25")],
        )
        .await?;
    let album = query.album.as_deref().map(fold);
    let mut seen = HashSet::new();
    let mut found: Vec<(bool, TagSuggestion)> = Vec::new();
    for recording in answer.map(|answer| answer.recordings).unwrap_or_default() {
        let mut releases: Vec<&Release> = recording.releases.iter().collect();
        releases.sort_by_key(|release| rank(release, album.as_deref()));
        let mut taken = 0;
        for release in releases {
            // The same album in another country says nothing new.
            let key = (release.release_group.id, fold(&recording.title));
            if taken < RELEASES_EACH && seen.insert(key) {
                taken += 1;
                let same_album = album.as_deref() == Some(&fold(&release.title));
                found.push((!same_album, suggestion(&recording, release)));
            }
        }
    }
    // Stable, so the database's own order decides among the rest.
    found.sort_by_key(|(other_album, _)| *other_album);
    found.truncate(MAX_SUGGESTIONS);
    Ok(found
        .into_iter()
        .map(|(_, suggestion)| suggestion)
        .collect())
}

/// Lower comes first: the album the file names, then official studio albums, then the oldest.
fn rank<'a>(release: &'a Release, album: Option<&str>) -> (bool, bool, bool, bool, &'a str) {
    let group = &release.release_group;
    (
        album != Some(&fold(&release.title)),
        release.status.as_deref() != Some("Official"),
        !group.secondary_types.is_empty(),
        group.primary_type.as_deref() != Some("Album"),
        release.date.as_deref().unwrap_or("9999"),
    )
}

fn suggestion(recording: &Recording, release: &Release) -> TagSuggestion {
    let artist = credited(&recording.artist_credit);
    let album_artist = credited(&release.artist_credit).or_else(|| artist.clone());
    let medium = release.media.first();
    let genre = recording.tags.iter().max_by_key(|tag| tag.count);
    TagSuggestion {
        tags: TrackTags {
            title: Some(recording.title.clone()),
            compilation: album_artist.as_deref() == Some(VARIOUS_ARTISTS),
            artist,
            album: Some(release.title.clone()),
            album_artist,
            genre: genre.map(|tag| tag.name.clone()),
            year: year(release.date.as_deref()),
            track_number: medium
                .and_then(|medium| medium.track.first())
                .and_then(|track| track.number.parse().ok()),
            disc_number: medium.and_then(|medium| medium.position),
        },
        duration_ms: recording.length,
        release_id: release.release_group.id,
    }
}

pub async fn releases(
    client: &Client,
    address: &str,
    title: &str,
    artist: Option<&str>,
) -> DomainResult<Vec<ReleaseSuggestion>> {
    let words = search(&[("releasegroup", Some(title)), ("artist", artist)]);
    let answer: Option<ReleaseGroups> = client
        .json(
            &format!("{address}/release-group"),
            &[("query", &words), ("fmt", "json"), ("limit", "10")],
        )
        .await?;
    let groups = answer.map(|answer| answer.release_groups);
    Ok(groups
        .unwrap_or_default()
        .into_iter()
        .map(|group| ReleaseSuggestion {
            id: group.id,
            artist: credited(&group.artist_credit).unwrap_or_default(),
            year: year(group.first_release_date.as_deref()),
            title: group.title,
        })
        .collect())
}

/// The front cover, up to 1200 pixels wide.
pub async fn artwork(
    client: &Client,
    address: &str,
    release_id: Uuid,
) -> DomainResult<Option<Artwork>> {
    let address = format!("{address}/release-group/{release_id}/front-1200");
    let bytes = client.bytes(&address, &[], MAX_ARTWORK_BYTES).await?;
    Ok(bytes.and_then(|bytes| Artwork::new(bytes).ok()))
}

/// A Lucene query for the exact phrases, which are escaped so that they stay phrases.
fn search(fields: &[(&str, Option<&str>)]) -> String {
    let phrases: Vec<String> = fields
        .iter()
        .filter_map(|(field, phrase)| {
            let phrase = phrase.as_ref()?.replace('\\', "\\\\").replace('"', "\\\"");
            Some(format!("{field}:\"{phrase}\""))
        })
        .collect();
    phrases.join(" AND ")
}

fn credited(credits: &[Credit]) -> Option<String> {
    let parts = credits
        .iter()
        .flat_map(|credit| [credit.name.as_str(), credit.joinphrase.as_str()]);
    let name: String = parts.collect();
    (!name.is_empty()).then_some(name)
}

/// The year of `1999-05-01`, `1999-05`, or `1999`.
fn year(date: Option<&str>) -> Option<u16> {
    date?.split('-').next()?.parse().ok()
}
