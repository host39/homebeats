use async_trait::async_trait;
use uuid::Uuid;

use crate::domains::playlists::playlist::{Playlist, PlaylistEntry};
use crate::shared::errors::DomainResult;
use crate::shared::types::UserId;

/// Playlists by owner. A playlist of someone else reads as missing (`None` or `false`).
#[async_trait]
pub trait PlaylistRepository: Send + Sync {
    /// By name. Counts leave out tracks whose file is missing.
    async fn list(&self, owner: UserId) -> DomainResult<Vec<Playlist>>;
    async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Option<Playlist>>;
    /// In order, without tracks whose file is missing. They return with their file.
    async fn entries(&self, id: Uuid) -> DomainResult<Vec<PlaylistEntry>>;
    async fn holds(&self, id: Uuid, track: Uuid) -> DomainResult<bool>;
    async fn create(&self, owner: UserId, name: &str, tracks: &[Uuid]) -> DomainResult<Uuid>;
    async fn rename(&self, owner: UserId, id: Uuid, name: &str) -> DomainResult<bool>;
    /// Adds the tracks at the end.
    async fn append(&self, owner: UserId, id: Uuid, tracks: &[Uuid]) -> DomainResult<bool>;
    /// Puts these tracks in place of all entries.
    async fn replace(&self, owner: UserId, id: Uuid, tracks: &[Uuid]) -> DomainResult<bool>;
    async fn remove(&self, owner: UserId, id: Uuid, entry: Uuid) -> DomainResult<bool>;
    /// Puts the entry in front of `before`, or at the end. `false` when either is not there.
    async fn move_entry(
        &self,
        owner: UserId,
        id: Uuid,
        entry: Uuid,
        before: Option<Uuid>,
    ) -> DomainResult<bool>;
    async fn delete(&self, owner: UserId, id: Uuid) -> DomainResult<bool>;
}
