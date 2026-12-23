//! SQL of the library reads. Every query leaves out tracks whose file is missing.

use homebeats_core::{
    AlbumQuery, AlbumSort, ArtistQuery, PaginationOptions, TrackQuery, TrackSort,
};
use sqlx::{Postgres, QueryBuilder};
use uuid::Uuid;

pub const TRACK_COLUMNS: &str = "tracks.added_at, tracks.modified_at, tracks.duration_ms, \
    tracks.size, tracks.bitrate_kbps, tracks.sample_rate, tracks.channels, tracks.bit_depth, \
    tracks.year, \
    tracks.track_number, tracks.disc_number, tracks.id, tracks.album_id, tracks.artist_id, \
    tracks.uploaded_by, tracks.compilation, tracks.path, tracks.format, tracks.fingerprint, \
    tracks.title, tracks.artist, tracks.album, tracks.album_artist, tracks.genre";

const TRACK_SOURCE: &str = " FROM tracks \
    JOIN albums ON albums.id = tracks.album_id \
    JOIN artists ON artists.id = albums.artist_id \
    WHERE tracks.missing_since IS NULL";

const ALBUM_SOURCE: &str = " FROM albums \
    JOIN artists ON artists.id = albums.artist_id \
    JOIN tracks ON tracks.album_id = albums.id AND tracks.missing_since IS NULL \
    WHERE true";

const ARTIST_SOURCE: &str = " FROM artists \
    LEFT JOIN (albums JOIN tracks \
      ON tracks.album_id = albums.id AND tracks.missing_since IS NULL) \
      ON albums.artist_id = artists.id \
    WHERE true";

/// The order of a record shelf.
const SHELF_ORDER: &str = "artists.key, albums.key, tracks.disc_number NULLS FIRST, \
    tracks.track_number NULLS LAST, tracks.title_key, tracks.id";

type Query = QueryBuilder<Postgres>;

/// Pushes one `LIKE` for each folded word on `column`.
fn push_terms(query: &mut Query, column: &str, terms: &[String]) {
    for term in terms {
        let escaped = term
            .replace('\\', "\\\\")
            .replace('%', "\\%")
            .replace('_', "\\_");
        query.push(format!(" AND {column} LIKE "));
        query.push_bind(format!("%{escaped}%"));
    }
}

fn push_page(query: &mut Query, page: PaginationOptions) {
    query.push(" LIMIT ").push_bind(i64::from(page.limit));
    query.push(" OFFSET ").push_bind(i64::from(page.offset));
}

fn filter_tracks(query: &mut Query, filter: &TrackQuery) {
    query.push(TRACK_SOURCE);
    push_terms(query, "tracks.search_text", &filter.terms);
    if let Some(album_id) = filter.album_id {
        query.push(" AND tracks.album_id = ").push_bind(album_id);
    }
    if let Some(artist_id) = filter.artist_id {
        query.push(" AND (tracks.artist_id = ").push_bind(artist_id);
        query
            .push(" OR albums.artist_id = ")
            .push_bind(artist_id)
            .push(")");
    }
    if let Some(genre) = &filter.genre {
        query
            .push(" AND lower(tracks.genre) = lower(")
            .push_bind(genre.clone())
            .push(")");
    }
    if let Some((first, last)) = filter.years {
        query
            .push(" AND tracks.year BETWEEN ")
            .push_bind(i32::from(first))
            .push(" AND ")
            .push_bind(i32::from(last));
    }
    if let Some(folder) = &filter.folder {
        query
            .push(" AND tracks.folder = ")
            .push_bind(folder.clone());
    }
    if let Some(format) = filter.format {
        query
            .push(" AND tracks.format = ")
            .push_bind(format.extension());
    }
}

pub fn tracks(filter: &TrackQuery) -> Query {
    let mut query = Query::new(format!("SELECT {TRACK_COLUMNS}"));
    filter_tracks(&mut query, filter);
    query.push(" ORDER BY ");
    if filter.sort == TrackSort::Match {
        query.push("(true");
        push_terms(&mut query, "tracks.title_key", &filter.terms);
        query.push(") DESC, ");
    }
    query.push(match filter.sort {
        TrackSort::Album | TrackSort::Match => SHELF_ORDER,
        TrackSort::Title => "tracks.title_key, tracks.id",
        TrackSort::Added => "tracks.added_at DESC, tracks.id DESC",
        TrackSort::Random => "random()",
    });
    push_page(&mut query, filter.page);
    query
}

pub fn track(id: Uuid) -> Query {
    let mut query = Query::new(format!(
        "SELECT {TRACK_COLUMNS} FROM tracks WHERE tracks.missing_since IS NULL AND tracks.id = "
    ));
    query.push_bind(id);
    query
}

/// Tracks whose lyrics contain the folded `phrase` within one line.
pub fn lyrics_with(phrase: &str, limit: u32) -> Query {
    let mut query = Query::new(format!(
        "SELECT {TRACK_COLUMNS}, tracks.lyrics, tracks.lyrics_text FROM tracks \
         WHERE tracks.missing_since IS NULL"
    ));
    push_terms(&mut query, "tracks.lyrics_text", &[phrase.to_owned()]);
    query.push(" ORDER BY tracks.title_key, tracks.id LIMIT ");
    query.push_bind(i64::from(limit));
    query
}

pub fn track_total(filter: &TrackQuery) -> Query {
    let mut query = Query::new("SELECT count(*)");
    filter_tracks(&mut query, filter);
    query
}

fn filter_albums(query: &mut Query, filter: &AlbumQuery) {
    query.push(ALBUM_SOURCE);
    push_terms(query, "(artists.key || ' ' || albums.key)", &filter.terms);
    if let Some(artist_id) = filter.artist_id {
        query.push(" AND albums.artist_id = ").push_bind(artist_id);
    }
    if let Some(genre) = &filter.genre {
        query.push(
            " AND EXISTS (SELECT FROM tracks AS tagged WHERE tagged.album_id = albums.id \
             AND tagged.missing_since IS NULL AND lower(tagged.genre) = lower(",
        );
        query.push_bind(genre.clone()).push("))");
    }
    if let Some((first, last)) = filter.years {
        query.push(
            " AND (SELECT max(dated.year) FROM tracks AS dated WHERE dated.album_id = albums.id \
             AND dated.missing_since IS NULL) BETWEEN ",
        );
        query.push_bind(i32::from(first));
        query.push(" AND ").push_bind(i32::from(last));
    }
}

fn select_albums() -> Query {
    Query::new(
        "SELECT albums.id, albums.artist_id, albums.title, artists.name AS artist, \
         min(tracks.genre) AS genre, max(tracks.year) AS year, count(*) AS track_count, \
         sum(tracks.duration_ms)::bigint AS duration_ms, max(tracks.added_at) AS added_at",
    )
}

pub fn albums(filter: &AlbumQuery) -> Query {
    let mut query = select_albums();
    filter_albums(&mut query, filter);
    query.push(" GROUP BY albums.id, artists.id");
    query.push(match filter.sort {
        AlbumSort::Title => " ORDER BY albums.key, albums.id",
        AlbumSort::Artist => " ORDER BY artists.key, max(tracks.year), albums.key, albums.id",
        AlbumSort::Added => " ORDER BY max(tracks.added_at) DESC, albums.id DESC",
        AlbumSort::Year => " ORDER BY max(tracks.year) DESC NULLS LAST, albums.key, albums.id",
        AlbumSort::Oldest => " ORDER BY max(tracks.year), albums.key, albums.id",
        AlbumSort::Random => " ORDER BY random()",
    });
    push_page(&mut query, filter.page);
    query
}

pub fn album_total(filter: &AlbumQuery) -> Query {
    let mut query = Query::new("SELECT count(DISTINCT albums.id)");
    filter_albums(&mut query, filter);
    query
}

pub fn album(id: Uuid) -> Query {
    let mut query = select_albums();
    query
        .push(ALBUM_SOURCE)
        .push(" AND albums.id = ")
        .push_bind(id);
    query.push(" GROUP BY albums.id, artists.id");
    query
}

fn select_artists() -> Query {
    let mut query = Query::new(
        "SELECT artists.id, artists.name, count(DISTINCT albums.id) AS album_count, \
         count(tracks.id) AS track_count",
    );
    query.push(ARTIST_SOURCE);
    query
}

/// Artists with an album of their own; guests on other albums are reached from their tracks.
pub fn artists(filter: &ArtistQuery) -> Query {
    let mut query = select_artists();
    push_terms(&mut query, "artists.key", &filter.terms);
    query.push(
        " GROUP BY artists.id HAVING count(albums.id) > 0 \
         ORDER BY regexp_replace(artists.key, '^the ', ''), artists.id",
    );
    push_page(&mut query, filter.page);
    query
}

pub fn artist_total(filter: &ArtistQuery) -> Query {
    let mut query = Query::new("SELECT count(DISTINCT artists.id)");
    query.push(ARTIST_SOURCE).push(" AND albums.id IS NOT NULL");
    push_terms(&mut query, "artists.key", &filter.terms);
    query
}

pub fn artist(id: Uuid) -> Query {
    let mut query = select_artists();
    query.push(" AND artists.id = ").push_bind(id);
    query.push(
        " GROUP BY artists.id HAVING count(albums.id) > 0 OR EXISTS (SELECT FROM tracks AS guest \
         WHERE guest.artist_id = artists.id AND guest.missing_since IS NULL)",
    );
    query
}
