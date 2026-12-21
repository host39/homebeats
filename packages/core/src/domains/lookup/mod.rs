//! Looking up tags, covers, and lyrics in public music databases.
//!
//! A lookup only suggests. The person picks a result and saves it through the library's edits.

mod lookup_service;
mod music_catalog;

pub use crate::domains::lookup::lookup_service::LookupService;
pub use crate::domains::lookup::music_catalog::{
    LyricsSuggestion, MusicCatalog, RecordingQuery, ReleaseSuggestion, TagSuggestion,
};
