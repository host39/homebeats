use jiff::Timestamp;
use uuid::Uuid;

use crate::domains::imports::source_importer::ImportRequest;
use crate::shared::types::Actor;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ImportState {
    /// Another import runs first.
    Waiting,
    Running,
    /// It went through the whole source. Single items may have failed.
    Done,
    Failed,
    Canceled,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ImportOutcome {
    Added(Uuid),
    /// The library already had this file.
    Known(Uuid),
    Failed(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportItem {
    /// `None` when the source could not even tell a title.
    pub title: Option<String>,
    pub outcome: ImportOutcome,
}

/// One import and what came of it so far.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportJob {
    pub id: Uuid,
    pub actor: Actor,
    pub request: ImportRequest,
    pub state: ImportState,
    pub items: Vec<ImportItem>,
    /// Why the whole import failed.
    pub problem: Option<String>,
    pub created_at: Timestamp,
}

impl ImportJob {
    pub fn is_open(&self) -> bool {
        matches!(self.state, ImportState::Waiting | ImportState::Running)
    }
}
