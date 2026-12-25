//! Installing and updating the programs Scryer runs on its own machine: the
//! managed ffmpeg and the managed transcode worker.
//!
//! Each is installed the same way: Scryer downloads the release [`release`]
//! names, verifies it with the shared artifact verifier and the manifest's
//! hashes, and keeps it in its own managed folder under the config
//! directory. An update does the same for a newer release and switches over
//! only once the new files are verified and in place. With auto-update on, a
//! background pass does the update by itself.
//!
//! A managed folder holds only names Scryer builds, and the disk service's
//! `.scryer-<digest>.partial` staging files. The ffmpeg folder holds the
//! binary `ffmpeg-<version>`; the worker folder holds one folder per release,
//! `scryer-transcode-worker-<version>`, with the worker and the helper it
//! runs from beside itself. Nothing else in them is touched.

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
use super::release::{Product, ReleaseSource, ReleaseVersion};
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
/// The installed managed worker's release, as JSON, or `null`.
pub const MANAGED_WORKER_INSTALLED_KEY: &str = "transcode.local_worker.installed";
/// Whether a background pass moves the managed worker to newer releases.
/// Default off.
pub const MANAGED_WORKER_AUTO_UPDATE_KEY: &str = "transcode.local_worker.auto_update";
/// A check the operator asks for reuses an answer this young rather than
/// asking GitHub again.
const ASKED_CHECK_FRESH_FOR: Duration = Duration::from_secs(60);

/// The installed release's settings key.
const fn installed_key(product: Product) -> &'static str {
    match product {
        Product::Ffmpeg => MANAGED_FFMPEG_INSTALLED_KEY,
        Product::Worker => MANAGED_WORKER_INSTALLED_KEY,
    }
}

/// The auto-update setting's key.
const fn auto_update_key(product: Product) -> &'static str {
    match product {
        Product::Ffmpeg => MANAGED_FFMPEG_AUTO_UPDATE_KEY,
        Product::Worker => MANAGED_WORKER_AUTO_UPDATE_KEY,
    }
}

/// The managed folder, under Scryer's config directory.
const fn managed_dir_name(product: Product) -> &'static str {
    match product {
        Product::Ffmpeg => "managed-ffmpeg",
        Product::Worker => "managed-transcode-worker",
    }
}

/// The worker's executable, inside its release's folder.
const WORKER_BINARY: &str = if cfg!(windows) {
    "scryer-transcode-worker.exe"
} else {
    "scryer-transcode-worker"
};

/// The prefix of a worker release's folder name.
const WORKER_FOLDER_PREFIX: &str = "scryer-transcode-worker-";

/// The file name the ffmpeg binary of `version` is kept under.
pub fn binary_file_name(version: &ReleaseVersion) -> String {
    match version.product() {
        Product::Ffmpeg => format!("ffmpeg-{version}{}", std::env::consts::EXE_SUFFIX),
        Product::Worker => WORKER_BINARY.to_string(),
    }
}

/// The folder `version`'s files are installed in: the managed folder itself
/// for ffmpeg, a folder of its own for the worker.
pub(crate) fn install_folder(dir: &std::path::Path, version: &ReleaseVersion) -> PathBuf {
    match version.product() {
        Product::Ffmpeg => dir.to_path_buf(),
        Product::Worker => dir.join(format!("{WORKER_FOLDER_PREFIX}{version}")),
    }
}

/// The installed binary of `version` in the managed folder `dir`.
pub fn binary_path(dir: &std::path::Path, version: &ReleaseVersion) -> PathBuf {
    install_folder(dir, version).join(binary_file_name(version))
}

/// The ffmpeg release a managed binary name was built for; `None` for any
/// name [`binary_file_name`] does not build.
fn binary_version(name: &str) -> Option<ReleaseVersion> {
    let version = name
        .strip_prefix("ffmpeg-")?
        .strip_suffix(std::env::consts::EXE_SUFFIX)?;
    let version = Product::Ffmpeg.parse(version)?;
    (binary_file_name(&version) == name).then_some(version)
}

/// The release a folder of `product`'s managed folder holds; `None` for any
/// name [`install_folder`] does not build.
pub(super) fn folder_version(product: Product, name: &str) -> Option<ReleaseVersion> {
    match product {
        Product::Ffmpeg => None,
        Product::Worker => {
            let version = Product::Worker.parse(name.strip_prefix(WORKER_FOLDER_PREFIX)?)?;
            (format!("{WORKER_FOLDER_PREFIX}{version}") == name).then_some(version)
        }
    }
}

/// The names Scryer installs inside a release's own folder.
pub(super) fn managed_file_names(product: Product) -> Vec<&'static str> {
    match product {
        Product::Ffmpeg => Vec::new(),
        Product::Worker => std::iter::once(WORKER_BINARY)
            .chain(product.helpers().iter().copied())
            .collect(),
    }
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
    /// A `TRANSCODE_LOCAL_FFMPEG_` reason for ffmpeg, a
    /// `TRANSCODE_MANAGED_WORKER_` reason for the worker.
    pub code: refusal::InstallReason,
    pub message: String,
    pub at: DateTime<Utc>,
    /// The host's glibc, beside [`refusal::LocalFfmpegReason::GlibcTooOld`].
    pub host_glibc: Option<String>,
    /// The glibc the build needs, beside [`refusal::LocalFfmpegReason::GlibcTooOld`].
    pub required_glibc: Option<String>,
    /// The release the install or update was for; `None` for a lookup.
    pub version: Option<String>,
    /// The installed release that stays in use, beside
    /// [`refusal::LocalFfmpegReason::NewBinaryCheckFailed`].
    pub kept_version: Option<String>,
    /// Why the new binary failed its check, beside
    /// [`refusal::LocalFfmpegReason::NewBinaryCheckFailed`].
    pub check_reason: Option<refusal::InstallReason>,
    attempt: Attempt,
}

/// What a failure was trying to do.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Attempt {
    /// Look the newest release up.
    Lookup,
    /// Install this release.
    Install(ReleaseVersion),
}

impl InstallFailure {
    /// Whether the failure still describes the state after a lookup that
    /// succeeded: a failed lookup no longer does; a failed install does
    /// while nothing is installed, while it was for the installed release
    /// (a repair), or while its release is still the one an update takes.
    fn still_current(
        &self,
        installed: Option<&ReleaseVersion>,
        update: Option<&ReleaseVersion>,
    ) -> bool {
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

/// A managed program's install state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedInstallStatus {
    /// The manifest target of Scryer's platform; `None` where no build of
    /// the program is made.
    pub target: Option<&'static str>,
    pub installed_version: Option<String>,
    /// The installed binary.
    pub path: Option<PathBuf>,
    /// The installed release's binary, or a helper it runs beside itself,
    /// is not in its managed folder; an install or update puts it back.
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
    /// Why the installed release is held back:
    /// [`refusal::worker::ManagedWorkerReason::Outdated`] for a worker older than the release
    /// this build is made against, which is not started, and
    /// [`refusal::LocalFfmpegReason::Outdated`] for an ffmpeg below the level
    /// disc and menu work needs, which only encodes.
    pub held_reason: Option<refusal::InstallReason>,
    /// Whether "Transcode on this machine" is on. Installing never turns
    /// this on.
    pub enabled: bool,
    /// Always `true`: every host may turn Scryer's own ffmpeg on.
    pub available: bool,
}

/// What Scryer holds in memory about one managed program's installs. A
/// restart forgets the progress, the last check and the last failure.
pub struct InstallState {
    product: Product,
    /// One install, update or update pass at a time.
    flight: Arc<tokio::sync::Mutex<()>>,
    live: std::sync::Mutex<Live>,
    /// The managed ffmpeg's newest-release lookup. The worker's is the
    /// shared worker release lookup in the app's services.
    lookup: std::sync::OnceLock<LatestReleaseLookup<ReleaseVersion>>,
    /// Releases read from a mock, for tests.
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
    pub(crate) fn new(product: Product) -> Self {
        Self {
            product,
            flight: Arc::default(),
            live: std::sync::Mutex::default(),
            lookup: std::sync::OnceLock::new(),
            source: std::sync::Mutex::default(),
            #[cfg(test)]
            verify: std::sync::Mutex::default(),
            #[cfg(test)]
            host_glibc: std::sync::Mutex::default(),
        }
    }

    fn with<T>(&self, f: impl FnOnce(&mut Live) -> T) -> T {
        f(&mut self
            .live
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()))
    }

    fn source(&self) -> ReleaseSource {
        if let Some(source) = self
            .source
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
        {
            return source;
        }
        ReleaseSource::from_env(self.product)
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

    fn lookup(&self) -> &LatestReleaseLookup<ReleaseVersion> {
        self.lookup.get_or_init(|| {
            LatestReleaseLookup::with_tags(
                self.source().latest_url(),
                "managed ffmpeg release",
                self.product.tag_parser(),
            )
        })
    }

    fn latest_known(&self) -> Option<ReleaseVersion> {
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
            code: refusal::InstallReason::of(error)
                .unwrap_or(self.product.reasons().install_failed),
            message: error.to_string(),
            at: Utc::now(),
            host_glibc: refusal_fact(error, refusal::HOST_GLIBC_FACT),
            required_glibc: refusal_fact(error, refusal::REQUIRED_GLIBC_FACT),
            version: match &attempt {
                Attempt::Lookup => None,
                Attempt::Install(version) => Some(version.to_string()),
            },
            kept_version: refusal_fact(error, refusal::KEPT_VERSION_FACT),
            check_reason: refusal_fact(error, refusal::CHECK_REASON_FACT)
                .and_then(|code| refusal::InstallReason::parse(&code)),
            attempt,
        };
        self.with(|live| live.last_failure = Some(failure));
    }

    /// Read releases from `source`, for tests.
    pub(crate) fn set_source(&self, source: ReleaseSource) {
        *self
            .source
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(source);
    }

    /// Install as if the host's glibc were `host`, for tests.
    #[cfg(all(test, feature = "runtime-plugin-trust"))]
    pub(crate) fn set_host_glibc(&self, host: Option<&str>) {
        *self
            .host_glibc
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) =
            Some(host.map(|host| pipeline::GlibcVersion::parse(host).expect("glibc version")));
    }

    /// Check manifests with `verify` in place of the signature check, for
    /// tests.
    #[cfg(all(test, feature = "runtime-plugin-trust"))]
    pub(crate) fn set_verifier(&self, verify: VerifyManifest) {
        *self
            .verify
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(verify);
    }
}

fn refused(reason: refusal::InstallReason, message: impl Into<String>) -> AppError {
    AppError::validation_refused(reason.code(), message)
}

/// Why `installed` is older than this build of Scryer needs, `None` when it
/// is not: a worker older than the release Scryer is made against, or an
/// ffmpeg older than the default that is below the level disc and menu work
/// needs. The default release replaces either. Compared from the installed
/// record alone; nothing is run.
fn outdated(installed: &ReleaseVersion) -> Option<refusal::InstallReason> {
    let product = installed.product();
    if *installed >= product.default_version() {
        return None;
    }
    match product {
        Product::Worker => Some(refusal::worker::ManagedWorkerReason::Outdated.into()),
        Product::Ffmpeg => (!installed.does_disc_and_menu_work())
            .then(|| refusal::LocalFfmpegReason::Outdated.into()),
    }
}

/// Whether an outdated release is kept from running at all: a worker is,
/// while an ffmpeg goes on encoding until it is updated.
fn is_stopped(installed: &ReleaseVersion) -> bool {
    match installed.product() {
        Product::Worker => outdated(installed).is_some(),
        Product::Ffmpeg => false,
    }
}

/// The release an update moves to from `installed`: the newest of the newest
/// published release and the default, when it is newer.
fn update_target(
    installed: &ReleaseVersion,
    latest: Option<ReleaseVersion>,
) -> Option<ReleaseVersion> {
    let newest = latest
        .into_iter()
        .chain([installed.product().default_version()])
        .max()?;
    (newest > *installed).then_some(newest)
}

impl AppUseCase {
    /// The managed ffmpeg's install state.
    #[cfg(test)]
    fn managed_install(&self) -> &InstallState {
        self.managed_state(Product::Ffmpeg)
    }

    pub(crate) fn managed_state(&self, product: Product) -> &InstallState {
        // The queue lives as long as the app; the state is in its local runs.
        let local = &self.services.config.transcode_queue.local;
        match product {
            Product::Ffmpeg => &local.install,
            Product::Worker => &local.worker_install,
        }
    }

    fn managed_binary(&self, product: Product) -> &dyn super::ManagedBinary {
        match product {
            Product::Ffmpeg => self.services.config.managed_ffmpeg.as_ref(),
            Product::Worker => self.services.config.managed_worker.as_ref(),
        }
    }

    fn managed_dir(&self, product: Product) -> PathBuf {
        self.runtime
            .environment
            .config_dir
            .as_ref()
            .join(managed_dir_name(product))
    }

    async fn managed_auto_update(&self, product: Product) -> AppResult<bool> {
        Ok(self
            .read_setting_bool_value(auto_update_key(product), None)
            .await?
            .unwrap_or(false))
    }

    /// The installed release, read from the settings once.
    async fn installed_managed(
        &self,
        product: Product,
    ) -> AppResult<Option<(ReleaseVersion, String)>> {
        let state = self.managed_state(product);
        let known = state.with(|live| live.installed.clone());
        let record = match known {
            Some(record) => record,
            None => {
                let stored = self
                    .read_setting_json_value::<Option<InstalledRecord>>(
                        installed_key(product),
                        None,
                    )
                    .await?
                    .flatten();
                state.with(|live| live.installed.get_or_insert(stored).clone())
            }
        };
        Ok(record.and_then(|record| {
            product
                .parse(&record.version)
                .map(|version| (version, record.target))
        }))
    }

    /// Make the stored managed ffmpeg the one Scryer's own worker runs.
    /// Called once at startup; it reads the settings only and touches no
    /// file, so a missing binary shows in the worker's check-in.
    pub async fn load_managed_ffmpeg(&self) -> AppResult<()> {
        self.load_managed(Product::Ffmpeg).await
    }

    /// Make the stored managed worker the one Scryer runs on its own
    /// machine. Called once at startup; it reads the settings only. A worker
    /// older than the release this build is made against is not made active,
    /// so it is never started; [`Self::ensure_managed_worker`] installs that
    /// release, which becomes active once it is in place.
    pub async fn load_managed_worker(&self) -> AppResult<()> {
        self.load_managed(Product::Worker).await
    }

    async fn load_managed(&self, product: Product) -> AppResult<()> {
        let installed = self.installed_managed(product).await?;
        let path = installed
            .filter(|(version, _)| !is_stopped(version))
            .map(|(version, _)| binary_path(&self.managed_dir(product), &version));
        self.managed_binary(product).set_active(path);
        Ok(())
    }

    /// The managed ffmpeg's install state. Reads the settings and memory only.
    pub async fn transcode_managed_ffmpeg_status(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.managed_status(Product::Ffmpeg).await
    }

    /// The managed worker's install state. Reads the settings and memory
    /// only, and probes the installed binary's one path.
    pub async fn transcode_managed_worker_status(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.managed_status(Product::Worker).await
    }

    async fn managed_status(&self, product: Product) -> AppResult<ManagedInstallStatus> {
        let installed = self.installed_managed(product).await?;
        let auto_update = self.managed_auto_update(product).await?;
        let latest = self.managed_latest_known(product);
        let update_version = installed
            .as_ref()
            .and_then(|(version, _)| update_target(version, latest.clone()))
            .map(|version| version.to_string());
        let binary_missing = match &installed {
            Some((version, _)) => self.managed_binary_missing(version).await,
            None => false,
        };
        let (progress, last_checked_at, last_failure) = self.managed_state(product).with(|live| {
            (
                live.progress.clone(),
                live.last_checked_at,
                live.last_failure.clone(),
            )
        });
        let held_reason = installed
            .as_ref()
            .and_then(|(version, _)| outdated(version));
        Ok(ManagedInstallStatus {
            target: product.this_target(),
            held_reason,
            path: installed
                .as_ref()
                .map(|(version, _)| binary_path(&self.managed_dir(product), version)),
            binary_missing,
            installed_version: installed.map(|(version, _)| version.to_string()),
            default_version: product.default_version_text().to_string(),
            latest_version: latest.map(|version| version.to_string()),
            update_version,
            auto_update,
            progress,
            last_checked_at,
            last_failure,
            enabled: self.local_ffmpeg_enabled().await?,
            available: true,
        })
    }

    /// Whether the binary of `version`, or a helper it runs from beside
    /// itself, is gone from its managed folder: one probe of each path, in
    /// order, until one is gone, made only when the operator asks for the
    /// status, an install or an update, or once at startup for the worker.
    /// A probe that cannot tell counts as present, so nothing is reinstalled
    /// on a guess.
    async fn managed_binary_missing(&self, version: &ReleaseVersion) -> bool {
        let dir = self.managed_dir(version.product());
        let folder = install_folder(&dir, version);
        let paths = std::iter::once(binary_path(&dir, version)).chain(
            version
                .product()
                .helpers()
                .iter()
                .map(|helper| folder.join(helper)),
        );
        for path in paths {
            if Disk::process().uncached(path).await.exists() == Some(false) {
                return true;
            }
        }
        false
    }

    fn this_platform(product: Product) -> AppResult<&'static str> {
        product.this_target().ok_or_else(|| {
            refused(
                product.reasons().platform_unsupported,
                format!("no build of {} is made for this platform", product.label()),
            )
        })
    }

    /// Install the default release when no managed ffmpeg is installed or the
    /// installed one is below the level disc and menu work needs, or put the installed release back when its binary is gone. The install
    /// runs in the background; its progress and any failure are in the
    /// status.
    pub async fn install_transcode_managed_ffmpeg(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.install_managed_for(actor, Product::Ffmpeg).await
    }

    /// [`Self::install_transcode_managed_ffmpeg`], for the managed worker.
    pub async fn install_transcode_managed_worker(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.install_managed_for(actor, Product::Worker).await
    }

    async fn install_managed_for(
        &self,
        actor: &User,
        product: Product,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        let target = Self::this_platform(product)?;
        // Decided while holding the flight: no other install can change the
        // record before this one runs.
        let flight = self.take_install_flight(product)?;
        let version = match self.installed_managed(product).await? {
            None => product.default_version(),
            // A release older than this build needs is replaced by the default.
            Some((installed, _)) if outdated(&installed).is_some() => product.default_version(),
            Some((installed, _)) if self.managed_binary_missing(&installed).await => {
                installed.max(product.default_version())
            }
            Some(_) => {
                return Err(refused(
                    product.reasons().already_installed,
                    format!(
                        "{} is already installed; update it instead",
                        product.label()
                    ),
                ));
            }
        };
        self.spawn_managed_install(flight, version, target);
        self.managed_status(product).await
    }

    /// Install the managed worker when Scryer transcodes on its own machine
    /// and the worker it needs is not in place: none is installed, the
    /// installed one is older than the release Scryer is built against, or
    /// its binary is gone. Run once at startup and when the operator turns
    /// "Transcode on this machine" on, never on a timer: the operator opted
    /// into local transcoding and the downloads it takes. Local jobs wait
    /// while it is missing, and an older worker is not started in the
    /// meantime; the status shows the install's progress or its failure, and
    /// the operator's install retries it. Returns whether an install was
    /// started.
    pub async fn ensure_managed_worker(&self) -> bool {
        if self.transcoding_disabled_by_environment() {
            return false;
        }
        match self.local_ffmpeg_enabled().await {
            Ok(true) => {}
            Ok(false) => return false,
            Err(error) => {
                warn!(error = %error, "could not read whether Scryer transcodes on its own machine");
                return false;
            }
        }
        let Some(target) = Product::Worker.this_target() else {
            return false;
        };
        let Ok(flight) = self.take_install_flight(Product::Worker) else {
            // An install already running puts it in place.
            return false;
        };
        let default = Product::Worker.default_version();
        let version = match self.installed_managed(Product::Worker).await {
            Ok(None) => default,
            Ok(Some((installed, _))) if installed < default => default,
            Ok(Some((installed, _))) if self.managed_binary_missing(&installed).await => installed,
            Ok(Some(_)) => return false,
            Err(error) => {
                warn!(error = %error, "could not read the installed managed worker");
                return false;
            }
        };
        info!(version = %version, "installing Scryer's transcode worker");
        self.spawn_managed_install(flight, version, target);
        true
    }

    /// Look the newest release up now, unless it was looked up within the
    /// last minute.
    pub async fn check_transcode_managed_ffmpeg_update(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.check_managed_update_for(actor, Product::Ffmpeg).await
    }

    /// [`Self::check_transcode_managed_ffmpeg_update`], for the managed
    /// worker.
    pub async fn check_transcode_managed_worker_update(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.check_managed_update_for(actor, Product::Worker).await
    }

    async fn check_managed_update_for(
        &self,
        actor: &User,
        product: Product,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        self.look_up_latest_managed(product, ASKED_CHECK_FRESH_FOR)
            .await?;
        self.managed_status(product).await
    }

    /// The newest release of `product` the last lookup found. The worker's
    /// is the one lookup Scryer keeps for the worker repository, which also
    /// tells SSH hosts and remote workers whether they are behind.
    fn managed_latest_known(&self, product: Product) -> Option<ReleaseVersion> {
        match product {
            Product::Ffmpeg => self.managed_state(product).latest_known(),
            Product::Worker => match self.services.config.transcode_worker_releases.latest() {
                LatestRelease::Known(version) => Product::Worker.parse(&version.to_string()),
                LatestRelease::Unknown | LatestRelease::NoReleases => None,
            },
        }
    }

    /// Ask for the newest release of `product` when the kept answer is older
    /// than `fresh_for`.
    async fn refresh_managed_latest(
        &self,
        product: Product,
        fresh_for: Duration,
    ) -> AppResult<Answered> {
        let refreshed = match product {
            Product::Ffmpeg => {
                self.managed_state(product)
                    .lookup()
                    .refresh_if_older_than(fresh_for)
                    .await?
                    .answered
            }
            Product::Worker => {
                self.services
                    .config
                    .transcode_worker_releases
                    .refresh_if_older_than(fresh_for)
                    .await?
                    .answered
            }
        };
        Ok(refreshed)
    }

    /// Refresh the newest release. Only a lookup that asked moves the last
    /// check and settles a failure that no longer holds.
    async fn look_up_latest_managed(&self, product: Product, fresh_for: Duration) -> AppResult<()> {
        let state = self.managed_state(product);
        match self.refresh_managed_latest(product, fresh_for).await {
            Ok(answered) => {
                if answered == Answered::Asked {
                    let installed = self
                        .installed_managed(product)
                        .await
                        .ok()
                        .flatten()
                        .map(|(version, _)| version);
                    let update = installed.as_ref().and_then(|installed| {
                        update_target(installed, self.managed_latest_known(product))
                    });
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
                let error = refused(product.reasons().release_unreachable, error.to_string());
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
    ) -> AppResult<ManagedInstallStatus> {
        self.update_managed_for(actor, Product::Ffmpeg).await
    }

    /// [`Self::update_transcode_managed_ffmpeg`], for the managed worker.
    pub async fn update_transcode_managed_worker(
        &self,
        actor: &User,
    ) -> AppResult<ManagedInstallStatus> {
        self.update_managed_for(actor, Product::Worker).await
    }

    async fn update_managed_for(
        &self,
        actor: &User,
        product: Product,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        self.ensure_transcoding_allowed()?;
        let platform = Self::this_platform(product)?;
        let flight = self.take_install_flight(product)?;
        let (installed, target) = self.installed_managed(product).await?.ok_or_else(|| {
            refused(
                product.reasons().not_installed,
                format!("{} is not installed", product.label()),
            )
        })?;
        let next = match update_target(&installed, self.managed_latest_known(product)) {
            Some(next) => next,
            None if self.managed_binary_missing(&installed).await => installed,
            None => {
                return Err(refused(
                    product.reasons().no_update,
                    format!(
                        "no release newer than the installed {} is known",
                        product.label()
                    ),
                ));
            }
        };
        if platform != target {
            warn!(installed = %target, platform, product = product.label(), "the managed release was installed for another target");
        }
        self.spawn_managed_install(flight, next, platform);
        self.managed_status(product).await
    }

    /// Turn auto-update of the managed ffmpeg on or off.
    pub async fn set_transcode_managed_ffmpeg_auto_update(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<ManagedInstallStatus> {
        self.set_managed_auto_update_for(actor, Product::Ffmpeg, enabled)
            .await
    }

    /// Turn auto-update of the managed worker on or off.
    pub async fn set_transcode_managed_worker_auto_update(
        &self,
        actor: &User,
        enabled: bool,
    ) -> AppResult<ManagedInstallStatus> {
        self.set_managed_auto_update_for(actor, Product::Worker, enabled)
            .await
    }

    async fn set_managed_auto_update_for(
        &self,
        actor: &User,
        product: Product,
        enabled: bool,
    ) -> AppResult<ManagedInstallStatus> {
        self.require_transcode_executor_admin(actor, &ExecutorRef::LocalFfmpeg)
            .await?;
        // Turning auto-update off only stops; turning it on sets it up.
        if enabled {
            self.ensure_transcoding_allowed()?;
        }
        let key = auto_update_key(product);
        let value = scryer_codec::json::to_string(&enabled)
            .map_err(|error| AppError::Repository(error.to_string()))?;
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
        info!(
            enabled,
            product = product.label(),
            "saved whether a managed program updates itself"
        );
        self.managed_status(product).await
    }

    /// One pass of the managed ffmpeg's auto-update. With auto-update off or
    /// nothing installed it makes no request and writes nothing. Otherwise it
    /// looks the newest release up at most once per
    /// [`crate::transcoding::workers::release::FRESH_FOR`] and installs it
    /// when it is newer than what is installed once the flight is held;
    /// never an older one.
    pub async fn managed_ffmpeg_auto_update_pass(&self) {
        self.managed_auto_update_pass(Product::Ffmpeg).await;
    }

    /// One pass of the managed worker's auto-update, as for ffmpeg. Putting
    /// the release Scryer needs in place is [`Self::ensure_managed_worker`]'s,
    /// at startup and when transcoding on this machine is turned on. While
    /// the installed worker is held back as older than that release, as
    /// after a start-up install that failed, each pass tries that install
    /// once more, under the one install flight; otherwise the pass is the
    /// auto-update alone.
    pub async fn managed_worker_auto_update_pass(&self) {
        let held = matches!(
            self.installed_managed(Product::Worker).await,
            Ok(Some((installed, _))) if outdated(&installed).is_some()
        );
        if held {
            self.ensure_managed_worker().await;
            return;
        }
        self.managed_auto_update_pass(Product::Worker).await;
    }

    async fn managed_auto_update_pass(&self, product: Product) {
        // While the host turned transcoding off, nothing is looked up,
        // downloaded or installed.
        if self.transcoding_disabled_by_environment() {
            return;
        }
        match self.installed_managed(product).await {
            Ok(Some(_)) => {}
            Ok(None) => return,
            Err(error) => {
                warn!(error = %error, product = product.label(), "could not read the installed managed release");
                return;
            }
        }
        match self.managed_auto_update(product).await {
            Ok(true) => {}
            Ok(false) => return,
            Err(error) => {
                warn!(error = %error, product = product.label(), "could not read whether a managed program updates itself");
                return;
            }
        }
        let Some(platform) = product.this_target() else {
            return;
        };
        if self
            .look_up_latest_managed(product, crate::transcoding::workers::release::FRESH_FOR)
            .await
            .is_err()
        {
            return;
        }
        let Ok(flight) = self.take_install_flight(product) else {
            return;
        };
        // The lookup waited on the network; an install may have finished
        // meanwhile. Decide from the record as it is now.
        let installed = match self.installed_managed(product).await {
            Ok(Some((installed, _))) => installed,
            Ok(None) => return,
            Err(error) => {
                warn!(error = %error, product = product.label(), "could not read the installed managed release");
                return;
            }
        };
        let Some(next) = update_target(&installed, self.managed_latest_known(product)) else {
            return;
        };
        info!(from = %installed, to = %next, product = product.label(), "updating a managed program");
        self.run_managed_install(flight, next, platform).await;
    }

    /// At startup, once the installed releases are loaded: remove what
    /// earlier runs left in the managed ffmpeg and worker folders, staging
    /// files, releases no record names and folders of installs that were cut
    /// short, by the exact names Scryer builds. The recorded release stays,
    /// a worker held back as outdated included: an install replaces it.
    /// Skipped for a product while an install holds its flight, or when its
    /// record cannot be read. A file that cannot be removed now, such as a
    /// binary still running on Windows, is left for the next sweep. Reads
    /// the settings and lists the folders; writes no setting.
    pub async fn sweep_managed_installs(&self) {
        for product in [Product::Ffmpeg, Product::Worker] {
            let Ok(flight) = self.take_install_flight(product) else {
                continue;
            };
            let keep = match self.installed_managed(product).await {
                Ok(installed) => installed.map(|(version, _)| version),
                Err(error) => {
                    warn!(error = %error, product = product.label(), "could not read the installed managed release; its folder is not swept");
                    continue;
                }
            };
            pipeline::sweep_leftovers(product, &self.managed_dir(product), keep.as_ref()).await;
            drop(flight);
        }
    }

    fn take_install_flight(&self, product: Product) -> AppResult<tokio::sync::OwnedMutexGuard<()>> {
        self.managed_state(product)
            .flight
            .clone()
            .try_lock_owned()
            .map_err(|_| {
                refused(
                    product.reasons().install_in_progress,
                    format!(
                        "an install or update of {} is already running",
                        product.label()
                    ),
                )
            })
    }

    fn spawn_managed_install(
        &self,
        flight: tokio::sync::OwnedMutexGuard<()>,
        version: ReleaseVersion,
        target: &'static str,
    ) {
        self.managed_state(version.product()).with(|live| {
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
    /// active release and remove the one it replaces. A failure leaves the
    /// installed release installed and active.
    async fn run_managed_install(
        &self,
        flight: tokio::sync::OwnedMutexGuard<()>,
        version: ReleaseVersion,
        target: &'static str,
    ) {
        let product = version.product();
        let state = self.managed_state(product);
        let result = self.install_managed_release(&version, target).await;
        state.with(|live| live.progress = None);
        match result {
            Ok(()) => {
                state.with(|live| live.last_failure = None);
                info!(version = %version, product = product.label(), "a managed program is installed");
            }
            Err(error) => {
                warn!(version = %version, product = product.label(), error = %error, "a managed program could not be installed");
                state.fail(Attempt::Install(version), &error);
            }
        }
        drop(flight);
    }

    /// Runs only under the install flight, so the record read here is the
    /// one every sweep must keep.
    async fn install_managed_release(
        &self,
        version: &ReleaseVersion,
        target: &'static str,
    ) -> AppResult<()> {
        let product = version.product();
        let reasons = product.reasons();
        let state = self.managed_state(product);
        let dir = self.managed_dir(product);
        let recorded = self
            .installed_managed(product)
            .await?
            .map(|(installed, _)| installed);
        pipeline::ensure_dir(reasons, &dir).await?;
        pipeline::sweep_leftovers(product, &dir, recorded.as_ref()).await;
        let report = |progress: InstallProgress| state.with(|live| live.progress = Some(progress));
        let installed = pipeline::install_release(pipeline::InstallRequest {
            dir: &dir,
            source: &state.source(),
            version,
            target,
            verify: state.verifier(),
            host_glibc: state.host_glibc(),
            progress: &report,
        })
        .await;
        // A failed install leaves nothing of its own behind: no staging
        // file, and no release folder it made.
        let binary = match installed {
            Ok(binary) => binary,
            Err(error) => {
                pipeline::sweep_leftovers(product, &dir, recorded.as_ref()).await;
                return Err(error);
            }
        };
        // The new binary runs its own check before anything switches to it:
        // one that fails is not recorded or made active, and the installed
        // release stays as it is.
        if let Some(reason) = check_new_binary(&binary, version).await {
            // A repair wrote the installed release's own files again, so the
            // files that failed are the ones the active path names: nothing
            // of that release stays active, the local worker stops, and the
            // release's files go by the names Scryer built. The record stays,
            // and the status shows the binary missing, so an install puts the
            // release back. Any other install leaves the installed release as
            // it is.
            let repair = recorded.as_ref() == Some(version);
            if repair {
                self.managed_binary(product).set_active(None);
                if let Err(error) = self.restart_local_worker().await {
                    warn!(error = %error, "could not stop the local transcode worker");
                }
            }
            let keep = recorded.as_ref().filter(|_| !repair);
            pipeline::sweep_leftovers(product, &dir, keep).await;
            // The installed release is named as staying in use only while
            // it is the active one: an outdated worker Scryer holds back is
            // installed but not in use.
            let kept = recorded.filter(|_| self.managed_binary(product).active().is_some());
            return Err(new_binary_check_failed(version, kept, reason));
        }
        self.record_managed_install(version, target)
            .await
            .map_err(|error| {
                refused(
                    reasons.install_write_failed,
                    format!("the installed release could not be recorded: {error}"),
                )
            })?;
        self.managed_binary(product)
            .set_active(Some(binary.clone()));
        // The local worker starts again on the new release, and the replaced
        // release and any leftover go only once the worker before it, and
        // its ffmpeg, have ended. On Windows a binary still running cannot
        // be removed and stays until the next sweep.
        if let Err(error) = self.restart_local_worker().await {
            warn!(error = %error, "could not start the local transcode worker on the new release");
        }
        self.ring_transcode_queue();
        pipeline::sweep_leftovers(product, &dir, Some(version)).await;
        Ok(())
    }

    async fn record_managed_install(
        &self,
        version: &ReleaseVersion,
        target: &str,
    ) -> AppResult<()> {
        let product = version.product();
        let record = InstalledRecord {
            version: version.to_string(),
            target: target.to_string(),
        };
        let value = scryer_codec::json::to_string(&record)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        self.services
            .config
            .settings
            .upsert_global_settings_json(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                &[(installed_key(product).to_string(), value)],
                crate::settings::keys::SETTINGS_SOURCE_TYPED_GRAPHQL,
                None,
            )
            .await?;
        self.managed_state(product)
            .with(|live| live.installed = Some(Some(record)));
        Ok(())
    }
}

/// Run the new binary's own check; `None` when it passed, else why not.
/// ffmpeg's is its version line; the worker's its version banner, which
/// must name the release installed.
#[cfg(not(all(test, not(unix))))]
async fn check_new_binary(
    binary: &std::path::Path,
    version: &ReleaseVersion,
) -> Option<refusal::InstallReason> {
    match version.product() {
        Product::Ffmpeg => {
            super::probe::probe_local_ffmpeg(binary, super::probe::PROBE_COMMAND_TIMEOUT)
                .await
                .refused
                .map(refusal::InstallReason::Ffmpeg)
        }
        Product::Worker => super::probe::probe_worker(
            binary,
            version.as_str(),
            super::probe::PROBE_COMMAND_TIMEOUT,
        )
        .await
        .map(refusal::InstallReason::Worker),
    }
}

/// The synthetic releases tests install are shell scripts, which only a
/// Unix host runs; elsewhere a test's binary passes its check as it is.
#[cfg(all(test, not(unix)))]
async fn check_new_binary(
    _binary: &std::path::Path,
    _version: &ReleaseVersion,
) -> Option<refusal::InstallReason> {
    None
}

/// The refusal for a new binary that did not pass its check.
fn new_binary_check_failed(
    version: &ReleaseVersion,
    kept: Option<ReleaseVersion>,
    reason: refusal::InstallReason,
) -> AppError {
    let label = version.product().label();
    let kept = kept.filter(|kept| kept != version);
    let check = reason.code();
    let mut facts = vec![
        crate::RefusalFact::new(refusal::VERSION_FACT, version.to_string()),
        crate::RefusalFact::new(refusal::CHECK_REASON_FACT, reason.code()),
    ];
    let message = match &kept {
        Some(kept) => {
            facts.push(crate::RefusalFact::new(
                refusal::KEPT_VERSION_FACT,
                kept.to_string(),
            ));
            format!("{label} {version} did not pass its check ({check}); {kept} stays in use")
        }
        None => format!("{label} {version} did not pass its check ({check})"),
    };
    AppError::validation_refused_with_facts(
        version.product().reasons().new_binary_check_failed.code(),
        message,
        facts,
    )
}

/// Whether `name` is a staging file the disk service builds:
/// `.scryer-<nine hex digits>.partial`.
pub(super) fn is_staging_name(name: &str) -> bool {
    name.strip_prefix(".scryer-")
        .and_then(|rest| rest.strip_suffix(".partial"))
        .is_some_and(|digest| {
            digest.len() == 9
                && digest
                    .bytes()
                    .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        })
}

/// Whether the file `name` at the top of `product`'s managed folder is
/// Scryer's to remove while `keep` is installed: a staging file, or an
/// ffmpeg binary of another release. A worker release's folder is not a
/// file and is swept on its own.
fn is_leftover(product: Product, name: &str, keep: Option<&ReleaseVersion>) -> bool {
    if is_staging_name(name) {
        return true;
    }
    match product {
        Product::Ffmpeg => {
            binary_version(name).is_some() && keep.map(binary_file_name).as_deref() != Some(name)
        }
        Product::Worker => false,
    }
}
