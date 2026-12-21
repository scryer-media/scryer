//! "Transcode on this machine": the managed ffmpeg and transcode worker
//! Scryer installs, and the switch and thread setting of the worker it runs
//! on its own machine.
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

use tracing::info;

pub use binaries::{InMemoryManagedBinary, ManagedBinary, NoManagedBinary};

use crate::host_tier::HostTier;
use crate::transcoding::threads::ExecutorThreads;
use crate::{AppError, AppResult, AppUseCase, User};

/// The executor id of Scryer's own worker. Enrolled workers' ids are UUIDs
/// and SSH hosts' begin with `ssh:`, so it names nothing else.
pub const LOCAL_EXECUTOR_ID: &str = "local";
/// Whether the local ffmpeg takes jobs. Default off.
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
        refusal::NO_STORAGE_MAPPINGS,
        "Scryer's own ffmpeg reads each source where Scryer stores it; it takes no storage mappings.",
    )
}

/// Refuse the local ffmpeg on a host of this tier: a small host transcodes
/// on remote workers and SSH hosts only.
pub fn available_on(tier: HostTier) -> AppResult<()> {
    if tier.transcodes_locally() {
        return Ok(());
    }
    Err(AppError::validation_refused(
        refusal::HOST_TOO_SMALL,
        "Scryer's machine is too small to transcode itself; transcodes run on workers and SSH hosts only.",
    ))
}

/// The local ffmpeg's settings, whether this host may run it, and whether a
/// managed ffmpeg is installed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LocalFfmpegSettings {
    pub enabled: bool,
    pub cpu_threads: ExecutorThreads,
    /// `false` on a small host: the local ffmpeg is never offered there.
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
    /// The tier a test runs as, in place of the machine's.
    #[cfg(test)]
    tier: std::sync::Mutex<Option<HostTier>>,
}

impl Default for LocalRuns {
    fn default() -> Self {
        Self {
            install: install::InstallState::new(release::Product::Ffmpeg),
            worker_install: install::InstallState::new(release::Product::Worker),
            worker: Default::default(),
            #[cfg(test)]
            tier: Default::default(),
        }
    }
}

impl LocalRuns {
    /// The tier of the host Scryer runs on, which decides whether the local
    /// worker exists at all.
    pub(crate) fn host_tier(&self) -> HostTier {
        #[cfg(test)]
        if let Some(tier) = *self.tier.lock().unwrap_or_else(|p| p.into_inner()) {
            return tier;
        }
        crate::host_tier::host_tier()
    }

    /// Run as a host of `tier`, for tests.
    #[cfg(all(test, feature = "runtime-plugin-trust"))]
    pub(crate) fn set_host_tier(&self, tier: HostTier) {
        *self.tier.lock().unwrap_or_else(|p| p.into_inner()) = Some(tier);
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
            available: self
                .transcode_queue()
                .local
                .host_tier()
                .transcodes_locally(),
            installed: self.managed_ffmpeg().is_some(),
        })
    }

    /// Turn the local ffmpeg on or off. It may be turned on before a managed
    /// ffmpeg is installed: it takes jobs once one is. Turning it on installs
    /// the managed worker when it is not in place. It cannot be turned on on
    /// a small host. Turning it off leaves a running job to the dispatcher,
    /// which puts it back in the queue.
    pub async fn set_transcode_local_ffmpeg_enabled(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<LocalFfmpegSettings> {
        self.require_transcode_executor_admin(
            actor,
            &crate::transcoding::executors::ExecutorRef::LocalFfmpeg,
        )
        .await?;
        if enabled {
            self.ensure_transcoding_allowed()?;
            available_on(self.transcode_queue().local.host_tier())?;
        }
        let value = serde_json::to_string(&enabled)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.store_local_ffmpeg_setting(actor, LOCAL_FFMPEG_ENABLED_KEY, value)
            .await?;
        // The next dispatch pass starts or stops the local worker.
        self.ring_transcode_queue();
        if enabled {
            self.ensure_managed_worker().await;
        }
        info!(
            enabled,
            "saved whether Scryer's own ffmpeg takes transcode jobs"
        );
        self.load_local_ffmpeg_settings().await
    }

    /// Store the local ffmpeg's thread setting. The caller checks the actor.
    pub(crate) async fn store_local_ffmpeg_threads(
        &self,
        actor: &User,
        threads: ExecutorThreads,
    ) -> AppResult<()> {
        let value = serde_json::to_string(&threads.stored())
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

    async fn store_local_ffmpeg_setting(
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
