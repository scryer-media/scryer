//! Letting transcode workers connect.
//!
//! The link opens when transcoding is first on, at start-up or later, and
//! the route in [`crate::transcode_link_routes`] then serves it. Turning
//! transcoding off does not close it, which would cut off connected workers
//! and their jobs; it ends with Scryer. A link that cannot open is logged once
//! and shown to administrators, stops nothing else, and is tried again when
//! transcoding is next turned on.

use std::sync::Arc;

use scryer_application::{AppUseCase, RestoreCoordinator};
use scryer_interface_transcode_link::TranscodeLink;
use tokio_util::sync::CancellationToken;

/// Make the link ready for the workers Scryer starts itself, and leave a task
/// that opens it for the others.
pub(crate) async fn start(
    link: Arc<TranscodeLink>,
    app: AppUseCase,
    restore: &Arc<RestoreCoordinator>,
) {
    if let Err(error) = link.start_for_started_workers(app.clone()).await {
        tracing::warn!(%error, "the transcode worker link is not ready; it is tried again when it opens");
    }
    let shutdown = restore.shutdown_workers.child_token();
    restore.spawn_worker(run(link, app, shutdown));
}

/// Open `link` when transcoding is first on, and end it at `shutdown`.
///
/// Losing the race in here loses nothing: a missed switch change is read
/// again from the settings.
async fn run(link: Arc<TranscodeLink>, app: AppUseCase, shutdown: CancellationToken) {
    let mut changes = app.transcoding_switch_changes();
    let mut failure_logged = false;
    loop {
        let opened = match app.transcoding_turned_on().await {
            Ok(true) => link.open(app.clone()).await,
            Ok(false) => Ok(()),
            Err(error) => Err(error),
        };
        if let Err(error) = opened
            && !std::mem::replace(&mut failure_logged, true)
        {
            tracing::warn!(%error, "transcode workers cannot connect");
        }
        if link.is_open() {
            break;
        }
        let more = tokio::select! {
            () = shutdown.cancelled() => false,
            more = changes.next() => more,
        };
        if !more {
            break;
        }
    }
    shutdown.cancelled().await;
    link.stop();
}

#[cfg(test)]
mod tests;
