//! The library's lists made from the tracks on this device, in the server's order
//! (`packages/database/src/repositories/library/queries.rs`).

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasher, RandomState};

use homebeats_contracts::{
    AlbumOrder, AlbumResponse, ArtistResponse, FolderResponse, ListAlbumsQuery, ListArtistsQuery,
    ListTracksQuery, SearchResponse, TrackOrder, TrackResponse,
};
use homebeats_core::{AudioFormat, fold, folders_named, search_terms};

pub struct Catalog {
    tracks: Vec<TrackResponse>,
    /// Artists by folded name. Tracks carry the id of their own artist, not of the album's.
    ids: HashMap<String, String>,
}

fn matches(text: &str, terms: &[String]) -> bool {
    let text = fold(text);
    terms.iter().all(|term| text.contains(term))
}

fn terms(search: Option<&String>) -> Vec<String> {
    search.map(|text| search_terms(text)).unwrap_or_default()
}

fn same_genre(genre: Option<&String>, wanted: Option<&String>) -> bool {
    wanted.is_none_or(|wanted| {
        genre.is_some_and(|genre| genre.to_lowercase() == wanted.to_lowercase())
    })
}

fn shuffle<T>(items: &mut [T], id: impl Fn(&T) -> &str) {
    let random = RandomState::new();
    items.sort_by_cached_key(|item| random.hash_one(id(item)));
}

impl Catalog {
    pub fn new(tracks: Vec<TrackResponse>) -> Self {
        let ids = tracks
            .iter()
            .map(|track| (fold(&track.artist), track.artist_id.clone()))
            .collect();
        Self { tracks, ids }
    }

    fn artist_id(&self, name: &str) -> String {
        let key = fold(name);
        let known = self.ids.get(&key).cloned();
        known.unwrap_or_else(|| format!("name:{key}"))
    }

    pub fn tracks(&self, query: &ListTracksQuery) -> Vec<TrackResponse> {
        let terms = terms(query.search.as_ref());
        let of_artist = |track: &TrackResponse| {
            query.artist_id.as_ref().is_none_or(|id| {
                track.artist_id == *id || self.artist_id(&track.album_artist) == *id
            })
        };
        let in_folder = |track: &TrackResponse| {
            query
                .folder
                .as_ref()
                .is_none_or(|folder| folder_of(track) == folder)
        };
        let mut tracks: Vec<TrackResponse> = self
            .tracks
            .iter()
            .filter(|track| {
                query
                    .album_id
                    .as_ref()
                    .is_none_or(|id| track.album_id == *id)
            })
            .filter(|track| {
                query
                    .format
                    .as_ref()
                    .is_none_or(|format| format_of(track) == Some(format))
            })
            .filter(|track| of_artist(track) && in_folder(track))
            .filter(|track| same_genre(track.genre.as_ref(), query.genre.as_ref()))
            .filter(|track| {
                let TrackResponse {
                    title,
                    artist,
                    album_artist,
                    album,
                    ..
                } = track;
                matches(&format!("{title} {artist} {album_artist} {album}"), &terms)
            })
            .cloned()
            .collect();
        match query.order {
            TrackOrder::Album => tracks.sort_by_cached_key(|track| {
                (
                    fold(&track.album_artist),
                    fold(&track.album),
                    track.disc_number,
                    track.track_number.unwrap_or(u32::MAX),
                    fold(&track.title),
                )
            }),
            TrackOrder::Title => tracks.sort_by_cached_key(|track| fold(&track.title)),
            TrackOrder::Added => tracks.sort_by_cached_key(|track| Reverse(track.added_at.clone())),
            TrackOrder::Random => shuffle(&mut tracks, |track| &track.id),
        }
        tracks
    }

    pub fn albums(&self, query: &ListAlbumsQuery) -> Vec<AlbumResponse> {
        let terms = terms(query.search.as_ref());
        let mut albums: BTreeMap<&str, AlbumResponse> = BTreeMap::new();
        let mut of_genre = HashSet::new();
        for track in &self.tracks {
            if same_genre(track.genre.as_ref(), query.genre.as_ref()) {
                of_genre.insert(track.album_id.as_str());
            }
            let album = albums
                .entry(&track.album_id)
                .or_insert_with(|| self.empty_album(track));
            album.track_count += 1;
            album.duration_ms += track.duration_ms;
            album.year = album.year.max(track.year);
            let genres = [album.genre.take(), track.genre.clone()];
            album.genre = genres.into_iter().flatten().min();
            if album.added_at < track.added_at {
                album.added_at.clone_from(&track.added_at);
            }
        }
        let mut albums: Vec<AlbumResponse> = albums
            .into_values()
            .filter(|album| of_genre.contains(album.id.as_str()))
            .filter(|album| query.year.is_none_or(|year| album.year == Some(year)))
            .filter(|album| {
                query
                    .artist_id
                    .as_ref()
                    .is_none_or(|id| album.artist_id == *id)
            })
            .filter(|album| matches(&format!("{} {}", album.artist, album.title), &terms))
            .collect();
        match query.order {
            AlbumOrder::Title => albums.sort_by_cached_key(|album| fold(&album.title)),
            AlbumOrder::Artist => albums.sort_by_cached_key(|album| {
                let year = album.year.unwrap_or(u16::MAX);
                (fold(&album.artist), year, fold(&album.title))
            }),
            AlbumOrder::Added => albums.sort_by_cached_key(|album| Reverse(album.added_at.clone())),
            AlbumOrder::Year => {
                albums.sort_by_cached_key(|album| (Reverse(album.year), fold(&album.title)));
            }
            AlbumOrder::Random => shuffle(&mut albums, |album| &album.id),
        }
        albums
    }

    fn empty_album(&self, track: &TrackResponse) -> AlbumResponse {
        AlbumResponse {
            id: track.album_id.clone(),
            artist_id: self.artist_id(&track.album_artist),
            title: track.album.clone(),
            artist: track.album_artist.clone(),
            genre: None,
            year: None,
            track_count: 0,
            duration_ms: 0,
            added_at: String::new(),
        }
    }

    /// Artists with an album of their own.
    pub fn artists(&self, query: &ListArtistsQuery) -> Vec<ArtistResponse> {
        let terms = terms(query.search.as_ref());
        let mut artists: BTreeMap<String, ArtistResponse> = BTreeMap::new();
        for album in self.albums(&ListAlbumsQuery::default()) {
            if !matches(&album.artist, &terms) {
                continue;
            }
            let name = fold(&album.artist);
            let key = name.strip_prefix("the ").unwrap_or(&name).to_owned();
            let artist = artists
                .entry(format!("{key}\0{}", album.artist_id))
                .or_insert_with(|| ArtistResponse {
                    id: album.artist_id,
                    name: album.artist,
                    album_count: 0,
                    track_count: 0,
                });
            artist.album_count += 1;
            artist.track_count += album.track_count;
        }
        artists.into_values().collect()
    }

    /// Also finds guests on the albums of others.
    pub fn artist(&self, id: &str) -> Option<ArtistResponse> {
        let own = self.artists(&ListArtistsQuery::default());
        own.into_iter().find(|artist| artist.id == id).or_else(|| {
            let track = self.tracks.iter().find(|track| track.artist_id == id)?;
            Some(ArtistResponse {
                id: id.to_owned(),
                name: track.artist.clone(),
                album_count: 0,
                track_count: 0,
            })
        })
    }

    /// The folders directly below `parent`.
    pub fn folders(&self, parent: &str) -> Vec<FolderResponse> {
        let prefix = if parent.is_empty() {
            String::new()
        } else {
            format!("{parent}/")
        };
        let mut folders: BTreeMap<(String, &str), u64> = BTreeMap::new();
        for track in &self.tracks {
            let below = folder_of(track).strip_prefix(&prefix).unwrap_or_default();
            let name = below.split('/').next().unwrap_or_default();
            if !name.is_empty() {
                *folders.entry((name.to_lowercase(), name)).or_default() += 1;
            }
        }
        folders
            .into_iter()
            .map(|((_, name), track_count)| FolderResponse {
                name: name.to_owned(),
                path: format!("{prefix}{name}"),
                track_count,
            })
            .collect()
    }

    fn folders_named(&self, query: &str, limit: usize) -> Vec<FolderResponse> {
        let counts = self.tracks.iter().map(|track| (folder_of(track), 1));
        let folders = folders_named(counts, &search_terms(query), limit);
        let folders = folders.into_iter().map(|folder| FolderResponse {
            name: folder.name,
            path: folder.path,
            track_count: folder.track_count,
        });
        folders.collect()
    }

    /// Years of the albums, newest first.
    pub fn years(&self) -> Vec<u16> {
        let albums = self.albums(&ListAlbumsQuery::default());
        let years: BTreeSet<u16> = albums.iter().filter_map(|album| album.year).collect();
        years.into_iter().rev().collect()
    }

    pub fn formats(&self) -> Vec<String> {
        let formats: BTreeSet<&str> = self.tracks.iter().filter_map(format_of).collect();
        formats.into_iter().map(str::to_owned).collect()
    }

    pub fn search(&self, query: &str, limit: usize) -> SearchResponse {
        let search = Some(query.to_owned());
        let mut found = SearchResponse {
            artists: self.artists(&ListArtistsQuery {
                search: search.clone(),
                ..ListArtistsQuery::default()
            }),
            albums: self.albums(&ListAlbumsQuery {
                search: search.clone(),
                ..ListAlbumsQuery::default()
            }),
            tracks: self.tracks(&ListTracksQuery {
                search,
                ..ListTracksQuery::default()
            }),
            folders: self.folders_named(query, limit),
            // Read from the files on this device by the route.
            lyrics: Vec::new(),
        };
        found.artists.truncate(limit);
        found.albums.truncate(limit);
        found.tracks.truncate(limit);
        found
    }
}

/// The format as the server names it.
fn format_of(track: &TrackResponse) -> Option<&'static str> {
    let extension = track.path.rsplit_once('.')?.1;
    AudioFormat::parse_extension(extension).map(AudioFormat::extension)
}

/// The folder on the server, as people know it from the folder list.
fn folder_of(track: &TrackResponse) -> &str {
    track.path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::track;

    fn catalog() -> Catalog {
        let mut guest = track("3", "Duet", "Guest", "Zebra");
        guest.album_artist = "The Band".to_owned();
        guest.year = Some(2001);
        guest.genre = Some("Jazz".to_owned());
        Catalog::new(vec![
            track("1", "Ólafur", "The Band", "Zebra"),
            track("2", "Beta", "Árstíðir", "Alpha"),
            guest,
        ])
    }

    fn titles(tracks: &[TrackResponse]) -> Vec<&str> {
        tracks.iter().map(|track| track.title.as_str()).collect()
    }

    #[test]
    fn makes_albums_and_artists_from_tracks() {
        let catalog = catalog();
        let albums = catalog.albums(&ListAlbumsQuery::default());
        assert_eq!(albums[0].title, "Alpha");
        let zebra = &albums[1];
        assert_eq!((zebra.track_count, zebra.year), (2, Some(2001)));
        assert_eq!(zebra.genre.as_deref(), Some("Jazz"));
        let artists = catalog.artists(&ListArtistsQuery::default());
        let names: Vec<_> = artists.iter().map(|artist| artist.name.as_str()).collect();
        assert_eq!(names, ["Árstíðir", "The Band"]);
        assert_eq!(artists[1].id, zebra.artist_id);
        assert_eq!(artists[1].track_count, 2);
        assert_eq!(catalog.years(), [2001]);
        let guest = catalog.artist("artist-Guest").expect("found by the track");
        assert_eq!(guest.album_count, 0);
    }

    #[test]
    fn filters_and_searches_as_the_server_does() {
        let catalog = catalog();
        let query = ListTracksQuery {
            artist_id: Some("artist-The Band".to_owned()),
            order: TrackOrder::Title,
            ..ListTracksQuery::default()
        };
        assert_eq!(titles(&catalog.tracks(&query)), ["Duet", "Ólafur"]);
        let found = catalog.search("olaf band", 10);
        assert_eq!(titles(&found.tracks), ["Ólafur"]);
        assert!(found.artists.is_empty());
        let found = catalog.search("zebra", 10);
        assert_eq!(found.albums.len(), 1);
        assert_eq!(found.folders[0].path, "music/Zebra");
        let of_year = ListAlbumsQuery {
            year: Some(2001),
            ..ListAlbumsQuery::default()
        };
        assert_eq!(catalog.albums(&of_year).len(), 1);
        let format = catalog.formats().pop();
        let of_format = ListTracksQuery {
            format,
            ..ListTracksQuery::default()
        };
        assert_eq!(catalog.tracks(&of_format).len(), 3);
    }

    #[test]
    fn lists_folders_of_the_server() {
        let catalog = catalog();
        let top = catalog.folders("");
        assert_eq!((top[0].name.as_str(), top[0].track_count), ("music", 3));
        let below = catalog.folders("music");
        assert_eq!(below[0].path, "music/Alpha");
        assert!(catalog.folders("mus").is_empty());
    }
}
