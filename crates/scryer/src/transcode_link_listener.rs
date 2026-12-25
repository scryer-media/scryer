//! Starting the listener transcode workers connect to.
//!
//! With the link's variables set it starts with Scryer. With neither set it
//! starts when transcoding is on, at start-up or later. It is never stopped by
//! turning transcoding off, which would cut off connected workers and their
//! jobs; it ends with Scryer. One that cannot start is logged once and shown
//! to administrators, stops nothing else, and is tried again when transcoding
//! is turned off and on.

use std::net::IpAddr;
use std::sync::Arc;

use scryer_application::transcoding::workers::listener::LinkFailure;
use scryer_application::{AppUseCase, RestoreCoordinator};
use scryer_interface_transcode_link::{LinkConfig, LinkStart, TranscodeLink};
use tokio_util::sync::CancellationToken;

/// Make the link ready for the workers Scryer starts itself, and leave a task
/// that listens for the others. `web` is the address the web app is served on.
pub(crate) async fn start(
    link: Arc<TranscodeLink>,
    app: AppUseCase,
    web: IpAddr,
    restore: &Arc<RestoreCoordinator>,
) {
    if let Err(error) = link.start_for_started_workers(app.clone()).await {
        tracing::warn!(%error, "the transcode worker link is not ready; it is tried again when it starts to listen");
    }
    let config = match LinkConfig::from_env(web) {
        Ok(config) => config,
        Err(error) => {
            tracing::warn!(
                variable = error.variable(),
                %error,
                "the transcode worker link is not listening: its setting is invalid"
            );
            link.note_failure(LinkFailure::SettingInvalid, None);
            return;
        }
    };
    let shutdown = restore.shutdown_workers.child_token();
    restore.spawn_worker(run(link, app, config, shutdown));
}

/// When the listener is to be started, as the transcoding switch is read.
struct Attempts {
    first: bool,
    was_on: bool,
}

impl Attempts {
    fn new(start: LinkStart) -> Self {
        Self {
            first: match start {
                LinkStart::WithScryer => true,
                LinkStart::WithTranscoding => false,
            },
            was_on: false,
        }
    }

    /// Whether to start it now that transcoding is `on`.
    fn due(&mut self, on: bool) -> bool {
        let turned_on = on && !self.was_on;
        self.was_on = on;
        std::mem::take(&mut self.first) || turned_on
    }
}

/// Listen from when `config` says until `shutdown`.
async fn run(
    link: Arc<TranscodeLink>,
    app: AppUseCase,
    config: LinkConfig,
    shutdown: CancellationToken,
) {
    let mut changes = app.transcoding_switch_changes();
    let mut attempts = Attempts::new(config.start);
    let mut failure_logged = false;
    loop {
        let on = match app.transcoding_turned_on().await {
            Ok(on) => on,
            Err(error) => {
                tracing::warn!(%error, "could not read whether transcoding is on");
                attempts.was_on
            }
        };
        if attempts.due(on) {
            match link.start(app.clone(), &config).await {
                Ok(serving) => {
                    tokio::select! {
                        () = shutdown.cancelled() => {}
                        () = serving => {}
                    }
                    return;
                }
                Err(error) if !failure_logged => {
                    failure_logged = true;
                    tracing::warn!(%error, "the transcode worker link is not listening");
                }
                Err(_) => {}
            }
        }
        let more = tokio::select! {
            () = shutdown.cancelled() => false,
            more = changes.next() => more,
        };
        if !more {
            return;
        }
    }
}

#[cfg(test)]
mod tests;
