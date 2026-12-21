//! Background scans of the music folder.

use std::sync::Arc;
use std::time::Duration;

use homebeats_core::ScanService;
use tokio_util::sync::CancellationToken;

/// Scans at startup and then every `interval` until `shutdown`. Without an interval only the
/// first scan runs.
pub async fn keep_scanning(
    scans: Arc<ScanService>,
    interval: Option<Duration>,
    shutdown: CancellationToken,
) {
    loop {
        tokio::select! {
            () = shutdown.cancelled() => return,
            () = scan(&scans) => {}
        }
        let Some(interval) = interval else {
            return;
        };
        tokio::select! {
            () = shutdown.cancelled() => return,
            () = tokio::time::sleep(interval) => {}
        }
    }
}

/// Runs one scan and logs how it went.
pub async fn scan(scans: &ScanService) {
    match scans.scan().await {
        Ok(Some(report)) => tracing::info!(
            added = report.added,
            updated = report.updated,
            moved = report.moved,
            missing = report.missing,
            unreadable = report.unreadable,
            "api.library.scanned"
        ),
        Ok(None) => {}
        Err(error) => {
            let source = std::error::Error::source(&error).map(ToString::to_string);
            tracing::error!(error = %error, source, "api.library.scan.failed");
        }
    }
}
