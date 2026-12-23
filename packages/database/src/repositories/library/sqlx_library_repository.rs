use std::collections::HashSet;

use async_trait::async_trait;
use homebeats_core::{
    Album, AlbumQuery, Artist, ArtistQuery, AudioFormat, ChangeCursor, DomainError, DomainResult,
    Folder, Genre, IndexedFile, LibraryChanges, LibraryRepository, LibrarySummary, Lyrics,
    LyricsMatch, PaginatedResult, Track, TrackPath, TrackQuery, fold, folders_named,
};
use jiff_sqlx::ToSqlx;
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::repositories::library::queries::{self, TRACK_COLUMNS};
use crate::repositories::library::rows::{
    AlbumRow, ArtistRow, FileRow, FolderRow, GenreRow, LyricsRow, TrackRow, unsigned,
};
use crate::types::DbPool;

pub struct SqlxLibraryRepository {
    pool: DbPool,
}

impl SqlxLibraryRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

fn read_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.library.read.failed", error)
}

fn write_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.library.write.failed", error)
}

fn signed(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

/// Tag numbers beyond the column's range are nonsense and are dropped.
fn number(value: Option<u32>) -> Option<i32> {
    value.and_then(|value| i32::try_from(value).ok())
}

/// Starts a change: takes the next revision, which other writers wait for.
pub async fn begin(pool: &DbPool) -> DomainResult<(Transaction<'static, Postgres>, i64)> {
    let mut transaction = pool.begin().await.map_err(write_failed)?;
    let revision =
        sqlx::query_scalar("UPDATE library_state SET revision = revision + 1 RETURNING revision")
            .fetch_one(&mut *transaction)
            .await
            .map_err(write_failed)?;
    Ok((transaction, revision))
}

async fn save_artist(connection: &mut PgConnection, name: &str) -> DomainResult<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO artists (id, name, key) VALUES ($1, $2, $3) \
         ON CONFLICT (key) DO UPDATE SET name = excluded.name RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(name)
    .bind(fold(name))
    .fetch_one(connection)
    .await
    .map_err(write_failed)
}

async fn save_album(
    connection: &mut PgConnection,
    artist_id: Uuid,
    title: &str,
) -> DomainResult<Uuid> {
    sqlx::query_scalar(
        "INSERT INTO albums (id, artist_id, title, key) VALUES ($1, $2, $3, $4) \
         ON CONFLICT (artist_id, key) DO UPDATE SET title = excluded.title RETURNING id",
    )
    .bind(Uuid::now_v7())
    .bind(artist_id)
    .bind(title)
    .bind(fold(title))
    .fetch_one(connection)
    .await
    .map_err(write_failed)
}

/// Deletes the album and artists a track left behind, when nothing else uses them.
async fn prune(
    connection: &mut PgConnection,
    album_id: Uuid,
    track_artist_id: Uuid,
) -> DomainResult<()> {
    let album_artist_id: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM albums WHERE id = $1 \
         AND NOT EXISTS (SELECT FROM tracks WHERE album_id = $1) RETURNING artist_id",
    )
    .bind(album_id)
    .fetch_optional(&mut *connection)
    .await
    .map_err(write_failed)?;
    let mut artists = vec![track_artist_id];
    artists.extend(album_artist_id);
    sqlx::query(
        "DELETE FROM artists WHERE id = ANY($1) \
         AND NOT EXISTS (SELECT FROM albums WHERE artist_id = artists.id) \
         AND NOT EXISTS (SELECT FROM tracks WHERE artist_id = artists.id)",
    )
    .bind(artists)
    .execute(connection)
    .await
    .map_err(write_failed)?;
    Ok(())
}

const FILE_COLUMNS: &str = "SELECT id, path, size, modified_at, lyrics_modified_at, fingerprint, \
    added_at, uploaded_by, missing_since IS NOT NULL AS missing FROM tracks";

#[async_trait]
impl LibraryRepository for SqlxLibraryRepository {
    async fn summary(&self) -> DomainResult<LibrarySummary> {
        let formats = sqlx::query_scalar(
            "SELECT DISTINCT format FROM tracks WHERE missing_since IS NULL ORDER BY format",
        );
        let formats: Vec<String> = formats.fetch_all(&self.pool).await.map_err(read_failed)?;
        let years = sqlx::query_scalar(
            "SELECT DISTINCT max(year) AS year FROM tracks \
             WHERE year IS NOT NULL AND missing_since IS NULL GROUP BY album_id ORDER BY 1 DESC",
        );
        let years: Vec<i32> = years.fetch_all(&self.pool).await.map_err(read_failed)?;
        let (artists, albums, tracks, duration_ms, size): (i64, i64, i64, i64, i64) =
            sqlx::query_as(
                "SELECT count(DISTINCT albums.artist_id), count(DISTINCT albums.id), \
                 count(*), coalesce(sum(tracks.duration_ms), 0)::bigint, \
                 coalesce(sum(tracks.size), 0)::bigint \
                 FROM tracks JOIN albums ON albums.id = tracks.album_id \
                 WHERE tracks.missing_since IS NULL",
            )
            .fetch_one(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(LibrarySummary {
            artist_count: unsigned(artists),
            album_count: unsigned(albums),
            track_count: unsigned(tracks),
            duration_ms: unsigned(duration_ms),
            size: unsigned(size),
            years: years
                .into_iter()
                .filter_map(|year| u16::try_from(year).ok())
                .collect(),
            formats: formats
                .iter()
                .filter_map(|format| AudioFormat::parse_extension(format))
                .collect(),
        })
    }

    async fn artists(&self, query: &ArtistQuery) -> DomainResult<PaginatedResult<Artist>> {
        let (mut page, mut total) = (queries::artists(query), queries::artist_total(query));
        let (rows, total): (Vec<ArtistRow>, i64) = tokio::try_join!(
            page.build_query_as().fetch_all(&self.pool),
            total.build_query_scalar().fetch_one(&self.pool)
        )
        .map_err(read_failed)?;
        Ok(PaginatedResult {
            items: rows.into_iter().map(Artist::from).collect(),
            total: unsigned(total),
        })
    }

    async fn artist(&self, id: Uuid) -> DomainResult<Option<Artist>> {
        let row: Option<ArtistRow> = queries::artist(id)
            .build_query_as()
            .fetch_optional(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(row.map(Artist::from))
    }

    async fn albums(&self, query: &AlbumQuery) -> DomainResult<PaginatedResult<Album>> {
        let (mut page, mut total) = (queries::albums(query), queries::album_total(query));
        let (rows, total): (Vec<AlbumRow>, i64) = tokio::try_join!(
            page.build_query_as().fetch_all(&self.pool),
            total.build_query_scalar().fetch_one(&self.pool)
        )
        .map_err(read_failed)?;
        Ok(PaginatedResult {
            items: rows.into_iter().map(Album::from).collect(),
            total: unsigned(total),
        })
    }

    async fn album(&self, id: Uuid) -> DomainResult<Option<Album>> {
        let row: Option<AlbumRow> = queries::album(id)
            .build_query_as()
            .fetch_optional(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(row.map(Album::from))
    }

    async fn tracks(&self, query: &TrackQuery) -> DomainResult<PaginatedResult<Track>> {
        let (mut page, mut total) = (queries::tracks(query), queries::track_total(query));
        let (rows, total): (Vec<TrackRow>, i64) = tokio::try_join!(
            page.build_query_as().fetch_all(&self.pool),
            total.build_query_scalar().fetch_one(&self.pool)
        )
        .map_err(read_failed)?;
        Ok(PaginatedResult {
            items: rows
                .into_iter()
                .map(Track::try_from)
                .collect::<DomainResult<_>>()?,
            total: unsigned(total),
        })
    }

    async fn track(&self, id: Uuid) -> DomainResult<Option<Track>> {
        let mut query = queries::track(id);
        let row: Option<TrackRow> = query
            .build_query_as()
            .fetch_optional(&self.pool)
            .await
            .map_err(read_failed)?;
        row.map(Track::try_from).transpose()
    }

    async fn known_tracks(&self, ids: &[Uuid]) -> DomainResult<HashSet<Uuid>> {
        let known: Vec<Uuid> = sqlx::query_scalar("SELECT id FROM tracks WHERE id = ANY($1)")
            .bind(ids)
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(known.into_iter().collect())
    }

    async fn changes(
        &self,
        since: Option<ChangeCursor>,
        limit: u32,
    ) -> DomainResult<LibraryChanges> {
        let (index_id, newest): (Uuid, i64) =
            sqlx::query_as("SELECT index_id, revision FROM library_state")
                .fetch_one(&self.pool)
                .await
                .map_err(read_failed)?;
        // A restored backup can be older than what the client has seen.
        let since = since
            .filter(|since| since.index_id == index_id && since.revision <= unsigned(newest))
            .map(|since| since.revision);
        let mut rows: Vec<(i64, Uuid, bool)> = sqlx::query_as(
            "SELECT revision, id, gone FROM (\
             SELECT revision, id, missing_since IS NOT NULL AS gone FROM tracks \
             UNION ALL SELECT revision, id, true FROM removed_tracks) AS changes \
             WHERE revision > $1 AND ($2 OR NOT gone) ORDER BY revision LIMIT $3",
        )
        .bind(signed(since.unwrap_or_default()))
        .bind(since.is_some())
        .bind(i64::from(limit) + 1)
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        let more = rows.len() > limit as usize;
        rows.truncate(limit as usize);

        let ids = |gone| -> Vec<Uuid> {
            let rows = rows.iter().filter(|row| row.2 == gone);
            rows.map(|row| row.1).collect()
        };
        // A track that changes between the two reads comes again with the next changes.
        let sql = format!(
            "SELECT {TRACK_COLUMNS} FROM tracks \
             WHERE id = ANY($1) AND missing_since IS NULL ORDER BY revision"
        );
        let tracks: Vec<TrackRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(ids(false))
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        let revision = rows.last().map(|row| unsigned(row.0)).or(since);
        Ok(LibraryChanges {
            tracks: tracks
                .into_iter()
                .map(Track::try_from)
                .collect::<DomainResult<_>>()?,
            removed: ids(true),
            cursor: ChangeCursor {
                index_id,
                revision: revision.unwrap_or_default(),
            },
            more,
            from_start: since.is_none(),
        })
    }

    async fn genres(&self) -> DomainResult<Vec<Genre>> {
        let rows: Vec<GenreRow> = sqlx::query_as(
            "SELECT min(genre) AS name, count(DISTINCT album_id) AS album_count, \
             count(*) AS track_count FROM tracks \
             WHERE genre IS NOT NULL AND missing_since IS NULL \
             GROUP BY lower(genre) ORDER BY lower(genre)",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        Ok(rows.into_iter().map(Genre::from).collect())
    }

    async fn folders(&self, parent: &str) -> DomainResult<Vec<Folder>> {
        let prefix = if parent.is_empty() {
            String::new()
        } else {
            format!("{parent}/")
        };
        let rows: Vec<FolderRow> = sqlx::query_as(
            "SELECT split_part(substr(folder, length($1) + 1), '/', 1) AS name, \
             count(*) AS track_count FROM tracks \
             WHERE missing_since IS NULL AND folder <> '' AND starts_with(folder, $1) \
             GROUP BY 1 ORDER BY lower(split_part(substr(folder, length($1) + 1), '/', 1)), 1",
        )
        .bind(prefix)
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        Ok(rows.into_iter().map(|row| row.below(parent)).collect())
    }

    async fn folders_named(&self, terms: &[String], limit: u32) -> DomainResult<Vec<Folder>> {
        let counts: Vec<(String, i64)> = sqlx::query_as(
            "SELECT folder, count(*) FROM tracks \
             WHERE missing_since IS NULL AND folder <> '' GROUP BY folder",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        let counts = counts
            .iter()
            .map(|(folder, count)| (folder.as_str(), unsigned(*count)));
        Ok(folders_named(counts, terms, limit as usize))
    }

    async fn lyrics_with(&self, phrase: &str, limit: u32) -> DomainResult<Vec<LyricsMatch>> {
        let rows: Vec<LyricsRow> = queries::lyrics_with(phrase, limit)
            .build_query_as()
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        let matches = rows.into_iter().map(|row| {
            let folded = row.lyrics_text.lines();
            let mut lines = folded.zip(row.lyrics.lines());
            let line = lines.find(|(folded, _)| folded.contains(phrase));
            Ok(LyricsMatch {
                track: Track::try_from(row.track)?,
                line: line.map(|(_, line)| line.to_owned()).unwrap_or_default(),
            })
        });
        matches.collect()
    }

    async fn files(&self) -> DomainResult<Vec<IndexedFile>> {
        let rows: Vec<FileRow> = sqlx::query_as(sqlx::AssertSqlSafe(FILE_COLUMNS))
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        rows.into_iter().map(IndexedFile::try_from).collect()
    }

    async fn file(&self, path: &TrackPath) -> DomainResult<Option<IndexedFile>> {
        let sql = format!("{FILE_COLUMNS} WHERE path = $1");
        let row: Option<FileRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(path.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(read_failed)?;
        row.map(IndexedFile::try_from).transpose()
    }

    async fn files_like(&self, fingerprint: &str) -> DomainResult<Vec<IndexedFile>> {
        let sql = format!("{FILE_COLUMNS} WHERE fingerprint = $1");
        let rows: Vec<FileRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(fingerprint)
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        rows.into_iter().map(IndexedFile::try_from).collect()
    }

    async fn save(&self, track: &Track) -> DomainResult<Track> {
        let (mut transaction, revision) = begin(&self.pool).await?;
        let replaced: Option<(Uuid, Uuid)> =
            sqlx::query_as("SELECT album_id, artist_id FROM tracks WHERE id = $1")
                .bind(track.id)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(write_failed)?;

        let tags = &track.tags;
        let artist_id = save_artist(&mut transaction, tags.artist_name()).await?;
        let album_artist_id = save_artist(&mut transaction, tags.album_artist_name()).await?;
        let album_id = save_album(&mut transaction, album_artist_id, tags.album_title()).await?;
        let path = track.path.as_str();
        let properties = &track.properties;
        let search_text = fold(&format!(
            "{} {} {} {}",
            track.title,
            tags.artist_name(),
            tags.album_artist_name(),
            tags.album_title()
        ));
        sqlx::query(
            "INSERT INTO tracks (id, album_id, artist_id, uploaded_by, revision, added_at, \
             modified_at, duration_ms, size, bitrate_kbps, sample_rate, channels, \
             bit_depth, year, track_number, disc_number, compilation, path, folder, format, \
             fingerprint, title_key, search_text, title, artist, album, album_artist, genre) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, \
             $17, $18, $19, $20, $21, $22, $23, $24, $25, $26, $27, $28) \
             ON CONFLICT (id) DO UPDATE SET album_id = excluded.album_id, \
             artist_id = excluded.artist_id, revision = excluded.revision, \
             modified_at = excluded.modified_at, missing_since = NULL, \
             duration_ms = excluded.duration_ms, size = excluded.size, \
             bitrate_kbps = excluded.bitrate_kbps, sample_rate = excluded.sample_rate, \
             channels = excluded.channels, \
             bit_depth = excluded.bit_depth, year = excluded.year, \
             track_number = excluded.track_number, disc_number = excluded.disc_number, \
             compilation = excluded.compilation, path = excluded.path, \
             folder = excluded.folder, format = excluded.format, \
             fingerprint = excluded.fingerprint, title_key = excluded.title_key, \
             search_text = excluded.search_text, title = excluded.title, \
             artist = excluded.artist, album = excluded.album, \
             album_artist = excluded.album_artist, genre = excluded.genre",
        )
        .bind(track.id)
        .bind(album_id)
        .bind(artist_id)
        .bind(track.uploaded_by.map(|user| user.0))
        .bind(revision)
        .bind(track.added_at.to_sqlx())
        .bind(track.modified_at.to_sqlx())
        .bind(signed(properties.duration_ms))
        .bind(signed(track.size))
        .bind(number(properties.bitrate_kbps))
        .bind(number(properties.sample_rate))
        .bind(properties.channels.map(i32::from))
        .bind(properties.bit_depth.map(i32::from))
        .bind(tags.year.map(i32::from))
        .bind(number(tags.track_number))
        .bind(number(tags.disc_number))
        .bind(tags.compilation)
        .bind(path)
        .bind(path.rsplit_once('/').map_or("", |(folder, _)| folder))
        .bind(properties.format.extension())
        .bind(&track.fingerprint)
        .bind(fold(&track.title))
        .bind(search_text)
        .bind(&tags.title)
        .bind(&tags.artist)
        .bind(&tags.album)
        .bind(&tags.album_artist)
        .bind(&tags.genre)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        if let Some((old_album_id, old_artist_id)) = replaced {
            prune(&mut transaction, old_album_id, old_artist_id).await?;
        }
        transaction.commit().await.map_err(write_failed)?;
        Ok(Track {
            album_id,
            artist_id,
            ..track.clone()
        })
    }

    async fn save_lyrics(
        &self,
        id: Uuid,
        lyrics: Option<&Lyrics>,
        modified_at: Option<jiff::Timestamp>,
    ) -> DomainResult<()> {
        let words = lyrics.map(Lyrics::words);
        let folded = words.as_ref().map(|words| {
            let lines: Vec<String> = words.lines().map(fold).collect();
            lines.join("\n")
        });
        let (mut transaction, revision) = begin(&self.pool).await?;
        sqlx::query(
            "UPDATE tracks SET revision = $2, lyrics = $3, lyrics_text = $4, \
             lyrics_modified_at = $5 WHERE id = $1",
        )
        .bind(id)
        .bind(revision)
        .bind(words)
        .bind(folded)
        .bind(modified_at.map(|time| time.to_sqlx()))
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        transaction.commit().await.map_err(write_failed)
    }

    async fn mark_missing(&self, id: Uuid) -> DomainResult<()> {
        let (mut transaction, revision) = begin(&self.pool).await?;
        sqlx::query("UPDATE tracks SET missing_since = now(), revision = $2 WHERE id = $1")
            .bind(id)
            .bind(revision)
            .execute(&mut *transaction)
            .await
            .map_err(write_failed)?;
        transaction.commit().await.map_err(write_failed)
    }

    async fn delete(&self, id: Uuid) -> DomainResult<()> {
        let (mut transaction, revision) = begin(&self.pool).await?;
        sqlx::query(
            "UPDATE playlists SET revision = $2 WHERE id IN \
             (SELECT playlist_id FROM playlist_entries WHERE track_id = $1)",
        )
        .bind(id)
        .bind(revision)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        let deleted: Option<(Uuid, Uuid)> =
            sqlx::query_as("DELETE FROM tracks WHERE id = $1 RETURNING album_id, artist_id")
                .bind(id)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(write_failed)?;
        if let Some((album_id, artist_id)) = deleted {
            sqlx::query("INSERT INTO removed_tracks (revision, id) VALUES ($1, $2)")
                .bind(revision)
                .bind(id)
                .execute(&mut *transaction)
                .await
                .map_err(write_failed)?;
            prune(&mut transaction, album_id, artist_id).await?;
        }
        transaction.commit().await.map_err(write_failed)
    }
}

#[cfg(test)]
mod tests {
    use homebeats_core::{
        AlbumSort, AudioFile, AudioProperties, PaginationOptions, TrackSort, TrackTags,
        search_terms,
    };
    use jiff::Timestamp;

    use super::*;
    use crate::operations::migrate;

    async fn repository(pool: &DbPool) -> SqlxLibraryRepository {
        migrate::prepare(pool, true).await.expect("migrated");
        SqlxLibraryRepository::new(pool.clone())
    }

    fn track(artist: &str, album: &str, title: &str) -> Track {
        let file = AudioFile {
            tags: TrackTags {
                title: Some(title.to_owned()),
                artist: Some(artist.to_owned()),
                album: Some(album.to_owned()),
                genre: Some("Rock".to_owned()),
                year: Some(1999),
                track_number: Some(3),
                ..TrackTags::default()
            },
            properties: AudioProperties {
                format: AudioFormat::Flac,
                duration_ms: 60_000,
                bitrate_kbps: Some(900),
                sample_rate: Some(44_100),
                channels: Some(2),
                bit_depth: Some(16),
            },
            fingerprint: format!("{artist}{title}"),
            size: 1000,
            modified_at: Timestamp::UNIX_EPOCH,
        };
        let path = TrackPath::new(format!("{artist}/{album}/{title}.flac")).expect("valid path");
        Track::indexed(Uuid::now_v7(), path, file, Timestamp::UNIX_EPOCH, None)
    }

    fn titles(tracks: &PaginatedResult<Track>) -> Vec<&str> {
        tracks
            .items
            .iter()
            .map(|track| track.title.as_str())
            .collect()
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn saves_and_reads_back_a_track(pool: DbPool) {
        let library = repository(&pool).await;
        let saved = library
            .save(&track("Björk", "Homogenic", "Jóga"))
            .await
            .expect("saved");
        assert_eq!(
            library.track(saved.id).await.expect("read"),
            Some(saved.clone())
        );
        let same_artist = library
            .save(&track("bjork", "Post", "Hyperballad"))
            .await
            .expect("saved");
        assert_eq!(same_artist.artist_id, saved.artist_id, "one artist");

        let query = TrackQuery {
            terms: search_terms("joga bjork"),
            ..TrackQuery::default()
        };
        assert_eq!(
            titles(&library.tracks(&query).await.expect("found")),
            ["Jóga"]
        );
        let wildcard = TrackQuery {
            terms: search_terms("%"),
            ..TrackQuery::default()
        };
        assert_eq!(library.tracks(&wildcard).await.expect("read").total, 0);
        let summary = library.summary().await.expect("summary");
        assert_eq!(
            (
                summary.artist_count,
                summary.album_count,
                summary.track_count
            ),
            (1, 2, 2)
        );
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn finds_a_phrase_in_the_lyrics(pool: DbPool) {
        let library = repository(&pool).await;
        let saved = library
            .save(&track("Björk", "Homogenic", "Jóga"))
            .await
            .expect("saved");
        let lyrics = Lyrics::parse("[00:01]First line\n[00:02]All the  Ácçidents").expect("lyrics");
        library
            .save_lyrics(saved.id, Some(&lyrics), None)
            .await
            .expect("saved");
        let found = library.lyrics_with("the acc", 5).await.expect("found");
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, "All the  Ácçidents");
        assert_eq!(found[0].track.id, saved.id);
        let across = library.lyrics_with("line all", 5).await.expect("found");
        assert!(across.is_empty(), "a phrase stays within a line");
        // Saving the track again, as after an edit of its tags, keeps the lyrics.
        library.save(&saved).await.expect("saved");
        let found = library.lyrics_with("the acc", 5).await.expect("found");
        assert_eq!(found.len(), 1);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn browses_by_every_view(pool: DbPool) {
        let library = repository(&pool).await;
        let first = library
            .save(&track("The Alpha", "One", "A"))
            .await
            .expect("saved");
        library
            .save(&track("Beta", "Two", "B"))
            .await
            .expect("saved");
        library
            .save(&track("Beta", "Two", "C"))
            .await
            .expect("saved");

        for sort in [
            AlbumSort::Title,
            AlbumSort::Artist,
            AlbumSort::Added,
            AlbumSort::Year,
            AlbumSort::Random,
        ] {
            let query = AlbumQuery {
                sort,
                genre: Some("rock".to_owned()),
                ..AlbumQuery::default()
            };
            assert_eq!(library.albums(&query).await.expect("albums").total, 2);
        }
        for sort in [
            TrackSort::Album,
            TrackSort::Title,
            TrackSort::Added,
            TrackSort::Random,
        ] {
            let query = TrackQuery {
                sort,
                page: PaginationOptions {
                    limit: 2,
                    offset: 0,
                },
                ..TrackQuery::default()
            };
            let page = library.tracks(&query).await.expect("tracks");
            assert_eq!((page.items.len(), page.total), (2, 3));
        }
        let query = TrackQuery {
            terms: vec!["b".to_owned()],
            sort: TrackSort::Match,
            ..TrackQuery::default()
        };
        let found = library.tracks(&query).await.expect("tracks").items;
        assert_eq!(
            found[0].tags.title.as_deref(),
            Some("B"),
            "a title comes before an artist"
        );
        let artists = library
            .artists(&ArtistQuery::default())
            .await
            .expect("artists");
        let names: Vec<_> = artists
            .items
            .iter()
            .map(|artist| artist.name.as_str())
            .collect();
        assert_eq!(names, ["The Alpha", "Beta"], "`The` does not count");

        let album = library
            .album(first.album_id)
            .await
            .expect("read")
            .expect("album");
        assert_eq!(
            (album.track_count, album.duration_ms, album.year),
            (1, 60_000, Some(1999))
        );
        let artist = library
            .artist(first.artist_id)
            .await
            .expect("read")
            .expect("artist");
        assert_eq!((artist.album_count, artist.track_count), (1, 1));

        let genres = library.genres().await.expect("genres");
        assert_eq!((genres.len(), genres[0].track_count), (1, 3));
        let top = library.folders("").await.expect("folders");
        assert_eq!(top[0].path, "Beta");
        let below = library.folders("Beta").await.expect("folders");
        assert_eq!(
            (below[0].path.as_str(), below[0].track_count),
            ("Beta/Two", 2)
        );
        let named = library
            .folders_named(&search_terms("two"), 9)
            .await
            .expect("folders");
        assert_eq!(named, below);
        let summary = library.summary().await.expect("summary");
        assert_eq!(summary.years, [1999]);
        assert_eq!(summary.formats, [AudioFormat::Flac]);
        for (format, total) in [(AudioFormat::Flac, 3), (AudioFormat::Mp3, 0)] {
            let query = TrackQuery {
                format: Some(format),
                ..TrackQuery::default()
            };
            assert_eq!(library.tracks(&query).await.expect("tracks").total, total);
        }
        let query = TrackQuery {
            folder: Some("Beta/Two".to_owned()),
            ..TrackQuery::default()
        };
        assert_eq!(
            titles(&library.tracks(&query).await.expect("tracks")),
            ["B", "C"]
        );
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn missing_tracks_hide_and_return(pool: DbPool) {
        let library = repository(&pool).await;
        let saved = library
            .save(&track("Artist", "Album", "Song"))
            .await
            .expect("saved");
        library.mark_missing(saved.id).await.expect("marked");
        assert_eq!(library.track(saved.id).await.expect("read"), None);
        assert_eq!(library.album(saved.album_id).await.expect("read"), None);
        assert_eq!(library.artist(saved.artist_id).await.expect("read"), None);
        assert!(library.files().await.expect("files")[0].missing);
        assert!(library.files_like(&saved.fingerprint).await.expect("files")[0].missing);

        library.save(&saved).await.expect("returned");
        assert!(
            !library
                .file(&saved.path)
                .await
                .expect("read")
                .expect("indexed")
                .missing
        );
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn changes_leave_no_empty_albums_or_artists(pool: DbPool) {
        let library = repository(&pool).await;
        let saved = library
            .save(&track("Old", "Old", "Song"))
            .await
            .expect("saved");
        let mut renamed = saved.clone();
        renamed.tags.artist = Some("New".to_owned());
        renamed.tags.album = Some("New".to_owned());
        library.save(&renamed).await.expect("renamed");
        assert_eq!(library.artist(saved.artist_id).await.expect("read"), None);
        library.delete(saved.id).await.expect("deleted");
        let left: i64 = sqlx::query_scalar(
            "SELECT (SELECT count(*) FROM albums) + (SELECT count(*) FROM artists)",
        )
        .fetch_one(&pool)
        .await
        .expect("counted");
        assert_eq!(left, 0);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn clients_follow_every_change(pool: DbPool) {
        let library = repository(&pool).await;
        let mut saved = Vec::new();
        for title in ["A", "B", "C"] {
            let track = track("Artist", "Album", title);
            saved.push(library.save(&track).await.expect("saved"));
        }
        library.mark_missing(saved[2].id).await.expect("marked");

        let first = library.changes(None, 1).await.expect("changes");
        assert_eq!(first.tracks, saved[..1]);
        assert!(first.more && first.from_start);
        let rest = library.changes(Some(first.cursor), 10).await;
        let rest = rest.expect("changes");
        assert_eq!(rest.tracks, saved[1..2]);
        assert_eq!(rest.removed, [saved[2].id]);
        assert!(!rest.more && !rest.from_start);

        library
            .save_lyrics(saved[0].id, None, None)
            .await
            .expect("saved");
        library.delete(saved[1].id).await.expect("deleted");
        let next = library.changes(Some(rest.cursor), 10).await;
        let next = next.expect("changes");
        assert_eq!(next.tracks, saved[..1]);
        assert_eq!(next.removed, [saved[1].id]);
        let quiet = library.changes(Some(next.cursor), 10).await;
        let quiet = quiet.expect("changes");
        assert!(quiet.tracks.is_empty() && quiet.removed.is_empty());
        assert_eq!(quiet.cursor, next.cursor);

        for unknown in [
            ChangeCursor {
                index_id: Uuid::now_v7(),
                ..next.cursor
            },
            ChangeCursor {
                revision: next.cursor.revision + 1,
                ..next.cursor
            },
        ] {
            let again = library.changes(Some(unknown), 10).await;
            let again = again.expect("changes");
            assert!(again.from_start);
            assert_eq!(again.tracks, saved[..1]);
        }
    }
}
