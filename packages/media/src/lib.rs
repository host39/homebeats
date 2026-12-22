//! The music folder on disk, behind the `MusicStore` port of `homebeats-core`.
//!
//! File system calls and tag parsing run on Tokio's blocking pool.

mod artwork;
mod edit;
mod fingerprint;
mod music_folder;
mod tags;
#[cfg(any(test, feature = "testing"))]
pub mod testing;
mod upload;

pub use crate::artwork::{THUMBNAIL_SIZES, read_artwork, thumbnail};
pub use crate::music_folder::MusicFolder;

use homebeats_core::{DomainError, DomainResult};

/// Runs blocking file work off the async threads.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> DomainResult<T> + Send + 'static,
) -> DomainResult<T> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|error| DomainError::internal("media.task.failed", error))?
}
