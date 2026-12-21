use std::io;

#[derive(Debug, thiserror::Error)]
pub enum OfflineError {
    #[error("Sign in again to keep your music up to date.")]
    SignedOut,
    #[error("The server cannot be reached.")]
    Unreachable(#[source] reqwest::Error),
    #[error("The server answered with an error ({0}).")]
    Refused(u16),
    #[error("The folder for your music is not there. Is its drive connected?")]
    FolderMissing,
    #[error("The music could not be saved: {0}")]
    Storage(#[from] io::Error),
}

pub type OfflineResult<T> = Result<T, OfflineError>;
