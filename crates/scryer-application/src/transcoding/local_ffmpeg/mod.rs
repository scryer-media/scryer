//! "Transcode on this machine": the managed ffmpeg and transcode worker
//! Scryer installs, and the switch and thread setting of the worker it runs
//! on its own machine. The switch brings the software with it: turning it on
//! installs both, turning it off removes both.
//!
//! The worker itself is [`crate::transcoding::local_worker`]: the managed
//! worker's binary as a child process, served as any worker is, under the
//! executor id [`LOCAL_EXECUTOR_ID`]. It runs while the switch is on, the
//! managed ffmpeg and worker are installed and Scryer has a transcode
//! scratch folder.

pub mod install;
pub mod probe;
pub mod refusal;
pub mod release;

mod binaries;

use std::path::PathBuf;
use std::time::Duration;

use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::warn;

pub use binaries::{InMemoryManagedBinary, ManagedBinary, NoManagedBinary};

use crate::transcoding::threads::ExecutorThreads;
use crate::{AppError, AppResult, AppUseCase, User};

/// The executor id of Scryer's own worker. Enrolled workers' ids are UUIDs
/// and SSH hosts' begin with `ssh:`, so it names nothing else.
pub const LOCAL_EXECUTOR_ID: &str = "local";
/// "Transcode on this machine": whether Scryer keeps a transcode worker of
/// its own, with the software it needs installed. Default off.
pub const LOCAL_FFMPEG_ENABLED_KEY: &str = "transcode.local_ffmpeg.enabled";
/// The CPU threads the local ffmpeg gives a pass: `null` for automatic, or a
/// count. Default automatic.
pub const LOCAL_FFMPEG_CPU_THREADS_KEY: &str = "transcode.local_ffmpeg.cpu_threads";

/// Whether a dispatcher id names the local ffmpeg.
pub fn is_local(executor_id: &str) -> bool {
    executor_id == LOCAL_EXECUTOR_ID
}

/// The refusal for storage mappings on the local ffmpeg.
pub fn no_storage_mappings() -> AppError {
    AppError::validation_refused(
        refusal::LocalFfmpegReason::NoStorageMappings.code(),
        "Scryer's own ffmpeg reads each source where Scryer stores it; it takes no storage mappings.",
    )
}

/// The local ffmpeg's settings and whether a managed ffmpeg is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalFfmpegSettings {
    pub enabled: bool,
    pub cpu_threads: ExecutorThreads,
    /// Always `true`: every host may run the local ffmpeg. Scryer does not
    /// judge the machine; an encode it cannot carry fails as any other does.
    pub available: bool,
    pub installed: bool,
}

/// What Scryer keeps in memory about its own machine as an executor.
pub struct LocalRuns {
    /// Installs and updates of the managed ffmpeg.
    pub(crate) install: install::InstallState,
    /// Installs and updates of the managed worker.
    pub(crate) worker_install: install::InstallState,
    /// The local transcode worker's supervisor.
    pub(crate) worker: std::sync::Arc<crate::transcoding::local_worker::LocalWorker>,
    /// The installs and removals running in the background.
    tasks: TaskTracker,
    /// Ends [`Self::tasks`] when Scryer stops.
    stop: CancellationToken,
}

/// How long shutdown waits for the installs and removals it ended.
const TASKS_STOP: Duration = Duration::from_secs(5);

impl LocalRuns {
    /// Run `work` in the background until it ends or Scryer stops.
    pub(crate) fn spawn(&self, work: impl Future<Output = ()> + Send + 'static) {
        let stop = self.stop.clone();
        self.tasks.spawn(async move {
            tokio::select! {
                biased;
                () = stop.cancelled() => {}
                () = work => {}
            }
        });
    }

    /// End the installs and removals for shutdown. What one leaves half done
    /// is finished at the next start.
    pub(crate) async fn stop_tasks(&self) {
        self.stop.cancel();
        self.tasks.close();
        if tokio::time::timeout(TASKS_STOP, self.tasks.wait())
            .await
            .is_err()
        {
            warn!("an install or removal of the local transcode software did not end in time");
        }
    }

    /// Wait until every install and removal started so far has ended.
    #[cfg(test)]
    pub(crate) async fn tasks_ended(&self) {
        self.tasks.close();
        self.tasks.wait().await;
        self.tasks.reopen();
    }
}

impl Default for LocalRuns {
    fn default() -> Self {
        Self {
            install: install::InstallState::new(release::Product::Ffmpeg),
            worker_install: install::InstallState::new(release::Product::Worker),
            worker: Default::default(),
            tasks: TaskTracker::new(),
            stop: CancellationToken::new(),
        }
    }
}

impl AppUseCase {
    pub(crate) async fn local_ffmpeg_enabled(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(LOCAL_FFMPEG_ENABLED_KEY, None)
            .await?
            .unwrap_or(false))
    }

    pub(crate) async fn local_ffmpeg_threads(&self) -> AppResult<ExecutorThreads> {
        Ok(ExecutorThreads::from_stored(
            self.read_setting_i64_value(LOCAL_FFMPEG_CPU_THREADS_KEY, None)
                .await?,
        ))
    }

    pub(crate) fn managed_ffmpeg(&self) -> Option<PathBuf> {
        self.services.config.managed_ffmpeg.active()
    }

    pub(crate) fn managed_worker(&self) -> Option<PathBuf> {
        self.services.config.managed_worker.active()
    }

    /// The local ffmpeg's settings.
    pub async fn transcode_local_ffmpeg_settings(
        &self,
        actor: &User,
    ) -> AppResult<LocalFfmpegSettings> {
        self.require_transcode_executor_admin(
            actor,
            &crate::transcoding::executors::ExecutorRef::LocalFfmpeg,
        )
        .await?;
        self.load_local_ffmpeg_settings().await
    }

    async fn load_local_ffmpeg_settings(&self) -> AppResult<LocalFfmpegSettings> {
        Ok(LocalFfmpegSettings {
            enabled: self.local_ffmpeg_enabled().await?,
            cpu_threads: self.local_ffmpeg_threads().await?,
            available: true,
            installed: self.managed_ffmpeg().is_some(),
        })
    }

    /// [`Self::set_transcode_local_enabled`], answering with the local
    /// ffmpeg's settings.
    pub async fn set_transcode_local_ffmpeg_enabled(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<LocalFfmpegSettings> {
        self.switch_transcode_local(actor, enabled).await?;
        self.load_local_ffmpeg_settings().await
    }

    /// Store the local ffmpeg's thread setting. The caller checks the actor.
    pub(crate) async fn store_local_ffmpeg_threads(
        &self,
        actor: &User,
        threads: ExecutorThreads,
    ) -> AppResult<()> {
        let value = scryer_codec::json::to_string(&threads.stored())
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.store_local_ffmpeg_setting(actor, LOCAL_FFMPEG_CPU_THREADS_KEY, value)
            .await?;
        // The running local worker's record takes the setting at once, as an
        // SSH host's does; its next pass runs with it.
        if let Some(seat) = self.transcode_queue().started.seat(LOCAL_EXECUTOR_ID) {
            seat.set_cpu_threads(threads);
        }
        self.sync_started_worker(LOCAL_EXECUTOR_ID, threads).await
    }

    pub(crate) async fn store_local_ffmpeg_setting(
        &self,
        actor: &User,
        key: &str,
        value: String,
    ) -> AppResult<()> {
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &[(key.to_string(), value)],
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;
        self.ring_transcode_queue();
        self.emit_configuration_changed_event(
            actor,
            "transcode_local_ffmpeg",
            None,
            scryer_domain::ConfigurationChangeAction::Updated,
        )
        .await;
        let _ = self
            .runtime
            .events
            .settings_changed_broadcast
            .send(vec![key.to_string()]);
        Ok(())
    }
}
