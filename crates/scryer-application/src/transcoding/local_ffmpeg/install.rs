//! Installing and updating the managed ffmpeg.
//!
//! The operator installs it from Scryer: Scryer downloads the scryer-ffmpeg
//! release [`release`] names, verifies it with the shared artifact verifier
//! and the manifest's hashes, and keeps the binary in its own managed folder
//! under the config directory. An update does the same for a newer release
//! and switches over only once the new binary is verified and in place. With
//! auto-update on, a background pass does the update by itself.
//!
//! The managed folder holds only names Scryer builds: the binary
//! `ffmpeg-<version>`, and the disk service's `.scryer-<digest>.partial`
//! staging files. Nothing else in it is touched.

#[cfg(feature = "runtime-plugin-trust")]
mod archive;
mod pipeline;
#[cfg(test)]
mod tests;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::refusal;
use super::release::{self, ForkVersion, ReleaseSource};
use crate::disk::Disk;
use crate::transcoding::executors::ExecutorRef;
use crate::transcoding::workers::{Answered, LatestRelease, LatestReleaseLookup};
use crate::{AppError, AppResult, AppUseCase, RefusalFactValue, User};

pub use pipeline::VerifyManifest;

/// The installed managed ffmpeg's release, as JSON, or `null`.
pub const MANAGED_FFMPEG_INSTALLED_KEY: &str = "transcode.local_ffmpeg.installed";
/// Whether a background pass moves the managed ffmpeg to newer releases.
/// Default off.
pub const MANAGED_FFMPEG_AUTO_UPDATE_KEY: &str = "transcode.local_ffmpeg.auto_update";
/// The managed folder, under Scryer's config directory.
const MANAGED_DIR_NAME: &str = "managed-ffmpeg";
/// A check the operator asks for reuses an answer this young rather than
/// asking GitHub again.
const ASKED_CHECK_FRESH_FOR: Duration = Duration::from_secs(60);

/// The file name the binary of `version` is kept under.
pub fn binary_file_name(version: &ForkVersion) -> String {
    format!("ffmpeg-{version}{}", std::env::consts::EXE_SUFFIX)
}

/// The release a managed binary name was built for; `None` for any name
/// [`binary_file_name`] does not build.
fn binary_version(name: &str) -> Option<ForkVersion> {
    let version = name
        .strip_prefix("ffmpeg-")?
        .strip_suffix(std::env::consts::EXE_SUFFIX)?;
    let version = ForkVersion::parse(version)?;
    (binary_file_name(&version) == name).then_some(version)
}

/// What is stored of the installed release.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct InstalledRecord {
    version: String,
    target: String,
}

/// Where an install or update is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InstallPhase {
    /// Fetching and verifying the signed manifest.
    Verifying,
    /// Downloading the archive.
    Downloading,
    /// Checking the archive and taking the binary out of it.
    Unpacking,
}

/// An install or update that is running.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallProgress {
    /// The release being installed.
    pub version: String,
    pub phase: InstallPhase,
    pub downloaded_bytes: u64,
    /// The archive's size from the manifest; 0 before it is read.
    pub total_bytes: u64,
}

/// The last install, update or check that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstallFailure {
    /// A `TRANSCODE_LOCAL_FFMPEG_` reason.
    pub code: &'static str,
    pub message: String,
    pub at: DateTime<Utc>,
    /// The host's glibc, beside [`refusal::GLIBC_TOO_OLD`].
    pub host_glibc: Option<String>,
    /// The glibc the build needs, beside [`refusal::GLIBC_TOO_OLD`].
    pub required_glibc: Option<String>,
    /// The release the install or update was for; `None` for a lookup.
    pub version: Option<String>,
    /// The installed release that stays in use, beside
    /// [`refusal::NEW_BINARY_CHECK_FAILED`].
    pub kept_version: Option<String>,
    /// Why the new binary failed its check, beside
    /// [`refusal::NEW_BINARY_CHECK_FAILED`].
    pub check_reason: Option<String>,
    attempt: Attempt,
}

/// What a failure was trying to do.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Attempt {
    /// Look the newest release up.
    Lookup,
    /// Install this release.
    Install(ForkVersion),
}

impl InstallFailure {
    /// Whether the failure still describes the state after a lookup that
    /// succeeded: a failed lookup no longer does; a failed install does
    /// while nothing is installed, while it was for the installed release
    /// (a repair), or while its release is still the one an update takes.
    fn still_current(&self, installed: Option<&ForkVersion>, update: Option<&ForkVersion>) -> bool {
        match &self.attempt {
            Attempt::Lookup => false,
            Attempt::Install(version) => {
                installed.is_none_or(|installed| installed == version || update == Some(version))
            }
        }
    }
}

/// A text fact a coded refusal carries.
fn refusal_fact(error: &AppError, key: &str) -> Option<String> {
    let AppError::ValidationRefused { facts, .. } = error else {
        return None;
    };
    facts
        .iter()
        .find(|fact| fact.key == key)
        .and_then(|fact| match &fact.value {
            RefusalFactValue::Text(text) => Some(text.clone()),
            RefusalFactValue::List(_) => None,
        })
}

/// The managed ffmpeg's install state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedFfmpegStatus {
    /// The manifest target of Scryer's platform; `None` where no build of
    /// the fork is made.
    pub target: Option<&'static str>,
    pub installed_version: Option<String>,
    /// The installed binary.
    pub path: Option<PathBuf>,
    /// The installed release's binary is not in the managed folder; an
    /// install or update puts it back.
    pub binary_missing: bool,
    /// The release an install takes.
    pub default_version: String,
    /// The newest published release, from the last lookup that succeeded.
    pub latest_version: Option<String>,
    /// The release an update would install: the newest known, when it is
    /// newer than the installed one.
    pub update_version: Option<String>,
    pub auto_update: bool,
    pub progress: Option<InstallProgress>,
    /// When the newest release was last looked up successfully.
    pub last_checked_at: Option<DateTime<Utc>>,
    pub last_failure: Option<InstallFailure>,
    /// Whether Scryer's own ffmpeg takes transcode jobs. Installing it never
    /// turns this on.
    pub enabled: bool,
    /// `false` on a small host: Scryer's own ffmpeg cannot be turned on
    /// there.
    pub available: bool,
    /// An ffmpeg a run stopped that has not ended: no other local run
    /// starts until it has.
    pub lingering: Option<super::LingeringFfmpeg>,
}

/// What Scryer holds in memory about the managed ffmpeg's installs. A
/// restart forgets the progress, the last check and the last failure.
#[derive(Default)]
pub struct InstallState {
    /// One install, update or update pass at a time.
    flight: Arc<tokio::sync::Mutex<()>>,
    live: std::sync::Mutex<Live>,
    lookup: std::sync::OnceLock<LatestReleaseLookup<ForkVersion>>,
    /// Releases read from a mock, for tests.
    #[cfg(test)]
    source: std::sync::Mutex<Option<ReleaseSource>>,
    /// The manifest check a test runs in place of the signature check.
    #[cfg(test)]
    verify: std::sync::Mutex<Option<VerifyManifest>>,
    /// The host glibc a test installs on, in place of the real one.
    #[cfg(test)]
    host_glibc: std::sync::Mutex<Option<Option<pipeline::GlibcVersion>>>,
}

#[derive(Default)]
struct Live {
    /// The installed release, once read from the settings.
    installed: Option<Option<InstalledRecord>>,
    progress: Option<InstallProgress>,
    last_checked_at: Option<DateTime<Utc>>,
    last_failure: Option<InstallFailure>,
}

impl InstallState {
    fn with<T>(&self, f: impl FnOnce(&mut Live) -> T) -> T {
        f(&mut self
            .live
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()))
    }

    fn source(&self) -> ReleaseSource {
        #[cfg(test)]
        if let Some(source) = self
            .source
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
        {
            return source;
        }
        ReleaseSource::from_env()
    }

    fn verifier(&self) -> VerifyManifest {
        #[cfg(test)]
        if let Some(verify) = *self
            .verify
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return verify;
        }
        pipeline::verify_manifest_signature
    }

    fn host_glibc(&self) -> Option<pipeline::GlibcVersion> {
        #[cfg(test)]
        if let Some(host) = self
            .host_glibc
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
        {
            return host;
        }
        pipeline::host_glibc_version()
    }

    fn lookup(&self) -> &LatestReleaseLookup<ForkVersion> {
        self.lookup.get_or_init(|| {
            LatestReleaseLookup::with_tags(
                self.source().latest_url(),
                "managed ffmpeg release",
                ForkVersion::from_tag,
            )
        })
    }

    fn latest_known(&self) -> Option<ForkVersion> {
        match self.lookup.get().map(LatestReleaseLookup::latest) {
            Some(LatestRelease::Known(version)) => Some(version),
            _ => None,
        }
    }

    /// Keep `error` as the last failure. Every path in here raises a coded
    /// refusal; an error without one is reported as a failed install, never
    /// as a reason it may not be.
    fn fail(&self, attempt: Attempt, error: &AppError) {
        let failure = InstallFailure {
            code: error.validation_reason().unwrap_or(refusal::INSTALL_FAILED),
            message: error.to_string(),
            at: Utc::now(),
            host_glibc: refusal_fact(error, refusal::HOST_GLIBC_FACT),
            required_glibc: refusal_fact(error, refusal::REQUIRED_GLIBC_FACT),
            version: match &attempt {
                Attempt::Lookup => None,
                Attempt::Install(version) => Some(version.to_string()),
            },
            kept_version: refusal_fact(error, refusal::KEPT_VERSION_FACT),
            check_reason: refusal_fact(error, refusal::CHECK_REASON_FACT),
            attempt,
        };
        self.with(|live| live.last_failure = Some(failure));
    }

    /// Read releases from `source`, for tests.
    #[cfg(test)]
    pub(crate) fn set_source(&self, source: ReleaseSource) {
        *self
            .source
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(source);
    }

    /// Install as if the host's glibc were `host`, for tests.
    #[cfg(test)]
    pub(crate) fn set_host_glibc(&self, host: Option<&str>) {
        *self
            .host_glibc
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) =
            Some(host.map(|host| pipeline::GlibcVersion::parse(host).expect("glibc version")));
    }

    /// Check manifests with `verify` in place of the signature check, for
    /// tests.
    #[cfg(test)]
    pub(crate) fn set_verifier(&self, verify: VerifyManifest) {
        *self
            .verify
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(verify);
    }
}

fn refused(reason: &'static str, message: impl Into<String>) -> AppError {
    AppError::validation_refused(reason, message)
}

/// The release an update moves to from `installed`: the newest of the newest
/// published release and the default, when it is newer.
fn update_target(installed: &ForkVersion, latest: Option<ForkVersion>) -> Option<ForkVersion> {
    let newest = latest
        .into_iter()
        .chain([release::default_version()])
        .max()?;
    (newest > *installed).then_some(newest)
}

impl AppUseCase {
    fn managed_install(&self) -> &InstallState {
        // The queue lives as long as the app; the state is in its local runs.
        &self.services.config.transcode_queue.local.install
    }

    fn managed_ffmpeg_dir(&self) -> PathBuf {
        self.runtime
            .environment
            .config_dir
            .as_ref()
            .join(MANAGED_DIR_NAME)
    }

    async fn managed_ffmpeg_auto_update(&self) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(MANAGED_FFMPEG_AUTO_UPDATE_KEY, None)
            .await?
            .unwrap_or(false))
    }

    /// The installed release, read from the settings once.
    async fn installed_managed_ffmpeg(&self) -> AppResult<Option<(ForkVersion, String)>> {
        let state = self.managed_install();
        let known = state.with(|live| live.installed.clone());
        let record = match known {
            Some(record) => record,
            None => {
                let stored = self
                    .read_setting_json_value::<Option<InstalledRecord>>(
                        MANAGED_FFMPEG_INSTALLED_KEY,
                        None,
                    )
                    .await?
                    .flatten();
                state.with(|live| live.installed.get_or_insert(stored).clone())
            }
        };
        Ok(record.and_then(|record| {
            ForkVersion::parse(&record.version).map(|version| (version, record.target))
        }))
    }

    /// Make the stored managed ffmpeg the one the local executor runs. Called
    /// once at startup; it reads the settings only and touches no file, so a
    /// missing binary shows as a failed probe.
    pub async fn load_managed_ffmpeg(&self) -> AppResult<()> {
        let installed = self.installed_managed_ffmpeg().await?;
        let path = installed
            .map(|(version, _)| self.managed_ffmpeg_dir().join(binary_file_name(&version)));
        self.services.config.managed_ffmpeg.set_active_ffmpeg(path);
        Ok(())
    }

    /// The managed ffmpeg's install state. Reads the settings and memory only.
    pub async fn transcode_managed_ffmpeg_status(
        &self,
        actor: &User,
    ) -> AppResult<ManagedFfmpegStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.managed_ffmpeg_status().await
    }

    async fn managed_ffmpeg_status(&self) -> AppResult<ManagedFfmpegStatus> {
        let installed = self.installed_managed_ffmpeg().await?;
        let auto_update = self.managed_ffmpeg_auto_update().await?;
        let state = self.managed_install();
        let latest = state.latest_known();
        let update_version = installed
            .as_ref()
            .and_then(|(version, _)| update_target(version, latest.clone()))
            .map(|version| version.to_string());
        let binary_missing = match &installed {
            Some((version, _)) => self.managed_binary_missing(version).await,
            None => false,
        };
        let (progress, last_checked_at, last_failure) = state.with(|live| {
            (
                live.progress.clone(),
                live.last_checked_at,
                live.last_failure.clone(),
            )
        });
        Ok(ManagedFfmpegStatus {
            target: release::this_target(),
            path: installed
                .as_ref()
                .map(|(version, _)| self.managed_ffmpeg_dir().join(binary_file_name(version))),
            binary_missing,
            installed_version: installed.map(|(version, _)| version.to_string()),
            default_version: release::DEFAULT_VERSION.to_string(),
            latest_version: latest.map(|version| version.to_string()),
            update_version,
            auto_update,
            progress,
            last_checked_at,
            last_failure,
            enabled: self.local_ffmpeg_enabled().await?,
            available: self
                .transcode_queue()
                .local
                .host_tier()
                .transcodes_locally(),
            lingering: self.transcode_queue().local.lingering(),
        })
    }

    /// Whether the binary of `version` is gone from the managed folder: one
    /// probe of that one path, made only when the operator asks for the
    /// status, an install or an update. A probe that cannot tell counts as
    /// present, so nothing is reinstalled on a guess.
    async fn managed_binary_missing(&self, version: &ForkVersion) -> bool {
        let path = self.managed_ffmpeg_dir().join(binary_file_name(version));
        Disk::process().uncached(path).await.exists() == Some(false)
    }

    fn this_platform() -> AppResult<&'static str> {
        release::this_target().ok_or_else(|| {
            refused(
                refusal::PLATFORM_UNSUPPORTED,
                "no build of Scryer's ffmpeg is made for this platform",
            )
        })
    }

    /// Install the default release when no managed ffmpeg is installed, or
    /// put the installed release back when its binary is gone. The install
    /// runs in the background; its progress and any failure are in the
    /// status.
    pub async fn install_transcode_managed_ffmpeg(
        &self,
        actor: &User,
    ) -> AppResult<ManagedFfmpegStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        super::available_on(self.transcode_queue().local.host_tier())?;
        let target = Self::this_platform()?;
        // Decided while holding the flight: no other install can change the
        // record before this one runs.
        let flight = self.take_install_flight()?;
        let version = match self.installed_managed_ffmpeg().await? {
            None => release::default_version(),
            Some((installed, _)) if self.managed_binary_missing(&installed).await => {
                installed.max(release::default_version())
            }
            Some(_) => {
                return Err(refused(
                    refusal::ALREADY_INSTALLED,
                    "Scryer's ffmpeg is already installed; update it instead",
                ));
            }
        };
        self.spawn_managed_install(flight, version, target);
        self.managed_ffmpeg_status().await
    }

    /// Look the newest release up now, unless it was looked up within the
    /// last minute.
    pub async fn check_transcode_managed_ffmpeg_update(
        &self,
        actor: &User,
    ) -> AppResult<ManagedFfmpegStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        self.look_up_latest_managed_ffmpeg(ASKED_CHECK_FRESH_FOR)
            .await?;
        self.managed_ffmpeg_status().await
    }

    /// Refresh the newest release. Only a lookup that asked moves the last
    /// check and settles a failure that no longer holds.
    async fn look_up_latest_managed_ffmpeg(&self, fresh_for: Duration) -> AppResult<()> {
        let state = self.managed_install();
        match state.lookup().refresh_if_older_than(fresh_for).await {
            Ok(refreshed) => {
                if refreshed.answered == Answered::Asked {
                    let installed = self
                        .installed_managed_ffmpeg()
                        .await
                        .ok()
                        .flatten()
                        .map(|(version, _)| version);
                    let update = installed
                        .as_ref()
                        .and_then(|installed| update_target(installed, state.latest_known()));
                    state.with(|live| {
                        live.last_checked_at = Some(Utc::now());
                        if live.last_failure.as_ref().is_some_and(|failure| {
                            !failure.still_current(installed.as_ref(), update.as_ref())
                        }) {
                            live.last_failure = None;
                        }
                    });
                }
                Ok(())
            }
            Err(error) => {
                let error = refused(refusal::RELEASE_UNREACHABLE, error.to_string());
                state.fail(Attempt::Lookup, &error);
                Err(error)
            }
        }
    }

    /// Update the installed managed ffmpeg to the newest known release, or
    /// put the installed release back when its binary is gone. The update
    /// runs in the background; the installed binary stays in use until the
    /// new one is verified and in place.
    pub async fn update_transcode_managed_ffmpeg(
        &self,
        actor: &User,
    ) -> AppResult<ManagedFfmpegStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        let platform = Self::this_platform()?;
        let flight = self.take_install_flight()?;
        let (installed, target) = self
            .installed_managed_ffmpeg()
            .await?
            .ok_or_else(|| refused(refusal::NOT_INSTALLED, "Scryer's ffmpeg is not installed"))?;
        let next = match update_target(&installed, self.managed_install().latest_known()) {
            Some(next) => next,
            None if self.managed_binary_missing(&installed).await => installed,
            None => {
                return Err(refused(
                    refusal::NO_UPDATE,
                    "no release newer than the installed ffmpeg is known",
                ));
            }
        };
        if platform != target {
            warn!(installed = %target, platform, "the managed ffmpeg was installed for another target");
        }
        self.spawn_managed_install(flight, next, platform);
        self.managed_ffmpeg_status().await
    }

    /// Turn auto-update of the managed ffmpeg on or off.
    pub async fn set_transcode_managed_ffmpeg_auto_update(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<ManagedFfmpegStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        // Turning auto-update off only stops; turning it on sets it up.
        if enabled {
            self.ensure_transcoding_allowed()?;
        }
        let value = serde_json::to_string(&enabled)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &[(MANAGED_FFMPEG_AUTO_UPDATE_KEY.to_string(), value)],
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;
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
            .send(vec![MANAGED_FFMPEG_AUTO_UPDATE_KEY.to_string()]);
        info!(enabled, "saved whether Scryer's ffmpeg updates itself");
        self.managed_ffmpeg_status().await
    }

    /// One pass of auto-update. With auto-update off or nothing installed it
    /// makes no request and writes nothing. Otherwise it looks the newest
    /// release up at most once per [`crate::transcoding::workers::release::FRESH_FOR`]
    /// and installs it when it is newer than what is installed once the
    /// flight is held; never an older one.
    pub async fn managed_ffmpeg_auto_update_pass(&self) {
        // While the host turned transcoding off, nothing is looked up,
        // downloaded or installed.
        if self.transcoding_disabled_by_environment() {
            return;
        }
        match self.installed_managed_ffmpeg().await {
            Ok(Some(_)) => {}
            Ok(None) => return,
            Err(error) => {
                warn!(error = %error, "could not read the installed managed ffmpeg");
                return;
            }
        }
        match self.managed_ffmpeg_auto_update().await {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                warn!(error = %error, "could not read whether the managed ffmpeg updates itself");
                return;
            }
        }
        let Some(platform) = release::this_target() else {
            return;
        };
        if self
            .look_up_latest_managed_ffmpeg(crate::transcoding::workers::release::FRESH_FOR)
            .await
            .is_err()
        {
            return;
        }
        let Ok(flight) = self.take_install_flight() else {
            return;
        };
        // The lookup waited on the network; an install may have finished
        // meanwhile. Decide from the record as it is now.
        let installed = match self.installed_managed_ffmpeg().await {
            Ok(Some((installed, _))) => installed,
            Ok(None) => return,
            Err(error) => {
                warn!(error = %error, "could not read the installed managed ffmpeg");
                return;
            }
        };
        let Some(next) = update_target(&installed, self.managed_install().latest_known()) else {
            return;
        };
        info!(from = %installed, to = %next, "updating Scryer's ffmpeg");
        self.run_managed_install(flight, next, platform).await;
    }

    fn take_install_flight(&self) -> AppResult<tokio::sync::OwnedMutexGuard<()>> {
        self.managed_install()
            .flight
            .clone()
            .try_lock_owned()
            .map_err(|_| {
                refused(
                    refusal::INSTALL_IN_PROGRESS,
                    "an install or update of Scryer's ffmpeg is already running",
                )
            })
    }

    fn spawn_managed_install(
        &self,
        flight: tokio::sync::OwnedMutexGuard<()>,
        version: ForkVersion,
        target: &'static str,
    ) {
        self.managed_install().with(|live| {
            live.progress = Some(InstallProgress {
                version: version.to_string(),
                phase: InstallPhase::Verifying,
                downloaded_bytes: 0,
                total_bytes: 0,
            });
        });
        let app = self.clone();
        tokio::spawn(async move {
            app.run_managed_install(flight, version, target).await;
        });
    }

    /// Install `version` while holding the install flight, then make it the
    /// active managed ffmpeg and remove the binary it replaces. A failure
    /// leaves the installed binary installed and active.
    async fn run_managed_install(
        &self,
        flight: tokio::sync::OwnedMutexGuard<()>,
        version: ForkVersion,
        target: &'static str,
    ) {
        let state = self.managed_install();
        let result = self.install_managed_release(&version, target).await;
        state.with(|live| live.progress = None);
        match result {
            Ok(()) => {
                state.with(|live| live.last_failure = None);
                info!(version = %version, "Scryer's ffmpeg is installed");
            }
            Err(error) => {
                warn!(version = %version, error = %error, "Scryer's ffmpeg could not be installed");
                state.fail(Attempt::Install(version), &error);
            }
        }
        drop(flight);
    }

    /// Runs only under the install flight, so the record read here is the
    /// one every sweep must keep.
    async fn install_managed_release(
        &self,
        version: &ForkVersion,
        target: &'static str,
    ) -> AppResult<()> {
        let state = self.managed_install();
        let dir = self.managed_ffmpeg_dir();
        let recorded_version = self
            .installed_managed_ffmpeg()
            .await?
            .map(|(installed, _)| installed);
        let recorded = recorded_version.as_ref().map(binary_file_name);
        pipeline::ensure_dir(&dir).await?;
        pipeline::sweep_leftovers(&dir, recorded.clone()).await;
        let report = |progress: InstallProgress| state.with(|live| live.progress = Some(progress));
        let binary = pipeline::install_release(pipeline::InstallRequest {
            dir: &dir,
            source: &state.source(),
            version,
            target,
            verify: state.verifier(),
            host_glibc: state.host_glibc(),
            progress: &report,
        })
        .await?;
        // The new binary runs its own check before anything switches to it:
        // one that fails is not recorded or made active, and the installed
        // binary stays as it is.
        let probe = check_new_binary(&binary).await;
        if let Some(reason) = probe.refused {
            pipeline::sweep_leftovers(&dir, recorded).await;
            return Err(new_binary_check_failed(version, recorded_version, reason));
        }
        self.record_managed_install(version, target)
            .await
            .map_err(|error| {
                refused(
                    refusal::INSTALL_WRITE_FAILED,
                    format!("the installed release could not be recorded: {error}"),
                )
            })?;
        self.services
            .config
            .managed_ffmpeg
            .set_active_ffmpeg(Some(binary.clone()));
        // The check stands for the dispatcher's probe of the new binary.
        self.transcode_queue().local.passed_probe(probe);
        self.ring_transcode_queue();
        // The replaced binary and any leftover go once the new one is
        // recorded and active. A pass already running keeps its ffmpeg: on
        // Unix the running process keeps the removed file, and on Windows a
        // binary still running cannot be removed and stays until the next
        // sweep. The next run of that job starts the new binary.
        pipeline::sweep_leftovers(&dir, Some(binary_file_name(version))).await;
        Ok(())
    }

    async fn record_managed_install(&self, version: &ForkVersion, target: &str) -> AppResult<()> {
        let record = InstalledRecord {
            version: version.to_string(),
            target: target.to_string(),
        };
        let value = serde_json::to_string(&record)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &[(MANAGED_FFMPEG_INSTALLED_KEY.to_string(), value)],
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                None,
            )
            .await?;
        self.managed_install()
            .with(|live| live.installed = Some(Some(record)));
        Ok(())
    }
}

/// Run the new binary's own check: the probe the dispatcher runs on the
/// active ffmpeg, its version line and then its listings.
#[cfg(not(all(test, not(unix))))]
async fn check_new_binary(binary: &std::path::Path) -> super::probe::LocalProbe {
    super::probe::probe_local_ffmpeg(binary, super::probe::PROBE_COMMAND_TIMEOUT).await
}

/// The synthetic releases tests install are shell scripts, which only a
/// Unix host runs; elsewhere a test's binary passes its check as it is.
#[cfg(all(test, not(unix)))]
async fn check_new_binary(binary: &std::path::Path) -> super::probe::LocalProbe {
    super::probe::LocalProbe {
        path: binary.to_path_buf(),
        refused: None,
        version: Some("ffmpeg version 9.1-synthetic".to_string()),
        capabilities: None,
    }
}

/// The refusal for a new binary that did not pass its check.
fn new_binary_check_failed(
    version: &ForkVersion,
    kept: Option<ForkVersion>,
    reason: &'static str,
) -> AppError {
    let kept = kept.filter(|kept| kept != version);
    let mut facts = vec![
        crate::RefusalFact::new(refusal::VERSION_FACT, version.to_string()),
        crate::RefusalFact::new(refusal::CHECK_REASON_FACT, reason),
    ];
    let message = match &kept {
        Some(kept) => {
            facts.push(crate::RefusalFact::new(
                refusal::KEPT_VERSION_FACT,
                kept.to_string(),
            ));
            format!(
                "Scryer's ffmpeg {version} did not pass its check ({reason}); {kept} stays in use"
            )
        }
        None => format!("Scryer's ffmpeg {version} did not pass its check ({reason})"),
    };
    AppError::validation_refused_with_facts(refusal::NEW_BINARY_CHECK_FAILED, message, facts)
}

/// Whether `name` is a staging file the disk service builds:
/// `.scryer-<nine hex digits>.partial`.
fn is_staging_name(name: &str) -> bool {
    name.strip_prefix(".scryer-")
        .and_then(|rest| rest.strip_suffix(".partial"))
        .is_some_and(|digest| {
            digest.len() == 9
                && digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
}

/// Whether `name` in the managed folder is Scryer's to remove when it is not
/// `keep`: a staging file, or a managed binary.
fn is_leftover(name: &str, keep: Option<&str>) -> bool {
    keep != Some(name) && (is_staging_name(name) || binary_version(name).is_some())
}
