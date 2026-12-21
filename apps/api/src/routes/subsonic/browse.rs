use homebeats_core::{
    Album, AlbumQuery, AlbumSort, Artist, ArtistQuery, Lyrics, PaginationOptions, TrackQuery,
    TrackSort, fold, search_terms,
};
use uuid::Uuid;

use crate::routes::subsonic::answer::{Element, Failure};
use crate::routes::subsonic::items::{album_folder, song};
use crate::routes::subsonic::parameters::Item;
use crate::routes::subsonic::{Answer, Call, items};

/// The one music folder. The protocol wants a number.
const MUSIC_FOLDER: u32 = 1;
const MAX_PAGE: u32 = 500;
/// For answers the protocol does not page.
const EVERYTHING: PaginationOptions = PaginationOptions {
    limit: 100_000,
    offset: 0,
};
const IGNORED_ARTICLES: &str = "The";

/// Answers the calls of this module, `None` for others.
pub async fn answer(method: &str, call: &Call) -> Option<Answer> {
    let answer = match method {
        "getMusicFolders" => Ok(music_folders()),
        "getIndexes" => indexes(call).await,
        "getMusicDirectory" => directory(call).await,
        "getGenres" => genres(call).await,
        "getArtists" => artists(call).await,
        "getArtist" => artist(call).await,
        "getAlbum" => album(call).await,
        "getSong" => track(call).await,
        "getAlbumList" => album_list(call, "albumList").await,
        "getAlbumList2" => album_list(call, "albumList2").await,
        "getRandomSongs" => random_songs(call).await,
        "getSongsByGenre" => songs_by_genre(call).await,
        "search2" => search(call, "searchResult2").await,
        "search3" => search(call, "searchResult3").await,
        "getLyrics" => lyrics(call).await,
        "getLyricsBySongId" => lyrics_by_song(call).await,
        _ => return None,
    };
    Some(answer)
}

fn page(
    call: &Call,
    limit: &str,
    default: u32,
    offset: &str,
) -> Result<PaginationOptions, Failure> {
    Ok(PaginationOptions {
        limit: call.parameters.number(limit, default)?.min(MAX_PAGE),
        offset: call.parameters.number(offset, 0)?,
    })
}

fn music_folders() -> Element {
    let folder = Element::new().set("id", MUSIC_FOLDER).set("name", "Music");
    Element::new().one("musicFolders", Element::new().many("musicFolder", [folder]))
}

/// All artists under the first letter of their name.
async fn letters(call: &Call) -> Result<Vec<Element>, Failure> {
    let query = ArtistQuery {
        page: EVERYTHING,
        ..ArtistQuery::default()
    };
    let artists = call.state.library.artists(&query).await?.items;
    let mut letters: Vec<(char, Vec<Element>)> = Vec::new();
    for artist in &artists {
        let letter = initial(artist);
        let element = items::artist(artist);
        match letters.iter_mut().find(|(known, _)| *known == letter) {
            Some((_, group)) => group.push(element),
            None => letters.push((letter, vec![element])),
        }
    }
    letters.sort_by_key(|(letter, _)| *letter);
    Ok(letters
        .into_iter()
        .map(|(letter, artists)| {
            Element::new()
                .set("name", letter.to_string())
                .many("artist", artists)
        })
        .collect())
}

fn initial(artist: &Artist) -> char {
    let name = fold(&artist.name);
    let name = name.strip_prefix("the ").unwrap_or(&name);
    let letter = name.chars().next().filter(|letter| letter.is_alphabetic());
    letter.map_or('#', |letter| letter.to_uppercase().next().unwrap_or(letter))
}

async fn indexes(call: &Call) -> Answer {
    let changed = call.state.scans.status().finished_at;
    let indexes = Element::new()
        .set(
            "lastModified",
            changed.map_or(0, |time| time.as_millisecond()),
        )
        .set("ignoredArticles", IGNORED_ARTICLES)
        .many("index", letters(call).await?);
    Ok(Element::new().one("indexes", indexes))
}

async fn artists(call: &Call) -> Answer {
    let artists = Element::new()
        .set("ignoredArticles", IGNORED_ARTICLES)
        .many("index", letters(call).await?);
    Ok(Element::new().one("artists", artists))
}

async fn albums_of(call: &Call, artist_id: Uuid) -> Result<Vec<Album>, Failure> {
    let query = AlbumQuery {
        artist_id: Some(artist_id),
        sort: AlbumSort::Oldest,
        page: EVERYTHING,
        ..AlbumQuery::default()
    };
    Ok(call.state.library.albums(&query).await?.items)
}

async fn songs_of(call: &Call, album_id: Uuid) -> Result<Vec<Element>, Failure> {
    let query = TrackQuery {
        album_id: Some(album_id),
        page: EVERYTHING,
        ..TrackQuery::default()
    };
    let tracks = call.state.library.tracks(&query).await?.items;
    Ok(tracks.iter().map(song).collect())
}

async fn artist(call: &Call) -> Answer {
    let id = call.parameters.artist("id")?;
    let artist = call.state.library.artist(id).await?;
    let albums = albums_of(call, id).await?;
    let element = items::artist(&artist).many("album", albums.iter().map(items::album));
    Ok(Element::new().one("artist", element))
}

async fn album(call: &Call) -> Answer {
    let id = call.parameters.album("id")?;
    let album = call.state.library.album(id).await?;
    let element = items::album(&album).many("song", songs_of(call, id).await?);
    Ok(Element::new().one("album", element))
}

async fn track(call: &Call) -> Answer {
    let track = call
        .state
        .library
        .track(call.parameters.track("id")?)
        .await?;
    Ok(Element::new().one("song", song(&track)))
}

/// Folders of the protocol are artists that hold albums, whatever the folders on disk are.
async fn directory(call: &Call) -> Answer {
    let item = call.parameters.item("id")?;
    let directory = match item {
        Item::Artist(id) => {
            let artist = call.state.library.artist(id).await?;
            let albums = albums_of(call, id).await?;
            Element::new()
                .set("id", item.text())
                .set("name", artist.name)
                .many("child", albums.iter().map(album_folder))
        }
        Item::Album(id) => {
            let album = call.state.library.album(id).await?;
            Element::new()
                .set("id", item.text())
                .set("parent", Item::Artist(album.artist_id).text())
                .set("name", album.title)
                .many("child", songs_of(call, id).await?)
        }
        Item::Track(_) | Item::Playlist(_) => return Err(Failure::not_found()),
    };
    Ok(Element::new().one("directory", directory))
}

async fn genres(call: &Call) -> Answer {
    let genres = call.state.library.genres().await?.into_iter().map(|genre| {
        Element::new()
            .set("songCount", genre.track_count)
            .set("albumCount", genre.album_count)
            .text(genre.name)
    });
    Ok(Element::new().one("genres", Element::new().many("genre", genres)))
}

async fn album_list(call: &Call, name: &'static str) -> Answer {
    let mut query = AlbumQuery {
        page: page(call, "size", 10, "offset")?,
        ..AlbumQuery::default()
    };
    match call.parameters.text("type")? {
        "random" => query.sort = AlbumSort::Random,
        "newest" => query.sort = AlbumSort::Added,
        "alphabeticalByName" => query.sort = AlbumSort::Title,
        "alphabeticalByArtist" => query.sort = AlbumSort::Artist,
        "byGenre" => query.genre = Some(call.parameters.text("genre")?.to_owned()),
        "byYear" => {
            let year = |name| -> Result<u16, Failure> {
                let year = call.parameters.text(name)?.parse();
                year.map_err(|_| Failure::missing(name))
            };
            let (from, to) = (year("fromYear")?, year("toYear")?);
            query.years = Some((from.min(to), from.max(to)));
            query.sort = if from > to {
                AlbumSort::Year
            } else {
                AlbumSort::Oldest
            };
        }
        // Homebeats keeps no ratings and no history to order by.
        "highest" | "frequent" | "recent" | "starred" => query.page.limit = 0,
        _ => return Err(Failure::missing("type")),
    }
    let albums = call.state.library.albums(&query).await?.items;
    let serialize = if name == "albumList" {
        album_folder
    } else {
        items::album
    };
    Ok(Element::new().one(
        name,
        Element::new().many("album", albums.iter().map(serialize)),
    ))
}

async fn random_songs(call: &Call) -> Answer {
    let query = TrackQuery {
        genre: call.parameters.get("genre").map(str::to_owned),
        sort: TrackSort::Random,
        page: page(call, "size", 10, "offset")?,
        ..TrackQuery::default()
    };
    let tracks = call.state.library.tracks(&query).await?.items;
    let songs = Element::new().many("song", tracks.iter().map(song));
    Ok(Element::new().one("randomSongs", songs))
}

async fn songs_by_genre(call: &Call) -> Answer {
    let query = TrackQuery {
        genre: Some(call.parameters.text("genre")?.to_owned()),
        page: page(call, "count", 10, "offset")?,
        ..TrackQuery::default()
    };
    let tracks = call.state.library.tracks(&query).await?.items;
    let songs = Element::new().many("song", tracks.iter().map(song));
    Ok(Element::new().one("songsByGenre", songs))
}

/// An empty search lists everything, page by page: players copy the whole library that way.
async fn search(call: &Call, name: &'static str) -> Answer {
    // Some players send a pair of quotes for an empty search.
    let words = call.parameters.get("query").unwrap_or_default();
    let terms = search_terms(words.trim_matches('"'));
    let artists = ArtistQuery {
        terms: terms.clone(),
        page: page(call, "artistCount", 20, "artistOffset")?,
    };
    let albums = AlbumQuery {
        terms: terms.clone(),
        page: page(call, "albumCount", 20, "albumOffset")?,
        ..AlbumQuery::default()
    };
    let tracks = TrackQuery {
        terms,
        page: page(call, "songCount", 20, "songOffset")?,
        ..TrackQuery::default()
    };
    let library = &call.state.library;
    let (artists, albums, tracks) = tokio::try_join!(
        library.artists(&artists),
        library.albums(&albums),
        library.tracks(&tracks)
    )?;
    let album = if name == "searchResult2" {
        album_folder
    } else {
        items::album
    };
    let result = Element::new()
        .many("artist", artists.items.iter().map(items::artist))
        .many("album", albums.items.iter().map(album))
        .many("song", tracks.items.iter().map(song));
    Ok(Element::new().one(name, result))
}

/// Finds the track by its names, as old players ask.
async fn lyrics(call: &Call) -> Answer {
    let artist = call.parameters.get("artist").unwrap_or_default();
    let title = call.parameters.get("title").unwrap_or_default();
    let query = TrackQuery {
        terms: search_terms(&format!("{artist} {title}")),
        page: PaginationOptions {
            limit: MAX_PAGE,
            offset: 0,
        },
        ..TrackQuery::default()
    };
    let tracks = call.state.library.tracks(&query).await?.items;
    let track = tracks
        .iter()
        .find(|track| !title.is_empty() && fold(&track.title) == fold(title));
    let mut element = Element::new();
    if let Some(track) = track {
        element = element
            .set("artist", track.tags.artist_name())
            .set("title", track.title.as_str());
        if let Some(lyrics) = call.state.lyrics.get(track.id).await? {
            element = element.text(plain(&lyrics));
        }
    }
    Ok(Element::new().one("lyrics", element))
}

fn plain(lyrics: &Lyrics) -> String {
    let lines: Vec<&str> = lyrics
        .lines()
        .iter()
        .map(|line| line.text.as_str())
        .collect();
    lines.join("\n")
}

async fn lyrics_by_song(call: &Call) -> Answer {
    let track = call
        .state
        .library
        .track(call.parameters.track("id")?)
        .await?;
    let lyrics = call.state.lyrics.get(track.id).await?;
    let element = lyrics.map(|lyrics| {
        let lines = lyrics.lines().iter().map(|line| {
            Element::new()
                .maybe("start", line.start_ms)
                .text(line.text.as_str())
        });
        Element::new()
            .set("displayArtist", track.tags.artist_name())
            .set("displayTitle", track.title.as_str())
            .set("lang", "xxx")
            .set("offset", 0)
            .set("synced", lyrics.is_synced())
            .many("line", lines)
    });
    let list = Element::new().many("structuredLyrics", element);
    Ok(Element::new().one("lyricsList", list))
}
