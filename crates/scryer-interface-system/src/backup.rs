use crate::resolve::*;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use chrono::{DateTime, Utc};
use graphql_turbo::{Context, ID, Object, Result as GqlResult, SimpleObject, Upload};

use scryer_interface_media::types::{
    BackupInfoPayload, BackupRowCountPayload, CreateBackupInput, DeleteBackupInput,
    DeleteBackupPayload, Long, PrepareBackupDownloadInput,
};

const INSTANCE_SECRETS_ENV_FILENAME: &str = "instance-secrets.env";
const PENDING_RESTORE_DB_FILENAME: &str = "restored-scryer.db";
const PENDING_RESTORE_PREPARED_BUNDLE_DIRNAME: &str = "prepared-bundle";
const PENDING_RESTORE_DIRNAME: &str = "restore-pending";
const PENDING_RESTORE_READY_FILENAME: &str = "restore-ready";
pub(crate) const RESTORE_STAGING_DIRNAME: &str = "restore-staging";
pub(crate) const RESTORE_UPLOAD_TTL_SECONDS: u64 = 24 * 60 * 60;
pub(crate) const STAGED_BUNDLE_FILENAME: &str = "bundle.upload";

#[derive(Clone, SimpleObject)]
/// Summarizes the contents and source compatibility metadata of a backup bundle.
pub(crate) struct RestoreSummaryPayload {
    /// Backup bundle format version.
    pub(crate) format_version: String,
    /// UTC timestamp when the backup bundle was created.
    pub(crate) created_at: DateTime<Utc>,
    /// Scryer version that created the backup.
    pub(crate) source_scryer_version: String,
    /// Datastore engine used by the source instance.
    pub(crate) source_engine: String,
    /// Source database migration key; null when the bundle does not provide one.
    pub(crate) source_migration_key: Option<String>,
    /// Whether the backup contents are encrypted.
    pub(crate) encrypted: bool,
    /// Row counts grouped by backed-up entity.
    pub(crate) row_counts: Vec<BackupRowCountPayload>,
    /// Total rows contained in the backup.
    pub(crate) total_rows: Long,
}

#[derive(Clone, SimpleObject)]
/// Identifies a staged restore upload and its inspected contents.
struct RestoreInspectPayload {
    /// Temporary restore upload ID used by the apply operation.
    upload_id: ID,
    /// Inspected backup contents and source metadata.
    summary: RestoreSummaryPayload,
}

#[derive(Clone, SimpleObject)]
/// Reports the backup contents staged for restoration on restart.
struct RestoreApplyPayload {
    /// Backup contents and source metadata accepted for restoration.
    summary: RestoreSummaryPayload,
}

#[derive(Clone, SimpleObject)]
/// Provides a temporary authorization token and route for downloading one backup.
struct BackupDownloadUrlPayload {
    /// HTTP path from which the selected backup can be downloaded.
    download_url: String,
    /// Short-lived token authorizing the backup download.
    download_authorization_token: String,
    /// UTC timestamp after which the download token is invalid.
    expires_at: DateTime<Utc>,
}

#[derive(Clone, SimpleObject)]
/// An independently owned restore attempt and its current processing phase.
pub struct RestoreJobPayload {
    /// Stable identifier for this accepted attempt.
    pub(crate) id: ID,
    /// Staged upload associated with this attempt.
    pub(crate) upload_id: ID,
    /// Whether this attempt inspects or applies the backup.
    pub(crate) kind: String,
    /// Current processing or recovery phase.
    pub(crate) phase: String,
    /// UTC time when the processing budget began.
    pub(crate) started_at: DateTime<Utc>,
    /// Original UTC deadline, preserved through restart.
    pub(crate) expires_at: DateTime<Utc>,
    /// Stable failure reason code, if processing stopped.
    pub(crate) reason: Option<String>,
    /// Server sentence for the failure, when this process observed it; clients
    /// translate `reason` and show this only for a code they do not know.
    pub(crate) message: Option<String>,
    /// Approximate database import percentage; 100 still requires finalization.
    pub(crate) import_percent: Option<i32>,
    /// Inspected contents when available; never contains backup secrets.
    pub(crate) summary: Option<RestoreSummaryPayload>,
}

#[derive(Default)]
pub struct BackupQueries;
#[Object]
impl BackupQueries {
    /// Observe the current restore without extending its deadline or starting work.
    async fn restore_status(
        &self,
        ctx: &Context<'_>,
        #[graphql(
            secret,
            desc = "One-time setup code authorizing restore while initial authentication is pending."
        )]
        setup_code: Option<String>,
    ) -> GqlResult<Option<RestoreJobPayload>> {
        require_restore_permission(ctx, setup_code.as_deref()).await?;
        let app = app_from_ctx(ctx)?;
        app.restore_coordinator()
            .snapshot()
            .map(|s| job_payload(&app, s))
            .transpose()
    }
}

#[derive(Default)]
pub struct BackupMutations;

#[Object]
impl BackupMutations {
    /// Create a password-protected backup and return its stored backup metadata.
    async fn create_backup(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Password used to encrypt the new backup bundle.")]
        input: CreateBackupInput,
    ) -> GqlResult<BackupInfoPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let info = app
            .create_backup(&actor, &input.password)
            .await
            .map_err(to_gql_error)?;
        from_backup_info(info).map_err(|error| to_gql_error(AppError::Repository(error)))
    }

    /// Create a short-lived authorization token for downloading an existing backup.
    async fn prepare_backup_download(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Stored backup filename to authorize for download.")]
        input: PrepareBackupDownloadInput,
    ) -> GqlResult<BackupDownloadUrlPayload> {
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let app = app_from_ctx(ctx)?;
        let ticket = app
            .prepare_backup_download(&actor, &input.filename)
            .await
            .map_err(to_gql_error)?;
        let encoded_filename = encode_path_segment(&input.filename);

        Ok(BackupDownloadUrlPayload {
            download_url: format!("/backups/{encoded_filename}/download"),
            download_authorization_token: ticket.token,
            expires_at: parse_datetime(&ticket.expires_at, "backup download expires_at")
                .map_err(to_gql_error)?,
        })
    }

    /// Delete a stored backup by filename and report whether it existed.
    async fn delete_backup(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Stored backup filename to delete.")] input: DeleteBackupInput,
    ) -> GqlResult<DeleteBackupPayload> {
        let app = app_from_ctx(ctx)?;
        let actor = require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
        let filename = input.filename;
        let deleted = app
            .delete_backup(&actor, &filename)
            .await
            .map_err(to_gql_error)?;
        Ok(DeleteBackupPayload { filename, deleted })
    }

    /// Inspect and stage an uploaded restore bundle while setup mode is active.
    /// The returned upload ID remains temporary and must be supplied to the apply operation.
    async fn start_inspect_restore_bundle(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Backup bundle supplied through GraphQL multipart upload.")]
        bundle_upload: Upload,
        #[graphql(desc = "Password required to decrypt the backup bundle.")] password: Option<
            String,
        >,
        #[graphql(
            secret,
            desc = "One-time setup code authorizing restore while initial authentication is pending."
        )]
        setup_code: Option<String>,
    ) -> GqlResult<RestoreJobPayload> {
        require_restore_permission(ctx, setup_code.as_deref()).await?;
        let app = app_from_ctx(ctx)?;
        ensure_setup_mode(&app).await.map_err(to_gql_error)?;

        let restore = restore_context_from_ctx(ctx)?;
        ensure_restore_supported(&restore.datastore_config).map_err(to_gql_error)?;

        let upload = bundle_upload.value(ctx).map_err(|error| {
            to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::RestoreUploadInvalid,
                format!("invalid upload: {error}"),
            ))
        })?;
        let password = normalize_password(password);
        if !upload.filename.to_ascii_lowercase().ends_with(".enc") {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_application::SecurityReason::BackupBundleInvalid,
                "restore requires an encrypted .enc backup bundle",
            )));
        }
        let guard = app.try_acquire_system_maintenance().map_err(to_gql_error)?;

        if !app
            .restore_coordinator()
            .snapshot()
            .is_some_and(|s| s.phase.active())
        {
            prune_stale_restore_uploads(&restore.data_dir).await;
        }
        let disk = Disk::process();
        let upload_id = next_restore_upload_id();
        let upload_dir = restore_upload_dir(&restore.data_dir, &upload_id);
        disk.create_dir(&upload_dir, Parents::Create)
            .await
            .map_err(|error| {
                to_gql_error(AppError::Repository(format!(
                    "failed to create restore staging directory: {}",
                    error.words()
                )))
            })?;
        disk.restrict_to_owner(&upload_dir, OwnerOnly::Directory)
            .await
            .if_present()
            .map_err(|error| {
                to_gql_error(AppError::Repository(format!(
                    "failed to protect restore staging directory: {}",
                    error.words()
                )))
            })?;

        let bundle_path = upload_dir.join(STAGED_BUNDLE_FILENAME);
        let guard = match write_uploaded_bundle(upload, bundle_path, guard).await {
            Ok(guard) => guard,
            Err(error) => {
                let _ = disk.remove(&upload_dir, Remove::Tree).await;
                return Err(to_gql_error(error));
            }
        };

        let (status, _) = app
            .restore_coordinator()
            .start(
                &restore.data_dir,
                &upload_id,
                scryer_application::RestoreJobKind::Inspect,
            )
            .map_err(to_gql_error)?;
        let worker_app = app.clone();
        let id = status.id.clone();
        let deadline = scryer_application::RestoreDeadline::resume(status.expires_at);
        tokio::spawn(async move {
            let _guard = guard;
            let mut run = scryer_application::RestoreRun::start(&worker_app, &id).await;
            if let Some(run) = run.as_mut() {
                run.phase(scryer_application::RestoreJobPhase::Inspecting)
                    .await;
            }
            let result = inspect_staged_upload(
                worker_app.restore_coordinator(),
                &id,
                &deadline,
                upload_dir,
                password,
            )
            .await;
            let outcome = match result {
                Ok(summary) => {
                    worker_app.restore_coordinator().set_summary(summary);
                    worker_app.restore_coordinator().transition(
                        &id,
                        scryer_application::RestoreJobPhase::Complete,
                        None,
                    )
                }
                Err(error) => Err(error),
            };
            // The restore's own record moves first; the run follows it.
            if let Err(error) = outcome {
                tracing_restore_error(&worker_app, &id, &deadline, error.clone());
                if let Some(run) = run {
                    run.failed(&error).await;
                }
            } else if let Some(run) = run {
                run.succeeded(scryer_application::RestoreJobKind::Inspect)
                    .await;
            }
        });
        job_payload(&app, status)
    }

    /// Compatibility operation; accepted work survives a disconnected caller.
    async fn inspect_restore_bundle(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Backup bundle supplied through GraphQL multipart upload.")]
        bundle_upload: Upload,
        #[graphql(desc = "Password required to decrypt the backup bundle.")] password: Option<
            String,
        >,
        #[graphql(
            secret,
            desc = "One-time setup code authorizing restore while initial authentication is pending."
        )]
        setup_code: Option<String>,
    ) -> GqlResult<RestoreInspectPayload> {
        let job = self
            .start_inspect_restore_bundle(ctx, bundle_upload, password, setup_code)
            .await?;
        let app = app_from_ctx(ctx)?;
        let job = wait_for_restore(&app, job.id.as_str()).await?;
        Ok(RestoreInspectPayload {
            upload_id: job.upload_id,
            summary: job.summary.ok_or_else(|| {
                to_gql_error(scryer_application::RestoreCoordinator::lifecycle_error())
            })?,
        })
    }

    /// Stage an inspected restore bundle for application on restart and schedule that restart.
    async fn start_apply_restore_bundle(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Temporary upload ID returned by inspectRestoreBundle.")] upload_id: ID,
        #[graphql(desc = "Password required to decrypt the backup bundle.")] password: Option<
            String,
        >,
        #[graphql(
            secret,
            desc = "One-time setup code authorizing restore while initial authentication is pending."
        )]
        setup_code: Option<String>,
    ) -> GqlResult<RestoreJobPayload> {
        require_restore_permission(ctx, setup_code.as_deref()).await?;
        let app = app_from_ctx(ctx)?;
        ensure_setup_mode(&app).await.map_err(to_gql_error)?;
        if let Some(status) = app.restore_coordinator().snapshot().filter(|s| {
            s.phase.active()
                && s.kind == scryer_application::RestoreJobKind::Apply
                && s.upload_id == upload_id.as_str()
        }) {
            return job_payload(&app, status);
        }
        let maintenance_guard = app.try_acquire_system_maintenance().map_err(to_gql_error)?;

        let restore = restore_context_from_ctx(ctx)?;
        ensure_restore_supported(&restore.datastore_config).map_err(to_gql_error)?;

        let upload_id = upload_id.as_ref().trim();
        if !is_valid_restore_upload_id(upload_id) {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::RestoreUploadIdInvalid,
                "invalid restore upload id",
            )));
        }

        if let Some(status) = resume_failed_restart(
            app.restore_coordinator(),
            &restore.data_dir,
            upload_id,
            &restore.restart,
        )
        .map_err(to_gql_error)?
        {
            drop(maintenance_guard);
            return job_payload(&app, status);
        }

        let bundle_path =
            staged_upload_bundle_path(&restore.data_dir, upload_id).map_err(to_gql_error)?;

        let upload_dir = restore_upload_dir(&restore.data_dir, upload_id);
        let data_dir = restore.data_dir.clone();
        let datastore_config = restore.datastore_config;
        let datastore = restore.datastore.clone();
        let password = normalize_password(password);
        let (status, _) = app
            .restore_coordinator()
            .start(
                &data_dir,
                upload_id,
                scryer_application::RestoreJobKind::Apply,
            )
            .map_err(to_gql_error)?;
        let deadline = scryer_application::RestoreDeadline::resume(status.expires_at);
        let id = status.id.clone();
        let worker_app = app.clone();
        tokio::spawn(async move {
            let _guard = maintenance_guard;
            let mut run = scryer_application::RestoreRun::start(&worker_app, &id).await;
            if let Some(run) = run.as_mut() {
                run.phase(scryer_application::RestoreJobPhase::Draining)
                    .await;
            }
            let work = async {
                worker_app.restore_coordinator().shutdown_workers.cancel();
                worker_app.shutdown_scripts().await;
                worker_app.restore_coordinator().drain(&deadline).await?;
                worker_app.restore_coordinator().transition(
                    &id,
                    scryer_application::RestoreJobPhase::Restoring,
                    None,
                )?;
                if let Some(run) = run.as_mut() {
                    run.phase(scryer_application::RestoreJobPhase::Restoring)
                        .await;
                }
                let worker_deadline = deadline.clone();
                tokio::task::spawn_blocking(move || {
                    worker_deadline.scope_blocking(|| {
                        stage_restore_bundle(
                            data_dir,
                            bundle_path,
                            datastore_config,
                            datastore,
                            password,
                        )
                    })
                })
                .await
                .map_err(|e| AppError::Repository(format!("restore worker failed: {e}")))?
            };
            let result = worker_app
                .restore_coordinator()
                .supervise(&id, &deadline, work)
                .await;
            // A finished or failed apply restarts the process, so the run ends
            // before the step that can start that restart: its last write
            // must not race it.
            match result {
                Ok(summary) => {
                    // The staged copy is no longer needed once the restore is
                    // prepared, and it holds the bundle's instance secrets.
                    let _ = Disk::process().remove(&upload_dir, Remove::Tree).await;
                    worker_app.restore_coordinator().set_summary(summary);
                    match worker_app.restore_coordinator().transition(
                        &id,
                        scryer_application::RestoreJobPhase::Restarting,
                        None,
                    ) {
                        Ok(()) => {
                            if let Some(run) = run {
                                run.succeeded(scryer_application::RestoreJobKind::Apply)
                                    .await;
                            }
                            restore.restart.schedule_restart();
                        }
                        Err(error) => {
                            if let Some(run) = run {
                                run.failed(&error).await;
                            }
                            tracing_restore_error(&worker_app, &id, &deadline, error);
                        }
                    }
                }
                Err(error) => {
                    if let Some(run) = run {
                        run.failed(&error).await;
                    }
                    tracing_restore_error(&worker_app, &id, &deadline, error);
                }
            }
        });
        job_payload(&app, status)
    }

    /// Compatibility operation; restoration is owned by the coordinator.
    async fn apply_restore_bundle(
        &self,
        ctx: &Context<'_>,
        #[graphql(desc = "Temporary upload ID returned by inspectRestoreBundle.")] upload_id: ID,
        #[graphql(desc = "Password required to decrypt the backup bundle.")] password: Option<
            String,
        >,
        #[graphql(
            secret,
            desc = "One-time setup code authorizing restore while initial authentication is pending."
        )]
        setup_code: Option<String>,
    ) -> GqlResult<RestoreApplyPayload> {
        let job = self
            .start_apply_restore_bundle(ctx, upload_id, password, setup_code)
            .await?;
        let app = app_from_ctx(ctx)?;
        let _ = wait_for_restore(&app, job.id.as_str()).await?;
        let summary = app.restore_coordinator().summary().ok_or_else(|| {
            to_gql_error(scryer_application::RestoreCoordinator::lifecycle_error())
        })?;
        Ok(RestoreApplyPayload {
            summary: restore_summary_payload(&summary).map_err(to_gql_error)?,
        })
    }
}

fn normalize_password(password: Option<String>) -> Option<String> {
    password
}

fn restore_upload_dir(data_dir: &Path, upload_id: &str) -> PathBuf {
    data_dir.join(RESTORE_STAGING_DIRNAME).join(upload_id)
}

pub(crate) fn restore_upload_bundle_path(data_dir: &Path, upload_id: &str) -> PathBuf {
    restore_upload_dir(data_dir, upload_id).join(STAGED_BUNDLE_FILENAME)
}

pub(crate) fn pending_restore_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(PENDING_RESTORE_DIRNAME)
}

pub(crate) fn pending_restore_db_path(data_dir: &Path) -> PathBuf {
    pending_restore_dir(data_dir).join(PENDING_RESTORE_DB_FILENAME)
}

pub(crate) fn pending_restore_prepared_bundle_dir(data_dir: &Path) -> PathBuf {
    pending_restore_dir(data_dir).join(PENDING_RESTORE_PREPARED_BUNDLE_DIRNAME)
}

pub(crate) fn pending_restore_instance_secrets_path(data_dir: &Path) -> PathBuf {
    pending_restore_dir(data_dir).join(INSTANCE_SECRETS_ENV_FILENAME)
}

pub(crate) fn pending_restore_ready_path(data_dir: &Path) -> PathBuf {
    pending_restore_dir(data_dir).join(PENDING_RESTORE_READY_FILENAME)
}

pub(crate) fn next_restore_upload_id() -> String {
    let timestamp_micros = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or_default(|duration| duration.as_micros());
    format!("restore_{}_{}", timestamp_micros, std::process::id())
}

#[cfg(test)]
// disk-guard: test, example and build-script code may call the filesystem directly.
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use scryer_interface_core::{
        RestoreDatastoreConfig, RestoreDatastoreEngine, RestoreDatastoreHandle,
    };
    use std::time::Duration;

    /// A uniquely named scratch directory removed when the test ends.
    struct ScratchDir(PathBuf);
    impl ScratchDir {
        fn new() -> Self {
            static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let path = std::env::temp_dir().join(format!(
                "scryer-backup-test-{}-{}",
                next_restore_upload_id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            std::fs::create_dir(&path).unwrap();
            Self(path)
        }
        fn path(&self) -> &Path {
            &self.0
        }
    }
    impl Drop for ScratchDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn background_restore_expired_staging_preserves_existing_and_unrelated_files() {
        let scratch = ScratchDir::new();
        let directory = scratch.path().to_path_buf();
        let pending = pending_restore_dir(&directory);
        std::fs::create_dir(&pending).unwrap();
        let existing = pending.join("existing-stage");
        let unrelated = directory.join("unrelated-file");
        std::fs::write(&existing, b"preserve").unwrap();
        std::fs::write(&unrelated, b"preserve").unwrap();
        let deadline = scryer_application::RestoreDeadline::new();
        deadline.cancel();
        let result = deadline.scope_blocking(|| {
            stage_restore_bundle(
                directory.clone(),
                directory.join("bundle"),
                RestoreDatastoreConfig {
                    engine: RestoreDatastoreEngine::Sqlite,
                    migration_mode: scryer_interface_core::RestoreMigrationMode::Apply,
                },
                RestoreDatastoreHandle::unavailable(),
                None,
            )
        });
        assert_eq!(
            result.unwrap_err().validation_reason(),
            Some(scryer_application::restore_refusal::RestoreRefusal::DeadlineExceeded.code())
        );
        assert_eq!(std::fs::read(existing).unwrap(), b"preserve");
        assert_eq!(std::fs::read(unrelated).unwrap(), b"preserve");
        assert!(!pending_restore_ready_path(&directory).exists());
    }

    #[tokio::test]
    async fn background_restore_failed_inspection_removes_only_its_own_upload() {
        let scratch = ScratchDir::new();
        let upload_dir = restore_upload_dir(scratch.path(), "restore_1_1");
        let sibling_dir = restore_upload_dir(scratch.path(), "restore_2_2");
        std::fs::create_dir_all(&upload_dir).unwrap();
        std::fs::create_dir_all(&sibling_dir).unwrap();
        std::fs::write(
            upload_dir.join(STAGED_BUNDLE_FILENAME),
            b"not a backup bundle",
        )
        .unwrap();
        std::fs::write(sibling_dir.join(STAGED_BUNDLE_FILENAME), b"preserve").unwrap();
        let coordinator = scryer_application::RestoreCoordinator::default();
        let (job, _) = coordinator
            .start(
                scratch.path(),
                "restore_1_1",
                scryer_application::RestoreJobKind::Inspect,
            )
            .unwrap();
        let deadline = scryer_application::RestoreDeadline::resume(job.expires_at);
        let result = tokio::time::timeout(
            Duration::from_mins(1),
            inspect_staged_upload(&coordinator, &job.id, &deadline, upload_dir.clone(), None),
        )
        .await
        .expect("inspection must finish");
        assert!(result.is_err());
        assert!(!upload_dir.exists());
        assert_eq!(
            std::fs::read(sibling_dir.join(STAGED_BUNDLE_FILENAME)).unwrap(),
            b"preserve"
        );
        assert!(scratch.path().join(RESTORE_STAGING_DIRNAME).is_dir());
    }

    #[test]
    fn background_restore_failure_keeps_the_workers_reason_and_sentence() {
        scryer_application::reason_codes! {
            /// A worker's own refusal.
            enum SyntheticReason {
                /// The bundle was refused.
                Refused => "SECURITY_BACKUP_SYNTHETIC_REFUSAL",
            }
        }
        let scratch = ScratchDir::new();
        let coordinator = scryer_application::RestoreCoordinator::default();
        // A failed attempt carrying `reason`, recorded the way a worker leaves it.
        let status = |reason: scryer_application::reason_codes::CarriedReason| {
            let (job, _) = coordinator
                .start(
                    scratch.path(),
                    "restore_1_1",
                    scryer_application::RestoreJobKind::Inspect,
                )
                .unwrap();
            coordinator
                .transition(
                    &job.id,
                    scryer_application::RestoreJobPhase::Failed,
                    Some(reason),
                )
                .unwrap();
            coordinator.snapshot().unwrap()
        };
        let failed = status(SyntheticReason::Refused.into());
        record_failure(
            &failed.id,
            &AppError::validation_refused(SyntheticReason::Refused, "synthetic sentence"),
        );
        let error = restore_failure_error(&failed);
        assert_eq!(
            error.validation_reason(),
            Some(SyntheticReason::Refused.code())
        );
        assert_eq!(
            to_gql_error(error).message,
            "validation: synthetic sentence"
        );

        let interrupted = scryer_application::restore_refusal::RestoreRefusal::Interrupted;
        let failed = status(interrupted.into());
        record_failure(
            &failed.id,
            &AppError::Repository("synthetic storage failure".to_owned()),
        );
        let error = restore_failure_error(&failed);
        assert_eq!(error.validation_reason(), Some(interrupted.code()));
        assert!(error.to_string().contains("synthetic storage failure"));

        let deadline = scryer_application::restore_refusal::RestoreRefusal::DeadlineExceeded;
        let error = restore_failure_error(&status(deadline.into()));
        assert_eq!(error.validation_reason(), Some(deadline.code()));
    }

    #[test]
    fn background_restore_failed_restart_resumes_from_the_prepared_stage() {
        let scratch = ScratchDir::new();
        let restart_requests = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let requests = restart_requests.clone();
        let restart = scryer_interface_core::RestoreRestartHandle::new(move || {
            requests.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        });
        let coordinator = scryer_application::RestoreCoordinator::default();
        let (job, _) = coordinator
            .start(
                scratch.path(),
                "restore_1_1",
                scryer_application::RestoreJobKind::Apply,
            )
            .unwrap();
        coordinator
            .transition(
                &job.id,
                scryer_application::RestoreJobPhase::Failed,
                Some(scryer_application::restore_refusal::RestoreRefusal::RestartFailed.into()),
            )
            .unwrap();

        // Without the ready marker the stage is gone: nothing changes, and the
        // normal path reports the upload the successful stage removed.
        assert!(
            resume_failed_restart(&coordinator, scratch.path(), "restore_1_1", &restart)
                .unwrap()
                .is_none()
        );
        assert_eq!(
            coordinator.snapshot().unwrap().phase,
            scryer_application::RestoreJobPhase::Failed
        );
        assert_eq!(
            restart_requests.load(std::sync::atomic::Ordering::SeqCst),
            0
        );
        assert_eq!(
            staged_upload_bundle_path(scratch.path(), "restore_1_1")
                .unwrap_err()
                .reason(),
            Some(scryer_interface_core::refusal::InterfaceReason::RestoreUploadNotFound.code())
        );

        std::fs::create_dir_all(pending_restore_dir(scratch.path())).unwrap();
        std::fs::write(pending_restore_ready_path(scratch.path()), b"ready").unwrap();
        // Another upload's retry does not resume this attempt.
        assert!(
            resume_failed_restart(&coordinator, scratch.path(), "restore_2_2", &restart)
                .unwrap()
                .is_none()
        );
        let resumed = resume_failed_restart(&coordinator, scratch.path(), "restore_1_1", &restart)
            .unwrap()
            .expect("a failed restart with a ready stage resumes");
        assert_eq!(resumed.id, job.id);
        assert_eq!(
            coordinator.snapshot().unwrap().phase,
            scryer_application::RestoreJobPhase::Restarting
        );
        assert_eq!(
            restart_requests.load(std::sync::atomic::Ordering::SeqCst),
            1
        );
        assert!(!scratch.path().join(RESTORE_STAGING_DIRNAME).exists());
        assert!(pending_restore_ready_path(scratch.path()).is_file());
    }

    #[test]
    fn background_restore_upload_ids_stay_one_plain_directory_name() {
        assert!(is_valid_restore_upload_id(&next_restore_upload_id()));
        for invalid in ["", ".", "..", "../x", "a/b", "a\\b", "C:", "a b", "a\0b"] {
            assert!(!is_valid_restore_upload_id(invalid), "{invalid:?}");
        }
    }
}
