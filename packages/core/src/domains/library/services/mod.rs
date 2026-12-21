mod edit_service;
mod library_service;
mod lyrics_service;
mod scan_service;
mod upload_service;

pub use crate::domains::library::services::edit_service::{
    EditOutcome, EditService, FailedEdit, MAX_EDITED_TRACKS,
};
pub use crate::domains::library::services::library_service::{LibraryService, SearchResults};
pub use crate::domains::library::services::lyrics_service::LyricsService;
pub use crate::domains::library::services::scan_service::{ScanReport, ScanService, ScanStatus};
pub use crate::domains::library::services::upload_service::{UploadOutcome, UploadService};
