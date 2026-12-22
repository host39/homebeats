use async_trait::async_trait;
use homebeats_core::{
    Chapter, ChapterVersion, DomainError, DomainResult, HistoryRepository, NewChapter, UserId,
};
use uuid::Uuid;

use crate::types::DbPool;

pub struct SqlxHistoryRepository {
    pool: DbPool,
}

impl SqlxHistoryRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct ChapterRow {
    id: Uuid,
    version: Uuid,
    kid: String,
    sealed: String,
}

fn read_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.history.read.failed", error)
}

fn write_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.history.write.failed", error)
}

#[async_trait]
impl HistoryRepository for SqlxHistoryRepository {
    async fn list(&self, owner: UserId) -> DomainResult<Vec<ChapterVersion>> {
        let rows: Vec<(Uuid, Uuid, String)> = sqlx::query_as(
            "SELECT id, version, kid FROM history_chapters WHERE owner_id = $1 ORDER BY id",
        )
        .bind(owner.0)
        .fetch_all(&self.pool)
        .await
        .map_err(read_failed)?;
        let version = |(id, version, kid)| ChapterVersion { id, version, kid };
        Ok(rows.into_iter().map(version).collect())
    }

    async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Option<Chapter>> {
        let row: Option<ChapterRow> = sqlx::query_as(
            "SELECT id, version, kid, sealed FROM history_chapters \
             WHERE owner_id = $1 AND id = $2",
        )
        .bind(owner.0)
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .map_err(read_failed)?;
        Ok(row.map(|row| Chapter {
            id: row.id,
            version: row.version,
            kid: row.kid,
            sealed: row.sealed,
        }))
    }

    async fn save(&self, owner: UserId, chapter: &NewChapter) -> DomainResult<Option<Uuid>> {
        let version = Uuid::new_v4();
        let query = match chapter.replaces {
            Some(replaces) => sqlx::query(
                "UPDATE history_chapters SET version = $3, kid = $4, sealed = $5 \
                 WHERE owner_id = $1 AND id = $2 AND version = $6",
            )
            .bind(owner.0)
            .bind(chapter.id)
            .bind(version)
            .bind(&chapter.kid)
            .bind(&chapter.sealed)
            .bind(replaces),
            None => sqlx::query(
                "INSERT INTO history_chapters (owner_id, id, version, kid, sealed) \
                 VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
            )
            .bind(owner.0)
            .bind(chapter.id)
            .bind(version)
            .bind(&chapter.kid)
            .bind(&chapter.sealed),
        };
        let written = query.execute(&self.pool).await.map_err(write_failed)?;
        Ok((written.rows_affected() == 1).then_some(version))
    }

    async fn delete(&self, owner: UserId, id: Uuid, version: Uuid) -> DomainResult<bool> {
        let deleted = sqlx::query(
            "DELETE FROM history_chapters WHERE owner_id = $1 AND id = $2 AND version = $3",
        )
        .bind(owner.0)
        .bind(id)
        .bind(version)
        .execute(&self.pool)
        .await
        .map_err(write_failed)?;
        Ok(deleted.rows_affected() == 1)
    }
}
