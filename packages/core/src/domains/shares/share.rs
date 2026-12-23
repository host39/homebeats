use async_trait::async_trait;
use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::errors::DomainResult;
use crate::shared::types::UserId;

/// What a link opens, by id.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ShareSubject {
    Track(Uuid),
    Album(Uuid),
    Playlist(Uuid),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NewShare {
    pub owner: UserId,
    pub subject: ShareSubject,
    /// What it was called when the person shared it.
    pub name: String,
    /// Whether the link also saves the files, or only plays them.
    pub downloadable: bool,
    pub created_at: Timestamp,
    pub expires_at: Timestamp,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Share {
    pub id: Uuid,
    pub owner: UserId,
    pub subject: ShareSubject,
    pub name: String,
    /// Whether the link also saves the files, or only plays them.
    pub downloadable: bool,
    pub created_at: Timestamp,
    pub expires_at: Timestamp,
}

/// Shares that have ended read as missing. A share goes away with what it opens.
#[async_trait]
pub trait ShareRepository: Send + Sync {
    /// Newest first.
    async fn list(&self, owner: UserId, now: Timestamp) -> DomainResult<Vec<Share>>;
    async fn get(&self, id: Uuid, now: Timestamp) -> DomainResult<Option<Share>>;
    /// Also deletes shares that have ended.
    async fn create(&self, share: &NewShare) -> DomainResult<Share>;
    async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<bool>;
}

/// Turns a share's id into the secret part of its link, and back.
pub trait ShareLinks: Send + Sync {
    fn token(&self, id: Uuid) -> String;
    /// The id in a genuine token.
    fn open(&self, token: &str) -> Option<Uuid>;
}
