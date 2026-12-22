use async_trait::async_trait;
use homebeats_core::{
    DomainError, DomainResult, Playlist, PlaylistEntry, PlaylistRepository, Track, UserId,
};
use jiff_sqlx::Timestamp;
use sqlx::{PgConnection, Postgres, Transaction};
use uuid::Uuid;

use crate::repositories::library::{TRACK_COLUMNS, TrackRow, begin, unsigned};
use crate::types::DbPool;

pub struct SqlxPlaylistRepository {
    pool: DbPool,
}

impl SqlxPlaylistRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }

    /// Starts a change of the owner's playlist and marks it changed. The updated row stays
    /// locked, so changes to one playlist follow each other.
    async fn change(
        &self,
        owner: UserId,
        id: Uuid,
    ) -> DomainResult<Option<Transaction<'static, Postgres>>> {
        let (mut transaction, revision) = begin(&self.pool).await?;
        let changed = sqlx::query(
            "UPDATE playlists SET revision = $3, updated_at = now() \
             WHERE id = $1 AND owner_id = $2",
        )
        .bind(id)
        .bind(owner.0)
        .bind(revision)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        Ok((changed.rows_affected() == 1).then_some(transaction))
    }
}

fn read_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.playlists.read.failed", error)
}

fn write_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.playlists.write.failed", error)
}

#[derive(sqlx::FromRow)]
struct PlaylistRow {
    created_at: Timestamp,
    updated_at: Timestamp,
    revision: i64,
    track_count: i64,
    duration_ms: i64,
    id: Uuid,
    owner_id: Uuid,
    name: String,
}

impl From<PlaylistRow> for Playlist {
    fn from(row: PlaylistRow) -> Self {
        Self {
            id: row.id,
            owner: UserId(row.owner_id),
            name: row.name,
            revision: unsigned(row.revision),
            track_count: unsigned(row.track_count),
            duration_ms: unsigned(row.duration_ms),
            created_at: row.created_at.to_jiff(),
            updated_at: row.updated_at.to_jiff(),
        }
    }
}

#[derive(sqlx::FromRow)]
struct EntryRow {
    entry_id: Uuid,
    #[sqlx(flatten)]
    track: TrackRow,
}

/// `$1` is the owner; `$2` one playlist, or null for all.
const PLAYLISTS: &str = "SELECT playlists.created_at, playlists.updated_at, playlists.revision, \
    count(tracks.id) AS track_count, coalesce(sum(tracks.duration_ms), 0)::bigint AS duration_ms, \
    playlists.id, playlists.owner_id, playlists.name FROM playlists \
    LEFT JOIN playlist_entries ON playlist_entries.playlist_id = playlists.id \
    LEFT JOIN tracks ON tracks.id = playlist_entries.track_id AND tracks.missing_since IS NULL \
    WHERE playlists.owner_id = $1 AND ($2::uuid IS NULL OR playlists.id = $2) \
    GROUP BY playlists.id ORDER BY lower(playlists.name), playlists.id";

async fn append(
    connection: &mut PgConnection,
    playlist_id: Uuid,
    tracks: &[Uuid],
) -> DomainResult<()> {
    let ids: Vec<Uuid> = tracks.iter().map(|_| Uuid::now_v7()).collect();
    sqlx::query(
        "INSERT INTO playlist_entries (position, id, playlist_id, track_id) \
         SELECT added.place + coalesce( \
           (SELECT max(position) FROM playlist_entries WHERE playlist_id = $1), 0), \
           added.id, $1, added.track_id \
         FROM unnest($2::uuid[], $3::uuid[]) WITH ORDINALITY AS added (id, track_id, place)",
    )
    .bind(playlist_id)
    .bind(ids)
    .bind(tracks)
    .execute(connection)
    .await
    .map_err(write_failed)?;
    Ok(())
}

#[async_trait]
impl PlaylistRepository for SqlxPlaylistRepository {
    async fn list(&self, owner: UserId) -> DomainResult<Vec<Playlist>> {
        let rows: Vec<PlaylistRow> = sqlx::query_as(PLAYLISTS)
            .bind(owner.0)
            .bind(None::<Uuid>)
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(rows.into_iter().map(Playlist::from).collect())
    }

    async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Option<Playlist>> {
        let row: Option<PlaylistRow> = sqlx::query_as(PLAYLISTS)
            .bind(owner.0)
            .bind(id)
            .fetch_optional(&self.pool)
            .await
            .map_err(read_failed)?;
        Ok(row.map(Playlist::from))
    }

    async fn entries(&self, id: Uuid) -> DomainResult<Vec<PlaylistEntry>> {
        let sql = format!(
            "SELECT playlist_entries.id AS entry_id, {TRACK_COLUMNS} FROM playlist_entries \
             JOIN tracks ON tracks.id = playlist_entries.track_id \
             AND tracks.missing_since IS NULL \
             WHERE playlist_entries.playlist_id = $1 ORDER BY playlist_entries.position"
        );
        let rows: Vec<EntryRow> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_all(&self.pool)
            .await
            .map_err(read_failed)?;
        rows.into_iter()
            .map(|row| {
                Ok(PlaylistEntry {
                    id: row.entry_id,
                    track: Track::try_from(row.track)?,
                })
            })
            .collect()
    }

    async fn holds(&self, id: Uuid, track: Uuid) -> DomainResult<bool> {
        sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM playlist_entries \
             WHERE playlist_id = $1 AND track_id = $2)",
        )
        .bind(id)
        .bind(track)
        .fetch_one(&self.pool)
        .await
        .map_err(read_failed)
    }

    async fn create(&self, owner: UserId, name: &str, tracks: &[Uuid]) -> DomainResult<Uuid> {
        let (mut transaction, revision) = begin(&self.pool).await?;
        let id = Uuid::now_v7();
        sqlx::query("INSERT INTO playlists (revision, id, owner_id, name) VALUES ($1, $2, $3, $4)")
            .bind(revision)
            .bind(id)
            .bind(owner.0)
            .bind(name)
            .execute(&mut *transaction)
            .await
            .map_err(write_failed)?;
        append(&mut transaction, id, tracks).await?;
        transaction.commit().await.map_err(write_failed)?;
        Ok(id)
    }

    async fn rename(&self, owner: UserId, id: Uuid, name: &str) -> DomainResult<bool> {
        let Some(mut transaction) = self.change(owner, id).await? else {
            return Ok(false);
        };
        sqlx::query("UPDATE playlists SET name = $2 WHERE id = $1")
            .bind(id)
            .bind(name)
            .execute(&mut *transaction)
            .await
            .map_err(write_failed)?;
        transaction.commit().await.map_err(write_failed)?;
        Ok(true)
    }

    async fn append(&self, owner: UserId, id: Uuid, tracks: &[Uuid]) -> DomainResult<bool> {
        let Some(mut transaction) = self.change(owner, id).await? else {
            return Ok(false);
        };
        append(&mut transaction, id, tracks).await?;
        transaction.commit().await.map_err(write_failed)?;
        Ok(true)
    }

    async fn replace(&self, owner: UserId, id: Uuid, tracks: &[Uuid]) -> DomainResult<bool> {
        let Some(mut transaction) = self.change(owner, id).await? else {
            return Ok(false);
        };
        sqlx::query("DELETE FROM playlist_entries WHERE playlist_id = $1")
            .bind(id)
            .execute(&mut *transaction)
            .await
            .map_err(write_failed)?;
        append(&mut transaction, id, tracks).await?;
        transaction.commit().await.map_err(write_failed)?;
        Ok(true)
    }

    async fn remove(&self, owner: UserId, id: Uuid, entry: Uuid) -> DomainResult<bool> {
        let Some(mut transaction) = self.change(owner, id).await? else {
            return Ok(false);
        };
        let removed =
            sqlx::query("DELETE FROM playlist_entries WHERE id = $1 AND playlist_id = $2")
                .bind(entry)
                .bind(id)
                .execute(&mut *transaction)
                .await
                .map_err(write_failed)?;
        if removed.rows_affected() == 0 {
            return Ok(false);
        }
        transaction.commit().await.map_err(write_failed)?;
        Ok(true)
    }

    async fn move_entry(
        &self,
        owner: UserId,
        id: Uuid,
        entry: Uuid,
        before: Option<Uuid>,
    ) -> DomainResult<bool> {
        let Some(mut transaction) = self.change(owner, id).await? else {
            return Ok(false);
        };
        let place: Option<i64> = sqlx::query_scalar(
            "SELECT CASE WHEN $2::uuid IS NULL THEN max(position) + 1 \
             ELSE max(position) FILTER (WHERE id = $2) END \
             FROM playlist_entries WHERE playlist_id = $1",
        )
        .bind(id)
        .bind(before)
        .fetch_one(&mut *transaction)
        .await
        .map_err(write_failed)?;
        let Some(place) = place else {
            return Ok(false);
        };
        sqlx::query(
            "UPDATE playlist_entries SET position = position + 1 \
             WHERE playlist_id = $1 AND position >= $2",
        )
        .bind(id)
        .bind(place)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        let moved = sqlx::query(
            "UPDATE playlist_entries SET position = $3 WHERE id = $1 AND playlist_id = $2",
        )
        .bind(entry)
        .bind(id)
        .bind(place)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        if moved.rows_affected() == 0 {
            return Ok(false);
        }
        transaction.commit().await.map_err(write_failed)?;
        Ok(true)
    }

    async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<bool> {
        let deleted = sqlx::query("DELETE FROM playlists WHERE id = $1 AND owner_id = $2")
            .bind(id)
            .bind(owner.0)
            .execute(&self.pool)
            .await
            .map_err(write_failed)?;
        Ok(deleted.rows_affected() == 1)
    }
}
