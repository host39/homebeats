//! The shared music library: browsing, uploads, and media files.

mod artwork;
mod browse;
mod edit;
mod lookup;
mod lyrics;
mod media;
pub mod serializer;
mod upload;

pub use crate::routes::library::artwork::{router as artwork_router, send_artwork};
pub use crate::routes::library::browse::router;
pub use crate::routes::library::media::{
    router as media_router, send, send_download, ticket_router,
};
pub use crate::routes::library::upload::router as upload_router;

use homebeats_core::{
    DEFAULT_PAGE_SIZE, DomainError, DomainResult, MAX_PAGE_SIZE, PaginationOptions,
};
use uuid::Uuid;

fn page(limit: Option<u32>, offset: Option<u32>) -> DomainResult<PaginationOptions> {
    Ok(PaginationOptions {
        limit: limited(limit, DEFAULT_PAGE_SIZE, MAX_PAGE_SIZE)?,
        offset: offset.unwrap_or_default(),
    })
}

pub fn limited(limit: Option<u32>, default: u32, max: u32) -> DomainResult<u32> {
    let limit = limit.unwrap_or(default);
    if (1..=max).contains(&limit) {
        return Ok(limit);
    }
    Err(DomainError::validation(format!("The limit is 1 to {max}.")).with_field("limit"))
}

/// Finishes a change to files even when the client leaves or the request's deadline passes, so
/// that a file and its index entry never part.
pub async fn finish<T: Send + 'static>(
    work: impl Future<Output = DomainResult<T>> + Send + 'static,
) -> DomainResult<T> {
    tokio::spawn(work)
        .await
        .map_err(|error| DomainError::internal("api.library.edit.failed", error))?
}

pub fn track_ids(ids: &[String]) -> DomainResult<Vec<Uuid>> {
    ids.iter()
        .map(|id| {
            Uuid::parse_str(id)
                .map_err(|_| DomainError::validation("This is no id.").with_field("trackIds"))
        })
        .collect()
}

pub fn optional_id(field: &str, id: Option<&str>) -> DomainResult<Option<Uuid>> {
    id.map(|id| {
        Uuid::parse_str(id).map_err(|_| DomainError::validation("This is no id.").with_field(field))
    })
    .transpose()
}

#[cfg(test)]
mod offline_tests;
#[cfg(test)]
mod tests;
