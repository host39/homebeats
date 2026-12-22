use async_trait::async_trait;

use crate::domains::library::StagedUpload;
use crate::shared::errors::{DomainError, DomainResult};

const MAX_ADDRESS_BYTES: usize = 2000;

/// What to fetch.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportRequest {
    pub address: String,
    /// Fetches the playlist or album the address belongs to, not only the one track.
    pub whole_list: bool,
}

impl ImportRequest {
    pub fn new(address: &str, whole_list: bool) -> DomainResult<Self> {
        let address = address.trim();
        let web = address.starts_with("https://") || address.starts_with("http://");
        let clean = !address.contains(|letter: char| letter.is_whitespace() || letter.is_control());
        if !web || !clean || address.len() > MAX_ADDRESS_BYTES {
            return Err(DomainError::validation(
                "Enter the address of a page, starting with https://.",
            )
            .with_field("address"));
        }
        Ok(Self {
            address: address.to_owned(),
            whole_list,
        })
    }
}

/// Fetches audio from the websites it knows.
#[async_trait]
pub trait SourceImporter: Send + Sync {
    async fn start(&self, request: &ImportRequest) -> DomainResult<Box<dyn SourceDownload>>;
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SourceItem {
    /// A finished file, to be copied with [`SourceDownload::copy_to`].
    File { title: String },
    /// An item that could not be fetched, with the reason for the person.
    Problem(String),
}

/// A running download. Dropping it stops it and deletes what it fetched.
#[async_trait]
pub trait SourceDownload: Send {
    /// The next item, `None` at the end. Fails when the download cannot go on.
    async fn next(&mut self) -> DomainResult<Option<SourceItem>>;
    /// Writes the file [`Self::next`] returned last.
    async fn copy_to(&mut self, upload: &mut dyn StagedUpload) -> DomainResult<()>;
}
