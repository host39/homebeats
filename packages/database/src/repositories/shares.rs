use async_trait::async_trait;
use homebeats_core::{
    DomainError, DomainResult, NewShare, Share, ShareRepository, ShareSubject, UserId,
};
use jiff_sqlx::{Timestamp, ToSqlx};
use uuid::Uuid;

use crate::types::DbPool;

pub struct SqlxShareRepository {
    pool: DbPool,
}

impl SqlxShareRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ShareRow {
    created_at: Timestamp,
    expires_at: Timestamp,
    id: Uuid,
    owner_id: Uuid,
    track_id: Option<Uuid>,
    album_id: Option<Uuid>,
    playlist_id: Option<Uuid>,
    downloadable: bool,
    name: String,
}

impl TryFrom<ShareRow> for Share {
    type Error = DomainError;

    fn try_from(row: ShareRow) -> DomainResult<Self> {
        let track = row.track_id.map(ShareSubject::Track);
        let album = row.album_id.map(ShareSubject::Album);
        let playlist = row.playlist_id.map(ShareSubject::Playlist);
        Ok(Self {
            id: row.id,
            owner: UserId(row.owner_id),
            subject: track.or(album).or(playlist).ok_or_else(|| {
                DomainError::internal("database.shares.subject.missing", "a share opens nothing")
            })?,
            name: row.name,
            downloadable: row.downloadable,
            created_at: row.created_at.to_jiff(),
            expires_at: row.expires_at.to_jiff(),
        })
    }
}

fn read_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.shares.read.failed", error)
}

fn write_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.shares.write.failed", error)
}

#[async_trait]
impl ShareRepository for SqlxShareRepository {
    async fn list(&self, owner: UserId, now: jiff::Timestamp) -> DomainResult<Vec<Share>> {
        let rows: Vec<ShareRow> = sqlx::query_as(
            "SELECT created_at, expires_at, id, owner_id, track_id, album_id, playlist_id, \
             downloadable, name \
             FROM shares WHERE owner_id = $1 AND expires_at > $2 ORDER BY id DESC",
        )
        .bind(owner.0)
        .bind(now.to_sqlx())
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        rows.into_iter().map(Share::try_from).collect()
    }

    async fn get(&self, id: Uuid, now: jiff::Timestamp) -> DomainResult<Option<Share>> {
        let row: Option<ShareRow> = sqlx::query_as(
            "SELECT created_at, expires_at, id, owner_id, track_id, album_id, playlist_id, \
             downloadable, name \
             FROM shares WHERE id = $1 AND expires_at > $2",
        )
        .bind(id)
        .bind(now.to_sqlx())
        .fetch_optional(&self.pool)
        .await
        .map_err(read_failed)?;
        row.map(Share::try_from).transpose()
    }

    async fn create(&self, share: &NewShare) -> DomainResult<Share> {
        sqlx::query("DELETE FROM shares WHERE expires_at <= $1")
            .bind(share.created_at.to_sqlx())
            .execute(&self.pool)
            .await
            .map_err(write_failed)?;
        let (track, album, playlist) = match share.subject {
            ShareSubject::Track(id) => (Some(id), None, None),
            ShareSubject::Album(id) => (None, Some(id), None),
            ShareSubject::Playlist(id) => (None, None, Some(id)),
        };
        let id = Uuid::now_v7();
        sqlx::query(
            "INSERT INTO shares \
             (created_at, expires_at, id, owner_id, track_id, album_id, playlist_id, \
             downloadable, name) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)",
        )
        .bind(share.created_at.to_sqlx())
        .bind(share.expires_at.to_sqlx())
        .bind(id)
        .bind(share.owner.0)
        .bind(track)
        .bind(album)
        .bind(playlist)
        .bind(share.downloadable)
        .bind(&share.name)
        .execute(&self.pool)
        .await
        .map_err(write_failed)?;
        Ok(Share {
            id,
            owner: share.owner,
            subject: share.subject,
            name: share.name.clone(),
            downloadable: share.downloadable,
            created_at: share.created_at,
            expires_at: share.expires_at,
        })
    }

    async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<bool> {
        let deleted = sqlx::query("DELETE FROM shares WHERE id = $1 AND owner_id = $2")
            .bind(id)
            .bind(owner.0)
            .execute(&self.pool)
            .await
            .map_err(write_failed)?;
        Ok(deleted.rows_affected() == 1)
    }
}
