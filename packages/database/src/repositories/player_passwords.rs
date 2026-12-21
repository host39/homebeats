use async_trait::async_trait;
use homebeats_core::{DomainError, DomainResult, PlayerPassword, PlayerPasswordRepository, UserId};
use jiff_sqlx::{Timestamp, ToSqlx};
use uuid::Uuid;

use crate::types::DbPool;

pub struct SqlxPlayerPasswordRepository {
    pool: DbPool,
}

impl SqlxPlayerPasswordRepository {
    pub fn new(pool: DbPool) -> Self {
        Self { pool }
    }
}

#[derive(sqlx::FromRow)]
struct PasswordRow {
    created_at: Timestamp,
    user_id: Uuid,
    username: String,
    sealed: Vec<u8>,
}

impl From<PasswordRow> for PlayerPassword {
    fn from(row: PasswordRow) -> Self {
        Self {
            user_id: UserId(row.user_id),
            username: row.username,
            sealed: row.sealed,
            created_at: row.created_at.to_jiff(),
        }
    }
}

fn read_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.player-passwords.read.failed", error)
}

fn write_failed(error: sqlx::Error) -> DomainError {
    DomainError::internal("database.player-passwords.write.failed", error)
}

#[async_trait]
impl PlayerPasswordRepository for SqlxPlayerPasswordRepository {
    async fn get(&self, account: UserId) -> DomainResult<Option<PlayerPassword>> {
        let row: Option<PasswordRow> = sqlx::query_as(
            "SELECT created_at, user_id, username, sealed FROM player_passwords \
             WHERE user_id = $1",
        )
        .bind(account.0)
        .fetch_optional(&self.pool)
        .await
        .map_err(read_failed)?;
        Ok(row.map(PlayerPassword::from))
    }

    async fn find(&self, username: &str) -> DomainResult<Option<PlayerPassword>> {
        let row: Option<PasswordRow> = sqlx::query_as(
            "SELECT created_at, user_id, username, sealed FROM player_passwords \
             WHERE lower(username) = lower($1)",
        )
        .bind(username)
        .fetch_optional(&self.pool)
        .await
        .map_err(read_failed)?;
        Ok(row.map(PlayerPassword::from))
    }

    async fn save(&self, password: &PlayerPassword) -> DomainResult<()> {
        let mut transaction = self.pool.begin().await.map_err(write_failed)?;
        sqlx::query(
            "DELETE FROM player_passwords WHERE user_id = $1 OR lower(username) = lower($2)",
        )
        .bind(password.user_id.0)
        .bind(&password.username)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        sqlx::query(
            "INSERT INTO player_passwords (created_at, user_id, username, sealed) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(password.created_at.to_sqlx())
        .bind(password.user_id.0)
        .bind(&password.username)
        .bind(&password.sealed)
        .execute(&mut *transaction)
        .await
        .map_err(write_failed)?;
        transaction.commit().await.map_err(write_failed)
    }

    async fn delete(&self, account: UserId) -> DomainResult<()> {
        sqlx::query("DELETE FROM player_passwords WHERE user_id = $1")
            .bind(account.0)
            .execute(&self.pool)
            .await
            .map_err(write_failed)?;
        Ok(())
    }
}
