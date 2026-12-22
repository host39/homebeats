use std::sync::Arc;

use uuid::Uuid;

use crate::domains::history::chapter::{
    AccountKeys, Chapter, ChapterVersion, HistoryRepository, NewChapter,
};
use crate::shared::errors::{DomainError, DomainResult};
use crate::shared::types::UserId;

/// The apps seal chapters of 64 KiB, which are about 88,000 characters.
pub const MAX_SEALED_BYTES: usize = 100_000;
/// About 600,000 plays.
pub const MAX_CHAPTERS: usize = 2_000;

/// Keeps what the apps seal. Nothing here can read a play or count them.
pub struct HistoryService {
    chapters: Arc<dyn HistoryRepository>,
    keys: Arc<dyn AccountKeys>,
}

impl HistoryService {
    pub fn new(chapters: Arc<dyn HistoryRepository>, keys: Arc<dyn AccountKeys>) -> Self {
        Self { chapters, keys }
    }

    pub async fn list(&self, owner: UserId) -> DomainResult<Vec<ChapterVersion>> {
        self.chapters.list(owner).await
    }

    pub async fn get(&self, owner: UserId, id: Uuid) -> DomainResult<Chapter> {
        let chapter = self.chapters.get(owner, id).await?;
        chapter.ok_or_else(|| DomainError::not_found("Chapter", id))
    }

    pub async fn save(&self, owner: UserId, chapter: &NewChapter) -> DomainResult<Uuid> {
        if chapter.sealed.is_empty() || !chapter.sealed.bytes().all(is_base64url) {
            let message = "The history must be encrypted before it is sent.";
            return Err(DomainError::validation(message).with_field("sealed"));
        }
        if chapter.sealed.len() > MAX_SEALED_BYTES {
            return Err(DomainError::validation("This chapter is too large.").with_field("sealed"));
        }
        self.keys.admit(owner, &chapter.kid).await?;
        if chapter.replaces.is_none() && self.chapters.list(owner).await?.len() >= MAX_CHAPTERS {
            return Err(DomainError::business_rule(
                "The history is full. Delete a part of it first.",
                "HISTORY_FULL",
            ));
        }
        self.chapters
            .save(owner, chapter)
            .await?
            .ok_or_else(conflict)
    }

    /// Deleting works without the key, so that a history nobody can open does not stay.
    pub async fn delete(&self, owner: UserId, id: Uuid, version: Uuid) -> DomainResult<()> {
        if self.chapters.delete(owner, id, version).await? {
            Ok(())
        } else {
            Err(conflict())
        }
    }
}

fn is_base64url(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
}

fn conflict() -> DomainError {
    DomainError::business_rule(
        "Another device changed the history. Read it again.",
        "HISTORY_CONFLICT",
    )
}
