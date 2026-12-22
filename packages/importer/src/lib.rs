//! Runs yt-dlp for imports. It is a program of its own that the operator installs and updates,
//! because websites change more often than Homebeats is released.

mod yt_dlp;

pub use crate::yt_dlp::YtDlp;
