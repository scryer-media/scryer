// graphql-turbo schema expansion exceeded the default macro recursion depth.
#![recursion_limit = "256"]
// disk-guard: test, example and build-script code may call the filesystem directly.
#![cfg_attr(test, allow(clippy::disallowed_methods))]

// Scryer never uses the system allocator: glibc's does not plateau on a large
// library (§15 of the load-test report: ~3 GB and still climbing after 30
// minutes of idle, against ~503 MB on jemalloc). jemalloc everywhere it
// exists, mimalloc on Windows, which has no jemalloc.
#[cfg(not(target_os = "windows"))]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[cfg(target_os = "windows")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[cfg(all(feature = "jemalloc-prof", not(target_os = "windows")))]
mod jemalloc_prof;

/// Moves jemalloc's decay work onto jemalloc's own threads.
///
/// jemalloc purges a dirty extent ~10 s after its last use, and with no
/// background thread that purge, and the page faults for re-faulting the pages
/// afterwards, land on whichever application thread happens to allocate next.
/// Measured on the 111k-item load-test library (§14b of the load-test report),
/// same image and same live workload, only this option differing: **7,022 →
/// 3,462 minor faults/s, 58.5% → 50.4% CPU, 687 → 532 MB mean RSS**. It costs
/// the process a handful of threads (22 → 25 at startup).
///
/// `background_thread` is a runtime-writable mallctl, so this needs no
/// `MALLOC_CONF`. Linux only: jemalloc builds without background-thread
/// support on macOS, where the write would be refused, so it is not attempted
/// there at all. jemalloc is still the allocator on macOS; it just purges
/// inline. A refusal on Linux is ignored rather than logged: at this point in
/// startup the tracing subscriber does not exist yet.
#[cfg(target_os = "linux")]
fn configure_jemalloc() {
    // SAFETY: `background_thread` is a `bool` mallctl. Writing the wrong type
    // to a mallctl is the unsoundness this `unsafe` guards against, and the
    // name and type are both from jemalloc's documented option list.
    let _ = unsafe { tikv_jemalloc_ctl::raw::write::<bool>(b"background_thread\0", true) };
}

#[cfg(all(test, target_os = "linux"))]
mod jemalloc_configuration_tests {
    /// The call must be harmless and must stay harmless when the process has
    /// already enabled background threads.
    #[test]
    fn enabling_background_threads_is_idempotent_and_never_panics() {
        super::configure_jemalloc();
        super::configure_jemalloc();
    }
}

mod application_upgrade_evidence;
mod application_upgrade_helper;
mod arr_compat;
mod backup_routes;
mod base_path;
/// The exit status this binary uses to ask `scryer-tray` to relaunch the
/// replaced application bundle. Both binaries compile this file so they cannot
/// drift apart.
mod bundle_relaunch;
#[cfg(any(debug_assertions, test, feature = "e2e-harness"))]
mod dev_api_keys;
mod device_session;
mod diagnostics_routes;
mod environment_file;
mod fd_limit;
mod http_error;
mod http_metrics;
mod indexer_search_routes;
mod init;
mod initial_auth;
mod list_account_origin;
mod local_network;
mod log_buffer;
mod log_delivery;
mod mcp;
mod metadata_gateway_url;
mod metrics_setup;
mod middleware;
mod nab_api;
mod oauth_routes;
mod oidc_routes;
mod optical_key_file_routes;
mod optical_preview_routes;
mod rate_limit;
mod runtime_health;
mod settings_bootstrap;
mod splash;
mod startup_auth;
mod startup_migrations;
mod transcode_comparison_routes;
mod transcode_link_opening;
mod transcode_link_routes;
mod transcode_pairing_routes;
mod tray_commands;
/// The messages the desktop wrapper and the server it started exchange. Both
/// binaries compile this file so they cannot drift apart.
mod tray_control;
/// The window class and messages `scryer-tray.exe` listens on. Both binaries
/// compile this file so they cannot drift apart.
#[cfg(windows)]
#[path = "tray_ipc.rs"]
mod tray_ipc;
mod ui_assets;
mod weaver_link_routes;
#[cfg(any(windows, test))]
mod windows_installer_recovery;
#[cfg(windows)]
mod windows_startup;

use std::ffi::OsString;
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use axum::Router;
use axum::extract::{Path as AxumPath, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use scryer_application::disk::{Disk, IfPresent, Open, Parents, reason};
use scryer_application::{
    AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY, AppUseCase, ArchiveExtractorPluginProvider,
    AutoBackupRunOutcome, DownloadClientCategorySnapshotStore, DownloadClientPluginProvider,
    DownloadQueuePollerOptions, FacetRegistry, IndexerArtifactResolver, IndexerPluginProvider,
    IndexerProviderRegistry, JobTriggerSource, MovieFacetHandler, NotificationPluginProvider,
    PLUGIN_HTTP_CA_BUNDLE_PEM_KEY, PluginHttpTrustConfigRuntime, PluginInstallationRepository,
    SETTINGS_SCOPE_SYSTEM, SeriesFacetHandler, SubtitlePluginProvider, SystemInfoProvider,
    TitleImageKind, TitleImageRepository,
    overlays::{AppPosterOverlayServices, PosterOverlayImageRead, start_poster_overlay_worker},
    start_background_acquisition_poller, start_background_auto_backup_scheduler,
    start_background_custom_job_scheduler, start_background_download_delete_poller,
    start_background_library_refresh_loop, start_background_manual_import_poller,
    start_background_media_server_playback_reconciliation_loop, start_background_subtitle_poller,
    start_background_title_hydration_loop, start_background_title_image_loop,
    start_download_queue_poller_with_options, start_navigation_badge_facts_refresh,
    start_notification_dispatcher, start_storage_capacity_sampler,
    tracked_downloads::{
        BridgedClientTypesHandle, TrackedDownloadHandle, TrackedDownloadSnapshotIngestHandle,
    },
};
use scryer_infrastructure_acquisition::{
    downloads::{
        clients::{
            BuiltinDownloadClientConnectionTester, PrioritizedDownloadClientRouter,
            start_weaver_bridge_supervisor,
        },
        staged_nzb_store::FileSystemStagedNzbStore,
    },
    indexers::{
        caps::DirectNabCapsSnapshotRefresher, error_store::QueuedIndexerErrorRecorder,
        providers::prowlarr::NativeProwlarrIndexerProvider,
        search_client::MultiIndexerSearchClient,
    },
};
use scryer_infrastructure_configuration::settings::settings_store::SettingsStore;
use scryer_infrastructure_crypto::EncryptionKey;
use scryer_infrastructure_datastore::MigrationMode;
use scryer_infrastructure_datastore::migrations::MigrationProgress;
use scryer_infrastructure_library::media::{
    images::{ImageProxyAnswer, ImageProxyBlob, ImageProxyRuntime},
    libraries::{renamer::FileSystemLibraryRenamer, scanner::FileSystemLibraryScanner},
    overlays::{EpisodeMasterEngine, OverlayEngine, PosterOverlayStore},
};
use scryer_infrastructure_metadata::metadata::gateway::client::{
    MetadataGatewayClient, SmgEnrollmentConfig,
};
use scryer_infrastructure_runtime::{
    DatastoreAssembly, DatastoreConfig, DatastoreCustomizationStore, DatastoreEngine,
    resolve_datastore_config_from_env, restore_backup_bundle_to_datastore_path, validate_datastore,
};
use scryer_infrastructure_workflow::workflow::file_importer::FsFileImporter;
use scryer_interface::context::{
    AuthRuntimeStateHandle, AuthRuntimeStateSnapshot, RestoreContext, RestoreDatastoreConfig,
    RestoreDatastoreEngine, RestoreDatastoreHandle, RestoreMigrationMode, RestoreRestartHandle,
    RestoreSqliteDatastoreRequest,
};
use scryer_interface::{
    LogBuffer, build_schema_with_log_buffer_and_restore_and_application_upgrade,
};
use scryer_logging::{JsonContextFormatter, LocalTimer, LogContextLayer, enable_context_spans};
use scryer_media_auth::passkey::WebauthnBuilder;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tower_http::compression::CompressionLayer;
use url::Url;

use backup_routes::{
    BackupRouteState, download_backup_handler, finalize_pending_restore_if_present,
};
use base_path::BasePath;
use indexer_search_routes::download_indexer_search_artifacts_handler;
use metadata_gateway_url::MetadataGatewayUrl;
use middleware::{
    AuthState, AuthlessAccessAllowlist, AuthlessAccessGuardState, AuthlessAccessPolicy,
    AuthlessWebClientProofRouteState, AuthlessWebClientProofState, CorsConfig,
    UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV, WebSocketOriginPolicy,
    authless_web_client_proof_handler, cors_handler, emby_avatar_handler,
    enforce_authless_access_guard, graphql_handler, graphql_ws_handler, health_handler,
    rate_limit_http_api,
};
use oauth_routes::{OAuthRouteState, oauth_router};
use oidc_routes::{OidcRouteState, oidc_router};
use rate_limit::ScryerRateLimiter;
use settings_bootstrap::{
    MOVIES_PATH_KEY, SERIES_PATH_KEY, extract_pending_migration_ids,
    load_or_create_plex_client_identifier,
    migrate_legacy_download_client_default_category_settings,
    migrate_legacy_download_client_routing_settings, normalize_media_path_setting,
    normalize_quality_profile_settings, parse_migration_mode, seed_service_setting_definitions,
    seed_service_settings_from_environment,
};
use splash::{BootstrapStatus, SplashState, build_splash_router};
use startup_auth::ensure_admin_password_configured;
use ui_assets::{UiAssetMode, ui_asset_mode, ui_fallback};

include!(concat!(env!("OUT_DIR"), "/smg_build_assets.rs"));

const VERSION: &str = env!("CARGO_PKG_VERSION");
const RECOVERY_ADMIN_PASSWORD_ENV: &str = "SCRYER_RECOVERY_ADMIN_PASSWORD";
const DEVELOPMENT_MODE_ENV: &str = "SCRYER_DEVELOPMENT_MODE";
const ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV: &str = "SCRYER_ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS";
const LOG_FILE_ENV: &str = "SCRYER_LOG_FILE";
const LOG_FORMAT_ENV: &str = "SCRYER_LOG_FORMAT";

fn compiled_binary_lane() -> scryer_runtime_info::BinaryLane {
    scryer_runtime_info::BinaryLane::parse(env!("SCRYER_COMPILED_BUILD_LANE"))
        .expect("SCRYER_COMPILED_BUILD_LANE must be emitted by build.rs")
}

fn spawn_plugin_catalog_refresh_task(app_use_case: AppUseCase) {
    let restore = app_use_case.restore_coordinator().clone();
    restore.spawn_worker(async move {
        if let Err(error) = app_use_case.refresh_plugin_catalog_internal().await {
            tracing::warn!(error = %error, "failed to refresh plugin catalog in background");
            return;
        }
        if let Err(error) = app_use_case
            .migrate_nzbgeek_builtin_to_official_internal()
            .await
        {
            tracing::warn!(error = %error, "failed to migrate nzbgeek builtin plugin");
        }
    });
}

fn spawn_sigstore_trust_root_prime_task(app_use_case: AppUseCase) {
    let restore = app_use_case.restore_coordinator().clone();
    let shutdown = restore.shutdown_workers.clone();
    restore.spawn_worker(async move {
        loop {
            if shutdown.is_cancelled() {
                break;
            }
            let delay = match app_use_case.prime_plugin_trust_roots_internal().await {
                Ok(()) => {
                    tracing::info!("sigstore trust roots refreshed; next refresh in 6 hours");
                    Duration::from_hours(6)
                }
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "failed to prime sigstore trust roots; retrying in 5 minutes"
                    );
                    Duration::from_mins(5)
                }
            };
            tokio::select! {
                _ = shutdown.cancelled() => break,
                _ = tokio::time::sleep(delay) => {},
            }
        }
    });
}

fn restore_datastore_config(config: &DatastoreConfig) -> RestoreDatastoreConfig {
    RestoreDatastoreConfig {
        engine: match config.engine {
            DatastoreEngine::Sqlite => RestoreDatastoreEngine::Sqlite,
            DatastoreEngine::Postgres => RestoreDatastoreEngine::Postgres,
        },
        migration_mode: match config.migration_mode {
            MigrationMode::ValidateOnly => RestoreMigrationMode::ValidateOnly,
            MigrationMode::Apply => RestoreMigrationMode::Apply,
        },
    }
}

fn restore_migration_mode_to_infra(mode: RestoreMigrationMode) -> MigrationMode {
    match mode {
        RestoreMigrationMode::ValidateOnly => MigrationMode::ValidateOnly,
        RestoreMigrationMode::Apply => MigrationMode::Apply,
    }
}

fn restore_datastore_handle() -> RestoreDatastoreHandle {
    RestoreDatastoreHandle::new(|request: RestoreSqliteDatastoreRequest| {
        let RestoreSqliteDatastoreRequest {
            target_db_path,
            migration_mode,
            bundle_path,
            passphrase,
        } = request;
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|error| {
                scryer_application::AppError::Repository(format!(
                    "failed to start restore runtime: {error}"
                ))
            })?;

        let work = restore_backup_bundle_to_datastore_path(
            &target_db_path,
            restore_migration_mode_to_infra(migration_mode),
            &bundle_path,
            passphrase.as_deref(),
        );
        match scryer_application::current_restore_deadline() {
            Some(deadline) => runtime.block_on(deadline.scope(work)),
            None => runtime.block_on(work),
        }
    })
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct AuthModeConfig {
    env_override_form_login_enabled: Option<bool>,
    env_override_description: Option<String>,
    used_legacy_dev_auto_login: bool,
    recovery_admin_password_set: bool,
    allow_unauthenticated_public_access: bool,
}

impl AuthModeConfig {
    fn env_override_active(&self) -> bool {
        self.env_override_form_login_enabled.is_some()
    }

    fn effective_form_login_enabled(&self, saved_form_login_enabled: bool) -> bool {
        self.env_override_form_login_enabled
            .unwrap_or(saved_form_login_enabled)
    }

    fn effective_skip_login_for_local_ips(&self, saved_skip_login_for_local_ips: bool) -> bool {
        saved_skip_login_for_local_ips && !self.recovery_active()
    }

    fn recovery_active(&self) -> bool {
        self.recovery_admin_password_set
    }

    /// The mode of a server an app runs on a phone or TV. Every app on such
    /// a device can reach the loopback address, so only the app's own screen
    /// is let in without a credential: sign-in is required of everyone else,
    /// whatever was saved or set.
    fn for_device_session(mut self) -> Self {
        if !self.recovery_active() {
            self.env_override_form_login_enabled = Some(true);
            self.env_override_description = Some(format!("{}=set", device_session::ENVIRONMENT));
        }
        self.used_legacy_dev_auto_login = false;
        self.allow_unauthenticated_public_access = false;
        self
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RestartSpec {
    executable: PathBuf,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    current_dir: PathBuf,
}

fn restart_spec_from_parts(
    executable: PathBuf,
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    current_dir: PathBuf,
) -> RestartSpec {
    RestartSpec {
        executable,
        args,
        env,
        current_dir,
    }
}

fn current_restart_spec() -> io::Result<RestartSpec> {
    let executable = std::env::current_exe()?;
    let args = std::env::args_os().skip(1).collect::<Vec<_>>();
    let env = std::env::vars_os().collect::<Vec<_>>();
    let current_dir = std::env::current_dir().or_else(|_| {
        executable.parent().map(PathBuf::from).ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "failed to determine current directory for restart",
            )
        })
    })?;
    Ok(restart_spec_from_parts(executable, args, env, current_dir))
}

/// The status a server run by an app exits with to be started again.
#[cfg(unix)]
const APP_OWNED_RESTART_STATUS: i32 = 75;

#[cfg(unix)]
fn restart_current_process(spec: &RestartSpec) -> io::Result<()> {
    use std::os::unix::process::CommandExt;

    // An app that runs this server gave it a device-session secret, which is
    // gone from the environment by now: a copy of this process started from
    // here would have none. The app starts the next one, with a new secret.
    if middleware::device_session_installed() {
        std::process::exit(APP_OWNED_RESTART_STATUS);
    }

    let mut command = Command::new(&spec.executable);
    command.current_dir(&spec.current_dir);
    command.args(&spec.args);
    command.env_clear();
    for (key, value) in &spec.env {
        command.env(key, value);
    }
    Err(command.exec())
}

#[cfg(windows)]
fn application_upgrade_boot_time() -> Option<std::time::SystemTime> {
    use windows_sys::Win32::System::SystemInformation::GetTickCount64;

    // SAFETY: GetTickCount64 has no arguments and is safe to call for the current host.
    let uptime_millis = unsafe { GetTickCount64() };
    std::time::SystemTime::now().checked_sub(std::time::Duration::from_millis(uptime_millis))
}

#[cfg(not(windows))]
fn application_upgrade_boot_time() -> Option<std::time::SystemTime> {
    None
}

/// Windows has no `exec`. Either the desktop tray supervises this process and
/// owns the relaunch, or nothing does and the process starts its own
/// replacement.
///
/// Handing the relaunch to the tray matters for more than tidiness: a
/// replacement this process spawned would be a grandchild of the tray, so the
/// tray would go on supervising a process that had already exited — its Stop,
/// Restart and quit-time teardown would all miss the server the user can see.
#[cfg(not(unix))]
fn restart_current_process(spec: &RestartSpec) -> io::Result<()> {
    #[cfg(windows)]
    if post_tray_restart() {
        tracing::info!("handed the restart to the Scryer tray");
        std::process::exit(0);
    }

    let mut command = Command::new(&spec.executable);
    command.current_dir(&spec.current_dir);
    command.args(&spec.args);
    command.env_clear();
    for (key, value) in &spec.env {
        command.env(key, value);
    }
    let _child = command.spawn()?;
    std::process::exit(0);
}

/// Ask the tray to restart the server it owns. False when no tray is running
/// in this session, or when the message could not be delivered — either way
/// the caller falls back to starting the replacement itself.
///
/// Both halves are required. `SCRYER_TRAY_SUPERVISED` says the tray started
/// this process; the window says the tray is still there to act. A portable
/// server the user runs beside the desktop tray has the window in its session
/// but not the variable, and must not hand its restart to a tray that would
/// relaunch its own server instead.
#[cfg(windows)]
fn post_tray_restart() -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::UI::WindowsAndMessaging::{FindWindowW, PostMessageW};

    let tray_supervised = std::env::var("SCRYER_TRAY_SUPERVISED")
        .is_ok_and(|value| value == "1" || value.eq_ignore_ascii_case("true"));
    if !tray_supervised {
        return false;
    }

    let class_name: Vec<u16> = std::ffi::OsStr::new(tray_ipc::CLASS_NAME)
        .encode_wide()
        .chain(Some(0))
        .collect();
    // SAFETY: The class name is a valid nul-terminated UTF-16 string.
    let window = unsafe { FindWindowW(class_name.as_ptr(), std::ptr::null()) };
    if window.is_null() {
        return false;
    }
    // SAFETY: The target is a same-session Scryer tray window identified by its private class.
    if unsafe { PostMessageW(window, tray_ipc::RESTART_MESSAGE, 0, 0) } == 0 {
        tracing::error!(
            error = %std::io::Error::last_os_error(),
            "failed to ask the Scryer tray to restart the server"
        );
        return false;
    }
    true
}

#[derive(Clone)]
struct SelfRestartController {
    inner: Arc<SelfRestartControllerInner>,
}

struct SelfRestartControllerInner {
    delay: Duration,
    scheduled: AtomicBool,
    launcher: Arc<dyn Fn() -> io::Result<()> + Send + Sync>,
}

impl SelfRestartController {
    fn new(delay: Duration) -> io::Result<Self> {
        let spec = Arc::new(current_restart_spec()?);
        Ok(Self::with_launcher(
            delay,
            Arc::new(move || restart_current_process(&spec)),
        ))
    }

    fn with_launcher(
        delay: Duration,
        launcher: Arc<dyn Fn() -> io::Result<()> + Send + Sync>,
    ) -> Self {
        Self {
            inner: Arc::new(SelfRestartControllerInner {
                delay,
                scheduled: AtomicBool::new(false),
                launcher,
            }),
        }
    }

    fn handle(&self, restore: Arc<scryer_application::RestoreCoordinator>) -> RestoreRestartHandle {
        let controller = self.clone();
        RestoreRestartHandle::new(move || {
            let restore = restore.clone();
            controller.schedule_restart_with_failure(move || {
                if let Some(status) = restore.snapshot().filter(|status| {
                    status.phase == scryer_application::RestoreJobPhase::Restarting
                }) && let Err(error) = restore.transition(
                    &status.id,
                    scryer_application::RestoreJobPhase::Failed,
                    Some(scryer_application::restore_refusal::RestoreRefusal::RestartFailed.into()),
                ) {
                    tracing::error!(%error, "could not persist failed restore restart");
                }
            });
        })
    }

    fn application_upgrade_handle(
        &self,
    ) -> scryer_application::application_upgrade::ApplicationUpgradeRestartHandle {
        let restart_controller = self.clone();
        let exit_controller = self.clone();
        let relaunch_controller = self.clone();
        scryer_application::application_upgrade::ApplicationUpgradeRestartHandle::new_with_exit(
            move || restart_controller.schedule_restart(),
            move || exit_controller.schedule_exit_only(),
        )
        .with_bundle_relaunch(move || {
            relaunch_controller
                .schedule_exit_with_code(crate::bundle_relaunch::BUNDLE_RELAUNCH_EXIT_CODE);
        })
    }

    fn schedule_restart(&self) {
        self.schedule_restart_with_failure(|| {});
    }

    fn schedule_restart_with_failure(&self, on_failure: impl FnOnce() + Send + 'static) {
        if self.inner.scheduled.swap(true, Ordering::SeqCst) {
            tracing::info!("restore restart already scheduled");
            return;
        }

        let inner = self.inner.clone();
        std::thread::spawn(move || {
            std::thread::sleep(inner.delay);
            if let Err(error) = (inner.launcher)() {
                tracing::error!(error = %error, "failed to restart after restore");
                inner.scheduled.store(false, Ordering::SeqCst);
                on_failure();
            }
        });
    }

    fn schedule_exit_only(&self) {
        self.schedule_exit_with_code(0);
    }

    /// Exit with a specific status after the usual delay.
    ///
    /// The delay is what lets the in-flight GraphQL response reach the client
    /// before the process goes away; the code is what the supervising wrapper
    /// reads, so it must survive that path unchanged.
    fn schedule_exit_with_code(&self, code: i32) {
        if self.inner.scheduled.swap(true, Ordering::SeqCst) {
            tracing::info!("restart or exit already scheduled");
            return;
        }
        let delay = self.inner.delay;
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            std::process::exit(code);
        });
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
enum VersionLifecycle {
    FirstRun,
    Unchanged,
    Upgraded { previous: String },
}

fn log_smg_version_incompatibility(
    incompat: &scryer_infrastructure_metadata::metadata::enrollment::VersionIncompatible,
) {
    let env = if Disk::process()
        .follow_blocking(Path::new("/.dockerenv"))
        .exists()
        == Some(true)
    {
        "docker"
    } else {
        "binary"
    };
    use scryer_infrastructure_metadata::metadata::enrollment::VersionCompatibilityStatus as Status;
    let blocked = match incompat.status {
        Status::Blocked => true,
        Status::Supported | Status::Deprecated | Status::Unknown | Status::Unrecognized(_) => false,
    };
    let level_message = if blocked {
        "SMG upgrade required"
    } else {
        "SMG upgrade recommended"
    };

    if blocked {
        tracing::error!(
            status = incompat.status.as_wire(),
            minimum_version = %incompat.minimum_version,
            your_version = %incompat.your_version,
            upgrade_deadline = ?incompat.upgrade_deadline,
            "{level_message}: {}",
            incompat.message
        );
    } else {
        tracing::warn!(
            status = incompat.status.as_wire(),
            minimum_version = %incompat.minimum_version,
            your_version = %incompat.your_version,
            upgrade_deadline = ?incompat.upgrade_deadline,
            "{level_message}: {}",
            incompat.message
        );
    }

    if env == "docker" {
        if blocked {
            tracing::error!(
                "To upgrade, pull the latest image and restart:\n  docker pull ghcr.io/scryer-media/scryer:latest\n  docker compose up -d"
            );
        } else {
            tracing::warn!(
                "To upgrade, pull the latest image and restart:\n  docker pull ghcr.io/scryer-media/scryer:latest\n  docker compose up -d"
            );
        }
    } else if blocked {
        tracing::error!(
            "Download the latest release from:\n  https://github.com/scryer-media/scryer/releases/latest"
        );
    } else {
        tracing::warn!(
            "Download the latest release from:\n  https://github.com/scryer-media/scryer/releases/latest"
        );
    }
}

fn install_panic_logging_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        let payload = panic_info
            .payload_as_str()
            .unwrap_or("<non-string panic payload>");
        let location = panic_info
            .location()
            .map(|location| {
                format!(
                    "{}:{}:{}",
                    location.file(),
                    location.line(),
                    location.column()
                )
            })
            .unwrap_or_else(|| "<unknown location>".to_string());

        tracing::error!(
            panic_payload = %payload,
            panic_location = %location,
            "scryer process panicked"
        );
        default_hook(panic_info);
    }));
}

/// Takes the device-session secret out of the environment, so nothing this
/// process starts later inherits it and no dump of the environment shows it.
fn take_device_session_secret() -> Option<std::ffi::OsString> {
    let value = std::env::var_os(device_session::ENVIRONMENT)?;
    #[cfg(unix)]
    scrub_environment_value(device_session::ENVIRONMENT);
    // SAFETY: called as the first statement of `main`, before this process
    // has started a thread or a runtime, so nothing else reads or writes the
    // environment at the same time.
    unsafe { std::env::remove_var(device_session::ENVIRONMENT) };
    Some(value)
}

/// Overwrites a variable's value where the process was given it. Removing a
/// variable only drops the pointer to it: the bytes stay in the block the
/// kernel shows as this process's starting environment.
#[cfg(unix)]
fn scrub_environment_value(name: &str) {
    let Ok(name) = std::ffi::CString::new(name) else {
        return;
    };
    // SAFETY: called from the first statement of `main`, before any thread
    // exists, so nothing else reads or changes the environment. `getenv`
    // returns null or a pointer to the NUL-terminated value inside the
    // process's own writable environment block; exactly the value's bytes,
    // up to and not including its terminator, are overwritten.
    unsafe {
        let value = libc::getenv(name.as_ptr());
        if value.is_null() {
            return;
        }
        let length = libc::strlen(value);
        for offset in 0..length {
            std::ptr::write_volatile(value.add(offset).cast::<u8>(), b'x');
        }
    }
}

fn main() -> std::process::ExitCode {
    let device_session = match device_session::from_environment_value(take_device_session_secret())
    {
        Ok(session) => session,
        Err(refusal) => {
            eprintln!(
                "{} cannot be used: it is {refusal}",
                device_session::ENVIRONMENT
            );
            return std::process::ExitCode::FAILURE;
        }
    };
    if let Some(session) = device_session {
        middleware::install_device_session(session);
    }
    #[cfg(target_os = "linux")]
    configure_jemalloc();
    // Read as OS strings: a data path that is not UTF-8 must not panic here.
    let mode = std::env::args_os().nth(1);
    if mode.as_deref() == Some(std::ffi::OsStr::new("__import-file-worker")) {
        std::process::exit(
            scryer_infrastructure_workflow::workflow::file_importer::run_import_file_worker(),
        );
    }
    match application_upgrade_helper::maybe_run_upgrade_helper() {
        Ok(true) => return std::process::ExitCode::SUCCESS,
        Ok(false) => {}
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    }
    // A server started by a process that interrupted another console server
    // inherits the ignore-Ctrl+C flag, and must clear it to stay stoppable.
    #[cfg(windows)]
    // SAFETY: A null handler with FALSE only clears this process's flag.
    unsafe {
        windows_sys::Win32::System::Console::SetConsoleCtrlHandler(None, 0)
    };
    // Before any other thread runs, and before the environment is read for a
    // later restart.
    let tray = tray_commands::TrayChannel::inherited();
    if let Err(error) = load_startup_environment() {
        eprintln!("{error}");
        std::process::exit(1);
    }
    // Before the runtime starts, so its threads and every child inherit it.
    fd_limit::raise_at_startup();
    #[cfg(all(feature = "jemalloc-prof", not(target_os = "windows")))]
    jemalloc_prof::spawn_dump_thread();
    run_application(tray);
    std::process::ExitCode::SUCCESS
}

#[tokio::main]
async fn run_application(tray: tray_commands::TrayChannel) {
    // Phase 1: Extract startup path flags before subcommand dispatch.
    let mut args: Vec<String> = std::env::args().collect();
    let data_dir_override = match extract_data_dir(&mut args) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    let log_file_override = match extract_log_file(&mut args) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };
    let port_override = match extract_port(&mut args) {
        Ok(port) => port,
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(1);
        }
    };

    // Phase 2: Handle CLI subcommands before any startup work.
    // args[0] is the binary name; subcommand (if any) is args[1].
    if let Some(arg) = args.get(1) {
        match arg.as_str() {
            #[cfg(windows)]
            "--repair-windows-installer" => {
                if args.len() != 2 {
                    eprintln!("usage: scryer --repair-windows-installer");
                    std::process::exit(1);
                }
                if let Err(error) = windows_installer_recovery::repair().await {
                    eprintln!("Installer recovery failed: {error}");
                    std::process::exit(1);
                }
                return;
            }
            "init" => {
                init::run_init(args);
                return;
            }
            "--generate-key" => {
                let key = EncryptionKey::generate();
                println!("{}", key.to_base64());
                return;
            }
            "--version" | "-V" => {
                println!("scryer {VERSION}");
                return;
            }
            other => {
                eprintln!("unknown argument: {other}");
                eprintln!(
                    "usage: scryer [--data-dir <path>] [--log-file <path>] [--port <number>] [init | --generate-key | --version]"
                );
                std::process::exit(1);
            }
        }
    }

    let data_dir = resolve_data_dir(data_dir_override.as_deref());
    let wasmtime_cache_dir = resolve_wasmtime_cache_dir(data_dir_override.as_deref(), &data_dir);

    if let Err(error) = scryer_plugins::initialize_wasm_runtime_at(&wasmtime_cache_dir) {
        eprintln!("failed to initialize required WASM plugin cache: {error}");
        std::process::exit(1);
    }

    let configured_log_format = normalize_env_option(LOG_FORMAT_ENV);
    let invalid_log_format = invalid_log_format(configured_log_format.as_deref());
    let log_format = resolve_log_format(configured_log_format.as_deref());

    scryer_outbound_http::install_default_rustls_provider();

    let log_ring_buffer = log_buffer::LogRingBuffer::with_default_capacity();
    let log_file_config = resolve_log_file_config(
        log_file_override.as_deref(),
        normalize_env_option(LOG_FILE_ENV).as_deref(),
        &data_dir,
        default_windows_log_file_path(),
    );
    let log_file_policy = log_file_config.as_ref().map(|_| {
        log_buffer::LogFilePolicy::from_env().unwrap_or_else(|error| {
            eprintln!("invalid file logging configuration: {error}");
            std::process::exit(1);
        })
    });
    let mut _log_file_guard = None;
    let log_file_writer = match log_file_config.as_ref() {
        Some(config) => match log_buffer::open_log_file(&config.path, log_file_policy.unwrap()) {
            Ok((writer, guard)) => {
                let (writer, delivery_guard) =
                    log_delivery::LogDelivery::new("file", move |bytes| {
                        use std::io::Write;
                        use tracing_subscriber::fmt::MakeWriter;
                        let _keep_alive = &guard;
                        writer.make_writer().write_all(bytes)
                    })
                    .unwrap_or_else(|error| {
                        eprintln!("failed to start file log delivery: {error}");
                        std::process::exit(1);
                    });
                _log_file_guard = Some(delivery_guard);
                Some(writer)
            }
            Err(error) if config.explicit => {
                eprintln!(
                    "failed to open Scryer log file at {}: {error}",
                    config.path.display()
                );
                std::process::exit(1);
            }
            Err(error) => {
                eprintln!(
                    "warning: failed to open default Scryer log file at {}: {error}; continuing with console and in-app logs",
                    config.path.display()
                );
                None
            }
        },
        None => None,
    };
    let file_logging_path = log_file_writer
        .as_ref()
        .and_then(|_| log_file_config.as_ref().map(|config| config.path.clone()));
    let diagnostics_process = diagnostics_routes::DiagnosticsProcessFacts {
        started_at: chrono::Utc::now(),
        log_file: file_logging_path.clone(),
    };

    let (stdout_writer, _stdout_guard) = log_delivery::LogDelivery::new("stdout", |bytes| {
        use std::io::Write;
        std::io::stdout().lock().write_all(bytes)
    })
    .unwrap_or_else(|error| {
        eprintln!("failed to start console log delivery: {error}");
        std::process::exit(1);
    });

    {
        use tracing_subscriber::layer::SubscriberExt;
        use tracing_subscriber::util::SubscriberInitExt;

        let env_filter = enable_context_spans(
            tracing_subscriber::EnvFilter::try_from_default_env()
                // rmcp logs every request at info; an operator's own filter
                // still decides when one is set.
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,rmcp=warn")),
        );

        match log_format {
            LogFormat::Json => {
                let stdout_layer = tracing_subscriber::fmt::layer()
                    .event_format(JsonContextFormatter)
                    .with_writer(stdout_writer)
                    .with_ansi(false);
                let buffer_layer = tracing_subscriber::fmt::layer()
                    .event_format(JsonContextFormatter)
                    .with_writer(log_buffer::LogBufferWriter::new(log_ring_buffer.clone()))
                    .with_ansi(false);
                let file_layer = log_file_writer.map(|writer| {
                    tracing_subscriber::fmt::layer()
                        .event_format(JsonContextFormatter)
                        .with_writer(writer)
                        .with_ansi(false)
                });

                tracing_subscriber::registry()
                    .with(env_filter)
                    .with(LogContextLayer)
                    .with(stdout_layer)
                    .with(buffer_layer)
                    .with(file_layer)
                    .init();
            }
            LogFormat::Text => {
                let stdout_layer = tracing_subscriber::fmt::layer()
                    .with_timer(LocalTimer)
                    .with_writer(stdout_writer);
                let buffer_layer = tracing_subscriber::fmt::layer()
                    .with_timer(LocalTimer)
                    .with_writer(log_buffer::LogBufferWriter::new(log_ring_buffer.clone()))
                    .with_ansi(false);
                let file_layer = log_file_writer.map(|writer| {
                    tracing_subscriber::fmt::layer()
                        .with_timer(LocalTimer)
                        .with_writer(writer)
                        .with_ansi(false)
                });

                tracing_subscriber::registry()
                    .with(env_filter)
                    .with(stdout_layer)
                    .with(buffer_layer)
                    .with(file_layer)
                    .init();
            }
        }
    }
    install_panic_logging_hook();
    if let Some(outcome) = fd_limit::startup_outcome() {
        outcome.log();
    }
    if let Some(value) = invalid_log_format {
        tracing::warn!(
            value,
            default = "json",
            "unrecognized SCRYER_LOG_FORMAT; falling back to the default log format"
        );
    }
    if let Some(path) = file_logging_path.as_ref() {
        let policy = log_file_policy.unwrap();
        tracing::info!(path = %path.display(), max_bytes = policy.max_bytes,
            max_archives = policy.max_files, rotation = "UTC daily or size", compression = "gzip",
            "file logging enabled");
    }

    let migration_mode = parse_migration_mode(std::env::var("SCRYER_DB_MIGRATION_MODE").ok());
    // One handle for the whole process: the upgrade screen reads it, and every
    // datastore resolved below reports into it.
    let migration_progress = MigrationProgress::default();
    let pre_restore_datastore_config = match resolve_datastore_config_from_env(
        data_dir.clone(),
        migration_mode,
        migration_progress.clone(),
    ) {
        Ok(config) => config,
        Err(error) => {
            tracing::error!("{error}");
            std::process::exit(1);
        }
    };

    let restore_coordinator = Arc::new(
        scryer_application::RestoreCoordinator::recover(&data_dir).unwrap_or_else(|error| {
            tracing::error!(%error, "failed to recover restore ownership");
            std::process::exit(1);
        }),
    );

    let secrets_path = data_dir.join("instance-secrets.env");
    if Disk::process().follow(&secrets_path).await.exists() == Some(true)
        && dotenvy::from_path_override(&secrets_path).is_err()
    {
        tracing::error!("cannot load managed instance secrets");
        std::process::exit(1);
    }

    let datastore_config = match resolve_datastore_config_from_env(
        data_dir.clone(),
        migration_mode,
        migration_progress.clone(),
    ) {
        Ok(config) => config,
        Err(error) => {
            tracing::error!(error = %error, "failed to resolve datastore configuration");
            std::process::exit(1);
        }
    };
    tracing::info!(
        engine = datastore_config.engine.as_str(),
        config_source = datastore_config.source.as_str(),
        database_url = datastore_config.safe_database_url(),
        "datastore configuration resolved"
    );

    // Ensure the database directory exists for SQLite file URLs.
    if matches!(datastore_config.engine, DatastoreEngine::Sqlite)
        && let Some(path) = datastore_config.database_url.strip_prefix("sqlite://")
        && let Some(parent) = std::path::Path::new(path).parent()
    {
        let _ = Disk::process().create_dir(parent, Parents::Create).await;
    }
    let jwt_issuer = std::env::var("SCRYER_JWT_ISSUER").unwrap_or_else(|_| "scryer".to_string());
    let development_mode = resolve_development_mode_from_env().unwrap_or_else(|error| {
        eprintln!("invalid {DEVELOPMENT_MODE_ENV}: {error}");
        std::process::exit(1);
    });
    let base_path = BasePath::from_env();
    scryer_infrastructure_library::images::install_base_path(base_path.prefix());

    // Install Prometheus metrics recorder when enabled.
    // The `metrics` crate uses a global facade — once installed, `metrics::counter!()`
    // calls from any crate resolve to this recorder. When not installed, they are no-ops.
    let metrics_handle = metrics_setup::install_prometheus_recorder();

    tracing::info!(version = VERSION, "starting scryer");

    let application_upgrade_assessment =
        application_upgrade_evidence::collect_installation_assessment();
    tracing::info!(
        kind = ?application_upgrade_assessment.kind,
        "application upgrade installation assessment"
    );

    // ValidateOnly mode: check for pending migrations and exit immediately (no server).
    if matches!(migration_mode, MigrationMode::ValidateOnly) {
        run_validate_only(datastore_config).await;
        return;
    }

    let bind_resolution = resolve_startup_bind(&datastore_config, port_override).await;
    let bind_pin = (application_upgrade_assessment.kind
        == scryer_application::application_upgrade::InstallationKind::Docker)
        .then_some(scryer_application::network_bind::BindPin::Container);

    // Read TLS config from env vars (available before DB bootstrap).
    let tls_cert_path = normalize_env_option("SCRYER_TLS_CERT");
    let tls_key_path = normalize_env_option("SCRYER_TLS_KEY");

    // Create the watch channel for bootstrap status communication.
    let (status_tx, status_rx) = watch::channel(BootstrapStatus::Migrating);
    let splash_state = SplashState {
        status_rx,
        migration_progress: migration_progress.clone(),
        restore: restore_coordinator.clone(),
    };
    let cors = CorsConfig::from_env();
    let splash_app = build_splash_router(splash_state, cors.clone(), base_path.clone());

    let cors_allow_all = cors.allow_all || cors.allowed_origins.iter().any(|origin| origin == "*");
    if cors_allow_all {
        tracing::warn!("CORS configured with wildcard origin(s)");
    } else if cors.allowed_origins.is_empty() {
        tracing::info!("CORS configured for same-origin requests only");
    } else {
        tracing::info!(origins = ?cors.allowed_origins, "CORS configured with explicit origin list");
    }

    let (listener, bind_fallback) = match bind_listener(bind_resolution.address).await {
        Ok(bound) => bound,
        Err(error) => {
            tracing::error!(%error, "failed to bind the listening address");
            std::process::exit(1);
        }
    };
    let addr = listener.local_addr().expect("bound addr");
    let bind_state = scryer_application::network_bind::BindState::from_resolution(
        &bind_resolution,
        addr,
        bind_pin,
        bind_fallback,
    );
    let shutdown_token = CancellationToken::new();

    let listener_notice = tray.listener_notice();
    if answers_on_loopback(addr.ip()) {
        // An app or desktop wrapper that started this server opens it on
        // loopback, and trusts that address only once this server says it is
        // its own.
        listener_notice.listening().await;
        if middleware::device_session_installed() {
            let announced = tokio::task::spawn_blocking(|| {
                device_session::announce_bound(&mut std::io::stdout().lock())
            })
            .await
            .map_err(io::Error::other)
            .flatten();
            if let Err(error) = announced {
                tracing::warn!(%error, "could not tell the app that the address is bound");
            }
        }
    }

    // Drain raw histogram samples on a timer; without upkeep an instance with metrics enabled
    // and no scraper accumulates samples without bound. The task exits on the shutdown token.
    if let Some(ref handle) = metrics_handle {
        let _upkeep = metrics_setup::spawn_upkeep(handle.clone(), shutdown_token.clone());
    }

    let indexer_accounting_shutdown = IndexerAccountingShutdown::default();
    let startup_base_path = base_path.clone();
    let bootstrap_base_path = base_path.clone();

    // Spawn the full application bootstrap in the background.
    let bootstrap_shutdown = shutdown_token.clone();
    let bootstrap_indexer_accounting_shutdown = indexer_accounting_shutdown.clone();
    let script_shutdown = ScriptShutdown::default();
    let bootstrap_script_shutdown = script_shutdown.clone();
    let (tray_input, tray_commands) = tray.split();
    let bootstrap_bind = bind_state;
    let bootstrap_development_mode = development_mode;
    let runtime_handle = tokio::runtime::Handle::current();
    let shutdown_restore = restore_coordinator.clone();
    std::thread::Builder::new()
        .name("scryer-bootstrap".to_string())
        .spawn(move || {
            runtime_handle.block_on(async move {
                let startup_restore = restore_coordinator.snapshot();
                // A ready stage left by a failed restart handoff is promoted
                // by this boot, just as a Restarting one is.
                let may_finalize = startup_restore
                    .as_ref()
                    .is_none_or(scryer_application::RestoreJobStatus::awaits_promotion);
                let finalize = async {
                    if may_finalize {
                        finalize_pending_restore_if_present(
                            &data_dir,
                            &pre_restore_datastore_config,
                        )
                        .await
                    } else {
                        Ok(false)
                    }
                };
                // The restore budget covers promotion only. Once promotion
                // commits, the rest of startup runs without it.
                let restart_deadline = startup_restore
                    .as_ref()
                    .filter(|status| status.awaits_promotion())
                    .map(|status| scryer_application::RestoreDeadline::resume(status.expires_at));
                let finalized = if let Some(deadline) = &restart_deadline {
                    restore_coordinator.track_deadline(deadline);
                    deadline.scope(finalize).await
                } else {
                    finalize.await
                };
                let finalized_pending_restore = match finalized {
                    Ok(value) => {
                        // The restored files are committed. A later startup
                        // failure is an ordinary one and must never lock the
                        // instance behind restore recovery.
                        if let Err(error) = restore_coordinator.commit_promoted_restore(value) {
                            tracing::error!(%error, "could not persist committed restore status");
                        }
                        value
                    }
                    Err(error) => {
                        tracing::error!(%error, "restore startup failed");
                        let reason = error
                            .get_ref()
                            .and_then(|source| {
                                source.downcast_ref::<scryer_application::AppError>()
                            })
                            .and_then(scryer_application::reason_codes::CarriedReason::of_validation);
                        if reason.and_then(|reason| {
                            scryer_application::restore_refusal::RestoreRefusal::parse(
                                reason.code(),
                            )
                        }) == Some(
                            scryer_application::restore_refusal::RestoreRefusal::RecoveryRequired,
                        )
                            || startup_restore.is_none()
                        {
                            restore_coordinator.fail_startup();
                            let _ = status_tx.send(BootstrapStatus::Failed(error.to_string()));
                            return;
                        }
                        if let Some(status) = &startup_restore {
                            let _ = restore_coordinator.transition(
                                &status.id,
                                scryer_application::RestoreJobPhase::Failed,
                                Some(reason.unwrap_or(
                                    scryer_application::restore_refusal::RestoreRefusal::Interrupted.into(),
                                )),
                            );
                        }
                        // Rollback finished and the live files are intact, so
                        // the failed attempt releases the application and this
                        // start continues as an ordinary one.
                        false
                    }
                };
                let plugin_recovery_pending = restore_coordinator.plugin_recovery_pending();
                if finalized_pending_restore {
                    let secrets_path = data_dir.join("instance-secrets.env");
                    if dotenvy::from_path_override(&secrets_path).is_err() {
                        restore_coordinator.fail_startup();
                        let _ = status_tx.send(BootstrapStatus::Failed(
                            "Cannot load restored instance secrets".into(),
                        ));
                        return;
                    }
                }
                let datastore_config = match resolve_datastore_config_from_env(
                    data_dir.clone(),
                    migration_mode,
                    migration_progress,
                ) {
                    Ok(config) => config,
                    Err(error) => {
                        restore_coordinator.fail_startup();
                        let _ = status_tx.send(BootstrapStatus::Failed(error.to_string()));
                        return;
                    }
                };
                let bootstrapped = bootstrap_application(
                    datastore_config,
                    migration_mode,
                    plugin_recovery_pending,
                    jwt_issuer,
                    bootstrap_bind,
                    bootstrap_development_mode,
                    cors,
                    bootstrap_shutdown,
                    bootstrap_indexer_accounting_shutdown,
                    bootstrap_script_shutdown,
                    tray_commands,
                    log_ring_buffer,
                    metrics_handle,
                    data_dir,
                    wasmtime_cache_dir,
                    bootstrap_base_path,
                    application_upgrade_assessment,
                    restore_coordinator.clone(),
                    diagnostics_process,
                )
                .await;
                match bootstrapped {
                    Ok(router) => {
                        let _ = status_tx.send(BootstrapStatus::Ready(router));
                    }
                    Err(error) => {
                        // Promotion already committed or never started here,
                        // so this is an ordinary startup failure.
                        tracing::error!(error = %error, "application bootstrap failed");
                        let _ = status_tx.send(BootstrapStatus::Failed(error.to_string()));
                    }
                }
            });
        })
        .expect("failed to spawn bootstrap thread");

    // Start serving immediately — splash handlers delegate to the full app once ready.
    match (tls_cert_path, tls_key_path) {
        (Some(cert_path), Some(key_path)) => {
            let rustls_config =
                axum_server::tls_rustls::RustlsConfig::from_pem_file(&cert_path, &key_path)
                    .await
                    .unwrap_or_else(|error| {
                        panic!(
                            "failed to load TLS certificates (cert={}, key={}): {error}",
                            cert_path, key_path
                        );
                    });
            let handle = axum_server::Handle::new();
            let shutdown_handle = handle.clone();
            let shutdown_token_tls = shutdown_token.clone();
            tokio::spawn(async move {
                shutdown_signal(
                    shutdown_token_tls,
                    shutdown_restore,
                    tray_input,
                    listener_notice,
                )
                .await;
                shutdown_handle.graceful_shutdown(Some(std::time::Duration::from_secs(5)));
            });
            tracing::info!("scryer service listening on {addr} with TLS");
            let url = format!("https://{addr}{}", startup_base_path.ui_root());
            tracing::info!("open the web UI at {url}");
            maybe_open_browser(&url);
            let listener = listener.into_std().unwrap_or_else(|error| {
                tracing::error!(%error, "failed to hand the listener to TLS");
                std::process::exit(1);
            });
            let server =
                axum_server::from_tcp_rustls(listener, rustls_config).unwrap_or_else(|error| {
                    tracing::error!(%error, "failed to start the TLS listener");
                    std::process::exit(1);
                });
            if let Err(error) = server
                .handle(handle)
                .serve(splash_app.into_make_service_with_connect_info::<SocketAddr>())
                .await
            {
                tracing::error!(error = %error, "TLS server failed");
                std::process::exit(1);
            }
        }
        (Some(_), None) | (None, Some(_)) => {
            panic!("both SCRYER_TLS_CERT and SCRYER_TLS_KEY must be set for TLS, or neither");
        }
        (None, None) => {
            tracing::info!("scryer service listening on {addr}");
            let url = format!("http://{addr}{}", startup_base_path.ui_root());
            tracing::info!("open the web UI at {url}");
            maybe_open_browser(&url);
            if let Err(error) = axum::serve(
                listener,
                splash_app.into_make_service_with_connect_info::<SocketAddr>(),
            )
            .with_graceful_shutdown(shutdown_signal(
                shutdown_token.clone(),
                shutdown_restore,
                tray_input,
                listener_notice,
            ))
            .await
            {
                tracing::error!(error = %error, "server failed");
                std::process::exit(1);
            }
        }
    }

    // Close any SSH tunnels a proxy configuration brought up, so their sessions
    // do not outlive the server that needed them.
    scryer_application::tunnel_proxy::stop_all_tunnels();
    // Running scripts were asked to exit when the shutdown token fired; wait
    // for them to end (or be killed) before the runtime is dropped, which
    // would otherwise leave them running unattended.
    if let Some(app) = script_shutdown.get() {
        app.stop_transcoding_for_shutdown().await;
        app.shutdown_scripts().await;
    }
    drain_indexer_accounting_on_shutdown(&indexer_accounting_shutdown).await;
}

/// The bootstrapped application, handed back so shutdown can stop running
/// scripts and wait for them before the runtime goes away.
type ScriptShutdown = Arc<std::sync::OnceLock<AppUseCase>>;

type IndexerAccountingShutdown = Arc<
    std::sync::OnceLock<
        Arc<scryer_infrastructure_acquisition::indexers::stats::InMemoryIndexerStatsTracker>,
    >,
>;

async fn drain_indexer_accounting_on_shutdown(accounting: &IndexerAccountingShutdown) {
    let Some(tracker) = accounting.get() else {
        return;
    };
    // Background jobs may outlive the HTTP server. Close their dispatch gate
    // before flushing so no new indexer request can enqueue a later count.
    tracker.close_dispatch_gate();
    let drain = async {
        tracker.wait_for_admitted_dispatches().await;
        loop {
            match tracker.drain_pending_quota_updates().await {
                Ok(()) => return,
                Err(error) => {
                    tracing::warn!(%error, "retrying final indexer request count flush");
                    tokio::time::sleep(Duration::from_millis(100)).await;
                }
            }
        }
    };
    if tokio::time::timeout(Duration::from_secs(5), drain)
        .await
        .is_err()
    {
        tracing::error!("shutdown ended with unpersisted indexer request counts");
    }
}

async fn run_image_cache_maintenance(
    app: &AppUseCase,
    runtime: Arc<ImageProxyRuntime>,
    shutdown: &CancellationToken,
) {
    let Some(admission) = app.acquire_image_maintenance(shutdown).await else {
        return;
    };
    // Keep admission until blocking I/O settles, even if the supervisor drops
    // the invocation during shutdown.
    if let Err(error) = tokio::spawn(async move {
        let _admission = admission;
        let started = std::time::Instant::now();
        let result = runtime.prune().await;
        tracing::info!(
            elapsed_ms = started.elapsed().as_millis(),
            success = result.is_ok(),
            "image cache maintenance finished"
        );
        if let Err(error) = result {
            tracing::warn!(%error, "image cache maintenance failed");
        }
    })
    .await
    {
        tracing::warn!(%error, "image cache maintenance task failed");
    }
}

/// Runs the full application bootstrap: DB init, migrations, service construction, and router
/// building. Returns the fully-constructed Axum router or an error.
#[expect(clippy::too_many_arguments)]
async fn bootstrap_application(
    datastore_config: DatastoreConfig,
    _migration_mode: MigrationMode,
    plugin_recovery_pending: bool,
    jwt_issuer: String,
    bind: scryer_application::network_bind::BindState,
    development_mode: bool,
    cors: CorsConfig,
    shutdown_token: CancellationToken,
    indexer_accounting_shutdown: IndexerAccountingShutdown,
    script_shutdown: ScriptShutdown,
    tray_commands: tray_commands::TrayCommandRunner,
    log_ring_buffer: log_buffer::LogRingBuffer,
    metrics_handle: Option<metrics_exporter_prometheus::PrometheusHandle>,
    data_dir: PathBuf,
    wasmtime_cache_dir: PathBuf,
    base_path: BasePath,
    application_upgrade_assessment: scryer_application::application_upgrade::InstallationAssessment,
    restore_coordinator: Arc<scryer_application::RestoreCoordinator>,
    diagnostics_process: diagnostics_routes::DiagnosticsProcessFacts,
) -> Result<Router, Box<dyn std::error::Error + Send + Sync>> {
    let bootstrap_start = std::time::Instant::now();
    let diagnostics_sqlite_path = matches!(datastore_config.engine, DatastoreEngine::Sqlite)
        .then(|| datastore_config.database_url.strip_prefix("sqlite://"))
        .flatten()
        .map(|path| PathBuf::from(path.split('?').next().unwrap_or(path)));
    scryer_application::initialize_archive_workspace_ownership(&data_dir)?;

    let t = std::time::Instant::now();
    let backup_datastore_config = datastore_config.clone();
    let migration_progress = datastore_config.migration_progress.clone();
    let datastore = match DatastoreAssembly::connect(datastore_config).await {
        Ok(datastore) => datastore,
        // An unreachable server is the one datastore failure a restart can
        // fix, so exit and let the service manager retry instead of parking
        // on the bootstrap error page.
        Err(error)
            if scryer_infrastructure_datastore::postgres::is_startup_window_exhausted(&error) =>
        {
            tracing::error!(error = %error, "PostgreSQL is unreachable; exiting");
            std::process::exit(1);
        }
        Err(error) => {
            return Err(format!("failed to initialize datastore services: {error}").into());
        }
    };
    let bootstrap_settings_store = datastore.settings_store();
    let bootstrap_quality_profile_store = datastore.quality_profile_store();
    let datastore_info = bootstrap_settings_store
        .datastore_info()
        .await
        .map_err(|e| format!("failed to read datastore info: {e}"))?;
    tracing::info!(
        elapsed_ms = %t.elapsed().as_millis(),
        engine = datastore_info.engine,
        migration_key = ?datastore_info.current_migration_key,
        "database initialized"
    );

    let t = std::time::Instant::now();
    seed_service_setting_definitions(bootstrap_settings_store.clone())
        .await
        .map_err(|e| format!("failed to seed service setting definitions: {e}"))?;
    tracing::info!(elapsed_ms = %t.elapsed().as_millis(), "setting definitions seeded");

    // Bootstrap encryption master key (env > keystore > legacy DB migration > auto-generate).
    let t = std::time::Instant::now();
    let encryption_bootstrap = datastore
        .bootstrap_encryption()
        .await
        .map_err(|e| {
            let credential_context = desktop_credential_namespace(&data_dir).map_or_default(
                |namespace| format!("; Windows Credential Manager namespace: {namespace}"),
            );
            format!(
                "failed to bootstrap datastore encryption for data directory {}{credential_context}: {e}",
                data_dir.display()
            )
        })?;
    if encryption_bootstrap.migrated_indexer_configs > 0 {
        tracing::info!(
            migrated = encryption_bootstrap.migrated_indexer_configs,
            "migrated legacy indexer base/api fields into config_json"
        );
    }
    if encryption_bootstrap.encrypted_release_attempt_source_passwords > 0
        || encryption_bootstrap.encrypted_pending_release_source_passwords > 0
    {
        tracing::info!(
            release_attempts = encryption_bootstrap.encrypted_release_attempt_source_passwords,
            pending_releases = encryption_bootstrap.encrypted_pending_release_source_passwords,
            "encrypted legacy release source passwords"
        );
    }
    tracing::info!(elapsed_ms = %t.elapsed().as_millis(), "encryption bootstrapped");

    // Detect version upgrades by comparing with last-run version stored in DB
    let version_lifecycle = check_version_upgrade(bootstrap_settings_store.clone()).await;
    let customization_store = datastore.customization_store();
    let mut application_migrator = startup_migrations::runner::ApplicationMigrator::load(
        datastore.datastore(),
        bootstrap_settings_store.clone(),
        migration_progress,
    )
    .await
    .map_err(|error| format!("failed to initialize application migrator: {error}"))?;
    application_migrator
        .run_early(
            datastore.indexer_configs(),
            &customization_store,
            &wasmtime_cache_dir,
        )
        .await
        .map_err(|error| format!("required early application migration failed: {error}"))?;
    application_migrator
        .run_proxy_compatibility(datastore.proxy_configs())
        .await?;
    record_post_upgrade_auto_backup_pending_if_needed(
        bootstrap_settings_store.clone(),
        &version_lifecycle,
    )
    .await;

    let t = std::time::Instant::now();
    if let Err(error) =
        seed_service_settings_from_environment(bootstrap_settings_store.clone()).await
    {
        tracing::warn!(
            error = %error,
            "failed to persist optional settings from environment"
        );
    }
    if let Err(error) =
        migrate_legacy_download_client_routing_settings(bootstrap_settings_store.clone()).await
    {
        tracing::warn!(
            error = %error,
            "failed to migrate legacy download client routing settings during bootstrap"
        );
    }

    if let Err(error) =
        migrate_legacy_download_client_default_category_settings(bootstrap_settings_store.clone())
            .await
    {
        tracing::warn!(
            error = %error,
            "failed to migrate legacy download client default category settings during bootstrap"
        );
    }
    tracing::info!(elapsed_ms = %t.elapsed().as_millis(), "environment settings synced");

    let t = std::time::Instant::now();
    if let Err(error) = normalize_media_path_setting(
        bootstrap_settings_store.clone(),
        MOVIES_PATH_KEY.to_string(),
    )
    .await
    {
        tracing::warn!(
            error = %error,
            "failed to normalize media movies.path setting during bootstrap"
        );
    }

    if let Err(error) = normalize_media_path_setting(
        bootstrap_settings_store.clone(),
        SERIES_PATH_KEY.to_string(),
    )
    .await
    {
        tracing::warn!(
            error = %error,
            "failed to normalize media series.path setting during bootstrap"
        );
    }

    // Construct the facet registry early so scope IDs are available for settings bootstrap.
    let mut registry = FacetRegistry::new();
    registry.register(Arc::new(MovieFacetHandler));
    registry.register(Arc::new(SeriesFacetHandler::new(
        scryer_domain::MediaFacet::Series,
    )));
    registry.register(Arc::new(SeriesFacetHandler::new(
        scryer_domain::MediaFacet::Anime,
    )));
    let facet_registry = Arc::new(registry);

    if let Err(error) = normalize_quality_profile_settings(
        bootstrap_settings_store.clone(),
        bootstrap_quality_profile_store.clone(),
        facet_registry
            .facet_ids()
            .into_iter()
            .map(str::to_string)
            .collect(),
    )
    .await
    {
        tracing::warn!(
            error = %error,
            "failed to normalize quality profile settings during bootstrap"
        );
    }
    tracing::info!(elapsed_ms = %t.elapsed().as_millis(), "settings normalized");

    tracing::info!(elapsed_ms = %bootstrap_start.elapsed().as_millis(), "bootstrap complete");

    let indexer_configs = datastore.indexer_configs();
    let download_client_configs = datastore.download_client_configs();
    let subtitle_provider_configs = datastore.subtitle_provider_configs();
    let settings_for_router = datastore.settings();
    let plugin_http_runtime = Arc::new(scryer_plugins::shared_plugin_http_runtime());
    let plugin_http_ca_bundle_pem = match settings_for_router
        .get_setting_json(SETTINGS_SCOPE_SYSTEM, PLUGIN_HTTP_CA_BUNDLE_PEM_KEY, None)
        .await
        .map_err(|error| format!("failed to load plugin HTTP trusted certificates: {error}"))?
    {
        Some(value_json) => match scryer_codec::json::from_str::<String>(&value_json) {
            Ok(value) => value,
            Err(error) => {
                tracing::warn!(
                    key = PLUGIN_HTTP_CA_BUNDLE_PEM_KEY,
                    error = %error,
                    "failed to decode stored plugin HTTP trusted certificate bundle; ignoring"
                );
                String::new()
            }
        },
        None => String::new(),
    };
    plugin_http_runtime
        .set_plugin_http_ca_bundle_pem(plugin_http_ca_bundle_pem)
        .map_err(|error| {
            format!("failed to initialize plugin HTTP trusted certificates: {error}")
        })?;
    let staged_nzb_store = Arc::new(
        FileSystemStagedNzbStore::new_with_startup_purge(datastore.staged_nzb_path(), true)
            .await
            .map_err(|e| format!("failed to initialize staged nzb store: {e}"))?,
    );
    let staged_nzb_pipeline_limit = Arc::new(tokio::sync::Semaphore::new(4));
    bootstrap_plugin_installations(&customization_store, plugin_recovery_pending)
        .await
        .map_err(|e| format!("failed to bootstrap plugin installations: {e}"))?;
    // The providers are assembled with the bundled builtins only. Persisted
    // plugins, saved settings and settings blockers are put into service once,
    // by `load_runtime_plugins_at_boot`, after the startup plugin compatibility
    // pass and before the router is handed over.
    let disabled_builtin_plugins = disabled_builtin_provider_types(&customization_store)
        .await
        .map_err(|e| format!("failed to read disabled builtin plugins: {e}"))?;
    // Built first because every other plugin family's host services take it:
    // the host-owned `ArchiveExtract` service delegates to whatever extractor
    // is installed, so the extractor provider has to exist before the families
    // that borrow it.
    let dynamic_archive_extractor_plugin_provider =
        Arc::new(scryer_plugins::DynamicArchiveExtractorPluginProvider::new(
            scryer_plugins::build_archive_extractor_plugin_provider_from_runtime_plugins(
                &[],
                &disabled_builtin_plugins,
            ),
        ));
    let archive_extractor_plugin_provider: Arc<dyn ArchiveExtractorPluginProvider> =
        dynamic_archive_extractor_plugin_provider.clone();
    // Wired unconditionally; the admin setting (default off) is what decides
    // whether an import ever asks it anything.
    let srrdb_filename_lookup: Arc<dyn scryer_application::SrrdbFilenameLookup> =
        Arc::new(scryer_application::SrrdbHttpFilenameLookup::new(
            url::Url::parse(scryer_application::SRRDB_API_BASE_URL)
                .expect("srrdb API base URL is a constant and must parse"),
        ));
    // Wired unconditionally; the admin setting (default off) is what decides
    // whether an import ever asks it anything.
    let disc_db_lookup: Arc<dyn scryer_application::DiscDbLookup> =
        Arc::new(scryer_application::TheDiscDbHttpLookup::new(
            url::Url::parse(scryer_application::THEDISCDB_BASE_URL)
                .expect("TheDiscDB base URL is a constant and must parse"),
        ));
    let download_client_plugin_provider: Arc<dyn DownloadClientPluginProvider> =
        Arc::new(scryer_plugins::DynamicDownloadClientPluginProvider::new(
            scryer_plugins::build_download_client_plugin_provider_from_runtime_plugins(
                &[],
                &disabled_builtin_plugins,
            )
            .with_archive_extractor_provider(dynamic_archive_extractor_plugin_provider.clone()),
        ));
    let download_client_category_snapshot_store = DownloadClientCategorySnapshotStore::default();
    let indexer_stats = datastore.indexer_stats_tracker();
    let _ = indexer_accounting_shutdown.set(indexer_stats.clone());
    // Seed the API hit counters from the persisted rows before any indexer
    // traffic starts. Without this the dashboard restarts at zero every time
    // the process does, while the indexer's own counter keeps climbing.
    indexer_stats.hydrate().await;
    if shutdown_token.is_cancelled() {
        indexer_stats.close_dispatch_gate();
        return Err("application shutdown requested during indexer initialization".into());
    }
    let indexer_learning = datastore.indexer_search_learning_repository();
    let indexer_errors = datastore.indexer_errors();
    let indexer_error_recorder = Arc::new(QueuedIndexerErrorRecorder::new(indexer_errors.clone()));

    // The indexer plugin provider is built before the artifact resolver and
    // the download router because the resolver consults it for indexer-owned
    // grab resolution.
    let dynamic_provider = Arc::new(scryer_plugins::DynamicPluginProvider::new(
        scryer_plugins::build_indexer_plugin_provider_from_runtime_plugins(
            &[],
            &disabled_builtin_plugins,
        )
        .with_indexer_error_recorder(indexer_error_recorder)
        .with_indexer_stats_tracker(indexer_stats.clone())
        .with_archive_extractor_provider(dynamic_archive_extractor_plugin_provider.clone()),
    ));
    // Host-native providers sit beside the plugin provider, not in front of
    // it: the registry routes each call by provider type.
    let plugin_provider: Arc<dyn IndexerPluginProvider> = Arc::new(
        IndexerProviderRegistry::new(dynamic_provider).with_native(Arc::new(
            NativeProwlarrIndexerProvider::new_with_indexer_error_repository(
                indexer_errors.clone(),
            )
            .with_indexer_stats_tracker(indexer_stats.clone()),
        )),
    );

    // Artifacts are resolved at the indexer boundary, so this is built before
    // the download router: browser downloads go through it, and it consults
    // the plugin provider for indexer-owned grab resolution.
    let indexer_artifact_resolver: Arc<dyn IndexerArtifactResolver> = Arc::new(
        scryer_infrastructure_acquisition::indexers::artifact_resolver::AcquisitionIndexerArtifactResolver::new(
            datastore.indexer_configs(),
            datastore.proxy_configs(),
            staged_nzb_store.clone(),
            staged_nzb_pipeline_limit.clone(),
        )
        .with_indexer_stats_tracker(indexer_stats.clone())
        .with_indexer_plugin_provider(plugin_provider.clone()),
    );

    let weaver_links = datastore.weaver_links();
    let download_client = Arc::new(
        PrioritizedDownloadClientRouter::new(
            download_client_configs.clone(),
            settings_for_router.clone(),
            staged_nzb_store.clone(),
            staged_nzb_pipeline_limit.clone(),
            Some(download_client_plugin_provider.clone()),
        )
        .with_indexer_config_repositories(indexer_configs.clone(), datastore.proxy_configs())
        .with_indexer_artifact_resolver(indexer_artifact_resolver.clone())
        .with_download_client_category_snapshot_store(
            download_client_category_snapshot_store.clone(),
        )
        .with_seed_goal_resolution(datastore.seeding_profiles())
        .with_download_client_status(datastore.download_client_status())
        .with_weaver_links(weaver_links.clone()),
    );
    let upstream_scheduler = datastore
        .upstream_scheduler()
        .await
        .map_err(|e| format!("failed to initialize upstream scheduler: {e}"))?;
    let subtitle_plugin_provider: Arc<dyn SubtitlePluginProvider> =
        Arc::new(scryer_plugins::DynamicSubtitlePluginProvider::new(
            scryer_plugins::build_subtitle_plugin_provider_from_runtime_plugins(
                &[],
                &disabled_builtin_plugins,
            )
            .with_archive_extractor_provider(dynamic_archive_extractor_plugin_provider.clone()),
        ));

    let indexer_caps_cache = Arc::new(scryer_application::CapsRequestCache::default());
    let indexer_caps_refresher = Arc::new(
        DirectNabCapsSnapshotRefresher::new()
            .with_indexer_stats_tracker(indexer_stats.clone())
            .with_upstream_scheduler(upstream_scheduler.clone())
            .with_managed_indexers(indexer_configs.clone(), indexer_errors.clone()),
    );
    let indexer_client = MultiIndexerSearchClient::new(
        indexer_configs.clone(),
        indexer_stats.clone(),
        plugin_provider.clone(),
    )
    .with_proxy_config_repository(datastore.proxy_configs())
    .with_search_learning_repository(indexer_learning)
    .with_blocklist_repository(datastore.blocklist())
    .with_indexer_error_repository(indexer_errors.clone())
    .with_upstream_scheduler(upstream_scheduler.clone())
    .with_caps_resolution(indexer_caps_cache.clone(), indexer_caps_refresher.clone());

    let indexer_client = Arc::new(indexer_client);
    let _prowlarr_recovery_checks = indexer_client
        .clone()
        .spawn_prowlarr_recovery_checks(std::time::Duration::from_secs(60), shutdown_token.clone());
    let title_images_for_route: Arc<dyn TitleImageRepository> = datastore.title_images();
    let image_proxy_runtime = Arc::new(ImageProxyRuntime::new(
        datastore.image_proxy(),
        title_images_for_route.clone(),
        &data_dir,
    ));
    let metadata_gateway_url = MetadataGatewayUrl::from_env();
    let smg_registration_secret = SMG_REGISTRATION_SECRET
        .map(String::from)
        .or_else(|| std::env::var("SCRYER_SMG_REGISTRATION_SECRET").ok())
        .filter(|s| !s.is_empty());

    // Prefer an explicit managed JWT signing secret so restored bundles can
    // preserve instance identity across environments. Fall back to the SMG
    // registration secret or a persistent local secret for fresh installs.
    let explicit_jwt_signing_secret = normalize_env_option("SCRYER_JWT_SIGNING_SECRET");
    let jwt_signing_salt = match explicit_jwt_signing_secret.clone() {
        Some(secret) => secret,
        None => match &smg_registration_secret {
            Some(secret) => secret.clone(),
            None => {
                tracing::warn!(
                    "no SMG registration secret available; using persistent local JWT salt"
                );
                load_or_create_persistent_jwt_signing_salt(&data_dir).await?
            }
        },
    };
    // Sessions sign with an explicit secret when one is set, and otherwise
    // with a salt derived from this instance's encryption master key, which
    // the encryption bootstrap above has already resolved or refused to start
    // without. The salt above keeps keying stored credential hashes.
    let session_master_key = bootstrap_settings_store
        .current_encryption_key_base64()
        .await?
        .ok_or("encryption master key is unavailable after bootstrap")?;
    let session_signing_salt = scryer_application::JwtAuthConfig::select_session_signing_salt(
        explicit_jwt_signing_secret.as_deref(),
        &session_master_key,
    )?;

    let metadata_gateway = Arc::new(datastore.metadata_gateway_client(
        metadata_gateway_url.as_str().to_string(),
        SmgEnrollmentConfig {
            registration_secret: smg_registration_secret,
        },
    ));
    let library_scanner = Arc::new(FileSystemLibraryScanner::new());
    let library_renamer = Arc::new(FileSystemLibraryRenamer::new());

    let (tracked_download_tx, tracked_download_rx) = tokio::sync::mpsc::channel(64);
    let (tracked_download_snapshot_tx, tracked_download_snapshot_rx) =
        tokio::sync::mpsc::channel(64);
    let tracked_download_snapshot_ingest =
        TrackedDownloadSnapshotIngestHandle::new(tracked_download_snapshot_tx);

    // Warm up SMG enrollment so the mTLS client is ready before the first real
    // metadata query, and check for version incompatibility.
    let metadata_gateway_for_warmup = metadata_gateway.clone();
    let metadata_shutdown = restore_coordinator.shutdown_workers.clone();
    restore_coordinator.spawn_worker(async move {
        if let Some(incompat) = metadata_gateway_for_warmup.warm_enrollment().await {
            log_smg_version_incompatibility(&incompat);
        }
        if !metadata_gateway_for_warmup.compatibility_polling_enabled() {
            return;
        }

        let phase = loop {
            match metadata_gateway_for_warmup
                .version_compatibility_poll_phase()
                .await
            {
                Ok(phase) => break phase,
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "failed to derive SMG version compatibility poll phase"
                    );
                    tokio::select! {
                        _ = metadata_shutdown.cancelled() => return,
                        _ = tokio::time::sleep(std::time::Duration::from_mins(15)) => {},
                    }
                }
            }
        };

        let mut minimum_delay = MetadataGatewayClient::version_compatibility_startup_guard();
        loop {
            let delay =
                MetadataGatewayClient::next_version_compatibility_poll_delay(phase, minimum_delay);
            minimum_delay = std::time::Duration::from_secs(0);
            tokio::select! {
                _ = metadata_shutdown.cancelled() => return,
                _ = tokio::time::sleep(delay) => {},
            }

            match metadata_gateway_for_warmup
                .refresh_version_compatibility(true)
                .await
            {
                Ok(Some(incompat)) => log_smg_version_incompatibility(&incompat),
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(error = %error, "SMG version compatibility refresh failed");
                }
            }
        }
    });

    let notif_provider = scryer_plugins::DynamicNotificationPluginProvider::new(
        scryer_plugins::build_notification_plugin_provider_from_runtime_plugins(
            &[],
            &disabled_builtin_plugins,
        )
        .with_archive_extractor_provider(dynamic_archive_extractor_plugin_provider.clone()),
    );
    let plex_client_identifier =
        match load_or_create_plex_client_identifier(bootstrap_settings_store.clone()).await {
            Ok(identifier) => identifier,
            Err(error) => {
                // Linking still works; this run presents a one-off device.
                tracing::warn!(error = %error, "could not keep a stable Plex client identifier");
                uuid::Uuid::new_v4().to_string()
            }
        };
    // What transcode workers connect to: built before the services, which end
    // a revoked worker's connections through it, and opened once the use
    // cases exist. Jobs upload their pieces into its scratch folder.
    let transcode_link = Arc::new(
        scryer_interface_transcode_link::TranscodeLink::new()
            .with_scratch(datastore.transcode_scratch_dir()),
    );
    let transcoding_disabled = transcoding_disabled_from_env();
    let services = datastore
        .app_services_builder(indexer_client, download_client)
        .with_transcode_worker_connections(transcode_link.clone())
        .with_transcode_assembler(Arc::new(
            scryer_interface_transcode_link::MatroskaJoinAssembler,
        ))
        .with_runtime_environment(
            compiled_binary_lane(),
            data_dir.clone(),
            scryer_plugins::detect_plugin_runtime_capabilities(),
        )
        .with_transcoding_disabled_by_environment(transcoding_disabled)
        .with_download_client_category_snapshot_store(download_client_category_snapshot_store)
        .with_smg_registration_secret(
            SMG_REGISTRATION_SECRET
                .map(String::from)
                .or_else(|| std::env::var("SCRYER_SMG_REGISTRATION_SECRET").ok())
                .filter(|value| !value.is_empty()),
        )
        .with_smg_gateway_url(Some(metadata_gateway_url.into_string()))
        .with_list_account_auth_gateway(Arc::new(
            scryer_infrastructure_metadata::metadata::gateway::client::HttpListAccountAuthGateway::new_with_client_identifier(
                metadata_gateway.clone(),
                plex_client_identifier,
            )
            .map_err(|error| error.to_string())?,
        ))
        .with_metadata_gateway(metadata_gateway)
        .with_image_proxy_cache_control(image_proxy_runtime.clone())
        .with_library_scanner(library_scanner)
        .with_library_renamer(library_renamer)
        .with_file_importer(Arc::new(FsFileImporter::with_worker_executable(
            std::env::current_exe().expect("current Scryer executable must be available"),
        )))
        .with_staged_nzb_store(staged_nzb_store)
        .with_staged_nzb_pipeline_limit(staged_nzb_pipeline_limit)
        .with_indexer_stats(indexer_stats.clone())
        .with_indexer_artifact_resolver(Some(indexer_artifact_resolver))
        .with_upstream_scheduler(upstream_scheduler.clone())
        .with_indexer_caps_cache(indexer_caps_cache)
        .with_indexer_client_repository(Arc::new(
            scryer_infrastructure_acquisition::indexers::client_store::IndexerClientStore::new(
                datastore.datastore(),
            ),
        ))
        .with_indexer_caps_refresher(indexer_caps_refresher)
        .with_plugin_http_trust_runtime(plugin_http_runtime)
        .with_plugin_provider(plugin_provider)
        .with_weaver_links(weaver_links)
        .with_builtin_download_client_connection_tester(Arc::new(
            BuiltinDownloadClientConnectionTester,
        ))
        .with_download_client_plugin_provider(download_client_plugin_provider.clone())
        .with_subtitle_provider_configs(subtitle_provider_configs)
        .with_subtitle_plugin_provider(subtitle_plugin_provider)
        .with_archive_extractor_plugin_provider(archive_extractor_plugin_provider)
        .with_srrdb_filename_lookup(srrdb_filename_lookup)
        .with_disc_db_lookup(disc_db_lookup)
        .with_notification_provider(Arc::new(notif_provider))
        .with_list_plugin_provider(Arc::new(scryer_plugins::DynamicListPluginProvider::new(
            scryer_plugins::build_list_plugin_provider_from_runtime_plugins(
                &[],
                &disabled_builtin_plugins,
            ),
        )))
        .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
        .with_tracked_download_handle(TrackedDownloadHandle::new(tracked_download_tx))
        .with_poster_overlays(build_poster_overlays(
            datastore.datastore(),
            datastore.media_server_connections(),
            &data_dir,
        ))
        .build();

    let public_url_policy = scryer_application::public_url::PublicUrlPolicy::new(
        std::env::var(scryer_application::public_url::PUBLIC_URL_ENV)
            .ok()
            .as_deref(),
        read_saved_public_url(bootstrap_settings_store.clone())
            .await
            .as_deref(),
    );
    if let Some(error) = public_url_policy.error() {
        tracing::warn!(
            source = public_url_policy.source().as_str(),
            %error,
            "the configured public URL is invalid; account linking uses local addresses only"
        );
    }
    let (webauthn, passkey_rp_source, passkey_rp) =
        build_webauthn_runtime(public_url_policy.url().as_ref());
    let webauthn_configured = webauthn.is_some();
    let mut app_use_case = AppUseCase::new_with_webauthn(
        services,
        scryer_application::JwtAuthConfig {
            issuer: jwt_issuer,
            jwt_signing_salt,
            session_signing_salt,
        },
        facet_registry,
        webauthn,
    );
    app_use_case.install_restore_coordinator(restore_coordinator);
    let restore_workers = app_use_case.restore_coordinator().clone();
    let worker_shutdown = restore_workers.shutdown_workers.clone();
    let process_shutdown = shutdown_token.clone();
    tokio::spawn(async move {
        tokio::select! {
            _ = process_shutdown.cancelled() => worker_shutdown.cancel(),
            _ = worker_shutdown.cancelled() => {},
        }
    });
    {
        // A stop asked for marks the transcode work Scryer runs itself as
        // stopped cleanly, so the next start resumes it rather than failing
        // it as work that took the process down.
        let transcode_shutdown = shutdown_token.clone();
        let transcode_app = app_use_case.clone();
        tokio::spawn(async move {
            transcode_shutdown.cancelled().await;
            transcode_app.stop_transcoding_for_shutdown().await;
        });
    }
    let _ = script_shutdown.set(app_use_case.clone());
    let serves_tls = ["SCRYER_TLS_CERT", "SCRYER_TLS_KEY"]
        .into_iter()
        .all(|key| normalize_env_option(key).is_some());
    {
        use scryer_application::public_url::{ConfigValueSource, InstanceAddressing};
        let env_source = |configured: bool| {
            if configured {
                ConfigValueSource::Environment
            } else {
                ConfigValueSource::Default
            }
        };
        let (passkey_rp_id, passkey_rp_origin) = passkey_rp.unzip();
        app_use_case.install_public_url(
            public_url_policy,
            InstanceAddressing {
                base_path: base_path.prefix().to_string(),
                base_path_source: env_source(BasePath::env_configured()),
                bind: bind.clone(),
                passkey_rp_id,
                passkey_rp_origin,
                passkey_rp_source,
                serves_tls,
            },
        );
    }
    app_use_case
        .rebuild_request_rules_engine()
        .await
        .map_err(|error| {
            format!("failed to rebuild persisted request rules at startup: {error}")
        })?;
    if let Err(error) = app_use_case.ensure_expired_request_leases_rule().await {
        tracing::warn!(error = %error, "failed to create the expired request leases rule");
    }
    if let Err(error) = app_use_case
        .refresh_download_client_category_admission()
        .await
    {
        tracing::warn!(
            error = %error,
            "failed to initialize download-client category feedback scopes; using unfiltered polling until a refresh succeeds"
        );
    }
    if let Err(error) = app_use_case.sync_image_cache_runtime_limit().await {
        tracing::warn!(error = %error, "failed to apply configured image cache limit");
    }
    {
        let source_repository = app_use_case.image_proxy_repository();
        let source_flush_shutdown = restore_workers.shutdown_workers.child_token();
        let services = app_use_case.service_tracker();
        services.register(scryer_application::ServiceKey::ImageCache);
        restore_workers.spawn_worker(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_secs(30));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            interval.tick().await;
            loop {
                tokio::select! {
                    _ = source_flush_shutdown.cancelled() => {
                        if let Err(error) = source_repository.flush_image_proxy_sources().await {
                            tracing::warn!(error = %error, "final image proxy source flush failed");
                        }
                        break;
                    }
                    _ = interval.tick() => {
                        if let Err(error) = source_repository.flush_image_proxy_sources().await {
                            tracing::warn!(error = %error, "periodic image proxy source flush failed");
                            services.failing(
                                scryer_application::ServiceKey::ImageCache,
                                &error.to_string(),
                                None,
                            );
                        }
                    }
                }
            }
        });
    }
    // While the host turned transcoding off, nothing of it starts: no release
    // lookup, no worker link and no auto-update, and nothing is dispatched.
    if !transcoding_disabled {
        // The newest transcode worker release, looked up only while a worker
        // is registered and at most once per freshness period. Lists read the
        // kept answer and never look it up themselves.
        let release_app = app_use_case.clone();
        let release_shutdown = restore_workers.shutdown_workers.child_token();
        restore_workers.spawn_worker(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_mins(30));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            loop {
                tokio::select! {
                    _ = release_shutdown.cancelled() => break,
                    _ = interval.tick() => release_app.refresh_transcode_worker_release().await,
                }
            }
        });
    }
    // Uploads left unfinished in the key folder by an add that stopped half
    // way, before any worker is handed the kept ones.
    app_use_case.sweep_optical_key_folder().await;
    if !transcoding_disabled {
        transcode_link_opening::start(
            transcode_link.clone(),
            app_use_case.clone(),
            &restore_workers,
        )
        .await;
    }
    // The installed managed ffmpeg, from the settings alone; a binary that is
    // gone shows as a failed probe.
    if let Err(error) = app_use_case.load_managed_ffmpeg().await {
        tracing::warn!(error = %error, "could not load the installed managed ffmpeg");
    }
    // The installed managed worker, from the settings alone. One older than
    // the release this build is made against is not started.
    if let Err(error) = app_use_case.load_managed_worker().await {
        tracing::warn!(error = %error, "could not load the installed managed worker");
    }
    // With the installed releases known and before any install starts: what
    // earlier runs left in the managed folders goes, by Scryer's own names;
    // all of it while transcoding on this machine is off.
    app_use_case.sweep_managed_installs().await;
    if !transcoding_disabled {
        // Once at startup: with "Transcode on this machine" on and the ffmpeg
        // or worker Scryer needs not in place (none installed, an older
        // release, or its binary gone), install it in the background. The
        // worker starts once both are in place; a failure shows on the
        // status, where the operator retries.
        app_use_case.ensure_transcode_local().await;
        // Auto-update of the managed ffmpeg and worker while transcoding on
        // this machine is on. With auto-update off or nothing installed a
        // pass makes no request and writes nothing; otherwise the newest
        // release is looked up at most once per freshness period.
        let update_app = app_use_case.clone();
        let update_shutdown = restore_workers.shutdown_workers.child_token();
        restore_workers.spawn_worker(async move {
            let mut interval = tokio::time::interval(std::time::Duration::from_mins(30));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            // Shutdown cuts a running update short; its staging files go with
            // it, and the installed binary stays.
            loop {
                tokio::select! {
                    _ = update_shutdown.cancelled() => break,
                    _ = async {
                        interval.tick().await;
                        update_app.managed_auto_update_pass().await;
                    } => {}
                }
            }
        });
    }
    image_proxy_runtime.set_title_artwork_gone_reporter(app_use_case.title_artwork_gone_reporter());
    {
        let runtime = image_proxy_runtime.clone();
        let maintenance_app = app_use_case.clone();
        let maintenance_shutdown = restore_workers.shutdown_workers.child_token();
        restore_workers.spawn_worker(async move {
            let services = maintenance_app.service_tracker();
            let key = scryer_application::ServiceKey::ImageCache;
            // The boot pass runs here rather than ahead of serving; requests
            // for cached images wait on the cache lock while it runs.
            services.busy(key);
            run_image_cache_maintenance(&maintenance_app, runtime.clone(), &maintenance_shutdown)
                .await;
            services.finished(key, None);
            let mut interval = tokio::time::interval(std::time::Duration::from_hours(6));
            interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
            interval.tick().await;
            loop {
                tokio::select! {
                    _ = maintenance_shutdown.cancelled() => break,
                    _ = interval.tick() => {
                        services.busy(key);
                        run_image_cache_maintenance(
                            &maintenance_app, runtime.clone(), &maintenance_shutdown,
                        ).await;
                        services.finished(key, None);
                    }
                }
            }
        });
    }
    restore_workers.spawn_worker(flush_upstream_scheduler_after_shutdown(
        restore_workers.shutdown_workers.child_token(),
        {
            let app_use_case = app_use_case.clone();
            move || async move { app_use_case.flush_upstream_scheduler().await }
        },
    ));
    tracing::info!(
        build_lane = %app_use_case.runtime_build_lane(),
        build_class = %app_use_case.runtime_build_class(),
        os = std::env::consts::OS,
        arch = std::env::consts::ARCH,
        "initialized runtime build identity"
    );
    app_use_case.warm_runtime_performance();
    if plugin_recovery_pending {
        // The restore is already committed. A catalog that cannot be reached
        // must not hold the instance down: the pending flag stays on the
        // restore record and the next start tries again.
        tracing::info!("recovering restored plugins from remote catalogs");
        match app_use_case
            .recover_restored_plugins_after_backup_restore()
            .await
        {
            Ok(()) => {
                if let Err(error) = app_use_case.restore_coordinator().finish_plugin_recovery() {
                    tracing::error!(%error, "could not record restored plugin recovery");
                }
            }
            Err(error) => {
                tracing::error!(
                    error = %error,
                    "failed to recover restored plugins; retrying on the next start"
                );
            }
        }
    }
    let previous_version = match &version_lifecycle {
        VersionLifecycle::Upgraded { previous } => Some(previous.as_str()),
        VersionLifecycle::FirstRun | VersionLifecycle::Unchanged => None,
    };
    application_migrator
        .run_plugin_component_compatibility(&app_use_case)
        .await?;
    load_runtime_plugins_at_boot(&app_use_case).await?;
    application_migrator
        .run_application_ready(
            &app_use_case,
            bootstrap_quality_profile_store.clone(),
            previous_version,
            VERSION,
        )
        .await?;
    spawn_post_upgrade_auto_backup_if_pending(
        app_use_case.clone(),
        bootstrap_settings_store.clone(),
    )
    .await;
    if let Err(error) = app_use_case
        .repair_legacy_jellyfin_external_account_invites()
        .await
    {
        tracing::warn!(
            error = %error,
            "failed to repair legacy Jellyfin external account invites"
        );
    }

    app_use_case.connect_library_scan_tracker().await;
    spawn_sigstore_trust_root_prime_task(app_use_case.clone());
    spawn_plugin_catalog_refresh_task(app_use_case.clone());

    let restore_restart_controller = SelfRestartController::new(Duration::from_millis(250))
        .map_err(|error| format!("failed to prepare restore restart controller: {error}"))?;
    app_use_case.set_application_upgrade_restart_handle(
        restore_restart_controller.application_upgrade_handle(),
    );
    {
        // A failed Apply already stopped the background workers; a restart
        // is what brings them back once the live data is known intact.
        let controller = restore_restart_controller.clone();
        app_use_case
            .restore_coordinator()
            .install_failure_restart(move || controller.schedule_restart());
    }

    let mut run_reservations_readable = true;
    let mut upgrade_reconcile_exclusions = match app_use_case
        .finalize_application_upgrade_journal_with_boot_time(application_upgrade_boot_time())
        .await
    {
        Ok(exclusions) => exclusions,
        Err(error) => {
            tracing::warn!(error = %error, "failed to finalize application upgrade journal on startup");
            Vec::new()
        }
    };

    // An interrupted location operation is resumed further down, after root
    // reconciliation — but its Activity run must be spared here, before the
    // generic reconciler can mark it Failed under the still-running move.
    match app_use_case
        .resumable_location_operation_job_run_ids()
        .await
    {
        Ok(reserved) => upgrade_reconcile_exclusions.extend(reserved),
        Err(error) => {
            tracing::warn!(error = %error, "could not read the interrupted location operations to spare their runs; preserved interrupted jobs for the next restart");
            run_reservations_readable = false;
        }
    }

    // A started transcode job keeps its run across the restart: the queue
    // takes it back when it loads, so the reconciler must spare it.
    match app_use_case.open_transcode_job_run_ids().await {
        Ok(runs) => upgrade_reconcile_exclusions.extend(runs),
        Err(error) => {
            tracing::warn!(error = %error, "could not read the open transcode jobs to spare their runs; preserved interrupted jobs for the next restart");
            run_reservations_readable = false;
        }
    }

    // A script run still marked running was cut off by the previous
    // process; nothing in this one can finish it.
    if let Err(error) = app_use_case.reconcile_interrupted_script_runs().await {
        tracing::warn!(error = %error, "failed to reconcile interrupted script runs on startup");
    }

    // Durable lifecycle search intents resume with their original job ids.
    // Keep those reservations out of generic interrupted-job reconciliation.
    match app_use_case.resume_interrupted_lifecycle_searches().await {
        Ok(recovered) if run_reservations_readable => {
            upgrade_reconcile_exclusions.extend(recovered);
            // Other abandoned jobs cannot be resumed; close them before pollers start.
            if let Err(e) = app_use_case
                .reconcile_interrupted_job_runs(&upgrade_reconcile_exclusions)
                .await
            {
                tracing::warn!(error = %e, "failed to reconcile interrupted job runs on startup");
            }
        }
        // Either the location or transcode reservations could not be read, or the
        // lifecycle-search reservation failed. Keep recovery evidence: an
        // optional recovery pass must not prevent the rest of the application
        // from starting, and reconciling against a partial exclusion list
        // would fail runs that are about to be resumed.
        Ok(_) => {}
        Err(error) => {
            tracing::warn!(error = %error, "could not reserve lifecycle searches; preserved interrupted jobs for the next restart");
        }
    }
    {
        // While the host turned transcoding off it only reads the open jobs
        // once, to show them, and ends.
        // Started after the reconciler, so a run the first pass starts is
        // never taken for one the previous process left. Waits on its wake,
        // so it does nothing while no job is open.
        let dispatch_app = app_use_case.clone();
        let dispatch_shutdown = restore_workers.shutdown_workers.child_token();
        restore_workers.spawn_worker(async move {
            dispatch_app
                .run_transcode_dispatcher(dispatch_shutdown)
                .await;
        });
        restore_workers.spawn_worker(tray_commands.run(
            app_use_case.clone(),
            restore_workers.shutdown_workers.child_token(),
        ));
    }

    if let Err(e) = app_use_case.reconcile_default_library_roots().await {
        tracing::warn!(error = %e, "failed to reconcile default library roots on startup");
    }
    // The disk owner learns the roots it caches and bounds; root writes
    // install them again. Shares are mounted first, so a root on one is
    // served from it from the first read.
    app_use_case.mount_network_shares().await;
    app_use_case.install_disk_volumes().await;
    app_use_case.install_disk_hash_store();

    if let Err(error) = app_use_case.resume_interrupted_media_issue_recycles().await {
        tracing::warn!(%error, "failed to resume confirmed media issue recycle jobs");
    }

    // After root reconciliation, so it reads the roots the library really has.
    application_migrator
        .spawn_empty_duplicate_title_folder_cleanup(&app_use_case, previous_version)
        .await;

    application_migrator.spawn_title_folder_recovery(&app_use_case);

    // A location operation is persisted and checkpointed precisely so a restart
    // can pick it up where it stopped, without repeating verified work
    // (FR-033). This runs after root reconciliation because a resumed move
    // needs its roots to be the ones the plan was confirmed against.
    match app_use_case.resume_interrupted_location_operations().await {
        Ok(0) => {}
        Ok(resumed) => tracing::info!(
            resumed,
            "resumed interrupted location operations from their last verified checkpoints"
        ),
        Err(e) => {
            tracing::warn!(error = %e, "failed to resume interrupted location operations on startup");
        }
    }

    if let Err(e) = app_use_case.migrate_legacy_persona_preferences().await {
        tracing::warn!(error = %e, "failed to migrate legacy persona preferences on startup");
    }
    if let Err(e) = app_use_case
        .migrate_canonical_audio_persona_settings()
        .await
    {
        tracing::warn!(error = %e, "failed to migrate canonical audio/persona settings on startup");
    }
    app_use_case
        .bootstrap_builtin_trash_rule_pack()
        .await
        .map_err(|error| format!("cannot activate the scoring configuration: {error}"))?;
    if let Err(e) = app_use_case
        .migrate_legacy_opensubtitles_provider_config()
        .await
    {
        tracing::warn!(
            error = %e,
            "failed to migrate legacy opensubtitles settings into subtitle provider configs on startup"
        );
    }
    if let Err(e) = app_use_case.reconcile_indexer_configs().await {
        tracing::warn!(error = %e, "failed to reconcile indexer configs on startup");
    }
    if let Err(e) = app_use_case
        .ensure_indexer_routing_entries_for_existing_indexers()
        .await
    {
        tracing::warn!(error = %e, "failed to ensure indexer routing on startup");
    }
    if let Err(e) = app_use_case.normalize_routing_settings().await {
        tracing::warn!(error = %e, "failed to normalize routing settings on startup");
    }
    if let Err(e) = app_use_case
        .refresh_download_client_category_admission()
        .await
    {
        tracing::warn!(
            error = %e,
            "failed to build download-client category admission snapshot on startup; untracked observations will be deferred"
        );
    }
    let bootstrap_admin = startup_auth::read_bootstrap_admin()?;
    let auth_mode = resolve_auth_mode_from_env(bootstrap_admin.active())?;
    let device_session_active = middleware::device_session_installed();
    let auth_mode = if device_session_active {
        auth_mode.for_device_session()
    } else {
        auth_mode
    };
    scryer_application::mcp_enabled_env_override()?;
    if bootstrap_admin.active() {
        app_use_case
            .configure_bootstrap_admin(
                bootstrap_admin.username.as_deref(),
                bootstrap_admin.password.as_deref(),
                bootstrap_admin.reset,
                bootstrap_admin.disable_default,
            )
            .await
            .map_err(|error| format!("failed to initialize admin credentials: {error}"))?;
        if bootstrap_admin.reset {
            tracing::warn!(
                "SCRYER_ADMIN_PASSWORD_RESET is active: the supplied password is temporary again; remove this flag to preserve the replacement password across restarts. MFA is unchanged."
            );
        }
    }
    app_use_case.set_recovery_admin_login_enabled(auth_mode.recovery_active());
    if auth_mode.recovery_active() {
        let recovery_password = normalize_env_option(RECOVERY_ADMIN_PASSWORD_ENV)
            .ok_or_else(|| format!("{RECOVERY_ADMIN_PASSWORD_ENV} was set but empty"))?;
        tracing::warn!(
            env = RECOVERY_ADMIN_PASSWORD_ENV,
            "instance recovery mode is active; form login is enabled for this boot and the reserved recovery-admin account will be created or repaired"
        );
        app_use_case
            .recover_reserved_admin_access(&recovery_password)
            .await
            .map_err(|error| format!("failed to recover recovery-admin access: {error}"))?;
        tracing::warn!(
            env = RECOVERY_ADMIN_PASSWORD_ENV,
            "instance recovery mode created or repaired recovery-admin; remove this environment variable and restart after regaining control"
        );
    }

    let saved_security_settings = app_use_case
        .security_settings()
        .await
        .map_err(|error| format!("failed to load security settings: {error}"))?;
    let effective_form_login_enabled =
        auth_mode.effective_form_login_enabled(saved_security_settings.form_login_enabled);
    let effective_skip_login_for_local_ips = auth_mode
        .effective_skip_login_for_local_ips(saved_security_settings.skip_login_for_local_ips);
    let auth_runtime = AuthRuntimeStateHandle::with_local_login_bypass_policy(
        AuthRuntimeStateSnapshot {
            form_login_enabled: saved_security_settings.form_login_enabled,
            skip_login_for_local_ips: effective_skip_login_for_local_ips,
            effective_form_login_enabled,
            webauthn_configured,
            passkey_enabled: webauthn_configured && effective_form_login_enabled,
            env_override_active: auth_mode.env_override_active(),
            env_override_description: auth_mode.env_override_description.clone(),
            epoch: 0,
        },
        // An address proves nothing where every app shares loopback.
        bootstrap_admin.active() || device_session_active,
    )
    .with_device_pairing(device_session_active);
    let log_buf_snapshot = log_ring_buffer.clone();
    let log_buf_subscribe = log_ring_buffer.clone();
    let schema = match build_schema_with_log_buffer_and_restore_and_application_upgrade(
        app_use_case.clone(),
        auth_runtime.clone(),
        Some(LogBuffer::new(
            move |limit| log_buf_snapshot.snapshot(limit),
            move || log_buf_subscribe.subscribe(),
        )),
        Some(RestoreContext {
            data_dir: data_dir.clone(),
            datastore_config: restore_datastore_config(&backup_datastore_config),
            datastore: restore_datastore_handle(),
            restart: restore_restart_controller.handle(app_use_case.restore_coordinator().clone()),
        }),
        application_upgrade_assessment,
    ) {
        Ok(schema) => schema,
        Err(error) => {
            tracing::error!(%error, "the GraphQL schema is not valid");
            std::process::exit(1);
        }
    };
    let authless_access_allowlist_raw =
        normalize_env_option(UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV).unwrap_or_default();
    let authless_access_allowlist_env_configured =
        comma_separated_env_has_entries(&authless_access_allowlist_raw);
    let authless_access_allowlist = AuthlessAccessAllowlist::parse(&authless_access_allowlist_raw);
    validate_unauthenticated_public_access_allowlist_config(
        authless_access_allowlist_env_configured,
        authless_access_allowlist.is_configured(),
    )
    .map_err(|error| -> Box<dyn std::error::Error + Send + Sync> { error.into() })?;
    validate_authless_runtime_config(
        !cfg!(debug_assertions),
        development_mode,
        &auth_mode,
        authless_access_allowlist_env_configured,
    )
    .map_err(|error| -> Box<dyn std::error::Error + Send + Sync> { error.into() })?;
    warn_about_deprecated_public_authless_release_bind(
        !cfg!(debug_assertions),
        &bind.listening.to_string(),
        auth_runtime.snapshot().effective_form_login_enabled,
    );
    if auth_mode.used_legacy_dev_auto_login {
        tracing::warn!(
            "SCRYER_DEV_AUTO_LOGIN is deprecated; use SCRYER_AUTH_ENABLED=false instead"
        );
    }
    let mut initial_auth_state = app_use_case.initial_authentication_state().await?;
    if device_session_active
        && matches!(
            initial_auth_state,
            Some(scryer_application::initial_auth::SetupState::Choice)
        )
    {
        // The owner signs in by holding the device. No password is chosen;
        // other devices are let in by pairing, never by address.
        app_use_case
            .complete_initial_authentication_with_network(
                None,
                true,
                Some(scryer_application::network_bind::InitialNetworkAccess::ThisComputer),
            )
            .await?;
        initial_auth_state = app_use_case.initial_authentication_state().await?;
    }
    if let Some(state) = &initial_auth_state {
        state.validate_runtime_mode(auth_runtime.snapshot().effective_form_login_enabled)?;
    }
    let initial_auth_pending = initial_auth_state
        .as_ref()
        .is_some_and(|state| state.is_pending());
    if initial_auth_pending {
        tracing::info!("initial authentication setup must be completed before application access");
    } else if auth_runtime.snapshot().effective_form_login_enabled {
        if auth_mode.recovery_active() {
            tracing::warn!(
                env = RECOVERY_ADMIN_PASSWORD_ENV,
                "running with authentication enabled in recovery mode; recovery-admin credentials are available for this boot"
            );
        } else if device_session_active {
            // The owner needs no password: the app's own screen is let in by
            // the device session, and other devices by pairing.
            tracing::info!("running with a device session; sign-in is required of other callers");
            startup_auth::ensure_default_admin_password_changed(&app_use_case).await?;
            app_use_case
                .find_or_create_default_user()
                .await
                .map_err(|error| format!("failed to ensure the device owner's account: {error}"))?;
        } else {
            tracing::info!("running with authentication enabled");
            ensure_admin_password_configured(&app_use_case).await?;
        }
    } else {
        app_use_case
            .find_or_create_default_user()
            .await
            .map_err(|error| {
                format!("failed to ensure default admin for disabled-auth mode: {error}")
            })?;
        if auth_mode.allow_unauthenticated_public_access
            || authless_access_allowlist.is_configured()
        {
            if authless_access_allowlist.is_configured() {
                if auth_mode.allow_unauthenticated_public_access {
                    tracing::warn!(
                        env = ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV,
                        allowlist_env = UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV,
                        "public unauthenticated access is explicitly enabled and narrowed by allowlist; matching clients will act as admin"
                    );
                } else {
                    tracing::warn!(
                        allowlist_env = UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV,
                        "public unauthenticated access is enabled by allowlist; matching clients will act as admin"
                    );
                }
            } else {
                tracing::warn!(
                    env = ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV,
                    "public unauthenticated access is explicitly enabled; all reachable clients will act as admin"
                );
            }
        } else {
            tracing::warn!(
                env = ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV,
                "running with authentication disabled; private/local clients act as admin and public clients are rejected unless explicitly allowed"
            );
        }
    }
    #[cfg(any(debug_assertions, test, feature = "e2e-harness"))]
    if let Err(error) = dev_api_keys::sync_from_env(&app_use_case).await {
        tracing::error!(error = %error, "failed to synchronize development API keys");
        std::process::exit(1);
    }
    // Bridge coverage is decided at runtime, not at boot. Resolving the
    // weaver subscription bridge once at startup meant a weaver client added
    // or promoted after boot (every fresh install) never got realtime
    // coverage until the next restart — it silently ran on interval polling,
    // which cannot see weaver's sub-second job lifetimes in the active-only
    // queue facade. The supervisor starts/stops the bridge as weaver
    // becomes/stops being the primary enabled client, and the poller reads
    // this shared handle every tick to stand down (or resume) in lockstep.
    let bridged_client_types = BridgedClientTypesHandle::new();
    let poller_options = DownloadQueuePollerOptions {
        bridged_client_types: bridged_client_types.clone(),
        ..DownloadQueuePollerOptions::default()
    };

    // Run the generic download queue poller for polling-based clients. Weaver
    // is excluded while its self-contained subscription bridge is active.
    restore_workers.spawn_worker(start_download_queue_poller_with_options(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
        tracked_download_rx,
        tracked_download_snapshot_rx,
        poller_options,
    ));
    restore_workers.spawn_worker(start_weaver_bridge_supervisor(
        restore_workers.shutdown_workers.child_token(),
        app_use_case.clone(),
        tracked_download_snapshot_ingest,
        bridged_client_types,
    ));
    restore_workers.spawn_worker(start_background_acquisition_poller(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(scryer_application::start_full_hash_backfill_worker(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_library_refresh_loop(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_media_server_playback_reconciliation_loop(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_title_hydration_loop(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_title_image_loop(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_navigation_badge_facts_refresh(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(runtime_health::start_runtime_health_monitor(
        datastore.datastore(),
        app_use_case.service_tracker(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_notification_dispatcher(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_poster_overlay_worker(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_subtitle_poller(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(
        scryer_application::subtitles::missing::start_subtitle_missing_worker(
            app_use_case.clone(),
            restore_workers.shutdown_workers.child_token(),
        ),
    );
    restore_workers.spawn_worker(
        scryer_application::subtitles::generation_auto::start_subtitle_ocr_worker(
            app_use_case.clone(),
            restore_workers.shutdown_workers.child_token(),
        ),
    );
    restore_workers.spawn_worker(
        scryer_application::subtitles::generation_auto::start_subtitle_ocr_backlog_scheduler(
            app_use_case.clone(),
            restore_workers.shutdown_workers.child_token(),
        ),
    );
    restore_workers.spawn_worker(start_background_auto_backup_scheduler(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_storage_capacity_sampler(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_custom_job_scheduler(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_manual_import_poller(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker(start_background_download_delete_poller(
        app_use_case.clone(),
        restore_workers.shutdown_workers.child_token(),
    ));
    restore_workers.spawn_worker({
        // One pass over the library roots' archive workspaces; housekeeping
        // repeats it daily.
        let app = app_use_case.clone();
        let shutdown = restore_workers.shutdown_workers.child_token();
        async move {
            tokio::select! {
                () = scryer_application::sweep_archive_workspaces_at_startup(&app) => {}
                () = shutdown.cancelled() => {}
            }
        }
    });
    restore_workers.spawn_worker({
        // Scene numbering and known release groups: one check after start,
        // then about once a day.
        let app = app_use_case.clone();
        let shutdown = restore_workers.shutdown_workers.child_token();
        async move {
            tokio::select! {
                () = scryer_application::reference_bundle::run_reference_bundle_refresh(&app) => {}
                () = shutdown.cancelled() => {}
            }
        }
    });
    app_use_case.wake_title_image_loops();

    if let Err(error) = app_use_case
        .initialize_trusted_proxy_policy(
            &std::env::var("SCRYER_RATE_LIMIT_TRUSTED_PROXY_IPS").unwrap_or_default(),
        )
        .await
    {
        tracing::error!(%error, "failed to load trusted proxy configuration");
        std::process::exit(1);
    }
    if let Err(error) = app_use_case.initialize_local_trust_policy().await {
        tracing::error!(%error, "failed to load local trust configuration");
        std::process::exit(1);
    }
    let rate_limiter = ScryerRateLimiter::from_env(app_use_case.trusted_proxy_runtime());
    if matches!(
        initial_auth_state,
        Some(scryer_application::initial_auth::SetupState::Choice)
    ) {
        // The choice itself is always required. A fresh instance that other
        // computers can reach also requires console proof, unless the
        // operator turned that off.
        if initial_auth::setup_code_required(
            std::env::var(initial_auth::REQUIRE_SETUP_CODE_ENV)
                .ok()
                .as_deref(),
            bind.listening.ip(),
            !app_use_case
                .trusted_proxy_runtime()
                .snapshot()
                .addresses
                .is_empty(),
        ) {
            let code = auth_runtime.initial_authentication.initialize()?;
            // Operator-only output: deliberately bypass tracing and its web log ring.
            initial_auth::print_setup_code(&code)?;
        } else {
            auth_runtime
                .initial_authentication
                .initialize_without_code();
        }
    }
    let authless_access_policy = AuthlessAccessPolicy {
        allow_unauthenticated_public_access: auth_mode.allow_unauthenticated_public_access,
    };
    let authless_web_client_proof = AuthlessWebClientProofState::new();
    let auth_state = AuthState {
        app: app_use_case.clone(),
        schema: schema.clone(),
        auth_runtime: auth_runtime.clone(),
        rate_limiter: rate_limiter.clone(),
        ws_origin_policy: WebSocketOriginPolicy::from_env(&cors),
        list_account_origin_policy: list_account_origin::ListAccountOriginPolicy::from_env(
            &bind.listening.to_string(),
            app_use_case.public_url_runtime(),
        ),
        authless_web_client_proof: authless_web_client_proof.clone(),
    };
    let authless_access_guard_state = AuthlessAccessGuardState {
        auth_runtime: auth_runtime.clone(),
        policy: authless_access_policy,
        allowlist: authless_access_allowlist.clone(),
        local_trust: middleware::LocalTrustContext::from_app(&app_use_case),
        transcode_link: transcode_link.clone(),
    };
    let authless_web_client_proof_route_state = AuthlessWebClientProofRouteState {
        auth_runtime: auth_runtime.clone(),
        policy: authless_access_policy,
        proof: authless_web_client_proof.clone(),
        allowlist: authless_access_allowlist,
        local_trust: middleware::LocalTrustContext::from_app(&app_use_case),
    };

    let cors_for_layer = cors.clone();
    let backup_route_state = BackupRouteState {
        app: app_use_case.clone(),
    };
    let oauth_route_state = OAuthRouteState {
        app: app_use_case.clone(),
        base_path: base_path.clone(),
        auth_runtime: auth_runtime.clone(),
    };
    let oidc_route_state = OidcRouteState {
        app: app_use_case.clone(),
        base_path: base_path.clone(),
    };
    let nab_key = bootstrap_settings_store
        .current_encryption_key_base64()
        .await?
        .ok_or("indexer reference encryption key is unavailable after bootstrap")?;
    if let Some(announcer) = local_network::announcer(bind.listening) {
        restore_workers.spawn_worker(
            scryer_application::transcoding::local_network::run_local_network_announcement(
                app_use_case.clone(),
                announcer,
                scryer_application::transcoding::local_network::WebAddress {
                    port: bind.listening.port(),
                    base_path: base_path.prefix().to_owned(),
                    tls: serves_tls,
                    host_name: diagnostics_routes::host_name(),
                },
                restore_workers.shutdown_workers.child_token(),
            ),
        );
    }
    let nab_route_state = nab_api::NabState {
        app: app_use_case.clone(),
        cipher: Arc::new(
            scryer_infrastructure_crypto::artifact_reference::ArtifactReferenceCipher::new(
                &EncryptionKey::from_base64(&nab_key)?,
            ),
        ),
        base_path: base_path.prefix().to_owned(),
        tls: serves_tls,
    };
    let ws_auth_state = auth_state.clone();
    let diagnostics_route_state = diagnostics_routes::DiagnosticsRouteState {
        auth: auth_state.clone(),
        host: Arc::new(diagnostics_routes::DiagnosticsHost {
            process: diagnostics_process,
            log_ring_buffer: log_ring_buffer.clone(),
            metrics: metrics_handle
                .clone()
                .map(|handle| metrics_setup::ScryerMetrics {
                    handle,
                    workers: app_use_case.transcode_worker_metrics(),
                }),
            installation: application_upgrade_assessment,
            data_dir: data_dir.clone(),
            listening: bind.listening,
            base_path_configured: !base_path.is_root(),
            sqlite_path: diagnostics_sqlite_path,
        }),
    };

    // WebSocket route must be outside CompressionLayer — compression wraps the
    // 101 upgrade response body and injects Content-Encoding, breaking the
    // WebSocket handshake.
    let ws_router = Router::new().route(
        "/graphql/ws",
        get(graphql_ws_handler).with_state(ws_auth_state),
    );
    // Outside compression for the same reason.
    let ws_router = ws_router.merge(transcode_link_routes::router(
        transcode_link.clone(),
        auth_state.clone(),
    ));

    let mut compressed_router = Router::new()
        .route("/health", get(health_handler))
        // The splash router owns both health routes for the process lifetime
        // (it never delegates them); this keeps the bare app router
        // self-consistent for anything that mounts it directly.
        .route("/health/ready", get(health_handler))
        .route(
            "/authless-client",
            get(authless_web_client_proof_handler)
                .with_state(authless_web_client_proof_route_state),
        )
        .merge(oauth_router(oauth_route_state))
        .merge(weaver_link_routes::weaver_link_router(
            oidc_route_state.clone(),
        ))
        .merge(oidc_router(oidc_route_state))
        .merge(transcode_pairing_routes::router(
            app_use_case.clone(),
            shutdown_token.clone(),
        ))
        .merge(arr_compat::router(auth_state.clone()))
        .merge(nab_api::router(nab_route_state))
        .route("/oauth/authorize", get(ui_fallback))
        .route(
            "/graphql",
            post(graphql_handler).with_state(auth_state.clone()).layer(
                graphql_turbo_axum::GraphQLOptions(middleware::graphql_request_options()),
            ),
        )
        .route(
            mcp::MCP_PATH,
            post(mcp::mcp_handler).with_state(mcp::McpState::new(
                auth_state.clone(),
                diagnostics_route_state.host.clone(),
            )),
        )
        .route(
            "/images/media/{token}/{variant}",
            get(media_image_route_handler).with_state(MediaImageRouteState {
                runtime: image_proxy_runtime,
                app: app_use_case.clone(),
            }),
        )
        .route(
            "/api/media-server-avatars/{connection_id}/{user_id}/{image_tag}",
            get(emby_avatar_handler).with_state(auth_state.clone()),
        )
        .route(
            "/api/indexer-search/artifacts",
            post(download_indexer_search_artifacts_handler).with_state(auth_state.clone()),
        )
        .route(
            diagnostics_routes::DIAGNOSTICS_BUNDLE_PATH,
            get(diagnostics_routes::download_diagnostics_bundle_handler)
                .with_state(diagnostics_route_state),
        )
        .route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_route_handler).with_state(TitleImageRouteState {
                images: title_images_for_route,
                app: app_use_case.clone(),
            }),
        )
        .route(
            "/backups/{filename}/download",
            get(download_backup_handler).with_state(backup_route_state),
        )
        .fallback(get(ui_fallback))
        .layer(axum::middleware::from_fn_with_state(
            auth_state.clone(),
            rate_limit_http_api,
        ))
        .layer(CompressionLayer::new().zstd(true).br(true).gzip(true));

    // Mounted after the compression layer on purpose: a player asks for byte
    // ranges of a video, which a compressed body would not answer.
    compressed_router = compressed_router.route(
        transcode_comparison_routes::TRANSCODE_COMPARISON_PATH,
        get(transcode_comparison_routes::transcode_comparison_file_handler)
            .with_state(auth_state.clone()),
    );
    // An import's menu pictures, preview files and key file upload, mounted
    // beside it for the same reason and metered by the API rate limit.
    compressed_router = compressed_router.merge(optical_preview_routes::optical_file_router(
        auth_state.clone(),
    ));

    // Mounted after the rate-limit and compression layers on purpose: a scraper on a fixed
    // interval must not be throttled, and the route does its own API-key check.
    if let Some(ref handle) = metrics_handle {
        compressed_router = compressed_router.route(
            "/metrics",
            get(metrics_setup::metrics_endpoint).with_state(metrics_setup::MetricsRouteState {
                auth: auth_state.clone(),
                handle: metrics_setup::ScryerMetrics {
                    handle: handle.clone(),
                    workers: app_use_case.transcode_worker_metrics(),
                },
            }),
        );
    }

    let app = ws_router
        .merge(compressed_router)
        .layer(axum::middleware::from_fn_with_state(
            authless_access_guard_state,
            enforce_authless_access_guard,
        ))
        .layer(axum::middleware::from_fn_with_state(
            auth_state.clone(),
            initial_auth::admit_http,
        ))
        .layer(axum::middleware::from_fn(move |request, next| {
            cors_handler(request, next, cors_for_layer.clone())
        }))
        // Outermost on purpose: serving metrics must observe the final status of every response,
        // including the ones produced by the rate-limit, authless-guard and CORS layers rather
        // than by a route handler. `Router::layer` still runs after routing, so `MatchedPath` is
        // available and `route` stays a bounded template label.
        .layer(axum::middleware::from_fn(http_metrics::record_http_metrics));

    match ui_asset_mode() {
        UiAssetMode::Filesystem(dist_dir) => {
            if Disk::process().follow(dist_dir).await.exists() == Some(true) {
                tracing::info!(path = %dist_dir.display(), "serving web UI from filesystem path");
            } else {
                tracing::warn!(
                    path = %dist_dir.display(),
                    "configured web UI path does not exist; serving fallback root notice"
                );
            }
        }
        UiAssetMode::Embedded => {
            tracing::info!("serving web UI from embedded assets bundled into this binary");
        }
        UiAssetMode::Fallback => {
            tracing::warn!("no web UI assets found; serving fallback root notice");
        }
    }

    Ok(app)
}

/// The image proxy route. Title posters and episode stills reach the client
/// through it, so a title whose library has overlays enabled gets its
/// rendered poster here, and an episode in a library with the episode switch
/// on gets its stored master; everything else is proxied unchanged.
#[derive(Clone)]
struct MediaImageRouteState {
    runtime: Arc<ImageProxyRuntime>,
    app: AppUseCase,
}

async fn media_image_route_handler(
    State(state): State<MediaImageRouteState>,
    headers: HeaderMap,
    path: AxumPath<(String, String)>,
) -> Response {
    let AxumPath((token, variant)) = &path;
    // Overlays change when media does, so unlike proxied originals they are
    // revalidated on every load: an unchanged poster costs a 304, answered
    // from its ETag without reading the image.
    match state
        .app
        .poster_overlay_image_for_media_token(token, variant, |etag| {
            title_image_not_modified(etag, None, &headers)
        })
        .await
    {
        Ok(PosterOverlayImageRead::Answered(response)) => return response,
        Ok(PosterOverlayImageRead::Image(image)) => {
            return title_image_response(
                image.bytes,
                image.content_type,
                &image.etag,
                None,
                &headers,
            );
        }
        Ok(PosterOverlayImageRead::Original) => {}
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to read poster overlay or episode master; serving the proxied image"
            );
        }
    }
    image_proxy_handler(State(state.runtime), headers, path).await
}

async fn image_proxy_handler(
    State(runtime): State<Arc<ImageProxyRuntime>>,
    headers: HeaderMap,
    AxumPath((token, variant)): AxumPath<(String, String)>,
) -> Response {
    match runtime.answer(&token, &variant).await {
        Some(ImageProxyAnswer::Image(blob)) => image_proxy_response(&headers, Some(blob)),
        Some(ImageProxyAnswer::Upstream(url)) => image_proxy_redirect(&url),
        None => image_proxy_response(&headers, None),
    }
}

/// Sends the browser to the image's host while the proxy caches a copy. The
/// redirect itself is never stored, so a later load gets the proxy's copy;
/// the host's image is cached by the browser under the host's own rules.
fn image_proxy_redirect(url: &str) -> Response {
    let Ok(location) = HeaderValue::from_str(url) else {
        return image_proxy_response(&HeaderMap::new(), None);
    };
    let mut response = StatusCode::FOUND.into_response();
    let headers = response.headers_mut();
    headers.insert(header::LOCATION, location);
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    response
}

fn image_proxy_response(headers: &HeaderMap, blob: Option<ImageProxyBlob>) -> Response {
    let Some(blob) = blob else {
        let mut response = StatusCode::NOT_FOUND.into_response();
        response.headers_mut().insert(
            header::CACHE_CONTROL,
            HeaderValue::from_static("public, max-age=60"),
        );
        return response;
    };
    let bare_etag = blob.etag.trim_matches('"');
    let cache_control = HeaderValue::from_static("public, max-age=86400, must-revalidate");
    if headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| if_none_match_matches(value, &blob.etag, bare_etag))
    {
        let mut response = StatusCode::NOT_MODIFIED.into_response();
        let headers = response.headers_mut();
        if let Ok(value) = HeaderValue::from_str(&blob.etag) {
            headers.insert(header::ETAG, value);
        }
        headers.insert(header::CACHE_CONTROL, cache_control);
        return response;
    }

    let body_len = blob.bytes.len();
    let mut response = blob.bytes.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(blob.content_type.content_type()) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    if let Ok(value) = HeaderValue::from_str(&body_len.to_string()) {
        headers.insert(header::CONTENT_LENGTH, value);
    }
    if let Ok(value) = HeaderValue::from_str(&blob.etag) {
        headers.insert(header::ETAG, value);
    }
    headers.insert(header::CACHE_CONTROL, cache_control);
    response
}

/// Overlay engine and store. Overlays stay off, and posters are served
/// unchanged, if the render pool cannot start.
fn build_poster_overlays(
    datastore: scryer_infrastructure_sql::runtime::StoreDatastore,
    media_server_connections: Arc<dyn scryer_application::MediaServerConnectionRepository>,
    data_dir: &std::path::Path,
) -> Option<AppPosterOverlayServices> {
    match OverlayEngine::with_http_fetch(data_dir) {
        Ok(engine) => Some(
            AppPosterOverlayServices::new(
                Arc::new(PosterOverlayStore::new(datastore)),
                Arc::new(engine),
            )
            .with_episode_masters(Arc::new(EpisodeMasterEngine::with_http_fetch(data_dir)))
            .with_plex(
                media_server_connections.clone(),
                Arc::new(
                    scryer_infrastructure_identity::media_server_posters::HttpPlexPosterClient::new(
                    ),
                ),
            )
            .with_jellyfin(
                media_server_connections,
                Arc::new(
                    scryer_infrastructure_identity::jellyfin_posters::HttpJellyfinPosterClient::new(
                    ),
                ),
            ),
        ),
        Err(error) => {
            tracing::warn!(%error, "poster overlays are unavailable");
            None
        }
    }
}

/// Poster overlays and the stored images share one route: a title whose
/// library has overlays enabled gets its rendered poster, everything else
/// falls through to the stored image unchanged.
#[derive(Clone)]
struct TitleImageRouteState {
    images: Arc<dyn TitleImageRepository>,
    app: AppUseCase,
}

async fn title_image_route_handler(
    State(state): State<TitleImageRouteState>,
    query: Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
    path: AxumPath<(String, String, String)>,
) -> Response {
    let AxumPath((title_id, kind, variant)) = &path;
    if TitleImageKind::parse(kind) == Some(TitleImageKind::Poster) {
        let version = query.get("v").map(String::as_str);
        // A revalidation of the current overlay is answered from its ETag,
        // without reading the image.
        match state
            .app
            .poster_overlay_image(title_id, variant, |etag| {
                title_image_not_modified(etag, version, &headers)
            })
            .await
        {
            Ok(PosterOverlayImageRead::Answered(response)) => return response,
            Ok(PosterOverlayImageRead::Image(image)) => {
                return title_image_response(
                    image.bytes,
                    image.content_type,
                    &image.etag,
                    version,
                    &headers,
                );
            }
            Ok(PosterOverlayImageRead::Original) => {}
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title_id,
                    "failed to read poster overlay; serving the stored poster"
                );
            }
        }
    }
    title_image_handler(State(state.images), query, headers, path).await
}

async fn title_image_handler(
    State(repository): State<Arc<dyn TitleImageRepository>>,
    Query(query): Query<std::collections::HashMap<String, String>>,
    headers: HeaderMap,
    AxumPath((title_id, kind, variant)): AxumPath<(String, String, String)>,
) -> Response {
    let Some(kind) = TitleImageKind::parse(&kind) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let blob = match repository
        .get_title_image_blob(&title_id, kind, &variant)
        .await
    {
        Ok(Some(blob)) => blob,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::warn!(
                error = %error,
                title_id = %title_id,
                kind = kind.as_str(),
                variant = %variant,
                "failed to serve title image"
            );
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    title_image_response(
        blob.bytes,
        &blob.content_type,
        &blob.etag,
        query.get("v").map(String::as_str),
        &headers,
    )
}

pub(crate) fn title_image_response(
    bytes: Vec<u8>,
    content_type: &str,
    raw_etag: &str,
    query_version: Option<&str>,
    request_headers: &HeaderMap,
) -> Response {
    if let Some(response) = title_image_not_modified(raw_etag, query_version, request_headers) {
        return response;
    }
    let etag = title_image_digest_value(raw_etag).to_string();
    let quoted_etag = format!("\"{etag}\"");
    let cache_control = title_image_cache_control(&etag, query_version);

    let body_len = bytes.len();
    let mut response = bytes.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(content_type) {
        headers.insert(header::CONTENT_TYPE, value);
    }
    if let Ok(value) = HeaderValue::from_str(&body_len.to_string()) {
        headers.insert(header::CONTENT_LENGTH, value);
    }
    if let Ok(value) = HeaderValue::from_str(&quoted_etag) {
        headers.insert(header::ETAG, value);
    }
    headers.insert(header::CACHE_CONTROL, cache_control);
    response
}

/// The 304 for a request whose If-None-Match names this image's ETag.
pub(crate) fn title_image_not_modified(
    raw_etag: &str,
    query_version: Option<&str>,
    request_headers: &HeaderMap,
) -> Option<Response> {
    let etag = title_image_digest_value(raw_etag);
    let quoted_etag = format!("\"{etag}\"");
    if !request_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| if_none_match_matches(value, &quoted_etag, etag))
    {
        return None;
    }
    let mut response = StatusCode::NOT_MODIFIED.into_response();
    let headers = response.headers_mut();
    if let Ok(value) = HeaderValue::from_str(&quoted_etag) {
        headers.insert(header::ETAG, value);
    }
    headers.insert(
        header::CACHE_CONTROL,
        title_image_cache_control(etag, query_version),
    );
    Some(response)
}

fn title_image_cache_control(etag: &str, query_version: Option<&str>) -> HeaderValue {
    let expected_version = title_image_version_from_etag(etag);
    if query_version.is_some_and(|version| version == expected_version.as_str()) {
        HeaderValue::from_static("public, max-age=31536000, immutable")
    } else {
        HeaderValue::from_static("public, max-age=0, must-revalidate")
    }
}

fn title_image_version_from_etag(etag: &str) -> String {
    title_image_digest_value(etag).chars().take(16).collect()
}

fn title_image_digest_value(value: &str) -> &str {
    value
        .split_once(':')
        .map(|(_, digest)| digest)
        .unwrap_or(value)
}

fn if_none_match_matches(raw_header: &str, quoted_etag: &str, bare_etag: &str) -> bool {
    raw_header.split(',').map(str::trim).any(|candidate| {
        candidate == "*"
            || candidate == quoted_etag
            || candidate == bare_etag
            || candidate
                .strip_prefix("W/")
                .is_some_and(|weak| weak == quoted_etag || weak == bare_etag)
    })
}

/// ValidateOnly mode: check for pending migrations and exit.
async fn run_validate_only(config: DatastoreConfig) {
    tracing::info!(
        engine = config.engine.as_str(),
        config_source = config.source.as_str(),
        database_url = config.safe_database_url(),
        "validating datastore"
    );
    match validate_datastore(config).await {
        Ok(_) => {}
        Err(error) => {
            let message = error.to_string();
            if let Some(pending) = extract_pending_migration_ids(&message) {
                for migration_id in pending {
                    eprintln!("{migration_id}");
                }
            } else {
                eprintln!("{error}");
            }
            std::process::exit(1);
        }
    }
}

async fn flush_upstream_scheduler_after_shutdown<F, Fut, E>(token: CancellationToken, flush: F)
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = Result<(), E>>,
    E: std::fmt::Display,
{
    token.cancelled().await;
    match flush().await {
        Ok(()) => tracing::debug!("flushed upstream scheduler state during shutdown"),
        Err(error) => {
            tracing::warn!(%error, "failed to flush upstream scheduler state during shutdown")
        }
    }
}

async fn shutdown_signal(
    token: CancellationToken,
    restore: Arc<scryer_application::RestoreCoordinator>,
    tray_input: tray_commands::TrayInput,
    listener_notice: tray_commands::ListenerNotice,
) {
    tray_input.listen(token.clone());
    let ctrl_c = tokio::signal::ctrl_c();

    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("failed to install SIGTERM handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            tracing::info!("received SIGINT, shutting down");
        }
        _ = terminate => {
            tracing::info!("received SIGTERM, shutting down");
        }
        _ = token.cancelled() => {}
    }
    token.cancel();
    // Before the listener closes, so whatever takes the address next is not
    // taken for this server.
    listener_notice.closing().await;

    // Restore cancellation may need longer than ordinary shutdown to finish
    // blocking I/O or rollback. Its worker, not a transport timer, owns that wait.
    restore.drain_for_shutdown().await;

    // Hard exit if graceful shutdown takes too long.
    tokio::spawn(async {
        tokio::time::sleep(std::time::Duration::from_secs(10)).await;
        tracing::warn!("graceful shutdown timed out, forcing exit");
        std::process::exit(0);
    });
}

/// Extract `--data-dir <path>` or `--data-dir=<path>` from the arg list,
/// removing those elements so the remaining args are clean for subcommand dispatch.
fn extract_data_dir(args: &mut Vec<String>) -> Result<Option<PathBuf>, String> {
    extract_path_arg(args, "--data-dir")
}

/// Extract `--log-file <path>` or `--log-file=<path>` from the arg list,
/// removing those elements so the remaining args are clean for subcommand dispatch.
fn extract_log_file(args: &mut Vec<String>) -> Result<Option<PathBuf>, String> {
    extract_path_arg(args, "--log-file")
}

/// Extract `--port <n>` or `--port=<n>`: the port a saved or default listening
/// host is served on. `SCRYER_BIND` still sets the whole address when present.
fn extract_port(args: &mut Vec<String>) -> Result<Option<u16>, String> {
    let Some(raw) = extract_path_arg(args, "--port")? else {
        return Ok(None);
    };
    let raw = raw.to_string_lossy();
    match raw.trim().parse::<u16>() {
        Ok(port) if port != 0 => Ok(Some(port)),
        _ => Err(format!(
            "--port requires a port number from 1 to 65535, not {raw:?}"
        )),
    }
}

fn extract_path_arg(args: &mut Vec<String>, flag: &str) -> Result<Option<PathBuf>, String> {
    let mut i = 1; // skip binary name
    let equals_flag = format!("{flag}=");
    while i < args.len() {
        if args[i] == flag {
            args.remove(i);
            if i < args.len() {
                if is_startup_arg_token(&args[i]) {
                    return Err(format!("{flag} requires a path argument"));
                }
                return Ok(Some(PathBuf::from(args.remove(i))));
            }
            return Err(format!("{flag} requires a path argument"));
        } else if let Some(value) = args[i].strip_prefix(&equals_flag) {
            if value.is_empty() {
                return Err(format!("{flag} requires a path argument"));
            }
            let path = PathBuf::from(value);
            args.remove(i);
            return Ok(Some(path));
        } else {
            i += 1;
        }
    }
    Ok(None)
}

fn is_startup_arg_token(value: &str) -> bool {
    matches!(
        value,
        "--data-dir" | "--log-file" | "--port" | "--generate-key" | "--version" | "-V" | "init"
    ) || value.starts_with("--data-dir=")
        || value.starts_with("--log-file=")
        || value.starts_with("--port=")
}

/// Resolve the data directory from CLI flag or platform default.
///
/// Priority: `--data-dir` flag > platform default via `directories` crate.
/// The env var `SCRYER_DB_PATH` can still override the *database path* specifically,
/// but the data directory itself is resolved here.
fn resolve_data_dir(cli_override: Option<&Path>) -> PathBuf {
    if let Some(dir) = cli_override {
        return dir.to_path_buf();
    }
    directories::ProjectDirs::from("", "", "scryer")
        .map(|p| p.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

fn desktop_credential_namespace(data_dir: &Path) -> Option<&'static str> {
    #[cfg(windows)]
    {
        let profile_name = data_dir.file_name()?.to_string_lossy();
        let vendor_name = data_dir.parent()?.file_name()?.to_string_lossy();
        if profile_name.eq_ignore_ascii_case("Scryer")
            && vendor_name.eq_ignore_ascii_case("ScryerMedia")
        {
            return Some("ScryerMedia.Scryer.Desktop.v1");
        }
    }

    #[cfg(not(windows))]
    let _ = data_dir;

    None
}

/// Resolve the private native-code cache independently from the persistent
/// database directory. On Windows the database remains in Roaming AppData for
/// backward compatibility, while Wasmtime artifacts stay in Local AppData so
/// they never roam between incompatible machines. Explicit `--data-dir`
/// instances keep their cache below that directory on every platform.
fn resolve_wasmtime_cache_dir(data_dir_override: Option<&Path>, data_dir: &Path) -> PathBuf {
    if data_dir_override.is_some() {
        return data_dir.join("cache").join("wasmtime");
    }

    #[cfg(windows)]
    {
        if let Some(project_dirs) = directories::ProjectDirs::from("", "", "scryer") {
            return project_dirs.data_local_dir().join("cache").join("wasmtime");
        }
    }

    data_dir.join("cache").join("wasmtime")
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ResolvedLogFileConfig {
    path: PathBuf,
    explicit: bool,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum LogFormat {
    Json,
    Text,
}

fn resolve_log_format(value: Option<&str>) -> LogFormat {
    match value.unwrap_or("json").trim().to_ascii_lowercase().as_str() {
        "json" => LogFormat::Json,
        "text" => LogFormat::Text,
        _ => LogFormat::Json,
    }
}

fn invalid_log_format(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !matches!(value.trim().to_ascii_lowercase().as_str(), "json" | "text"))
}

fn resolve_log_file_config(
    cli_override: Option<&Path>,
    env_override: Option<&str>,
    data_dir: &Path,
    default_path: Option<PathBuf>,
) -> Option<ResolvedLogFileConfig> {
    if let Some(path) = cli_override {
        return Some(ResolvedLogFileConfig {
            path: resolve_explicit_log_file_path(path, data_dir),
            explicit: true,
        });
    }

    if let Some(path) = env_override {
        return Some(ResolvedLogFileConfig {
            path: resolve_explicit_log_file_path(Path::new(path), data_dir),
            explicit: true,
        });
    }

    default_path.map(|path| ResolvedLogFileConfig {
        path,
        explicit: false,
    })
}

fn resolve_explicit_log_file_path(path: &Path, data_dir: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        data_dir.join(path)
    }
}

fn default_windows_log_file_path() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        directories::BaseDirs::new().map(|dirs| {
            dirs.data_local_dir()
                .join("scryer")
                .join("logs")
                .join("scryer.log")
        })
    }

    #[cfg(not(windows))]
    {
        None
    }
}

fn load_startup_environment() -> Result<(), String> {
    let mut args: Vec<String> = std::env::args().collect();
    let data_dir = extract_data_dir(&mut args)?;
    extract_log_file(&mut args)?;
    extract_port(&mut args)?;
    // Subcommands have their own configuration. The desktop supervisor parses
    // only its profile file and supplies the fully validated child environment.
    if args.len() != 1 || std::env::var("SCRYER_TRAY_SUPERVISED").as_deref() == Ok("1") {
        return Ok(());
    }
    let profile = resolve_data_dir(data_dir.as_deref());
    let mut candidates = vec![
        PathBuf::from("crates/scryer/.env"),
        PathBuf::from(".env"),
        profile.join(".env"),
    ];
    let disk = Disk::process();
    let exists = |path: &Path| disk.follow_blocking(path).exists() == Some(true);
    if !candidates.iter().any(|path| exists(path)) {
        for parent in std::env::current_dir()
            .map_err(|_| "cannot resolve working directory")?
            .ancestors()
            .skip(1)
        {
            let candidate = parent.join(".env");
            if exists(&candidate) {
                candidates.push(candidate);
                break;
            }
        }
    }
    let mut configured = std::collections::BTreeMap::new();
    for path in candidates {
        let values = if configured.is_empty() {
            environment_file::read(&path)?
        } else {
            environment_file::read_with_context(&path, &configured)?
        };
        for (name, value) in values {
            configured.entry(name).or_insert(value);
        }
    }
    for (name, value) in configured {
        if std::env::var_os(&name).is_none() {
            // SAFETY: main calls this before creating the async runtime or
            // starting application threads. Parsing has completed successfully.
            unsafe {
                std::env::set_var(name, value);
            }
        }
    }
    Ok(())
}

/// Open the user's default browser when running natively (not in Docker).
/// Controlled by `SCRYER_OPEN_BROWSER` env var: "false" disables, default is auto-detect.
fn maybe_open_browser(url: &str) {
    // Respect explicit opt-out.
    if let Ok(val) = std::env::var("SCRYER_OPEN_BROWSER")
        && matches!(
            val.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "no" | "off"
        )
    {
        return;
    }
    // Skip in containers (Docker sets /.dockerenv).
    if Disk::process()
        .follow_blocking(Path::new("/.dockerenv"))
        .exists()
        == Some(true)
    {
        return;
    }
    if let Err(err) = open::that(url) {
        tracing::debug!(error = %err, "could not open browser");
    }
}

pub(crate) fn normalize_env_option(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn comma_separated_env_has_entries(value: &str) -> bool {
    value.split(',').any(|entry| !entry.trim().is_empty())
}

/// The passkey relying party selected at startup, before the runtime is built.
#[derive(Debug, PartialEq, Eq)]
enum WebauthnRelyingPartySelection {
    /// Both variables are set; they win exactly as written.
    Environment { rp_id: String, rp_origin: String },
    /// Both variables are unset and the public URL implies a usable party.
    PublicUrl { rp_id: String, rp_origin: Url },
    /// Only one variable is set, which disables passkeys.
    Incomplete,
    /// Nothing configures passkeys.
    Disabled,
}

fn select_webauthn_relying_party(
    rp_id: Option<String>,
    rp_origin: Option<String>,
    public_url: Option<&Url>,
) -> WebauthnRelyingPartySelection {
    match (rp_id, rp_origin) {
        (Some(rp_id), Some(rp_origin)) => {
            WebauthnRelyingPartySelection::Environment { rp_id, rp_origin }
        }
        (Some(_), None) | (None, Some(_)) => WebauthnRelyingPartySelection::Incomplete,
        (None, None) => public_url
            .and_then(scryer_application::public_url::passkey_relying_party_from_public_url)
            .map_or(
                WebauthnRelyingPartySelection::Disabled,
                |(rp_id, rp_origin)| WebauthnRelyingPartySelection::PublicUrl { rp_id, rp_origin },
            ),
    }
}

/// Build the passkey runtime once at startup. Explicit WebAuthn variables win;
/// when both are unset, a public URL with a domain over https (or localhost)
/// supplies the relying party. A later public URL change applies on restart.
fn build_webauthn_runtime(
    public_url: Option<&Url>,
) -> (
    Option<Arc<scryer_media_auth::passkey::Webauthn>>,
    scryer_application::public_url::PasskeyRelyingPartySource,
    Option<(String, String)>,
) {
    use scryer_application::public_url::PasskeyRelyingPartySource;
    let rp_name =
        normalize_env_option("SCRYER_WEBAUTHN_RP_NAME").unwrap_or_else(|| "Scryer".to_string());
    let selection = select_webauthn_relying_party(
        normalize_env_option("SCRYER_WEBAUTHN_RP_ID"),
        normalize_env_option("SCRYER_WEBAUTHN_RP_ORIGIN"),
        public_url,
    );
    let (rp_id, origin, source) = match selection {
        WebauthnRelyingPartySelection::Environment { rp_id, rp_origin } => {
            match Url::parse(&rp_origin) {
                Ok(origin) => (rp_id, origin, PasskeyRelyingPartySource::Environment),
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        "disabling passkeys because SCRYER_WEBAUTHN_RP_ORIGIN is invalid"
                    );
                    return (None, PasskeyRelyingPartySource::None, None);
                }
            }
        }
        WebauthnRelyingPartySelection::PublicUrl { rp_id, rp_origin } => {
            (rp_id, rp_origin, PasskeyRelyingPartySource::PublicUrl)
        }
        WebauthnRelyingPartySelection::Incomplete => {
            tracing::warn!(
                "disabling passkeys because SCRYER_WEBAUTHN_RP_ID and SCRYER_WEBAUTHN_RP_ORIGIN must both be set"
            );
            return (None, PasskeyRelyingPartySource::None, None);
        }
        WebauthnRelyingPartySelection::Disabled => {
            return (None, PasskeyRelyingPartySource::None, None);
        }
    };

    let builder = match WebauthnBuilder::new(&rp_id, &origin) {
        Ok(builder) => builder,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "disabling passkeys because the WebAuthn RP config is invalid"
            );
            return (None, PasskeyRelyingPartySource::None, None);
        }
    }
    .rp_name(&rp_name);

    match builder.build() {
        Ok(runtime) => {
            if source == PasskeyRelyingPartySource::PublicUrl {
                tracing::info!(rp_id = %rp_id, "passkey relying party derived from the public URL");
            }
            let rp_origin = origin.origin().ascii_serialization();
            (Some(Arc::new(runtime)), source, Some((rp_id, rp_origin)))
        }
        Err(error) => {
            tracing::warn!(
                error = %error,
                "disabling passkeys because the WebAuthn runtime could not be built"
            );
            (None, PasskeyRelyingPartySource::None, None)
        }
    }
}

async fn load_or_create_persistent_jwt_signing_salt(data_dir: &Path) -> std::io::Result<String> {
    use aws_lc_rs::rand::{SecureRandom, SystemRandom};
    use tokio::io::AsyncWriteExt;

    let disk = Disk::process();
    disk.create_dir(data_dir, Parents::Create).await?;
    let path = data_dir.join("jwt-signing-secret");
    if let Some(existing) = disk.read_to_string(&path).await.if_present()? {
        let existing = existing.trim();
        if !existing.is_empty() {
            return Ok(existing.to_string());
        }
    }

    let rng = SystemRandom::new();
    let mut bytes = [0_u8; 32];
    rng.fill(&mut bytes)
        .map_err(|_| std::io::Error::other("failed to generate JWT signing secret"))?;
    let secret = format!("scryer-jwt-v1-{}", hex_bytes(&bytes));

    match disk.open(&path, Open::create_new()).await {
        Ok(mut file) => {
            file.write_all(secret.as_bytes()).await?;
            file.write_all(b"\n").await?;
            file.flush().await?;
            Ok(secret)
        }
        Err(error) if error.reason() == reason::DISK_DESTINATION_EXISTS => {
            let existing = disk.read_to_string(&path).await?;
            let existing = existing.trim();
            if existing.is_empty() {
                Err(std::io::Error::other("JWT signing secret file is empty"))
            } else {
                Ok(existing.to_string())
            }
        }
        Err(error) => Err(error.into()),
    }
}

fn hex_bytes(bytes: &[u8]) -> String {
    let mut encoded = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(&mut encoded, "{byte:02x}");
    }
    encoded
}

/// Whether the host turned transcoding off with
/// `SCRYER_DISABLE_TRANSCODING`, read once at startup. Logs the outcome when
/// transcoding is off.
fn transcoding_disabled_from_env() -> bool {
    let env = scryer_application::transcoding::availability::DISABLE_TRANSCODING_ENV;
    let raw = normalize_env_option(env);
    let resolved = resolve_transcoding_disabled(raw.as_deref());
    if resolved.unrecognised {
        tracing::warn!(
            value = raw.as_deref().unwrap_or_default(),
            "{env} is neither true nor false; transcoding is turned off"
        );
    }
    if resolved.disabled {
        tracing::info!(
            "transcoding is turned off by {env}; no transcoding work runs and nothing in Scryer turns it back on"
        );
    }
    resolved.disabled
}

/// How a `SCRYER_DISABLE_TRANSCODING` value reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct TranscodingSwitch {
    disabled: bool,
    /// The value was neither true nor false; it turns transcoding off.
    unrecognised: bool,
}

/// Unset, empty or false leaves transcoding on; true turns it off, and so
/// does any other value, with a warning.
fn resolve_transcoding_disabled(raw: Option<&str>) -> TranscodingSwitch {
    let raw = raw.map(str::trim).filter(|raw| !raw.is_empty());
    match raw.map(parse_env_bool_value) {
        None | Some(Some(false)) => TranscodingSwitch {
            disabled: false,
            unrecognised: false,
        },
        Some(Some(true)) => TranscodingSwitch {
            disabled: true,
            unrecognised: false,
        },
        Some(None) => TranscodingSwitch {
            disabled: true,
            unrecognised: true,
        },
    }
}

fn parse_env_bool_value(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "y" | "on" => Some(true),
        "0" | "false" | "no" | "n" | "off" => Some(false),
        _ => None,
    }
}

fn validate_unauthenticated_public_access_allowlist_config(
    allowlist_env_configured: bool,
    allowlist_has_valid_entries: bool,
) -> Result<(), String> {
    if allowlist_env_configured && !allowlist_has_valid_entries {
        return Err(format!(
            "{UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV} is set but contains no valid IP, CIDR, or DNS entries; fix the allowlist or unset it"
        ));
    }
    Ok(())
}

fn resolve_development_mode_from_env() -> Result<bool, String> {
    resolve_development_mode(
        normalize_env_option(DEVELOPMENT_MODE_ENV).as_deref(),
        !cfg!(debug_assertions),
    )
}

fn resolve_development_mode(raw: Option<&str>, release_build: bool) -> Result<bool, String> {
    let Some(raw) = raw else {
        return Ok(false);
    };
    let enabled = parse_env_bool_value(raw)
        .ok_or_else(|| format!("expected a boolean value, received {:?}", raw.trim()))?;
    if enabled && release_build {
        return Err("development mode is unavailable in release builds".to_string());
    }
    Ok(enabled)
}

fn validate_authless_runtime_config(
    release_build: bool,
    development_mode: bool,
    auth_mode: &AuthModeConfig,
    allowlist_env_configured: bool,
) -> Result<(), String> {
    if release_build {
        if auth_mode.used_legacy_dev_auto_login {
            return Err(
                "SCRYER_DEV_AUTO_LOGIN is unavailable in release builds; use authenticated sessions"
                    .to_string(),
            );
        }
        if auth_mode.allow_unauthenticated_public_access {
            return Err(format!(
                "{ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV}=true is unavailable in release builds"
            ));
        }
        if allowlist_env_configured {
            return Err(format!(
                "{UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV} is unavailable in release builds"
            ));
        }
        if development_mode {
            return Err("development mode is unavailable in release builds".to_string());
        }
        return Ok(());
    }

    if !development_mode
        && (auth_mode.used_legacy_dev_auto_login
            || auth_mode.allow_unauthenticated_public_access
            || allowlist_env_configured)
    {
        return Err(format!(
            "{DEVELOPMENT_MODE_ENV}=true is required for development authless access overrides"
        ));
    }
    Ok(())
}

/// Resolve the listening address before anything binds: `SCRYER_BIND`, then
/// the saved host, then loopback. An invalid `SCRYER_BIND` stops startup; a
/// saved value that cannot be used never does.
async fn resolve_startup_bind(
    datastore_config: &DatastoreConfig,
    port: Option<u16>,
) -> scryer_application::network_bind::BindResolution {
    use scryer_application::network_bind;
    let environment = normalize_env_option(network_bind::BIND_ENV);
    let saved = if environment.is_some() {
        Ok(None)
    } else {
        scryer_infrastructure_runtime::read_saved_bind_host(datastore_config).await
    };
    let resolution = network_bind::resolve_bind(
        environment.as_deref(),
        saved.as_ref().map(Option::as_deref).map_err(String::as_str),
        port,
    )
    .unwrap_or_else(|error| {
        tracing::error!("{error}");
        std::process::exit(1);
    });
    if environment.is_some() && port.is_some() {
        tracing::info!("--port is ignored because SCRYER_BIND sets the whole listening address");
    }
    if let Some(fallback) = &resolution.fallback {
        tracing::warn!(
            code = fallback.code.code(),
            detail = %fallback.detail,
            address = %resolution.address,
            "the saved listening address cannot be used; using the default"
        );
    }
    resolution
}

/// Whether a listener on `ip` is the one a connection to `127.0.0.1` reaches.
/// Windows gives an IPv6 listener IPv6 callers only.
fn answers_on_loopback(ip: std::net::IpAddr) -> bool {
    ip == std::net::Ipv4Addr::LOCALHOST
        || ip == std::net::Ipv4Addr::UNSPECIFIED
        || (cfg!(not(windows)) && ip.is_unspecified())
}

/// Bind the listener. A configured address this host cannot listen on must
/// not cost the operator the process, because the UI it serves is where the
/// address is fixed: loopback on the same port is tried instead and the
/// deviation is reported. A loopback failure stays fatal.
async fn bind_listener(
    desired: SocketAddr,
) -> io::Result<(
    TcpListener,
    Option<scryer_application::network_bind::BindFallback>,
)> {
    use scryer_application::network_bind;
    let error = match TcpListener::bind(desired).await {
        Ok(listener) => return Ok((listener, None)),
        Err(error) => error,
    };
    let Some(fallback) = network_bind::fallback_address(desired) else {
        return Err(io::Error::new(
            error.kind(),
            format!("could not listen on {desired}: {error}; is another program using this port?"),
        ));
    };
    tracing::warn!(
        %desired,
        %error,
        %fallback,
        "the configured listening address is not usable on this host; falling back to loopback"
    );
    let listener = TcpListener::bind(fallback).await.map_err(|fallback_error| {
        io::Error::new(
            fallback_error.kind(),
            format!(
                "could not listen on {fallback} after {desired} failed: {fallback_error}; is another program using this port?"
            ),
        )
    })?;
    Ok((
        listener,
        Some(network_bind::BindFallback {
            code: scryer_application::NetworkReason::BindFallbackUnbindable,
            attempted: Some(desired),
            detail: error.to_string(),
        }),
    ))
}

fn warn_about_deprecated_public_authless_release_bind(
    release_build: bool,
    bind: &str,
    effective_form_login_enabled: bool,
) {
    if should_warn_about_public_authless_release_bind(
        release_build,
        bind,
        effective_form_login_enabled,
    ) {
        tracing::warn!(
            bind,
            "authless browser access on a non-loopback bind is deprecated and will be disabled in a future release; set SCRYER_BIND to a loopback address and place any reverse proxy in front of it, or enable authentication"
        );
    }
}

fn should_warn_about_public_authless_release_bind(
    release_build: bool,
    bind: &str,
    effective_form_login_enabled: bool,
) -> bool {
    release_build
        && !effective_form_login_enabled
        && bind
            .parse::<SocketAddr>()
            .is_ok_and(|addr| !addr.ip().is_loopback())
}

fn resolve_auth_mode(
    auth_enabled_raw: Option<&str>,
    legacy_dev_auto_login_raw: Option<&str>,
    recovery_admin_password_raw: Option<&str>,
    allow_unauthenticated_public_access_raw: Option<&str>,
) -> Result<AuthModeConfig, String> {
    let used_legacy_dev_auto_login = matches!(
        legacy_dev_auto_login_raw.and_then(parse_env_bool_value),
        Some(true)
    );
    let allow_unauthenticated_public_access = matches!(
        allow_unauthenticated_public_access_raw.and_then(parse_env_bool_value),
        Some(true)
    );

    if recovery_admin_password_raw
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
    {
        if allow_unauthenticated_public_access {
            return Err(format!(
                "{ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV}=true cannot be used with {RECOVERY_ADMIN_PASSWORD_ENV}; recovery mode is private/local only"
            ));
        }
        return Ok(AuthModeConfig {
            env_override_form_login_enabled: Some(true),
            env_override_description: Some(format!("{RECOVERY_ADMIN_PASSWORD_ENV}=set")),
            used_legacy_dev_auto_login: false,
            recovery_admin_password_set: true,
            allow_unauthenticated_public_access: false,
        });
    }

    if let Some(auth_enabled) = auth_enabled_raw.and_then(parse_env_bool_value) {
        return Ok(AuthModeConfig {
            env_override_form_login_enabled: Some(auth_enabled),
            env_override_description: Some(format!("SCRYER_AUTH_ENABLED={auth_enabled}")),
            used_legacy_dev_auto_login: false,
            recovery_admin_password_set: false,
            allow_unauthenticated_public_access,
        });
    }

    Ok(AuthModeConfig {
        env_override_form_login_enabled: used_legacy_dev_auto_login.then_some(false),
        env_override_description: used_legacy_dev_auto_login
            .then_some("SCRYER_DEV_AUTO_LOGIN=true".to_string()),
        used_legacy_dev_auto_login,
        recovery_admin_password_set: false,
        allow_unauthenticated_public_access,
    })
}

fn resolve_auth_mode_from_env(bootstrap_active: bool) -> Result<AuthModeConfig, String> {
    resolve_bootstrap_auth_mode(
        bootstrap_active,
        normalize_env_option("SCRYER_AUTH_ENABLED").as_deref(),
        normalize_env_option("SCRYER_DEV_AUTO_LOGIN").as_deref(),
        normalize_env_option(RECOVERY_ADMIN_PASSWORD_ENV).as_deref(),
        normalize_env_option(ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV).as_deref(),
    )
}

fn resolve_bootstrap_auth_mode(
    bootstrap_active: bool,
    auth_enabled: Option<&str>,
    auto_login: Option<&str>,
    recovery_password: Option<&str>,
    public_access: Option<&str>,
) -> Result<AuthModeConfig, String> {
    let mut mode = resolve_auth_mode(auth_enabled, auto_login, recovery_password, public_access)?;
    if bootstrap_active {
        for (name, value) in [
            ("SCRYER_AUTH_ENABLED", auth_enabled),
            ("SCRYER_DEV_AUTO_LOGIN", auto_login),
            (ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV, public_access),
        ] {
            if value.is_some_and(|value| parse_env_bool_value(value).is_none()) {
                return Err(format!("{name} must be a valid boolean"));
            }
        }
        if mode.env_override_form_login_enabled == Some(false)
            || auto_login.and_then(parse_env_bool_value) == Some(true)
            || mode.allow_unauthenticated_public_access
            || mode.recovery_active()
        {
            return Err("administrator bootstrap settings cannot be combined with disabled authentication, SCRYER_DEV_AUTO_LOGIN=true, unauthenticated public access, or recovery credentials; remove the conflicting settings before restarting".into());
        }
        mode.env_override_form_login_enabled = Some(true);
        mode.env_override_description =
            Some("administrator bootstrap environment settings are active".into());
    }
    Ok(mode)
}

async fn read_saved_public_url(settings_store: Arc<SettingsStore>) -> Option<String> {
    match settings_store
        .get_setting_with_defaults(
            SETTINGS_SCOPE_SYSTEM,
            scryer_application::public_url::PUBLIC_URL_KEY,
            None,
        )
        .await
    {
        Ok(Some(record)) => parse_optional_setting_string(&record.effective_value_json),
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(error = %error, "failed to read the saved public URL");
            None
        }
    }
}

fn parse_optional_setting_string(value_json: &str) -> Option<String> {
    scryer_codec::json::from_str::<Option<String>>(value_json)
        .ok()
        .flatten()
        .or_else(|| scryer_codec::json::from_str::<String>(value_json).ok())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn read_post_upgrade_auto_backup_pending_version(
    settings_store: Arc<SettingsStore>,
) -> Option<String> {
    match settings_store
        .get_setting_with_defaults(
            SETTINGS_SCOPE_SYSTEM,
            AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY,
            None,
        )
        .await
    {
        Ok(Some(record)) => parse_optional_setting_string(&record.effective_value_json),
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to read post-upgrade automatic backup marker"
            );
            None
        }
    }
}

async fn record_post_upgrade_auto_backup_pending_if_needed(
    settings_store: Arc<SettingsStore>,
    lifecycle: &VersionLifecycle,
) {
    if !matches!(lifecycle, VersionLifecycle::Upgraded { .. }) {
        return;
    }

    let value_json = match scryer_codec::json::to_string(VERSION) {
        Ok(value_json) => value_json,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to encode post-upgrade automatic backup marker"
            );
            return;
        }
    };
    if let Err(error) = settings_store
        .upsert_setting_value(
            SETTINGS_SCOPE_SYSTEM,
            AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY,
            None,
            value_json,
            "system",
            None,
        )
        .await
    {
        tracing::warn!(
            error = %error,
            "failed to record post-upgrade automatic backup marker"
        );
    }
}

async fn clear_post_upgrade_auto_backup_pending_version(
    settings_store: Arc<SettingsStore>,
    reason: &'static str,
) {
    if let Err(error) = settings_store
        .delete_setting_value(
            SETTINGS_SCOPE_SYSTEM,
            AUTO_BACKUP_POST_UPGRADE_PENDING_VERSION_KEY,
            None,
        )
        .await
    {
        tracing::warn!(
            error = %error,
            reason,
            "failed to clear post-upgrade automatic backup marker"
        );
    }
}

async fn spawn_post_upgrade_auto_backup_if_pending(
    app: AppUseCase,
    settings_store: Arc<SettingsStore>,
) {
    let pending_version =
        read_post_upgrade_auto_backup_pending_version(settings_store.clone()).await;
    if pending_version.as_deref() != Some(VERSION) {
        return;
    }

    let settings = match app.auto_backup_settings().await {
        Ok(settings) => settings,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to read automatic backup settings for post-upgrade backup"
            );
            return;
        }
    };
    if !settings.enabled || !settings.auto_backup_key_present {
        clear_post_upgrade_auto_backup_pending_version(settings_store, "auto backup not eligible")
            .await;
        return;
    }

    app.restore_coordinator().clone().spawn_worker(async move {
        match app
            .run_scheduled_auto_backup_job_now(JobTriggerSource::SystemInternal)
            .await
        {
            Ok(AutoBackupRunOutcome::Created { info, .. }) => {
                clear_post_upgrade_auto_backup_pending_version(
                    settings_store,
                    "post-upgrade automatic backup created",
                )
                .await;
                tracing::info!(
                    filename = %info.filename,
                    "post-upgrade automatic backup completed"
                );
            }
            Ok(AutoBackupRunOutcome::Skipped { reason }) => {
                tracing::warn!(
                    reason,
                    "post-upgrade automatic backup skipped; will retry on next startup"
                );
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "post-upgrade automatic backup failed; will retry on next startup"
                );
            }
        }
    });
}

async fn check_version_upgrade(settings_store: Arc<SettingsStore>) -> VersionLifecycle {
    const SCOPE: &str = "system";
    const KEY: &str = "last_run_version";

    let previous = settings_store
        .get_setting_with_defaults(SCOPE, KEY, None)
        .await
        .ok()
        .flatten()
        .and_then(|r| r.value_json)
        .and_then(|v| scryer_codec::json::from_str::<String>(&v).ok());

    let lifecycle = match previous.as_deref() {
        Some(prev) if prev == VERSION => {
            tracing::debug!(version = VERSION, "version unchanged");
            VersionLifecycle::Unchanged
        }
        Some(prev) => {
            tracing::info!(
                previous_version = prev,
                current_version = VERSION,
                "upgraded from {prev} to {VERSION}"
            );
            VersionLifecycle::Upgraded {
                previous: prev.to_string(),
            }
        }
        None => {
            tracing::info!(version = VERSION, "first run — recording version");
            VersionLifecycle::FirstRun
        }
    };

    match scryer_codec::json::to_string(VERSION) {
        Ok(version_json) => {
            if let Err(error) = settings_store
                .upsert_setting_value(SCOPE, KEY, None, version_json, "system", None)
                .await
            {
                tracing::warn!(error = %error, "failed to persist last_run_version");
            }
        }
        Err(error) => {
            tracing::warn!(error = %error, "failed to encode last_run_version");
        }
    }

    lifecycle
}

pub(crate) fn normalize_env_option_with_legacy<'a>(
    names: impl IntoIterator<Item = &'a str>,
) -> Option<String> {
    for name in names {
        if let Some(value) = normalize_env_option(name) {
            return Some(value);
        }
    }

    None
}

/// The one load of runtime plugins at boot.
///
/// Runs after the startup plugin compatibility pass has made its repairs and
/// set its blockers, and before the application-ready migrations, the
/// background workers and the router can use a plugin. Module rehydration is
/// scheduled from what this load put into service, not from every enabled row.
async fn load_runtime_plugins_at_boot(app: &AppUseCase) -> Result<(), String> {
    let report = app
        .load_runtime_plugins_at_boot()
        .await
        .map_err(|error| format!("failed to load runtime plugins at boot: {error}"))?;
    scryer_plugins::schedule_plugin_rehydration(&report.loaded);
    Ok(())
}

/// Provider types of the builtins the operator turned off, so the builtin-only
/// providers assembled before the boot load never offer one.
async fn disabled_builtin_provider_types(
    customization_store: &DatastoreCustomizationStore,
) -> Result<Vec<String>, String> {
    let installations = customization_store
        .list_plugin_installations()
        .await
        .map_err(|error| error.to_string())?;
    Ok(scryer_application::disabled_builtin_provider_types(
        &installations,
        |plugin_type, provider_type| {
            scryer_application::is_indexer_plugin_type(plugin_type)
                && scryer_plugins::builtins::builtin_description_for_provider(provider_type)
                    .is_some()
        },
    ))
}

async fn bootstrap_plugin_installations(
    customization_store: &DatastoreCustomizationStore,
    _finalized_pending_restore: bool,
) -> Result<(), String> {
    // Compatibility migration needs the original installation and artifact.
    // An unavailable runtime is never a reason to delete either.
    seed_builtin_plugin_installations(customization_store).await
}

async fn seed_builtin_plugin_installations(
    customization_store: &DatastoreCustomizationStore,
) -> Result<(), String> {
    struct BuiltinPluginSeed {
        name: String,
        description: String,
        version: String,
        sdk_version: String,
        sdk_constraint: String,
        plugin_type: String,
        provider_type: String,
    }

    let mut builtins = Vec::new();

    let indexer_provider = scryer_plugins::build_indexer_plugin_provider(&[], &[]);
    for provider_type in indexer_provider.builtin_provider_types() {
        let provider_key = provider_type.trim().to_ascii_lowercase();
        let Some(name) = indexer_provider.plugin_name_for_provider(&provider_key) else {
            continue;
        };
        let description = indexer_provider
            .plugin_description_for_provider(&provider_key)
            .unwrap_or_default();
        let Some(version) = indexer_provider.plugin_version_for_provider(&provider_key) else {
            continue;
        };
        let Some(sdk_version) = indexer_provider.plugin_sdk_version_for_provider(&provider_key)
        else {
            continue;
        };
        let Some(sdk_constraint) =
            indexer_provider.plugin_sdk_constraint_for_provider(&provider_key)
        else {
            continue;
        };
        let plugin_type = indexer_provider
            .plugin_type_for_provider(&provider_key)
            .unwrap_or_else(|| "indexer".to_string());
        builtins.push(BuiltinPluginSeed {
            name,
            description,
            version,
            sdk_version,
            sdk_constraint,
            plugin_type,
            provider_type: provider_key,
        });
    }

    let subtitle_provider = scryer_plugins::build_subtitle_plugin_provider(&[], &[]);
    for provider_type in subtitle_provider.builtin_provider_types() {
        let provider_key = provider_type.trim().to_ascii_lowercase();
        let Some(name) = subtitle_provider.plugin_name_for_provider(&provider_key) else {
            continue;
        };
        let description = subtitle_provider
            .plugin_description_for_provider(&provider_key)
            .unwrap_or_default();
        let Some(version) = subtitle_provider.plugin_version_for_provider(&provider_key) else {
            continue;
        };
        let Some(sdk_version) = subtitle_provider.plugin_sdk_version_for_provider(&provider_key)
        else {
            continue;
        };
        let Some(sdk_constraint) =
            subtitle_provider.plugin_sdk_constraint_for_provider(&provider_key)
        else {
            continue;
        };
        builtins.push(BuiltinPluginSeed {
            name,
            description,
            version,
            sdk_version,
            sdk_constraint,
            plugin_type: "subtitle_provider".to_string(),
            provider_type: provider_key,
        });
    }

    let download_client_provider = scryer_plugins::build_download_client_plugin_provider(&[], &[]);
    for provider_type in download_client_provider.builtin_provider_types() {
        let provider_key = provider_type.trim().to_ascii_lowercase();
        let Some(name) = download_client_provider.plugin_name_for_provider(&provider_key) else {
            continue;
        };
        let description = download_client_provider
            .plugin_description_for_provider(&provider_key)
            .unwrap_or_default();
        let Some(version) = download_client_provider.plugin_version_for_provider(&provider_key)
        else {
            continue;
        };
        let Some(sdk_version) =
            download_client_provider.plugin_sdk_version_for_provider(&provider_key)
        else {
            continue;
        };
        let Some(sdk_constraint) =
            download_client_provider.plugin_sdk_constraint_for_provider(&provider_key)
        else {
            continue;
        };
        builtins.push(BuiltinPluginSeed {
            name,
            description,
            version,
            sdk_version,
            sdk_constraint,
            plugin_type: "download_client".to_string(),
            provider_type: provider_key,
        });
    }

    let notification_provider = scryer_plugins::build_notification_plugin_provider(&[], &[]);
    for provider_type in notification_provider.builtin_provider_types() {
        let provider_key = provider_type.trim().to_ascii_lowercase();
        let Some(name) = notification_provider.plugin_name_for_provider(&provider_key) else {
            continue;
        };
        let description = notification_provider
            .plugin_description_for_provider(&provider_key)
            .unwrap_or_default();
        let Some(version) = notification_provider.plugin_version_for_provider(&provider_key) else {
            continue;
        };
        let Some(sdk_version) =
            notification_provider.plugin_sdk_version_for_provider(&provider_key)
        else {
            continue;
        };
        let Some(sdk_constraint) =
            notification_provider.plugin_sdk_constraint_for_provider(&provider_key)
        else {
            continue;
        };
        builtins.push(BuiltinPluginSeed {
            name,
            description,
            version,
            sdk_version,
            sdk_constraint,
            plugin_type: "notification".to_string(),
            provider_type: provider_key,
        });
    }

    for builtin in builtins {
        customization_store
            .seed_builtin(
                &builtin.provider_type,
                &builtin.name,
                &builtin.description,
                &builtin.version,
                &builtin.sdk_version,
                &builtin.sdk_constraint,
                &builtin.plugin_type,
                &builtin.provider_type,
            )
            .await
            .map_err(|error| error.to_string())?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn disable_transcoding_reads_false_values_as_on_and_anything_else_as_off() {
        use super::{TranscodingSwitch, resolve_transcoding_disabled};
        let on = TranscodingSwitch {
            disabled: false,
            unrecognised: false,
        };
        let off = TranscodingSwitch {
            disabled: true,
            unrecognised: false,
        };
        let off_with_warning = TranscodingSwitch {
            disabled: true,
            unrecognised: true,
        };
        assert_eq!(resolve_transcoding_disabled(None), on);
        for raw in ["", "   ", "0", "false", "FALSE", "no", "off", " n "] {
            assert_eq!(resolve_transcoding_disabled(Some(raw)), on, "{raw:?}");
        }
        for raw in ["1", "true", "True", "yes", "on", " y "] {
            assert_eq!(resolve_transcoding_disabled(Some(raw)), off, "{raw:?}");
        }
        for raw in ["disabled", "2", "maybe", "tru"] {
            assert_eq!(
                resolve_transcoding_disabled(Some(raw)),
                off_with_warning,
                "{raw:?}"
            );
        }
    }

    use super::{
        ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV, AuthModeConfig, ImageProxyBlob, LogFormat,
        RECOVERY_ADMIN_PASSWORD_ENV, ResolvedLogFileConfig, SelfRestartController,
        UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV, bootstrap_plugin_installations,
        comma_separated_env_has_entries, extract_data_dir, extract_log_file,
        flush_upstream_scheduler_after_shutdown, image_proxy_redirect, image_proxy_response,
        invalid_log_format, resolve_auth_mode, resolve_development_mode, resolve_log_file_config,
        resolve_log_format, resolve_wasmtime_cache_dir, restart_spec_from_parts,
        should_warn_about_public_authless_release_bind, title_image_handler,
        title_image_not_modified, title_image_response, validate_authless_runtime_config,
        validate_unauthenticated_public_access_allowlist_config,
    };
    use chrono::Utc;
    use std::assert_matches;
    use std::ffi::OsString;
    use std::io;
    use std::path::PathBuf;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use std::time::Duration;

    use crate::base_path::{BasePath, mount_router};
    use axum::Router;
    use axum::body::{Body, to_bytes};
    use axum::http::{HeaderMap, HeaderValue, Request, StatusCode, header};
    use axum::routing::get;
    use scryer_application::{
        AppResult, PluginInstallationRepository, TitleImageBlob, TitleImageKind,
        TitleImageRepository, TitleImageSourceResult, TitleImageSyncTask,
    };
    use scryer_infrastructure_datastore::SqliteServices;
    use scryer_infrastructure_runtime::DatastoreCustomizationStore;
    use tempfile::tempdir;
    use tower::ServiceExt;

    #[tokio::test]
    async fn shutdown_accounting_waits_for_admitted_dispatch_and_closes_gate() {
        use scryer_application::IndexerStatsTracker;
        use scryer_infrastructure_acquisition::indexers::stats::InMemoryIndexerStatsTracker;

        let tracker = Arc::new(InMemoryIndexerStatsTracker::new(None));
        let gate = tracker
            .dispatch_gate()
            .expect("persistent tracker has a gate");
        let admission = gate.admit().expect("dispatch can start before shutdown");
        let accounting = super::IndexerAccountingShutdown::default();
        assert!(accounting.set(tracker.clone()).is_ok());
        let task = tokio::spawn(async move {
            super::drain_indexer_accounting_on_shutdown(&accounting).await;
        });

        tokio::time::timeout(Duration::from_secs(30), async {
            while let Some(probe) = gate.admit() {
                drop(probe);
                tokio::task::yield_now().await;
            }
        })
        .await
        .expect("shutdown must close dispatch admission");
        assert!(
            !task.is_finished(),
            "shutdown must await the admitted callback"
        );

        tracker.record_api_request_sent("shutdown-indexer", "Shutdown indexer");
        drop(admission);
        tokio::time::timeout(Duration::from_secs(30), task)
            .await
            .expect("shutdown must finish after the callback")
            .expect("shutdown task must not panic");
        assert!(
            gate.admit().is_none(),
            "shutdown must never reopen dispatch"
        );
    }

    #[tokio::test]
    async fn shutdown_flush_waiter_flushes_scheduler_after_cancellation() {
        let token = tokio_util::sync::CancellationToken::new();
        let flush_count = Arc::new(AtomicUsize::new(0));
        let flush_count_for_task = Arc::clone(&flush_count);
        let handle = tokio::spawn(flush_upstream_scheduler_after_shutdown(
            token.clone(),
            move || async move {
                flush_count_for_task.fetch_add(1, Ordering::SeqCst);
                Ok::<(), &'static str>(())
            },
        ));

        tokio::task::yield_now().await;
        assert_eq!(flush_count.load(Ordering::SeqCst), 0);

        token.cancel();
        tokio::time::timeout(Duration::from_secs(30), handle)
            .await
            .expect("shutdown flush waiter should finish")
            .expect("shutdown flush task should not panic");

        assert_eq!(flush_count.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn restart_spec_builder_preserves_executable_args_and_env() {
        let spec = restart_spec_from_parts(
            "/usr/local/bin/scryer".into(),
            vec![OsString::from("--data-dir"), OsString::from("/config")],
            vec![(OsString::from("SCRYER_MODE"), OsString::from("restore"))],
            "/opt/scryer".into(),
        );

        assert_eq!(
            spec.executable,
            std::path::PathBuf::from("/usr/local/bin/scryer")
        );
        assert_eq!(
            spec.args,
            vec![OsString::from("--data-dir"), OsString::from("/config")]
        );
        assert_eq!(
            spec.env,
            vec![(OsString::from("SCRYER_MODE"), OsString::from("restore"))]
        );
        assert_eq!(spec.current_dir, std::path::PathBuf::from("/opt/scryer"));
    }

    #[test]
    fn only_a_listener_loopback_reaches_is_announced() {
        for (address, reached) in [
            ("127.0.0.1", true),
            ("0.0.0.0", true),
            ("::", cfg!(not(windows))),
            ("::1", false),
            ("192.0.2.10", false),
        ] {
            let ip = address.parse::<std::net::IpAddr>().unwrap();
            assert_eq!(super::answers_on_loopback(ip), reached, "{address}");
        }
    }

    #[test]
    fn restart_controller_allows_retry_when_relaunch_fails() {
        let attempts = Arc::new(AtomicUsize::new(0));
        let attempts_handle = attempts.clone();
        let controller = SelfRestartController::with_launcher(
            Duration::from_millis(0),
            Arc::new(move || {
                attempts_handle.fetch_add(1, Ordering::SeqCst);
                Err(io::Error::other("boom"))
            }),
        );

        for expected in 1..=2 {
            let (finished, completion) = std::sync::mpsc::channel();
            controller.schedule_restart_with_failure(move || finished.send(()).unwrap());
            completion.recv_timeout(Duration::from_mins(1)).unwrap();
            assert_eq!(attempts.load(Ordering::SeqCst), expected);
            assert!(!controller.inner.scheduled.load(Ordering::SeqCst));
        }

        assert_eq!(attempts.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn background_restore_restart_failure_is_observable_and_retryable() {
        use scryer_application::{
            RestoreCoordinator, RestoreJobKind, RestoreJobPhase, restore_refusal,
        };
        let directory = tempfile::tempdir().unwrap();
        let restore = Arc::new(RestoreCoordinator::default());
        let (attempt, _) = restore
            .start(directory.path(), "fixture", RestoreJobKind::Apply)
            .unwrap();
        restore
            .transition(&attempt.id, RestoreJobPhase::Restarting, None)
            .unwrap();
        let controller = SelfRestartController::with_launcher(
            Duration::ZERO,
            Arc::new(|| {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "synthetic launch failure",
                ))
            }),
        );
        let changed = restore.changed.notified();
        tokio::pin!(changed);
        changed.as_mut().enable();
        controller.handle(restore.clone()).schedule_restart();
        tokio::time::timeout(Duration::from_mins(1), changed)
            .await
            .unwrap();
        let status = restore.snapshot().unwrap();
        assert_eq!(status.phase, RestoreJobPhase::Failed);
        assert_eq!(
            status.reason.as_deref(),
            Some(restore_refusal::RestoreRefusal::RestartFailed.code())
        );
        // Nothing was promoted, so the failed handoff releases the instance
        // now and on the next boot, while the record stays retryable.
        assert!(!restore.blocks_application());
        assert!(restore.can_retry());
        let recovered = RestoreCoordinator::recover(directory.path()).unwrap();
        assert!(!recovered.blocks_application());
        assert!(recovered.can_retry());
        // The ready stage stays promotable by the next boot.
        assert!(recovered.snapshot().unwrap().awaits_promotion());
        // Another upload does not resume this handoff and changes nothing.
        assert!(restore.resume_failed_restart("other").unwrap().is_none());
        assert_eq!(restore.snapshot().unwrap().phase, RestoreJobPhase::Failed);
        // The same upload resumes the handoff without staging again.
        let resumed = restore.resume_failed_restart("fixture").unwrap().unwrap();
        assert_eq!(resumed.id, attempt.id);
        assert_eq!(resumed.phase, RestoreJobPhase::Restarting);
        assert_eq!(resumed.reason, None);
        assert_eq!(resumed.pid, Some(std::process::id()));
        assert!(restore.blocks_application());
        let persisted = RestoreCoordinator::recover(directory.path()).unwrap();
        assert_eq!(
            persisted.snapshot().unwrap().phase,
            RestoreJobPhase::Restarting
        );
        // A fresh start still works once the handoff fails again.
        restore
            .transition(
                &attempt.id,
                RestoreJobPhase::Failed,
                Some(restore_refusal::RestoreRefusal::RestartFailed.into()),
            )
            .unwrap();
        let (retry, fresh) = restore
            .start(directory.path(), "fixture", RestoreJobKind::Apply)
            .unwrap();
        assert!(fresh);
        assert_ne!(retry.id, attempt.id);
    }

    #[test]
    fn extract_log_file_removes_space_form_before_subcommand_dispatch() {
        let mut args = vec![
            "scryer".to_string(),
            "--log-file".to_string(),
            "logs/scryer.log".to_string(),
            "--version".to_string(),
        ];

        let path = extract_log_file(&mut args)
            .expect("extract log file")
            .expect("log file path");

        assert_eq!(path, PathBuf::from("logs/scryer.log"));
        assert_eq!(args, vec!["scryer".to_string(), "--version".to_string()]);
    }

    #[test]
    fn extract_log_file_removes_equals_form_before_subcommand_dispatch() {
        let mut args = vec![
            "scryer".to_string(),
            "--log-file=logs/scryer.log".to_string(),
            "init".to_string(),
        ];

        let path = extract_log_file(&mut args)
            .expect("extract log file")
            .expect("log file path");

        assert_eq!(path, PathBuf::from("logs/scryer.log"));
        assert_eq!(args, vec!["scryer".to_string(), "init".to_string()]);
    }

    #[test]
    fn extract_log_file_reports_missing_value() {
        let mut args = vec!["scryer".to_string(), "--log-file".to_string()];

        let error = extract_log_file(&mut args).expect_err("missing value should fail");

        assert!(error.contains("--log-file requires a path argument"));
    }

    #[test]
    fn extract_log_file_rejects_version_flag_as_value() {
        let mut args = vec![
            "scryer".to_string(),
            "--log-file".to_string(),
            "--version".to_string(),
        ];

        let error = extract_log_file(&mut args).expect_err("flag value should fail");

        assert!(error.contains("--log-file requires a path argument"));
    }

    #[test]
    fn extract_log_file_rejects_subcommand_as_value() {
        let mut args = vec![
            "scryer".to_string(),
            "--log-file".to_string(),
            "init".to_string(),
        ];

        let error = extract_log_file(&mut args).expect_err("subcommand value should fail");

        assert!(error.contains("--log-file requires a path argument"));
    }

    #[test]
    fn extract_data_dir_rejects_log_file_flag_as_value() {
        let mut args = vec![
            "scryer".to_string(),
            "--data-dir".to_string(),
            "--log-file".to_string(),
            "logs/scryer.log".to_string(),
        ];

        let error = extract_data_dir(&mut args).expect_err("flag value should fail");

        assert!(error.contains("--data-dir requires a path argument"));
    }

    #[test]
    fn extract_log_file_reports_empty_equals_value() {
        let mut args = vec!["scryer".to_string(), "--log-file=".to_string()];

        let error = extract_log_file(&mut args).expect_err("empty value should fail");

        assert!(error.contains("--log-file requires a path argument"));
    }

    #[test]
    fn extract_data_dir_still_removes_data_dir_flag() {
        let mut args = vec![
            "scryer".to_string(),
            "--data-dir".to_string(),
            "/config".to_string(),
            "--version".to_string(),
        ];

        let path = extract_data_dir(&mut args)
            .expect("extract data dir")
            .expect("data dir path");

        assert_eq!(path, PathBuf::from("/config"));
        assert_eq!(args, vec!["scryer".to_string(), "--version".to_string()]);
    }

    #[test]
    fn extract_port_reads_both_spellings_and_refuses_bad_values() {
        let args = |rest: &[&str]| {
            std::iter::once("scryer")
                .chain(rest.iter().copied())
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        let mut plain = args(&["--port", "18080", "--version"]);
        assert_eq!(super::extract_port(&mut plain), Ok(Some(18080)));
        assert_eq!(plain, args(&["--version"]));
        let mut equals = args(&["--port=9090"]);
        assert_eq!(super::extract_port(&mut equals), Ok(Some(9090)));
        assert_eq!(equals, args(&[]));
        let mut absent = args(&["--version"]);
        assert_eq!(super::extract_port(&mut absent), Ok(None));
        for bad in ["0", "65536", "http", "-1"] {
            let mut invalid = args(&["--port", bad]);
            assert!(super::extract_port(&mut invalid).is_err(), "{bad}");
        }
        let mut flag_value = args(&["--port", "--data-dir"]);
        assert!(super::extract_port(&mut flag_value).is_err());
    }

    /// An address this host cannot listen on falls back to loopback on the
    /// same port and records why, so the UI stays reachable to fix it.
    #[tokio::test]
    async fn bind_listener_falls_back_to_loopback_when_the_address_is_unusable() {
        // TEST-NET-1 is never assigned to a local interface.
        let unusable: std::net::SocketAddr = "192.0.2.1:0".parse().unwrap();
        let (listener, fallback) = super::bind_listener(unusable).await.unwrap();
        assert!(listener.local_addr().unwrap().ip().is_loopback());
        let fallback = fallback.expect("the fallback is recorded");
        assert_eq!(
            fallback.code,
            scryer_application::NetworkReason::BindFallbackUnbindable
        );
        assert_eq!(fallback.attempted, Some(unusable));

        let (_, none) = super::bind_listener("127.0.0.1:0".parse().unwrap())
            .await
            .unwrap();
        assert!(none.is_none());

        // Loopback that cannot be bound is fatal, never a silent fallback.
        let taken = listener.local_addr().unwrap();
        assert!(super::bind_listener(taken).await.is_err());
    }

    #[test]
    fn explicit_data_dir_keeps_wasmtime_cache_in_the_instance_directory() {
        let data_dir = PathBuf::from("/instance-data");
        assert_eq!(
            resolve_wasmtime_cache_dir(Some(data_dir.as_path()), &data_dir),
            data_dir.join("cache").join("wasmtime")
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn default_wasmtime_cache_is_below_the_platform_data_dir() {
        let data_dir = PathBuf::from("/platform-data");
        assert_eq!(
            resolve_wasmtime_cache_dir(None, &data_dir),
            data_dir.join("cache").join("wasmtime")
        );
    }

    #[cfg(windows)]
    #[test]
    fn default_wasmtime_cache_uses_local_app_data() {
        let data_dir = PathBuf::from(r"C:\Roaming\scryer\data");
        let resolved = resolve_wasmtime_cache_dir(None, &data_dir);
        let expected = directories::ProjectDirs::from("", "", "scryer")
            .map(|project_dirs| project_dirs.data_local_dir().join("cache").join("wasmtime"))
            .unwrap_or_else(|| data_dir.join("cache").join("wasmtime"));
        assert_eq!(resolved, expected);
    }

    #[test]
    fn log_file_config_prefers_cli_then_env_then_default() {
        let dir = tempdir().expect("tempdir");
        let data_dir = dir.path().join("data");
        let default = dir.path().join("default").join("scryer.log");

        assert_eq!(
            resolve_log_file_config(
                Some(std::path::Path::new("cli.log")),
                Some("env.log"),
                &data_dir,
                Some(default.clone())
            ),
            Some(ResolvedLogFileConfig {
                path: data_dir.join("cli.log"),
                explicit: true,
            })
        );
        assert_eq!(
            resolve_log_file_config(None, Some("env.log"), &data_dir, Some(default.clone())),
            Some(ResolvedLogFileConfig {
                path: data_dir.join("env.log"),
                explicit: true,
            })
        );
        assert_eq!(
            resolve_log_file_config(None, None, &data_dir, Some(default.clone())),
            Some(ResolvedLogFileConfig {
                path: default,
                explicit: false,
            })
        );
    }

    #[test]
    fn log_file_config_has_no_default_when_default_path_is_absent() {
        let dir = tempdir().expect("tempdir");
        let data_dir = dir.path().join("data");

        assert_eq!(resolve_log_file_config(None, None, &data_dir, None), None);
    }

    #[test]
    fn log_file_config_keeps_absolute_explicit_paths() {
        let dir = tempdir().expect("tempdir");
        let data_dir = dir.path().join("data");
        let absolute = dir.path().join("scryer.log");

        assert_eq!(
            resolve_log_file_config(Some(&absolute), Some("env.log"), &data_dir, None),
            Some(ResolvedLogFileConfig {
                path: absolute,
                explicit: true,
            })
        );
    }

    #[test]
    fn log_format_defaults_to_json_and_allows_explicit_text() {
        assert_eq!(resolve_log_format(None), LogFormat::Json);
        assert_eq!(resolve_log_format(Some("JSON")), LogFormat::Json);
        assert_eq!(resolve_log_format(Some("text")), LogFormat::Text);
    }

    #[test]
    fn log_format_falls_back_to_json_for_unknown_values() {
        assert_eq!(resolve_log_format(Some("logfmt")), LogFormat::Json);
        assert_eq!(invalid_log_format(Some("logfmt")), Some("logfmt"));
    }

    #[derive(Default)]
    struct MockTitleImageRepository {
        blob: Option<TitleImageBlob>,
    }

    #[async_trait::async_trait]
    impl TitleImageRepository for MockTitleImageRepository {
        async fn list_title_image_refresh_work(
            &self,
            _limit: usize,
            _skipped: &[TitleImageSyncTask],
        ) -> AppResult<Vec<TitleImageSyncTask>> {
            Ok(Vec::new())
        }

        async fn clear_title_image_cache(&self) -> AppResult<()> {
            Ok(())
        }

        async fn upsert_title_image_source_result(
            &self,
            _title_id: &str,
            _result: TitleImageSourceResult,
            _event: Option<scryer_domain::NewDomainEvent>,
        ) -> AppResult<scryer_application::TitleImageUpsert> {
            Ok(scryer_application::TitleImageUpsert::stored(None))
        }

        async fn get_title_image_blob(
            &self,
            _title_id: &str,
            _kind: TitleImageKind,
            _variant_key: &str,
        ) -> AppResult<Option<TitleImageBlob>> {
            Ok(self.blob.clone())
        }

        async fn get_title_image_blob_for_source(
            &self,
            title_id: &str,
            kind: TitleImageKind,
            variant_key: &str,
            _source_url: &str,
        ) -> AppResult<Option<TitleImageBlob>> {
            self.get_title_image_blob(title_id, kind, variant_key).await
        }
    }

    #[test]
    fn bootstrap_auth_enables_login_and_rejects_conflicts() {
        let mode = super::resolve_bootstrap_auth_mode(true, None, None, None, None).unwrap();
        assert!(mode.effective_form_login_enabled(false));
        assert!(!mode.recovery_active());
        for (auth, auto, recovery, public) in [
            (Some("false"), None, None, None),
            (Some("true"), Some("true"), None, None),
            (None, None, Some("recovery-secret"), None),
            (None, None, None, Some("true")),
        ] {
            assert!(
                super::resolve_bootstrap_auth_mode(true, auth, auto, recovery, public).is_err()
            );
        }
        assert_eq!(
            super::resolve_bootstrap_auth_mode(false, None, None, None, None).unwrap(),
            resolve_auth_mode(None, None, None, None).unwrap()
        );
    }

    #[test]
    fn auth_defaults_to_disabled() {
        assert_eq!(
            resolve_auth_mode(None, None, None, None).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: None,
                env_override_description: None,
                used_legacy_dev_auto_login: false,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: false,
            }
        );
    }

    #[test]
    fn explicit_auth_enabled_wins() {
        assert_eq!(
            resolve_auth_mode(Some("true"), Some("true"), None, None).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: Some(true),
                env_override_description: Some("SCRYER_AUTH_ENABLED=true".to_string()),
                used_legacy_dev_auto_login: false,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: false,
            }
        );
    }

    #[tokio::test]
    async fn bootstrap_preserves_legacy_nzbgeek_builtin_for_catalog_migration() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("plugins.db");
        let services = SqliteServices::new(db_path.to_string_lossy())
            .await
            .unwrap();
        let customization = DatastoreCustomizationStore::new(services.datastore());
        let now = Utc::now();

        customization
            .create_plugin_installation(
                &scryer_domain::PluginInstallation {
                    id: scryer_domain::Id::new().0,
                    plugin_id: "nzbgeek".to_string(),
                    name: "NZBGeek Indexer".to_string(),
                    description: "legacy builtin".to_string(),
                    version: "0.2.10".to_string(),
                    sdk_version: "1.3.0".to_string(),
                    sdk_constraint: ">=1.3.0, <1.4.0".to_string(),
                    scryer_constraint: None,
                    plugin_type: "indexer".to_string(),
                    provider_type: "nzbgeek".to_string(),
                    source_kind: scryer_domain::PluginSourceKind::Bundled,
                    is_enabled: true,
                    is_builtin: true,
                    wasm_encoding: scryer_domain::PluginWasmEncoding::Identity,
                    wasm_digest_algo: None,
                    source_url: None,
                    support_tier: scryer_domain::PluginSupportTier::Official,
                    publisher: Some("scryer".to_string()),
                    docs_url: None,
                    source_repo: None,
                    manifest_url: None,
                    wasm_digest: None,
                    artifact_digest: None,
                    descriptor_json: None,
                    installed_at: now,
                    updated_at: now,
                },
                None,
            )
            .await
            .expect("seed legacy nzbgeek builtin row");

        bootstrap_plugin_installations(&customization, false)
            .await
            .expect("bootstrap plugin installations");

        let installation = customization
            .get_plugin_installation("nzbgeek")
            .await
            .expect("read plugin installation")
            .expect("legacy nzbgeek builtin should be preserved for catalog migration");
        assert!(installation.is_builtin);
        assert_eq!(
            installation.source_kind,
            scryer_domain::PluginSourceKind::Bundled
        );
    }

    /// The boot load against `customization`, the way bootstrap runs it.
    async fn boot_load(
        customization: &DatastoreCustomizationStore,
    ) -> scryer_application::RuntimePluginLoadReport {
        use scryer_application::testing::AppUseCaseTestExt;
        let ctx = crate::middleware::integration_test_common::TestContext::new().await;
        let app = ctx.app.with_test_overrides(|builder| {
            builder
                .with_plugin_installation_store(Arc::new(customization.clone()))
                .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
        });
        app.load_runtime_plugins_at_boot()
            .await
            .expect("load runtime plugins at boot")
    }

    #[tokio::test]
    async fn boot_load_retains_legacy_external_rows_for_compatibility_repair() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("plugins.db");
        let services = SqliteServices::new(db_path.to_string_lossy())
            .await
            .unwrap();
        let customization = DatastoreCustomizationStore::new(services.datastore());
        let now = Utc::now();

        customization
            .create_plugin_installation(
                &scryer_domain::PluginInstallation {
                    id: scryer_domain::Id::new().0,
                    plugin_id: "legacy".to_string(),
                    name: "Legacy".to_string(),
                    description: "legacy plugin".to_string(),
                    version: "0.1.0".to_string(),
                    sdk_version: "1.3.0".to_string(),
                    sdk_constraint: ">=1.3.0, <1.4.0".to_string(),
                    scryer_constraint: None,
                    plugin_type: "notification".to_string(),
                    provider_type: "legacy".to_string(),
                    source_kind: scryer_domain::PluginSourceKind::Downloaded,
                    is_enabled: true,
                    is_builtin: false,
                    wasm_encoding: scryer_domain::PluginWasmEncoding::Identity,
                    wasm_digest_algo: None,
                    source_url: Some("https://example.com/legacy.wasm".to_string()),
                    support_tier: scryer_domain::PluginSupportTier::Official,
                    publisher: None,
                    docs_url: None,
                    source_repo: None,
                    manifest_url: None,
                    wasm_digest: None,
                    artifact_digest: None,
                    descriptor_json: None,
                    installed_at: now,
                    updated_at: now,
                },
                Some(&[1_u8, 2, 3]),
            )
            .await
            .expect("seed legacy plugin row");

        bootstrap_plugin_installations(&customization, false)
            .await
            .expect("bootstrap plugin installations");

        let report = boot_load(&customization).await;

        assert!(report.loaded.is_empty());
        assert_eq!(report.sdk_incompatible, ["legacy"]);
        assert!(
            customization
                .get_plugin_installation("legacy")
                .await
                .expect("read plugin installation")
                .is_some()
        );
    }

    #[tokio::test]
    async fn bootstrap_preserves_restored_downloaded_plugin_rows_until_recovery() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("plugins.db");
        let services = SqliteServices::new(db_path.to_string_lossy())
            .await
            .unwrap();
        let customization = DatastoreCustomizationStore::new(services.datastore());
        let now = Utc::now();

        customization
            .create_plugin_installation(
                &scryer_domain::PluginInstallation {
                    id: scryer_domain::Id::new().0,
                    plugin_id: "email".to_string(),
                    name: "Email".to_string(),
                    description: "Email notifications".to_string(),
                    version: "0.1.9".to_string(),
                    sdk_version: scryer_plugins::SDK_VERSION.to_string(),
                    sdk_constraint: scryer_plugins::sdk_constraint_or_legacy(
                        scryer_plugins::SDK_VERSION,
                        "",
                    ),
                    scryer_constraint: None,
                    plugin_type: "notification".to_string(),
                    provider_type: "email".to_string(),
                    source_kind: scryer_domain::PluginSourceKind::Downloaded,
                    is_enabled: true,
                    is_builtin: false,
                    wasm_encoding: scryer_domain::PluginWasmEncoding::Zstd,
                    wasm_digest_algo: Some("blake3".to_string()),
                    source_url: Some("https://example.com/email.wasm.zst".to_string()),
                    support_tier: scryer_domain::PluginSupportTier::Official,
                    publisher: Some("scryer".to_string()),
                    docs_url: Some("https://example.com/email/docs".to_string()),
                    source_repo: Some("https://github.com/scryer-media/scryer-plugins".to_string()),
                    manifest_url: Some("https://example.com/email.manifest.json".to_string()),
                    wasm_digest: Some("a".repeat(64)),
                    artifact_digest: Some("blake3:abcd".to_string()),
                    descriptor_json: Some(
                        r#"{"id":"email","name":"Email","version":"0.1.9","sdk_version":"1.6.0","sdk_constraint":">=1.6.0, <2.0.0","socket_permissions":[],"provider":{"kind":"notification","provider_type":"email","provider_aliases":[],"config_fields":[],"allowed_hosts":[],"default_base_url":null,"capabilities":{"supported_events":[]}}}"#.to_string(),
                    ),
                    installed_at: now,
                    updated_at: now,
                },
                None,
            )
            .await
            .expect("seed restored downloaded plugin row");

        bootstrap_plugin_installations(&customization, true)
            .await
            .expect("bootstrap plugin installations");

        assert!(
            customization
                .get_plugin_installation("email")
                .await
                .expect("read plugin installation")
                .is_some()
        );

        let report = boot_load(&customization).await;

        assert!(report.loaded.is_empty());
        assert!(
            report.failed.is_empty(),
            "a row without an artifact is not a failure"
        );
    }

    #[tokio::test]
    async fn boot_load_skips_corrupted_external_plugin_rows() {
        let dir = tempdir().expect("tempdir");
        let db_path = dir.path().join("plugins.db");
        let services = SqliteServices::new(db_path.to_string_lossy())
            .await
            .unwrap();
        let customization = DatastoreCustomizationStore::new(services.datastore());
        let now = Utc::now();
        let compressed = vec![
            0x28, 0xb5, 0x2f, 0xfd, 0x24, 0x00, 0x01, 0x00, 0x00, 0x99, 0xe9, 0xd8, 0x51,
        ];

        customization
            .create_plugin_installation(
                &scryer_domain::PluginInstallation {
                    id: scryer_domain::Id::new().0,
                    plugin_id: "corrupt".to_string(),
                    name: "Corrupt".to_string(),
                    description: "corrupt plugin".to_string(),
                    version: "0.1.0".to_string(),
                    sdk_version: scryer_plugins::SDK_VERSION.to_string(),
                    sdk_constraint: scryer_plugins::sdk_constraint_or_legacy(
                        scryer_plugins::SDK_VERSION,
                        "",
                    ),
                    scryer_constraint: None,
                    plugin_type: "notification".to_string(),
                    provider_type: "corrupt".to_string(),
                    source_kind: scryer_domain::PluginSourceKind::Downloaded,
                    is_enabled: true,
                    is_builtin: false,
                    wasm_encoding: scryer_domain::PluginWasmEncoding::Zstd,
                    wasm_digest_algo: Some("blake3".to_string()),
                    source_url: Some("https://example.com/corrupt.wasm.zst".to_string()),
                    support_tier: scryer_domain::PluginSupportTier::Official,
                    publisher: None,
                    docs_url: None,
                    source_repo: None,
                    manifest_url: None,
                    wasm_digest: Some("deadbeef".to_string()),
                    artifact_digest: Some("blake3:abcd".to_string()),
                    descriptor_json: Some(
                        r#"{"id":"corrupt","name":"Corrupt","version":"0.1.0","sdk_version":"1.6.0","sdk_constraint":">=1.6.0, <2.0.0","socket_permissions":[],"provider":{"kind":"notification","provider_type":"corrupt","provider_aliases":[],"config_fields":[],"allowed_hosts":[],"default_base_url":null,"capabilities":{"supported_events":[]}}}"#.to_string(),
                    ),
                    installed_at: now,
                    updated_at: now,
                },
                Some(compressed.as_slice()),
            )
            .await
            .expect("seed corrupt plugin row");

        bootstrap_plugin_installations(&customization, false)
            .await
            .expect("bootstrap plugin installations");

        let report = boot_load(&customization).await;

        assert!(report.loaded.is_empty());
        assert_eq!(report.failed, ["corrupt"]);
        assert!(
            customization
                .get_plugin_installation("corrupt")
                .await
                .expect("read plugin installation")
                .is_some()
        );
    }

    #[test]
    fn explicit_auth_disabled_wins_over_legacy_alias() {
        assert_eq!(
            resolve_auth_mode(Some("false"), Some("true"), None, None).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: Some(false),
                env_override_description: Some("SCRYER_AUTH_ENABLED=false".to_string()),
                used_legacy_dev_auto_login: false,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: false,
            }
        );
    }

    #[test]
    fn legacy_dev_auto_login_disables_auth_when_new_flag_absent() {
        assert_eq!(
            resolve_auth_mode(None, Some("true"), None, None).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: Some(false),
                env_override_description: Some("SCRYER_DEV_AUTO_LOGIN=true".to_string()),
                used_legacy_dev_auto_login: true,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: false,
            }
        );
    }

    #[test]
    fn invalid_auth_flag_falls_back_to_default_disabled() {
        assert_eq!(
            resolve_auth_mode(Some("garbage"), None, None, None).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: None,
                env_override_description: None,
                used_legacy_dev_auto_login: false,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: false,
            }
        );
    }

    #[test]
    fn recovery_admin_password_forces_form_login_and_suppresses_local_bypass() {
        for (auth_enabled, legacy_dev_auto_login) in [
            (Some("true"), None),
            (Some("false"), None),
            (None, Some("true")),
        ] {
            let auth_mode = resolve_auth_mode(
                auth_enabled,
                legacy_dev_auto_login,
                Some("new-password"),
                None,
            )
            .expect("auth mode");
            assert_eq!(
                auth_mode,
                AuthModeConfig {
                    env_override_form_login_enabled: Some(true),
                    env_override_description: Some(format!("{RECOVERY_ADMIN_PASSWORD_ENV}=set")),
                    used_legacy_dev_auto_login: false,
                    recovery_admin_password_set: true,
                    allow_unauthenticated_public_access: false,
                }
            );
            assert!(auth_mode.effective_form_login_enabled(false));
            assert!(!auth_mode.effective_skip_login_for_local_ips(true));
            assert!(!auth_mode.effective_skip_login_for_local_ips(false));
        }
    }

    #[test]
    fn non_recovery_mode_preserves_saved_local_bypass() {
        let auth_mode = resolve_auth_mode(Some("true"), None, None, None).expect("auth mode");
        assert!(auth_mode.effective_skip_login_for_local_ips(true));
        assert!(!auth_mode.effective_skip_login_for_local_ips(false));
        assert!(
            auth_mode.effective_form_login_enabled(false),
            "explicit auth enabled should still force form login"
        );
    }

    #[test]
    fn unauthenticated_public_access_override_is_recorded_without_recovery() {
        assert_eq!(
            resolve_auth_mode(None, None, None, Some("true")).expect("auth mode"),
            AuthModeConfig {
                env_override_form_login_enabled: None,
                env_override_description: None,
                used_legacy_dev_auto_login: false,
                recovery_admin_password_set: false,
                allow_unauthenticated_public_access: true,
            }
        );
    }

    #[test]
    fn unauthenticated_public_access_override_is_rejected_with_recovery() {
        let error = resolve_auth_mode(None, None, Some("new-password"), Some("true"))
            .expect_err("recovery and public unauthenticated access conflict");

        assert!(error.contains(ALLOW_UNAUTHENTICATED_PUBLIC_ACCESS_ENV));
        assert!(error.contains(RECOVERY_ADMIN_PASSWORD_ENV));
    }

    #[test]
    fn unauthenticated_public_access_allowlist_accepts_without_public_access_override() {
        validate_unauthenticated_public_access_allowlist_config(true, true)
            .expect("valid allowlist should imply narrowed public access");
    }

    #[test]
    fn unauthenticated_public_access_allowlist_rejects_no_valid_entries() {
        let error = validate_unauthenticated_public_access_allowlist_config(true, false)
            .expect_err("allowlist with no valid entries should be rejected");

        assert!(error.contains(UNAUTHENTICATED_PUBLIC_ACCESS_ALLOWLIST_ENV));
        assert!(error.contains("no valid IP, CIDR, or DNS entries"));
    }

    #[test]
    fn unauthenticated_public_access_allowlist_accepts_public_access_override() {
        validate_unauthenticated_public_access_allowlist_config(true, true)
            .expect("allowlist should narrow public access override");
    }

    #[test]
    fn unauthenticated_public_access_allowlist_accepts_unset_allowlist() {
        validate_unauthenticated_public_access_allowlist_config(false, false)
            .expect("unset allowlist keeps broad public access override");
    }

    #[test]
    fn development_mode_is_rejected_in_release_builds() {
        assert!(resolve_development_mode(Some("true"), false).expect("debug mode"));
        let error = resolve_development_mode(Some("true"), true)
            .expect_err("release builds must reject development mode");
        assert!(error.contains("unavailable in release builds"));
    }

    #[test]
    fn release_authless_access_preserves_existing_public_bind_with_deprecation_warning() {
        let auth_mode = resolve_auth_mode(Some("false"), None, None, None).expect("auth mode");

        validate_authless_runtime_config(true, false, &auth_mode, false)
            .expect("release authless configuration");

        assert!(should_warn_about_public_authless_release_bind(
            true,
            "0.0.0.0:8080",
            false
        ));
        assert!(!should_warn_about_public_authless_release_bind(
            true,
            "127.0.0.1:8080",
            false
        ));
    }

    #[test]
    fn public_authless_overrides_require_explicit_development_mode() {
        let auth_mode = resolve_auth_mode(None, None, None, Some("true")).expect("auth mode");

        let error = validate_authless_runtime_config(false, false, &auth_mode, false)
            .expect_err("public override without development mode");
        assert!(error.contains("SCRYER_DEVELOPMENT_MODE=true"));

        validate_authless_runtime_config(false, true, &auth_mode, false)
            .expect("explicit development mode allows the override");
    }

    #[test]
    fn comma_separated_env_entries_ignore_empty_items() {
        assert!(!comma_separated_env_has_entries(" ,, "));
        assert!(comma_separated_env_has_entries(",,home.example.test,"));
    }

    #[tokio::test]
    async fn media_image_missing_returns_empty_short_cached_not_found() {
        let response = image_proxy_response(&HeaderMap::new(), None);

        assert_eq!(response.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=60"
        );
        assert!(response.headers().get(header::CONTENT_TYPE).is_none());
        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("read missing image response");
        assert!(body.is_empty());
    }

    #[test]
    fn media_image_not_yet_cached_redirects_to_its_host_without_being_stored() {
        let url = "https://image.tmdb.org/t/p/w300/fixture-poster.jpg";
        let response = image_proxy_redirect(url);

        assert_eq!(response.status(), StatusCode::FOUND);
        assert_eq!(response.headers().get(header::LOCATION).unwrap(), url);
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "no-store"
        );
        assert_eq!(
            response.headers().get(header::REFERRER_POLICY).unwrap(),
            "no-referrer"
        );
    }

    #[tokio::test]
    async fn media_image_real_bytes_preserve_headers_and_conditional_requests() {
        let blob = ImageProxyBlob {
            content_type: scryer_application::ImageFormat::Jpeg,
            etag: "\"blake3:image\"".to_string(),
            bytes: vec![1, 2, 3],
        };
        let response = image_proxy_response(&HeaderMap::new(), Some(blob.clone()));

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/jpeg"
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=86400, must-revalidate"
        );
        assert_eq!(
            to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("read media image response")
                .as_ref(),
            &[1, 2, 3]
        );

        let mut headers = HeaderMap::new();
        headers.insert(
            header::IF_NONE_MATCH,
            HeaderValue::from_static("\"blake3:image\""),
        );
        let response = image_proxy_response(&headers, Some(blob));
        assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(
            response.headers().get(header::ETAG).unwrap(),
            "\"blake3:image\""
        );
    }

    #[tokio::test]
    async fn title_image_route_serves_cached_bytes_with_headers() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository {
            blob: Some(TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "blake3:abc123def4567890abc123def4567890".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
        });
        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(repo),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/images/titles/title-1/poster/w500?v=abc123def4567890")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "image/avif"
        );
        assert_eq!(
            response.headers().get(header::ETAG).unwrap(),
            "\"abc123def4567890abc123def4567890\""
        );
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=31536000, immutable"
        );
    }

    #[tokio::test]
    async fn title_image_route_revalidates_unversioned_or_mismatched_variant_urls() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository {
            blob: Some(TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "blake3:abc123def4567890abc123def4567890".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
        });
        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(repo),
        );

        for uri in [
            "/images/titles/title-1/poster/w70",
            "/images/titles/title-1/poster/w70?v=w250digest",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");

            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response.headers().get(header::CACHE_CONTROL).unwrap(),
                "public, max-age=0, must-revalidate"
            );
        }
    }

    #[tokio::test]
    async fn title_image_route_ignores_a_countdown_parameter() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository {
            blob: Some(TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "blake3:abc123def4567890abc123def4567890".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
        });
        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(repo),
        );

        let mut answers = Vec::new();
        for uri in [
            "/images/titles/title-1/poster/w500?v=abc123def4567890",
            "/images/titles/title-1/poster/w500?v=abc123def4567890&countdown=2031-01-01",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            let status = response.status();
            let headers = response.headers().clone();
            let body = to_bytes(response.into_body(), usize::MAX)
                .await
                .expect("read title image response");
            answers.push((status, headers, body));
        }
        assert_eq!(answers[0].0, StatusCode::OK);
        assert_eq!(answers[0].2.as_ref(), &[1, 2, 3, 4]);
        assert_eq!(answers[0], answers[1], "the stored image, as without it");
    }

    #[tokio::test]
    async fn title_image_route_returns_not_found_for_missing_images() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository::default());
        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(repo),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/images/titles/title-1/poster/w500")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::NOT_FOUND);

        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(Arc::new(MockTitleImageRepository::default())),
        );
        for uri in [
            "/images/titles/title-1/poster/original",
            "/images/titles/title-1/fanart/master",
        ] {
            let response = app
                .clone()
                .oneshot(
                    Request::builder()
                        .uri(uri)
                        .body(Body::empty())
                        .expect("request"),
                )
                .await
                .expect("response");
            assert_eq!(response.status(), StatusCode::NOT_FOUND);
        }
    }

    #[tokio::test]
    async fn title_image_route_returns_not_modified_for_matching_etag() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository {
            blob: Some(TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "abc123".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
        });
        let app = Router::new().route(
            "/images/titles/{title_id}/{kind}/{variant}",
            get(title_image_handler).with_state(repo),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/images/titles/title-1/poster/w500?v=abc123")
                    .header(header::IF_NONE_MATCH, "\"abc123\"")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::NOT_MODIFIED);
        assert_eq!(response.headers().get(header::ETAG).unwrap(), "\"abc123\"");
        assert_eq!(
            response.headers().get(header::CACHE_CONTROL).unwrap(),
            "public, max-age=31536000, immutable"
        );
    }

    #[tokio::test]
    async fn an_overlay_revalidation_answers_as_the_full_read_does() {
        let hash = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
        let etag = format!("overlay:{hash}");
        let versioned = &hash[..16];
        for (if_none_match, query_version) in [
            (Some(format!("\"{hash}\"")), Some(versioned)),
            (Some(format!("\"{hash}\"")), None),
            (Some(format!("W/\"{hash}\", \"other\"")), Some("stale")),
            (Some("*".to_string()), None),
            (Some("\"other\"".to_string()), Some(versioned)),
            (None, Some(versioned)),
        ] {
            let mut headers = HeaderMap::new();
            if let Some(value) = &if_none_match {
                headers.insert(header::IF_NONE_MATCH, HeaderValue::from_str(value).unwrap());
            }
            let full =
                title_image_response(vec![1, 2, 3], "image/avif", &etag, query_version, &headers);
            match title_image_not_modified(&etag, query_version, &headers) {
                Some(early) => {
                    assert_eq!(early.status(), StatusCode::NOT_MODIFIED);
                    assert_eq!(early.status(), full.status(), "{if_none_match:?}");
                    assert_eq!(early.headers(), full.headers(), "{if_none_match:?}");
                    let early_body = to_bytes(early.into_body(), usize::MAX).await.unwrap();
                    let full_body = to_bytes(full.into_body(), usize::MAX).await.unwrap();
                    assert_eq!(early_body, full_body);
                }
                None => assert_eq!(full.status(), StatusCode::OK, "{if_none_match:?}"),
            }
        }
    }

    #[tokio::test]
    async fn title_image_route_serves_under_prefixed_base_path() {
        let repo: Arc<dyn TitleImageRepository> = Arc::new(MockTitleImageRepository {
            blob: Some(TitleImageBlob {
                content_type: "image/avif".to_string(),
                etag: "abc123".to_string(),
                bytes: vec![1, 2, 3, 4],
            }),
        });
        let app = mount_router(
            Router::new().route(
                "/images/titles/{title_id}/{kind}/{variant}",
                get(title_image_handler).with_state(repo),
            ),
            &BasePath::from_raw(Some("/scryer/")),
        );

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/scryer/images/titles/title-1/poster/w500")
                    .body(Body::empty())
                    .expect("request"),
            )
            .await
            .expect("response");

        assert_eq!(response.status(), StatusCode::OK);
    }

    #[test]
    fn webauthn_relying_party_selection_matrix() {
        use super::{WebauthnRelyingPartySelection as Selection, select_webauthn_relying_party};
        let public_url = url::Url::parse("https://Media.Example/scryer").unwrap();

        // Explicit variables win over the public URL, exactly as written.
        assert_eq!(
            select_webauthn_relying_party(
                Some("auth.example".into()),
                Some("https://auth.example".into()),
                Some(&public_url),
            ),
            Selection::Environment {
                rp_id: "auth.example".into(),
                rp_origin: "https://auth.example".into(),
            }
        );
        // One variable alone still disables passkeys, with or without a URL.
        for url in [Some(&public_url), None] {
            assert_eq!(
                select_webauthn_relying_party(Some("auth.example".into()), None, url),
                Selection::Incomplete
            );
            assert_eq!(
                select_webauthn_relying_party(None, Some("https://auth.example".into()), url),
                Selection::Incomplete
            );
        }
        // No variables: the public URL supplies the relying party.
        assert_eq!(
            select_webauthn_relying_party(None, None, Some(&public_url)),
            Selection::PublicUrl {
                rp_id: "media.example".into(),
                rp_origin: url::Url::parse("https://media.example").unwrap(),
            }
        );
        let localhost = url::Url::parse("http://localhost:8080").unwrap();
        assert_matches!(
            select_webauthn_relying_party(None, None, Some(&localhost)),
            Selection::PublicUrl { rp_id, .. } if rp_id == "localhost"
        );
        // No URL and no variables, or a URL that cannot carry a passkey
        // (insecure domain or IP literal), leaves passkeys disabled.
        assert_eq!(
            select_webauthn_relying_party(None, None, None),
            Selection::Disabled
        );
        for value in ["http://media.example", "https://192.168.1.20:8443"] {
            let url = url::Url::parse(value).unwrap();
            assert_eq!(
                select_webauthn_relying_party(None, None, Some(&url)),
                Selection::Disabled,
                "{value}"
            );
        }
    }
}

mod error_reasons;
