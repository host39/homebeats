//! Encrypted play histories, which the server keeps and cannot read. See
//! `docs/adr/016-play-history.md`.

mod chapter;
mod history_service;

pub use crate::domains::history::chapter::{
    AccountKeys, Chapter, ChapterVersion, HistoryRepository, NewChapter,
};
pub use crate::domains::history::history_service::{
    HistoryService, MAX_CHAPTERS, MAX_SEALED_BYTES,
};
