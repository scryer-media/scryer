use crate::backup::*;
use async_graphql::{Context, Result as GqlResult};
use chrono::{DateTime, Utc};
use scryer_application::disk::{
    Access, Disk, EntryKind, IfPresent, Open, OwnerOnly, Parents, PathReading, Remove, Replace,
};
use scryer_application::{
    AppError, AppUseCase, BackupBundleInspectSummary, inspect_backup_bundle,
    prepare_backup_restore_payload, validate_inspected_bundle_is_restorable,
};
use scryer_domain::AppPermission;
use scryer_interface_core::{
    RestoreDatastoreConfig, RestoreDatastoreEngine, RestoreDatastoreHandle,
    RestoreSqliteDatastoreRequest,
};
use scryer_interface_core::{app_from_ctx, require_config_app_permission, to_gql_error};
use scryer_interface_media::types::{BackupRowCountPayload, Long};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::time::SystemTime;

pub(crate) fn job_payload(
    app: &AppUseCase,
    status: scryer_application::RestoreJobStatus,
) -> GqlResult<RestoreJobPayload> {
    use scryer_application::{RestoreJobKind as K, RestoreJobPhase as P};
    let message = matches!(status.phase, P::Failed | P::Interrupted)
        .then(|| recorded_failure(&status.id))
        .flatten()
        .map(|error| to_gql_error(error).message);
    Ok(RestoreJobPayload {
        id: status.id.into(),
        upload_id: status.upload_id.into(),
        kind: match status.kind {
            K::Inspect => "inspect",
            K::Apply => "apply",
        }
        .into(),
        phase: match status.phase {
            P::Inspecting => "inspecting",
            P::Draining => "draining",
            P::Restoring => "restoring",
            P::Cancelling => "cancelling",
            P::Restarting => "restarting",
            P::Complete => "complete",
            P::Failed => "failed",
            P::Interrupted => "interrupted",
        }
        .into(),
        started_at: status.started_at,
        expires_at: status.expires_at,
        reason: status.reason,
        message,
        import_percent: status.import_percent.map(i32::from),
        summary: app
            .restore_coordinator()
            .summary()
            .as_ref()
            .map(restore_summary_payload)
            .transpose()
            .map_err(to_gql_error)?,
    })
}

// A first-run code authorizes only restore controls, never an administrator
// session or unrelated GraphQL operations. It remains retryable until restart.

pub(crate) async fn require_restore_permission(
    ctx: &Context<'_>,
    setup_code: Option<&str>,
) -> GqlResult<()> {
    use scryer_application::initial_auth::{SetupState, refusal};
    let app = app_from_ctx(ctx)?;
    if matches!(
        app.initial_authentication_state()
            .await
            .map_err(to_gql_error)?,
        Some(SetupState::Choice)
    ) {
        let Some(request) = ctx.data_opt::<scryer_interface_core::InitialAuthenticationRequest>()
        else {
            return Err(to_gql_error(AppError::validation_refused(
                refusal::REQUIRED,
                "initial restore requires an admitted HTTP setup request",
            )));
        };
        return scryer_interface_core::auth_runtime_from_ctx(ctx)
            .initial_authentication
            .verify(request.client_ip, setup_code)
            .map_err(to_gql_error);
    }
    require_config_app_permission(ctx, AppPermission::ManageSystemSettings).await?;
    Ok(())
}

/// The error a worker in this process last failed with, keyed by attempt id.
/// The coordinator persists only the reason code; this keeps the original
/// error so callers still waiting on the attempt receive it unchanged.

pub(crate) static LAST_RESTORE_FAILURE: std::sync::Mutex<Option<(String, AppError)>> =
    std::sync::Mutex::new(None);

pub(crate) fn record_failure(id: &str, error: &AppError) {
    *LAST_RESTORE_FAILURE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((id.to_owned(), error.clone()));
}

pub(crate) fn recorded_failure(id: &str) -> Option<AppError> {
    LAST_RESTORE_FAILURE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .as_ref()
        .filter(|(failed, _)| failed == id)
        .map(|(_, error)| error.clone())
}

/// The error a failed or interrupted attempt reports: the worker's own error
/// when the attempt kept its reason, otherwise the attempt's recorded reason.

pub(crate) fn restore_failure_error(status: &scryer_application::RestoreJobStatus) -> AppError {
    let recorded = recorded_failure(&status.id);
    if let Some(error) = recorded
        .as_ref()
        .filter(|error| error.validation_reason().is_some())
        .filter(|error| error.validation_reason() == status.reason.as_deref())
    {
        return error.clone();
    }
    let reason = scryer_application::restore_refusal::ALL
        .iter()
        .copied()
        .find(|reason| Some(*reason) == status.reason.as_deref())
        .unwrap_or(scryer_application::restore_refusal::RESTORE_INTERRUPTED);
    match recorded {
        Some(AppError::ValidationRefused { message, .. })
        | Some(AppError::ValidationRefusedWithCount { message, .. }) => {
            AppError::validation_refused(reason, message)
        }
        Some(error) => AppError::validation_refused(reason, error.to_string()),
        None => AppError::validation_refused(
            reason,
            "Restore did not complete; see restore status and server logs",
        ),
    }
}

pub(crate) async fn wait_for_restore(app: &AppUseCase, id: &str) -> GqlResult<RestoreJobPayload> {
    loop {
        let notified = app.restore_coordinator().changed.notified();
        tokio::pin!(notified);
        notified.as_mut().enable();
        if let Some(status) = app.restore_coordinator().snapshot().filter(|s| s.id == id) {
            use scryer_application::RestoreJobPhase as P;
            if matches!(status.phase, P::Complete | P::Restarting) {
                return job_payload(app, status);
            }
            if matches!(status.phase, P::Failed | P::Interrupted) {
                return Err(to_gql_error(restore_failure_error(&status)));
            }
        } else {
            return Err(to_gql_error(
                scryer_application::RestoreCoordinator::lifecycle_error(),
            ));
        }
        notified.await;
    }
}

pub(crate) fn tracing_restore_error(
    app: &AppUseCase,
    id: &str,
    deadline: &scryer_application::RestoreDeadline,
    error: AppError,
) {
    record_failure(id, &error);
    app.restore_coordinator().fail(id, deadline, error);
}

/// Inspect one staged upload under the attempt's deadline. A bundle that fails
/// inspection is never applied, so its upload directory is removed.

pub(crate) async fn inspect_staged_upload(
    coordinator: &scryer_application::RestoreCoordinator,
    id: &str,
    deadline: &scryer_application::RestoreDeadline,
    upload_dir: PathBuf,
    password: Option<String>,
) -> Result<BackupBundleInspectSummary, AppError> {
    let worker_deadline = deadline.clone();
    let bundle_path = upload_dir.join(STAGED_BUNDLE_FILENAME);
    let work = async {
        tokio::task::spawn_blocking(move || {
            worker_deadline.scope_blocking(|| {
                let summary = inspect_backup_bundle(&bundle_path, password.as_deref())?;
                worker_deadline.check()?;
                validate_inspected_bundle_is_restorable(&summary)?;
                Ok::<_, AppError>(summary)
            })
        })
        .await
        .unwrap_or_else(|error| {
            Err(AppError::Repository(format!(
                "restore inspection worker failed: {error}"
            )))
        })
    };
    let result = coordinator.supervise(id, deadline, work).await;
    if result.is_err() {
        let _ = Disk::process().remove(&upload_dir, Remove::Tree).await;
    }
    result
}

/// A successful stage removed its upload, so a restart whose launcher failed is
/// retried from the prepared stage instead of staging again. The ready marker
/// is checked first: without it the stage is gone, the record is left as it
/// is, and the caller reports the missing upload.

pub(crate) fn resume_failed_restart(
    coordinator: &scryer_application::RestoreCoordinator,
    data_dir: &Path,
    upload_id: &str,
    restart: &scryer_interface_core::RestoreRestartHandle,
) -> Result<Option<scryer_application::RestoreJobStatus>, AppError> {
    if Disk::process()
        .follow_blocking(&pending_restore_ready_path(data_dir))
        .kind()
        != Some(EntryKind::File)
    {
        return Ok(None);
    }
    let Some(status) = coordinator.resume_failed_restart(upload_id)? else {
        return Ok(None);
    };
    restart.schedule_restart();
    Ok(Some(status))
}

pub(crate) fn staged_upload_bundle_path(
    data_dir: &Path,
    upload_id: &str,
) -> Result<PathBuf, AppError> {
    let bundle_path = restore_upload_bundle_path(data_dir, upload_id);
    if Disk::process().follow_blocking(&bundle_path).exists() != Some(true) {
        return Err(AppError::not_found_reason(
            scryer_interface_core::refusal::INTERFACE_RESTORE_UPLOAD_NOT_FOUND,
            "restore upload could not be found; inspect the bundle again",
        ));
    }
    Ok(bundle_path)
}

pub(crate) fn encode_path_segment(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(byte as char);
        } else {
            use std::fmt::Write as _;
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

/// Upload ids are generated by `next_restore_upload_id`; accepting only its
/// alphabet keeps a supplied id to one plain directory name under staging
/// (no separators, `.`/`..`, or drive prefixes).

pub(crate) fn is_valid_restore_upload_id(upload_id: &str) -> bool {
    !upload_id.is_empty()
        && upload_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}

pub(crate) async fn ensure_setup_mode(app: &AppUseCase) -> Result<(), AppError> {
    if app.setup_complete().await? {
        return Err(AppError::validation_refused(
            scryer_interface_core::refusal::INTERFACE_RESTORE_SETUP_REQUIRED,
            "restore is only available while setup is still incomplete",
        ));
    }
    Ok(())
}

pub(crate) fn ensure_restore_supported(
    _datastore_config: &RestoreDatastoreConfig,
) -> Result<(), AppError> {
    Ok(())
}

pub(crate) fn parse_datetime(value: &str, field: &str) -> Result<DateTime<Utc>, AppError> {
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| {
            AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_TIMESTAMP_INVALID,
                format!("invalid {field} timestamp: {error}"),
            )
        })
}

pub(crate) fn restore_summary_payload(
    summary: &BackupBundleInspectSummary,
) -> Result<RestoreSummaryPayload, AppError> {
    Ok(RestoreSummaryPayload {
        format_version: summary.format_version.clone(),
        created_at: parse_datetime(&summary.created_at, "restore summary created_at")?,
        source_scryer_version: summary.source_scryer_version.clone(),
        source_engine: summary.source_engine.clone(),
        source_migration_key: summary.source_migration_key.clone(),
        encrypted: summary.encrypted,
        row_counts: summary
            .row_counts
            .iter()
            .map(|(table, row_count)| BackupRowCountPayload {
                table: table.clone(),
                row_count: Long::from_u64_saturating(*row_count),
            })
            .collect(),
        total_rows: Long::from_u64_saturating(summary.total_rows()),
    })
}

pub(crate) async fn prune_stale_restore_uploads(data_dir: &Path) {
    let disk = Disk::process();
    let Ok(entries) = disk.list(data_dir.join(RESTORE_STAGING_DIRNAME)).await else {
        return;
    };
    let cutoff = SystemTime::now().checked_sub(Duration::from_secs(RESTORE_UPLOAD_TTL_SECONDS));

    for entry in entries {
        // The removal is decided on an uncached read of the entry, never on the
        // listing.
        let PathReading::Known {
            kind: EntryKind::Directory,
            modified,
            ..
        } = disk.uncached(&entry.path).await
        else {
            continue;
        };
        let expired = modified
            .zip(cutoff)
            .is_some_and(|(modified, cutoff)| modified < cutoff);
        if expired {
            let _ = disk.remove(entry.path, Remove::Tree).await;
        }
    }
}

pub(crate) async fn write_uploaded_bundle(
    upload: async_graphql::UploadValue,
    bundle_path: PathBuf,
    guard: tokio::sync::OwnedMutexGuard<()>,
) -> Result<tokio::sync::OwnedMutexGuard<()>, AppError> {
    tokio::task::spawn_blocking(move || {
        let mut output = Disk::process()
            .open_blocking(&bundle_path, Open::create())
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to create restore staging bundle: {}",
                    error.words()
                ))
            })?;
        let mut reader = upload.content;
        std::io::copy(&mut reader, &mut output).map_err(|error| {
            AppError::Repository(format!("failed to write restore staging bundle: {error}"))
        })?;
        output.flush().map_err(|error| {
            AppError::Repository(format!("failed to flush restore staging bundle: {error}"))
        })?;
        ensure_owner_only_permissions(&bundle_path).map_err(|error| {
            AppError::Repository(format!("failed to protect restore staging bundle: {error}"))
        })?;
        Ok(guard)
    })
    .await
    .map_err(|error| AppError::Repository(format!("restore upload worker failed: {error}")))?
}

pub(crate) fn stage_restore_bundle(
    data_dir: PathBuf,
    bundle_path: PathBuf,
    datastore_config: RestoreDatastoreConfig,
    datastore: RestoreDatastoreHandle,
    password: Option<String>,
) -> Result<BackupBundleInspectSummary, AppError> {
    scryer_application::check_restore_deadline()?;
    let pending_dir = pending_restore_dir(&data_dir);
    let pending_db_path = pending_restore_db_path(&data_dir);
    let pending_prepared_bundle_dir = pending_restore_prepared_bundle_dir(&data_dir);
    let pending_secrets_path = pending_restore_instance_secrets_path(&data_dir);
    let pending_ready_path = pending_restore_ready_path(&data_dir);
    let disk = Disk::process();
    let _ = disk.remove_blocking(&pending_dir, Remove::Tree);
    disk.create_dir_blocking(&pending_dir, Parents::Create)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to create pending restore directory: {}",
                error.words()
            ))
        })?;
    ensure_owner_only_dir_permissions(&pending_dir).map_err(|error| {
        AppError::Repository(format!(
            "failed to protect pending restore directory: {error}"
        ))
    })?;

    let result = (|| match datastore_config.engine {
        RestoreDatastoreEngine::Postgres => {
            let prepared = prepare_backup_restore_payload(&bundle_path, password.as_deref())?;
            let summary = prepared.summary();
            let instance_secrets_env = prepared.instance_secrets_env()?;
            write_owner_only_file_atomically(&pending_secrets_path, &instance_secrets_env)?;
            prepared.persist_extracted_dir(&pending_prepared_bundle_dir)?;
            Ok::<_, AppError>(summary)
        }
        RestoreDatastoreEngine::Sqlite => {
            let prepared =
                datastore.restore_sqlite_bundle_to_path(RestoreSqliteDatastoreRequest {
                    target_db_path: pending_db_path.clone(),
                    migration_mode: datastore_config.migration_mode,
                    bundle_path: bundle_path.clone(),
                    passphrase: password.clone(),
                })?;

            write_owner_only_file_atomically(
                &pending_secrets_path,
                &prepared.instance_secrets_env(),
            )?;

            let summary = prepared.summary().clone();
            ensure_owner_only_permissions(&pending_db_path).map_err(|error| {
                AppError::Repository(format!(
                    "failed to protect pending restore database: {error}"
                ))
            })?;
            Ok::<_, AppError>(summary)
        }
    })();

    let result = result.and_then(|summary| {
        scryer_application::check_restore_deadline()?;
        Ok(summary)
    });
    match result {
        Ok(summary) => {
            let marker_result = disk
                .write_blocking(
                    &pending_ready_path,
                    b"ready",
                    Replace::Allowed,
                    Access::Default,
                )
                .map_err(std::io::Error::from)
                .and_then(|()| ensure_owner_only_permissions(&pending_ready_path));
            if let Err(error) = marker_result {
                let _ = disk.remove_blocking(&pending_dir, Remove::Tree);
                return Err(AppError::Repository(format!(
                    "failed to mark pending restore ready: {error}"
                )));
            }
            Ok(summary)
        }
        Err(error) => {
            let _ = disk.remove_blocking(&pending_dir, Remove::Tree);
            Err(error)
        }
    }
}

/// Narrow `path` to its owner where the platform has owner permissions; a
/// missing path is left as it is.

pub(crate) fn restrict_to_owner(path: &Path, what: OwnerOnly) -> std::io::Result<()> {
    Disk::process()
        .restrict_to_owner_blocking(path, what)
        .if_present()
        .map(drop)
        .map_err(std::io::Error::from)
}

pub(crate) fn ensure_owner_only_permissions(path: &Path) -> std::io::Result<()> {
    restrict_to_owner(path, OwnerOnly::File)
}

pub(crate) fn ensure_owner_only_dir_permissions(path: &Path) -> std::io::Result<()> {
    restrict_to_owner(path, OwnerOnly::Directory)
}

pub(crate) fn write_owner_only_file_atomically(
    path: &Path,
    contents: &str,
) -> Result<(), AppError> {
    Disk::process()
        .write_durable_blocking(
            path,
            contents.as_bytes(),
            Replace::Allowed,
            Access::OwnerOnly,
        )
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to write restore secrets {}: {}",
                path.display(),
                error.words()
            ))
        })
}
