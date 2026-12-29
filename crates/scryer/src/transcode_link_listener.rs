//! Starting the listener transcode workers connect to.
//!
//! With the variable that says where to listen set, it starts with Scryer.
//! Without it, it starts when transcoding is on, at start-up or later. It is
//! never stopped by turning transcoding off, which would cut off connected
//! workers and their jobs; it ends with Scryer. One that cannot start is
//! logged once and shown to administrators, stops nothing else, and is tried
//! again when transcoding is turned off and on. One that stops while Scryer
//! runs is started again after a growing wait, while it is wanted.
//!
//! The same start opens the way in through the web server, which the route in
//! [`crate::transcode_link_routes`] serves whether or not the port opened.

use std::hash::{BuildHasher, Hasher, RandomState};
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use futures_util::future::BoxFuture;
use scryer_application::transcoding::workers::listener::LinkFailure;
use scryer_application::{AppUseCase, RestoreCoordinator};
use scryer_interface_transcode_link::{LinkConfig, LinkStart, LinkStartError, TranscodeLink};
use tokio::time::Instant;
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
    let start = config.start;
    let open = opener(link.clone(), app.clone(), config);
    restore.spawn_worker(async move {
        run(app, start, Waits::STOPPED, open, shutdown).await;
        // Only at shutdown: connections have tasks of their own.
        link.stop();
    });
}

/// The future that serves a listener until it stops.
type Serving = BoxFuture<'static, ()>;

/// Opens the listener `config` describes, each time it is called.
fn opener(
    link: Arc<TranscodeLink>,
    app: AppUseCase,
    config: LinkConfig,
) -> impl FnMut() -> BoxFuture<'static, Result<Serving, LinkStartError>> {
    move || {
        let (link, app, config) = (link.clone(), app.clone(), config.clone());
        Box::pin(async move {
            let serving = link.start(app, &config).await?;
            Ok(Box::pin(serving) as Serving)
        })
    }
}

/// The waits before a listener that stopped is started again.
#[derive(Clone, Copy)]
struct Waits {
    first: Duration,
    most: Duration,
}

impl Waits {
    const STOPPED: Self = Self {
        first: Duration::from_secs(2),
        most: Duration::from_secs(5 * 60),
    };

    /// The wait after `failures` earlier ones: double each time up to `most`,
    /// between half of that and all of it as `random` falls.
    fn after(self, failures: u32, random: u64) -> Duration {
        let whole = self
            .first
            .saturating_mul(2u32.saturating_pow(failures))
            .min(self.most);
        let half = whole / 2;
        half + half.mul_f64((random % 1024) as f64 / 1024.0)
    }
}

/// A random number, good enough to spread waits.
fn random() -> u64 {
    RandomState::new().build_hasher().finish()
}

/// When the listener is to be started, as the transcoding switch is read.
struct Attempts {
    start: LinkStart,
    first: bool,
    was_on: bool,
}

impl Attempts {
    fn new(start: LinkStart) -> Self {
        Self {
            start,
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

    /// Whether one that stopped is to be started again, with transcoding as
    /// last read.
    fn wanted(&self) -> bool {
        match self.start {
            LinkStart::WithScryer => true,
            LinkStart::WithTranscoding => self.was_on,
        }
    }
}

/// Listen from when `start` says until `shutdown`, on the listener `open`
/// opens and serves.
///
/// Losing a race in here loses nothing: the wait is for an instant that is
/// kept, a missed switch change is read again from the settings, and serving
/// is dropped only on shutdown. Opening is not raced.
async fn run(
    app: AppUseCase,
    start: LinkStart,
    waits: Waits,
    mut open: impl FnMut() -> BoxFuture<'static, Result<Serving, LinkStartError>>,
    shutdown: CancellationToken,
) {
    let mut changes = app.transcoding_switch_changes();
    let mut attempts = Attempts::new(start);
    let mut failure_logged = false;
    // Set from when a listener stops until one listens again.
    let mut again_at: Option<Instant> = None;
    let mut failures = 0;
    let mut waited = false;
    loop {
        let on = match app.transcoding_turned_on().await {
            Ok(on) => on,
            Err(error) => {
                tracing::warn!(%error, "could not read whether transcoding is on");
                attempts.was_on
            }
        };
        let turned_on = attempts.due(on);
        let wait_over = std::mem::take(&mut waited) && attempts.wanted();
        if turned_on || wait_over {
            match open().await {
                Ok(serving) => {
                    failure_logged = false;
                    let since = Instant::now();
                    tokio::select! {
                        () = shutdown.cancelled() => return,
                        () = serving => {}
                    }
                    // One that stops soon after each start waits longer.
                    if since.elapsed() >= waits.most {
                        failures = 0;
                    }
                    again_at = Some(Instant::now() + waits.after(failures, random()));
                    failures = failures.saturating_add(1);
                    continue;
                }
                Err(error) => {
                    if !failure_logged {
                        failure_logged = true;
                        tracing::warn!(%error, "the transcode worker link is not listening");
                    }
                    if again_at.is_some() {
                        again_at = Some(Instant::now() + waits.after(failures, random()));
                        failures = failures.saturating_add(1);
                    }
                }
            }
        }
        let again = async {
            match again_at.filter(|_| attempts.wanted()) {
                Some(at) => tokio::time::sleep_until(at).await,
                None => std::future::pending().await,
            }
        };
        let more = tokio::select! {
            () = shutdown.cancelled() => false,
            more = changes.next() => more,
            () = again => {
                waited = true;
                true
            }
        };
        if !more {
            return;
        }
    }
}

#[cfg(test)]
mod tests;
