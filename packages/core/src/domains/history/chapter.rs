use async_trait::async_trait;
use uuid::Uuid;

use crate::shared::errors::DomainResult;
use crate::shared::types::UserId;

/// A part of a play history, sealed on the listener's device. How many plays it holds, and when
/// it was last written, stays with the devices.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Chapter {
    pub id: Uuid,
    /// Random, and new with every write.
    pub version: Uuid,
    /// The id of the key that sealed it.
    pub kid: String,
    pub sealed: String,
}

/// What a device needs to know which chapters changed.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ChapterVersion {
    pub id: Uuid,
    pub version: Uuid,
    pub kid: String,
}

/// A chapter as a device writes it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewChapter {
    pub id: Uuid,
    /// The version it replaces, or `None` for a new chapter.
    pub replaces: Option<Uuid>,
    pub kid: String,
    pub sealed: String,
}

/// Which key encrypts an account.
#[async_trait]
pub trait AccountKeys: Send + Sync {
    /// Refuses a record that the account's current key did not seal.
    async fn admit(&self, account: UserId, kid: &str) -> DomainResult<()>;
}

#[async_trait]
pub trait HistoryRepository: Send + Sync {
    async fn list(&self, owner: UserId) -> DomainResult<Vec<ChapterVersion>>;
    async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Option<Chapter>>;
    /// Writes the chapter and answers its new version, or `None` when another device was faster.
    async fn save(&self, owner: UserId, chapter: &NewChapter) -> DomainResult<Option<Uuid>>;
    /// Deletes the chapter if it still has `version`. `false` when another device changed it.
    async fn delete(&self, owner: UserId, id: Uuid, version: Uuid) -> DomainResult<bool>;
}
