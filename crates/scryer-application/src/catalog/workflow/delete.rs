#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TitleLogicalDeleteOptions {
    pub(crate) purge_recycle_bin_entries: bool,
    /// Record the title, in the transaction that deletes its row, as one
    /// whose recycle-bin entries the next housekeeping pass removes for good.
    pub(crate) record_recycle_purge: bool,
    pub(crate) explicit_download_retirement: bool,
    pub(crate) append_title_deleted_event: bool,
    /// Media file paths the title tracked before its files were deleted from
    /// disk; reported on the title-deleted event. Empty for catalog-only
    /// deletes.
    pub(crate) deleted_paths: Vec<String>,
}

/// Titles a deletion job that keeps files on disk admits and deletes
/// together. A multiple of the progress checkpoint interval, so every full
/// chunk ends on a checkpoint.
const TITLE_DELETE_CHUNK: usize = 64;

/// Titles a library deletion job deletes together, with one progress write
/// after each chunk.
pub(crate) const LIBRARY_DELETE_CHUNK: usize = TITLE_DELETE_CHUNK;

/// Catalog-cleanup failures carry the deletion reason code.
fn title_cleanup_error(error: AppError) -> AppError {
    match error {
        AppError::Repository(message)
        | AppError::RepositoryFailure { message, .. }
        | AppError::RepositoryFailed { message, .. } => AppError::RepositoryFailed {
            message,
            reason: deletion_reason::TitleDeleteReason::CatalogCleanupFailed.code(),
        },
        other => crate::delete_refusal::classify_validation(
            other,
            deletion_reason::TitleDeleteReason::CatalogCleanupFailed,
        ),
    }
}

/// Files one title's result into a deletion job's summary.
fn record_title_deletion_result(
    title_id: String,
    result: AppResult<()>,
    succeeded_title_ids: &mut Vec<String>,
    failures: &mut Vec<TitleDeletionFailure>,
) {
    match result {
        Ok(()) => succeeded_title_ids.push(title_id),
        Err(error) => failures.push(TitleDeletionFailure {
            title_id,
            reason: error.reason().map(str::to_owned),
            error: error.to_string(),
        }),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteTitlesJobItem {
    pub title_id: String,
    pub preview_fingerprint: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeleteTitlesJobRequest {
    pub items: Vec<DeleteTitlesJobItem>,
    pub delete_files_on_disk: bool,
    pub typed_confirmation: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DeleteTitlesJobAccepted {
    pub job_run: JobRun,
    pub accepted_title_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct DeleteMediaFileJobAccepted {
    pub job_run: JobRun,
}

/// How the on-disk half of a media-file delete is authorized.
#[derive(Clone, Debug)]
pub(crate) enum MediaFileDiskDeletion {
    /// Leave the files on disk; only catalog rows are removed.
    Keep,
    /// Delete from disk after validating this file's own preview fingerprint.
    DeleteConfirmed(DeleteExecutionConfirmation),
    /// Remove from disk the way a single-file delete confirmation chose,
    /// after validating this file's own preview fingerprint (the manifest
    /// part, without the bin state) and that the recycle bin still allows
    /// `disposal`.
    DisposeConfirmed {
        confirmation: DeleteExecutionConfirmation,
        disposal: crate::MediaFileDisposal,
        /// The bin state the preview recorded; `None` for a paired film
        /// file whose own preview did not record one.
        previewed_recycle_bin: Option<bool>,
    },
    DeleteByPolicy {
        plan: crate::library::user_delete::PolicyMediaFileDeletePlan,
        authorization: crate::PolicyDeleteAuthorization,
    },
    /// Delete from disk; an aggregate preview covering this file was already
    /// validated by the caller.
    DeletePreapproved,
    /// Remove strictly the media file with no preview, into the recycle bin
    /// when the bin of its root is on and outright when it is off; see
    /// [`crate::AppUseCase::start_remove_media_file_only_job`].
    RemoveFileOnly,
}

/// How a single media-file delete job takes the file off the disk.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MediaFileJobDisposal {
    /// As the confirmed delete preview says.
    Confirmed,
    /// As the confirmed single-file preview says, disposed of as chosen.
    Disposed(crate::MediaFileDisposal),
    /// Strictly the media file, by the bin state read when it runs.
    FileOnly,
}

/// One media file that could not be deleted during a batch delete.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct MediaFileBatchFailure {
    file_id: String,
    error: String,
}

/// Outcome of the batch deletion run loop. Internal to the job; it is
/// persisted as the run's `summary_json` rather than returned to callers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct MediaFileBatchOutcome {
    deleted_file_ids: Vec<String>,
    failed: Vec<MediaFileBatchFailure>,
}

/// How the files of a batch delete were chosen, and what authorized taking
/// each off the disk.
#[derive(Clone, Debug)]
enum MediaFileBatch {
    /// Every file of chosen episodes of one title, covered by one aggregate
    /// preview.
    Episodes { title_id: String },
    /// An explicit choice of files. Each leaves the disk as the single-file
    /// delete takes it, against its own confirmed preview.
    Chosen {
        disposal: crate::MediaFileDisposal,
        typed_confirmation: Option<String>,
        excluded: Vec<crate::ExcludedMediaFile>,
    },
}

impl MediaFileBatch {
    /// The one title an episode batch works on; a choice of files may span
    /// several.
    fn title_id(&self) -> Option<&str> {
        match self {
            Self::Episodes { title_id } => Some(title_id),
            Self::Chosen { .. } => None,
        }
    }
}

/// One file of a batch delete.
#[derive(Clone, Debug)]
struct MediaFileBatchItem {
    file_id: String,
    title_id: String,
    episode_ids: Vec<String>,
    /// The fingerprint of the file's own confirmed preview, or why that
    /// preview could not be built. `None` when no preview was needed: the
    /// file stays on disk.
    preview: Option<Result<String, String>>,
}

/// A media file a delete took off the disk, as
/// [`AppUseCase::after_media_files_deleted`] needs it.
#[derive(Clone, Debug)]
pub(crate) struct DeletedMediaFile {
    title_id: String,
    /// Whether it was a main file of its title rather than an additional
    /// version.
    main_file: bool,
    /// Every episode it was linked to.
    episode_ids: Vec<String>,
    /// Every film of its series it was linked to.
    series_movie_link_ids: Vec<String>,
}

impl DeletedMediaFile {
    /// `file` with the episodes it is linked to, read before its row goes.
    fn of(file: &TitleMediaFile, episode_ids: Vec<String>) -> Self {
        Self {
            title_id: file.title_id.clone(),
            main_file: file.role.is_primary(),
            episode_ids,
            series_movie_link_ids: file.series_movie_link_ids.clone(),
        }
    }
}

/// What a file delete stopped monitoring.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnmonitoredByDelete {
    /// Episodes whose files are all gone.
    #[serde(rename = "unmonitoredEpisodeIds")]
    pub episode_ids: Vec<String>,
    /// Seasons that followed their episodes out of monitoring.
    #[serde(rename = "unmonitoredCollectionIds")]
    pub collection_ids: Vec<String>,
    /// Film titles whose last main file is gone.
    #[serde(rename = "unmonitoredTitleIds")]
    pub title_ids: Vec<String>,
    /// Films linked into a series whose last main file is gone.
    #[serde(rename = "unmonitoredSeriesMovieLinkIds")]
    pub series_movie_link_ids: Vec<String>,
}

/// Outcome of a single media-file deletion job, persisted as the run's
/// `summary_json`.
#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaFileDeletionSummary {
    file_id: String,
    delete_from_disk: bool,
    #[serde(flatten)]
    unmonitored: UnmonitoredByDelete,
}

/// Where a batch delete is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum MediaFileBatchPhase {
    /// Registered; no file worked on yet.
    Queued,
    /// Taking files off the disk and out of the catalog.
    DeletingFiles,
    /// Taking files out of the catalog; they stay on disk.
    CleaningCatalog,
    /// Every file was worked on.
    Completed,
}

fn serialize_job_run_status<S: serde::Serializer>(
    status: &JobRunStatus,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(status.as_str())
}

/// Accepted batch episode-file deletion: the background run plus the media
/// files it will work through.
#[derive(Clone, Debug)]
pub struct DeleteEpisodeFilesJobAccepted {
    pub job_run: JobRun,
    pub accepted_file_ids: Vec<String>,
}

/// Accepted deletion of an explicit choice of media files: the background run,
/// the files it will work through, and the chosen files it leaves alone.
#[derive(Clone, Debug)]
pub struct DeleteMediaFilesJobAccepted {
    pub job_run: JobRun,
    pub accepted_file_ids: Vec<String>,
    pub excluded: Vec<crate::ExcludedMediaFile>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaFileBatchProgress {
    #[serde(serialize_with = "serialize_job_run_status")]
    status: JobRunStatus,
    phase: MediaFileBatchPhase,
    #[serde(skip_serializing_if = "Option::is_none")]
    title_id: Option<String>,
    delete_from_disk: bool,
    total: usize,
    processed: usize,
    deleted: usize,
    failed: usize,
    current_file_id: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaFileBatchSummary {
    #[serde(skip_serializing_if = "Option::is_none")]
    title_id: Option<String>,
    delete_from_disk: bool,
    deleted_file_ids: Vec<String>,
    failed: Vec<MediaFileBatchFailure>,
    /// Chosen files the run leaves alone, each with the reason.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    excluded: Vec<crate::ExcludedMediaFile>,
    /// What the run stopped monitoring because its files were deleted.
    #[serde(flatten)]
    unmonitored: UnmonitoredByDelete,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleDeletionProgress {
    status: String,
    phase: String,
    total: usize,
    processed: usize,
    succeeded: usize,
    failed: usize,
    current_title: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleDeletionFailure {
    title_id: String,
    error: String,
    reason: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleDeletionSummary {
    /// Requested titles; `succeeded` and `failed` count only these.
    total: usize,
    succeeded: usize,
    failed: usize,
    succeeded_title_ids: Vec<String>,
    failures: Vec<TitleDeletionFailure>,
    /// Other titles' film files a both-names choice was to remove and did
    /// not, each under the title that keeps it. Those titles were never
    /// requested, so they are not counted above.
    linked_film_file_failures: Vec<TitleDeletionFailure>,
}
impl AppUseCase {
    pub(crate) async fn should_remove_completed_download(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
        client_id: &str,
    ) -> bool {
        match self
            .read_download_client_routing_entry(library_id, facet, client_id)
            .await
            .ok()
            .flatten()
        {
            Some(entry) => entry.remove_completed,
            None => default_download_client_routing_entry().remove_completed,
        }
    }
}
impl AppUseCase {
    pub(crate) async fn should_remove_failed_download(
        &self,
        library_id: Option<&str>,
        facet: &MediaFacet,
        client_id: &str,
    ) -> bool {
        match self
            .read_download_client_routing_entry(library_id, facet, client_id)
            .await
            .ok()
            .flatten()
        {
            Some(entry) => entry.remove_failed,
            None => default_download_client_routing_entry().remove_failed,
        }
    }
}
impl AppUseCase {
    pub async fn delete_title(
        &self,
        actor: &User,
        id: &str,
        delete_files_on_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
    ) -> AppResult<()> {
        self.delete_title_with_linked_film(
            actor,
            id,
            delete_files_on_disk,
            delete_confirmation,
            None,
        )
        .await
    }

    /// [`Self::delete_title`] for a title that may share a film file with
    /// another title. A delete with files of a paired title needs `linked`;
    /// with [`crate::LinkedFilmChoice::BothNames`] the other titles' film
    /// files are removed after this title, and the other titles stay. A
    /// failure there keeps that file and answers with
    /// `FILM_LINK_SECOND_DELETE_FAILED`.
    pub async fn delete_title_with_linked_film(
        &self,
        actor: &User,
        id: &str,
        delete_files_on_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
    ) -> AppResult<()> {
        let item = DeleteTitlesJobItem {
            title_id: id.to_owned(),
            preview_fingerprint: delete_confirmation
                .as_ref()
                .map(|value| value.preview_fingerprint.clone()),
        };
        let typed_confirmation = delete_confirmation
            .as_ref()
            .and_then(|value| value.typed_confirmation.as_deref());
        let followers = if delete_files_on_disk {
            self.linked_film_titles_to_delete(
                actor,
                std::slice::from_ref(&item.title_id),
                linked.as_ref(),
            )
            .await?
        } else {
            Default::default()
        };
        // Removing both names counts this title's files and the other
        // titles' film files toward the typed confirmation, checked before
        // anything is removed.
        if !followers.items.is_empty()
            && typed_confirmation.map(str::trim)
                != Some(crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE)
        {
            let this = self
                .preview_delete_title_files_unpaired(actor, &item.title_id)
                .await?;
            let mut previews = followers.previews.clone();
            previews.push(crate::library::user_delete::DeleteTitlePreviewResult {
                title_id: item.title_id.clone(),
                preview: Some(this),
                error: None,
            });
            if crate::library::user_delete::aggregate_delete_title_previews(&previews)
                .requires_typed_confirmation
            {
                return Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::TypedConfirmationRequired,
                    format!(
                        "typed confirmation is required; enter {}",
                        crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE,
                    ),
                ));
            }
        }
        self.delete_title_job_item(actor, &item, delete_files_on_disk, typed_confirmation)
            .await?;
        for other in &followers.items {
            self.delete_linked_film_other_file(actor, other, typed_confirmation)
                .await
                .map_err(|error| {
                    crate::import_workflow::film_link::second_delete_failed(&other.title_id, error)
                })?;
        }
        Ok(())
    }

    /// After a both-names title delete removed the requested titles: remove
    /// another title's film file for the pair. The other title stays, like a
    /// single file delete. Grants are read again, and the file is read again
    /// by id; a file already gone removes nothing, and one now under another
    /// title is refused as a stale preview.
    pub(crate) async fn delete_linked_film_other_file(
        &self,
        actor: &User,
        other: &crate::import_workflow::film_link::LinkedFilmOtherFile,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let Some(media_file) = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&other.file_id)
            .await?
        else {
            return Ok(());
        };
        let stale = || {
            AppError::validation_refused(
                crate::delete_refusal::DeleteRefusal::PreviewStale,
                "the other title's film file changed; preview the delete again",
            )
        };
        if media_file.title_id != other.title_id {
            return Err(stale());
        }
        // The grant is checked against the library the title is in now, not
        // the one the preview saw.
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&media_file.title_id)
            .await?
            .ok_or_else(stale)?;
        let mut current_actor = actor.clone();
        current_actor.authorization = self.load_user_authorization(actor).await?;
        self.require_library_permission(
            &current_actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.delete_media_file_authorized(
            &current_actor,
            media_file,
            MediaFileDiskDeletion::DeleteConfirmed(DeleteExecutionConfirmation {
                preview_fingerprint: other.preview_fingerprint.clone(),
                typed_confirmation: typed_confirmation.map(str::to_owned),
            }),
        )
        .await?;
        Ok(())
    }

    /// Lifecycle-policy variant of [`Self::delete_title`] with files on disk.
    /// The same fresh-manifest fingerprint check applies; the
    /// human typed confirmation is replaced by the typed policy authorization,
    /// and the actor recorded on the logical cleanup is the system actor the
    /// action handler runs as. Only the lifecycle action executor calls this.
    pub(crate) async fn delete_title_by_policy(
        &self,
        actor: &User,
        id: &str,
        preview_fingerprint: &str,
        authorization: &crate::PolicyDeleteAuthorization,
    ) -> AppResult<()> {
        let delete_guard = self.acquire_title_delete_guard(id).await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        // A scheduled destructive action is a delete like any other: a title an
        // operation is mid-move stays out of reach (FR-084). The executor's
        // safety recheck holds the candidate before it gets here; this is the
        // choke point's own guarantee for any caller that did not.
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::LIFECYCLE_DELETE_ENTRY,
                &title.id,
            )
            .await?;

        delete_guard.activate();
        let deleted_paths = self.tracked_media_file_paths(id).await;
        self.execute_delete_title_files_by_policy(
            id,
            preview_fingerprint,
            authorization,
            &delete_guard,
        )
        .await?;
        let deleted_paths = paths_no_longer_on_disk(deleted_paths).await;

        // A list that added the title would add it again at its next sync,
        // and the rule would delete it again. The exclusion goes first: if it
        // cannot be written the title stays, and the next pass retries both.
        self.exclude_title_from_lists_that_added_it(&title).await?;
        self.delete_title_logical_cleanup(
            &title,
            actor,
            TitleLogicalDeleteOptions {
                purge_recycle_bin_entries: true,
                record_recycle_purge: false,
                explicit_download_retirement: false,
                append_title_deleted_event: true,
                deleted_paths,
            },
        )
        .await?;

        Ok(())
    }

    pub async fn start_delete_titles_job(
        &self,
        actor: &User,
        request: DeleteTitlesJobRequest,
    ) -> AppResult<DeleteTitlesJobAccepted> {
        self.start_delete_titles_job_with_linked_film(actor, request, None)
            .await
    }

    /// [`Self::start_delete_titles_job`] with the one choice a delete with
    /// files takes when any of its titles shares a film file with another
    /// title. Titles a both-names choice also removes are deleted after the
    /// requested ones.
    pub async fn start_delete_titles_job_with_linked_film(
        &self,
        actor: &User,
        request: DeleteTitlesJobRequest,
        linked: Option<crate::LinkedFilmDelete>,
    ) -> AppResult<DeleteTitlesJobAccepted> {
        if request.items.is_empty() {
            return Err(AppError::validation_refused(
                deletion_reason::TitleDeleteReason::EmptyRequest,
                "at least one title is required for deletion",
            ));
        }
        let deletion_guard = self
            .runtime
            .jobs
            .title_deletion_lock
            .clone()
            .try_lock_owned()
            .map_err(|_| {
                AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::JobAlreadyRunning,
                    "a title deletion job is already running",
                )
            })?;
        if self
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::TitleDeletion)
            .await
        {
            return Err(AppError::validation_refused(
                deletion_reason::TitleDeleteReason::JobAlreadyRunning,
                "a title deletion job is already running",
            ));
        }

        // One read for every title, and the actor's grants resolved once,
        // instead of a title read and a grant read per item. Either falls
        // back to the per-item read if it fails, so a failure surfaces at the
        // same item it would have.
        let prefetched_titles = self
            .services
            .catalog
            .titles
            .get_by_ids(
                &request
                    .items
                    .iter()
                    .map(|item| item.title_id.clone())
                    .collect::<Vec<_>>(),
            )
            .await
            .ok()
            .map(|titles| {
                titles
                    .into_iter()
                    .map(|title| (title.id.clone(), title))
                    .collect::<HashMap<_, _>>()
            });
        let mut checked_actor = actor.clone();
        if !checked_actor.authorization.loaded
            && let Ok(authorization) = self.load_user_authorization(actor).await
        {
            checked_actor.authorization = authorization;
        }
        let mut seen = HashSet::new();
        for item in &request.items {
            if item.title_id.trim().is_empty() {
                return Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::EmptyRequest,
                    "title id is required",
                ));
            }
            if !seen.insert(item.title_id.clone()) {
                return Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::DuplicateTitle,
                    format!("duplicate title id in delete request: {}", item.title_id),
                ));
            }
            if request.delete_files_on_disk
                && item
                    .preview_fingerprint
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .is_none()
            {
                return Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::ConfirmationRequired,
                    format!(
                        "delete preview confirmation is required before deleting files on disk for title {}",
                        item.title_id
                    ),
                ));
            }
            let title = match prefetched_titles.as_ref() {
                Some(titles) => titles.get(&item.title_id).cloned(),
                None => {
                    self.services
                        .catalog
                        .titles
                        .get_by_id(&item.title_id)
                        .await?
                }
            }
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", item.title_id),
                )
            })?;
            self.require_library_permission(
                &checked_actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        }

        let accepted_title_ids = request
            .items
            .iter()
            .map(|item| item.title_id.clone())
            .collect::<Vec<_>>();
        let followers = if request.delete_files_on_disk {
            self.linked_film_titles_to_delete(&checked_actor, &accepted_title_ids, linked.as_ref())
                .await?
        } else {
            Default::default()
        };
        if request.delete_files_on_disk
            && request.typed_confirmation.as_deref().map(str::trim)
                != Some(crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE)
        {
            // The other titles' film files a both-names choice removes count
            // too.
            let mut previews = self
                .preview_delete_titles_files(actor, &accepted_title_ids)
                .await?
                .items;
            previews.extend(followers.previews.iter().cloned());
            if crate::library::user_delete::aggregate_delete_title_previews(&previews)
                .requires_typed_confirmation
            {
                return Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::TypedConfirmationRequired,
                    format!(
                        "typed confirmation is required; enter {}",
                        crate::library::user_delete::DELETE_TYPED_CONFIRMATION_VALUE,
                    ),
                ));
            }
        }
        let actor_event = DomainEventActor::from(actor);
        // Not cancellable: stopping a delete partway can leave less consistent state than finishing it.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::TitleDeletion,
                    JobTriggerSource::Manual,
                    actor_event.clone(),
                )
                .operation_type(format!("title_deletion:{}", accepted_title_ids.len()))
                .owner(Some(actor.id.clone()))
                .progress_json(
                    scryer_codec::json::to_string(&TitleDeletionProgress {
                        status: JobRunStatus::Running.as_str().to_string(),
                        phase: "queued".to_string(),
                        total: accepted_title_ids.len(),
                        processed: 0,
                        succeeded: 0,
                        failed: 0,
                        current_title: None,
                    })
                    .ok(),
                ),
            )
            .await?;
        let run_payload = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();

        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            app.run_delete_titles_job(run, actor, request, followers.items, deletion_guard)
                .await;
        });

        Ok(DeleteTitlesJobAccepted {
            job_run: run_payload,
            accepted_title_ids,
        })
    }
}
impl AppUseCase {
    async fn run_delete_titles_job(
        &self,
        mut run: JobRunRecord,
        actor: User,
        mut request: DeleteTitlesJobRequest,
        linked_film_files: Vec<crate::import_workflow::film_link::LinkedFilmOtherFile>,
        _deletion_guard: tokio::sync::OwnedMutexGuard<()>,
    ) {
        let total = request.items.len();
        let mut succeeded_title_ids = Vec::new();
        let mut failures = Vec::new();

        if !request.delete_files_on_disk {
            for chunk in request.items.chunks(TITLE_DELETE_CHUNK) {
                let _ = self
                    .update_title_deletion_progress(
                        &mut run,
                        TitleDeletionProgress {
                            status: JobRunStatus::Running.as_str().to_string(),
                            phase: "validating".to_string(),
                            total,
                            processed: succeeded_title_ids.len() + failures.len(),
                            succeeded: succeeded_title_ids.len(),
                            failed: failures.len(),
                            current_title: Some(chunk[0].title_id.clone()),
                        },
                    )
                    .await;
                let results = self.delete_title_job_chunk(&actor, chunk).await;
                for (item, result) in chunk.iter().zip(results) {
                    record_title_deletion_result(
                        item.title_id.clone(),
                        result,
                        &mut succeeded_title_ids,
                        &mut failures,
                    );
                }
                let _ = self
                    .update_title_deletion_progress(
                        &mut run,
                        TitleDeletionProgress {
                            status: JobRunStatus::Running.as_str().to_string(),
                            phase: "running".to_string(),
                            total,
                            processed: succeeded_title_ids.len() + failures.len(),
                            succeeded: succeeded_title_ids.len(),
                            failed: failures.len(),
                            current_title: None,
                        },
                    )
                    .await;
            }
        }

        // Deleting files from disk stays title by title.
        let one_at_a_time = if request.delete_files_on_disk {
            std::mem::take(&mut request.items)
        } else {
            Vec::new()
        };
        for item in one_at_a_time {
            let phase = "validating";
            let _ = self
                .update_title_deletion_progress(
                    &mut run,
                    TitleDeletionProgress {
                        status: JobRunStatus::Running.as_str().to_string(),
                        phase: phase.to_string(),
                        total,
                        processed: succeeded_title_ids.len() + failures.len(),
                        succeeded: succeeded_title_ids.len(),
                        failed: failures.len(),
                        current_title: Some(item.title_id.clone()),
                    },
                )
                .await;

            let result = self
                .delete_title_job_item(
                    &actor,
                    &item,
                    request.delete_files_on_disk,
                    request.typed_confirmation.as_deref(),
                )
                .await;
            record_title_deletion_result(
                item.title_id,
                result,
                &mut succeeded_title_ids,
                &mut failures,
            );

            let _ = self
                .update_title_deletion_progress(
                    &mut run,
                    TitleDeletionProgress {
                        status: JobRunStatus::Running.as_str().to_string(),
                        phase: "running".to_string(),
                        total,
                        processed: succeeded_title_ids.len() + failures.len(),
                        succeeded: succeeded_title_ids.len(),
                        failed: failures.len(),
                        current_title: None,
                    },
                )
                .await;
        }

        // The other titles' film files a both-names choice removes go last,
        // once every requested title has gone. The other titles stay, so a
        // removal is not a title deleted; one that is kept is reported apart,
        // against its title.
        let requested_kept = !failures.is_empty();
        let mut linked_film_file_failures = Vec::new();
        for other in linked_film_files {
            let result = if requested_kept {
                Err(AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::CatalogCleanupFailed,
                    "a requested title was not deleted",
                ))
            } else {
                self.delete_linked_film_other_file(
                    &actor,
                    &other,
                    request.typed_confirmation.as_deref(),
                )
                .await
            };
            if let Err(error) = result {
                let error =
                    crate::import_workflow::film_link::second_delete_failed(&other.title_id, error);
                linked_film_file_failures.push(TitleDeletionFailure {
                    title_id: other.title_id,
                    reason: error.reason().map(str::to_owned),
                    error: error.to_string(),
                });
            }
        }

        let summary = TitleDeletionSummary {
            total,
            succeeded: succeeded_title_ids.len(),
            failed: failures.len(),
            succeeded_title_ids,
            failures,
            linked_film_file_failures,
        };
        let linked_failed = summary.linked_film_file_failures.len();
        let status = if summary.failed == 0 && linked_failed == 0 {
            JobRunStatus::Completed
        } else if summary.succeeded == 0 {
            JobRunStatus::Failed
        } else {
            JobRunStatus::Warning
        };
        let summary_text = match status {
            JobRunStatus::Completed => format!("Deleted {} title(s)", summary.succeeded),
            JobRunStatus::Warning if summary.failed == 0 => format!(
                "Deleted {} title(s); {linked_failed} linked film file(s) not removed",
                summary.succeeded
            ),
            JobRunStatus::Warning => format!(
                "Deleted {} title(s); {} failed",
                summary.succeeded, summary.failed
            ),
            JobRunStatus::Failed => format!("Failed to delete {} title(s)", summary.failed),
            _ => "Title deletion finished".to_string(),
        };
        if let Err(error) = self
            .finish_title_deletion_job(
                run,
                DomainEventActor::from(&actor),
                status,
                summary_text,
                summary,
            )
            .await
        {
            warn!(error = %error, "failed to finish title deletion job");
        }
    }

    async fn delete_title_job_item(
        &self,
        actor: &User,
        item: &DeleteTitlesJobItem,
        delete_files_on_disk: bool,
        typed_confirmation: Option<&str>,
    ) -> AppResult<()> {
        let delete_guard = self.acquire_title_delete_guard(&item.title_id).await?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_DELETE_ENTRY,
                &item.title_id,
            )
            .await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&item.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", item.title_id),
                )
            })?;
        // A job can outlive its admission permissions. Resolve current grants.
        let mut current_actor = actor.clone();
        current_actor.authorization = self.load_user_authorization(actor).await?;
        self.require_library_permission(
            &current_actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        delete_guard.activate();
        let mut deleted_paths = Vec::new();
        if delete_files_on_disk {
            let preview_fingerprint = item
                .preview_fingerprint
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        deletion_reason::TitleDeleteReason::ConfirmationRequired,
                        "delete preview confirmation is required before deleting files on disk",
                    )
                })?;
            deleted_paths = self.tracked_media_file_paths(&item.title_id).await;
            self.execute_delete_title_files(
                &item.title_id,
                preview_fingerprint,
                typed_confirmation,
                &delete_guard,
            )
            .await?;
            deleted_paths = paths_no_longer_on_disk(deleted_paths).await;
        }

        // The title's recycle-bin entries are left to housekeeping, which
        // removes them for good once this delete has recorded the title.
        self.delete_title_logical_cleanup(
            &title,
            actor,
            TitleLogicalDeleteOptions {
                purge_recycle_bin_entries: false,
                record_recycle_purge: true,
                explicit_download_retirement: true,
                append_title_deleted_event: true,
                deleted_paths,
            },
        )
        .await
        .map_err(title_cleanup_error)
    }

    /// One chunk of a deletion job that keeps files on disk: the same checks,
    /// guards and catalog cleanup, recording each title for its recycle
    /// purge, as
    /// [`Self::delete_title_job_item`] for each title, with the reads and
    /// writes shared across the chunk. Results are in item order.
    ///
    /// Every title is admitted (delete guard, location lease and ownership,
    /// existence, current grants) before any is changed, and the guards are
    /// held until the chunk is done. A title with recorded downloads goes
    /// through the title-by-title cleanup; the rest are deleted together in
    /// one transaction, and title by title if that transaction fails.
    async fn delete_title_job_chunk(
        &self,
        actor: &User,
        items: &[DeleteTitlesJobItem],
    ) -> Vec<AppResult<()>> {
        let mut results = (0..items.len()).map(|_| None).collect::<Vec<_>>();
        let mut delete_guards = Vec::with_capacity(items.len());
        for (index, item) in items.iter().enumerate() {
            match self.acquire_title_delete_guard(&item.title_id).await {
                Ok(guard) => delete_guards.push(Some(guard)),
                Err(error) => {
                    results[index] = Some(Err(error));
                    delete_guards.push(None);
                }
            }
        }

        let open = |results: &[Option<AppResult<_>>]| {
            (0..items.len())
                .filter(|index| results[*index].is_none())
                .collect::<Vec<_>>()
        };
        let admitted = open(&results);
        let location = self
            .acquire_location_title_mutations(
                &crate::location::ownership_guard::TITLE_DELETE_ENTRY,
                &admitted
                    .iter()
                    .map(|index| items[*index].title_id.clone())
                    .collect::<Vec<_>>(),
            )
            .await;
        let mut _location_guards = Vec::with_capacity(admitted.len());
        for (index, lease) in admitted.into_iter().zip(location) {
            match lease {
                Ok(lease) => _location_guards.push(lease),
                Err(error) => {
                    results[index] = Some(Err(error));
                    delete_guards[index] = None;
                }
            }
        }

        let admitted = open(&results);
        let ids = admitted
            .iter()
            .map(|index| items[*index].title_id.clone())
            .collect::<Vec<_>>();
        let mut titles = match self.services.catalog.titles.get_by_ids(&ids).await {
            Ok(titles) => titles
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>(),
            Err(_) => {
                let mut titles = HashMap::new();
                for index in &admitted {
                    match self
                        .services
                        .catalog
                        .titles
                        .get_by_id(&items[*index].title_id)
                        .await
                    {
                        Ok(Some(title)) => {
                            titles.insert(title.id.clone(), title);
                        }
                        Ok(None) => {}
                        Err(error) => {
                            results[*index] = Some(Err(error));
                            delete_guards[*index] = None;
                        }
                    }
                }
                titles
            }
        };
        // A job can outlive its admission permissions. Resolve current grants.
        let mut current_actor = actor.clone();
        let authorization = self.load_user_authorization(actor).await;
        let mut ready = Vec::new();
        for index in open(&results) {
            let item = &items[index];
            let Some(title) = titles.remove(&item.title_id) else {
                results[index] = Some(Err(AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", item.title_id),
                )));
                delete_guards[index] = None;
                continue;
            };
            // A failed shared read is retried for this title, as it would
            // have been read on its own.
            let title_authorization = match &authorization {
                Ok(authorization) => Ok(authorization.clone()),
                Err(_) => self.load_user_authorization(actor).await,
            };
            let permitted = match title_authorization {
                Ok(authorization) => {
                    current_actor.authorization = authorization;
                    self.require_library_permission(
                        &current_actor,
                        &title.library_id,
                        scryer_domain::LibraryPermission::ManageTitles,
                    )
                    .await
                }
                Err(error) => Err(error),
            };
            if let Err(error) = permitted {
                results[index] = Some(Err(error));
                delete_guards[index] = None;
                continue;
            }
            ready.push((index, title));
        }
        for (index, _) in &ready {
            if let Some(guard) = delete_guards[*index].as_ref() {
                guard.activate();
            }
        }

        let ready_ids = ready
            .iter()
            .map(|(_, title)| title.id.clone())
            .collect::<Vec<_>>();
        let with_downloads = self.titles_with_recorded_downloads(&ready_ids).await;
        // Titles are deleted in item order, so their events keep that order: a
        // run of titles without downloads is deleted together, and a title with
        // downloads is deleted on its own between runs.
        let mut runs: Vec<(bool, Vec<(usize, scryer_domain::Title)>)> = Vec::new();
        for (index, title) in ready {
            let single = match &with_downloads {
                Ok(with_downloads) => with_downloads.contains(&title.id),
                Err(_) => true,
            };
            match runs.last_mut() {
                Some((false, run)) if !single => run.push((index, title)),
                _ => runs.push((single, vec![(index, title)])),
            }
        }
        for (single, run) in runs {
            let together = !single
                && matches!(
                    self.delete_titles_without_downloads(
                        &run.iter().map(|(_, title)| title).collect::<Vec<_>>(),
                        DomainEventActor::from(actor),
                        true,
                    )
                    .await,
                    Ok(true)
                );
            for (index, title) in run {
                results[index] = Some(if together {
                    Ok(())
                } else {
                    self.delete_title_logical_cleanup(
                        &title,
                        actor,
                        TitleLogicalDeleteOptions {
                            purge_recycle_bin_entries: false,
                            record_recycle_purge: true,
                            explicit_download_retirement: true,
                            append_title_deleted_event: true,
                            deleted_paths: Vec::new(),
                        },
                    )
                    .await
                    .map_err(title_cleanup_error)
                });
            }
        }
        results
            .into_iter()
            .map(|result| {
                result.unwrap_or_else(|| {
                    Err(AppError::Repository(
                        "title deletion produced no result".to_string(),
                    ))
                })
            })
            .collect()
    }

    /// Titles among `title_ids` with any recorded download submission, bound
    /// or not yet bound to a client job. Their cleanup retires downloads, which
    /// stays title by title.
    async fn titles_with_recorded_downloads(
        &self,
        title_ids: &[String],
    ) -> AppResult<HashSet<String>> {
        let submissions = &self.services.workflow.download_submissions;
        let mut titles = submissions
            .list_for_titles(title_ids)
            .await?
            .into_iter()
            .map(|submission| submission.title_id)
            .collect::<HashSet<_>>();
        titles.extend(
            submissions
                .list_active_unbound_for_titles(title_ids)
                .await?
                .into_iter()
                .map(|submission| submission.title_id),
        );
        Ok(titles)
    }

    /// The catalog cleanup of [`Self::delete_title_logical_cleanup`] for
    /// titles with no recorded downloads, or whose downloads were already
    /// retired, shared across the titles: their unfinished imports, then
    /// their rows in one transaction, then one batch of title-deleted events,
    /// then their lifecycle claims. With `record_recycle_purge` the
    /// transaction also records each title for housekeeping's recycle purge.
    /// `Ok(false)` when the store has no batch delete; nothing was changed
    /// and the caller cleans up title by title.
    async fn delete_titles_without_downloads(
        &self,
        titles: &[&scryer_domain::Title],
        actor: DomainEventActor,
        record_recycle_purge: bool,
    ) -> AppResult<bool> {
        let ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let id_set = ids.iter().map(String::as_str).collect::<HashSet<_>>();
        // With no downloads, a title's unfinished imports are the ones that
        // name it.
        let imports = &self.services.workflow.imports;
        let pending = imports.list_pending_imports().await?;
        let doomed = pending
            .into_iter()
            .filter_map(|record| {
                crate::lifecycle_rules::safety::queued_import_title_id(&record)
                    .filter(|owner| id_set.contains(owner.as_str()))
                    .map(|_| record.id)
            })
            .collect::<Vec<_>>();
        let deleted = imports.delete_unfinished_imports(&doomed).await?;
        if deleted > 0 {
            info!(deleted, "deleted pending imports of deleted titles");
        }
        if !self
            .services
            .catalog
            .titles
            .delete_titles_with_records(
                &ids,
                record_recycle_purge.then(|| self.runtime.environment.now()),
            )
            .await?
        {
            return Ok(false);
        }
        self.clear_film_links_for_removed(&ids, None).await;
        self.prune_title_scoped_settings(&ids).await;
        if let Some(handle) = self.runtime.acquisition.tracked_download_handle.as_ref() {
            handle.forget_many(ids.clone(), Vec::new());
        }
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        self.invalidate_monitored_title_matcher().await;
        let _ = self
            .append_domain_events(
                titles
                    .iter()
                    .map(|title| {
                        new_title_domain_event(
                            actor.clone(),
                            title,
                            DomainEventPayload::TitleDeleted(TitleDeletedEventData {
                                title: title_context_snapshot(title),
                                deleted_paths: Vec::new(),
                            }),
                        )
                    })
                    .collect(),
            )
            .await;
        match self
            .services
            .catalog
            .lifecycle_claims
            .release_for_titles(
                &ids,
                crate::lifecycle_claims::CLAIM_RELEASE_TITLE_DELETED,
                chrono::Utc::now(),
            )
            .await
        {
            Ok(0) => {}
            Ok(released) => debug!(released, "released lifecycle claims for deleted titles"),
            Err(error) => {
                warn!(error = %error, "could not release lifecycle claims for deleted titles")
            }
        }
        Ok(true)
    }

    /// One chunk of a library delete: each title's catalog cleanup, with
    /// recycle entries left in place and no title recorded for their purge,
    /// sharing the reads and writes across the chunk. The library's admission
    /// already checked its roots, so no title guard is taken.
    ///
    /// The titles with recorded downloads retire them title by title first.
    /// Then the chunk's events, history, import artifacts and release attempts
    /// go, then every title row in one transaction, title by title if that
    /// transaction fails. The first error stops the chunk.
    pub(crate) async fn delete_library_title_chunk(
        &self,
        titles: &[scryer_domain::Title],
        actor: DomainEventActor,
    ) -> AppResult<()> {
        let ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        // A failed read retires every title's downloads.
        let with_downloads = self.titles_with_recorded_downloads(&ids).await;
        let mut cleared = HashSet::new();
        for title in titles {
            let has_downloads = match &with_downloads {
                Ok(with_downloads) => with_downloads.contains(&title.id),
                Err(_) => true,
            };
            if has_downloads {
                self.purge_title_logical_dependents(
                    title,
                    false,
                    actor.clone(),
                    &mut crate::recycle_bin::TitleRecycleEntryIndex::default(),
                )
                .await?;
                cleared.insert(title.id.as_str());
            }
        }
        self.delete_title_history_records(&ids).await?;

        let together = self
            .delete_titles_without_downloads(
                &titles.iter().collect::<Vec<_>>(),
                actor.clone(),
                false,
            )
            .await;
        if matches!(together, Ok(true)) {
            return Ok(());
        }
        // A title without downloads adds no events of its own while its
        // dependents go, so the history cleared above stays cleared.
        let mut deleted = Vec::with_capacity(titles.len());
        let mut outcome = Ok(());
        for title in titles {
            if !cleared.contains(title.id.as_str())
                && let Err(error) = self
                    .purge_title_logical_dependents(
                        title,
                        false,
                        actor.clone(),
                        &mut crate::recycle_bin::TitleRecycleEntryIndex::default(),
                    )
                    .await
            {
                outcome = Err(error);
                break;
            }
            if let Err(error) = self
                .delete_title_row_keeping_settings(title, actor.clone(), true, Vec::new(), false)
                .await
            {
                outcome = Err(error);
                break;
            }
            deleted.push(title.id.clone());
            self.release_lifecycle_claims_for_deleted_title(&title.id)
                .await;
        }
        // One prune for the titles whose rows went, failed or not.
        self.prune_title_scoped_settings(&deleted).await;
        outcome
    }

    async fn acquire_title_delete_guard(
        &self,
        id: &str,
    ) -> AppResult<crate::title_delete::TitleDeletionGuard> {
        let lock = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("title-delete:{id}"))
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    deletion_reason::TitleDeleteReason::InProgress,
                    "title deletion is already in progress",
                )
            })?;
        let active = self.runtime.acquisition.titles_in_deletion.clone();
        Ok(crate::title_delete::TitleDeletionGuard {
            _lock: lock,
            title_id: id.to_owned(),
            active,
        })
    }

    /// The title's tracked media file paths, read before a delete from disk so
    /// the title-deleted event can name what was removed. A read only: a
    /// failed listing reports no paths and leaves the delete itself alone.
    async fn tracked_media_file_paths(&self, title_id: &str) -> Vec<String> {
        match self
            .services
            .library
            .media_files
            .list_media_files_for_title(title_id)
            .await
        {
            Ok(files) => {
                let mut paths = files
                    .into_iter()
                    .map(|file| file.file_path)
                    .collect::<Vec<_>>();
                paths.sort();
                paths.dedup();
                paths
            }
            Err(error) => {
                warn!(
                    title_id,
                    error = %error,
                    "could not list media files for the title-deleted event"
                );
                Vec::new()
            }
        }
    }

    async fn update_title_deletion_progress(
        &self,
        run: &mut JobRunRecord,
        progress: TitleDeletionProgress,
    ) -> AppResult<()> {
        run.progress_json = scryer_codec::json::to_string(&progress).ok();
        run.updated_at = chrono::Utc::now();
        // Live updates remain available even if a checkpoint write fails.
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(run, None))
            .await;
        // Checkpoint completed groups, never each phase.
        if progress.current_title.is_none() && progress.processed.is_multiple_of(32) {
            *run = self.services.events.job_runs.update_job_run(run).await?;
        }
        Ok(())
    }

    async fn finish_title_deletion_job(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        status: JobRunStatus,
        summary_text: String,
        summary: TitleDeletionSummary,
    ) -> AppResult<()> {
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = Some(
            serde_json::json!({
                "status": status.as_str(),
                "phase": "completed",
                "total": summary.total,
                "processed": summary.total,
                "succeeded": summary.succeeded,
                "failed": summary.failed,
                "currentTitle": null,
            })
            .to_string(),
        );
        run.summary_text = Some(summary_text);
        run.summary_json = scryer_codec::json::to_string(&summary).ok();
        run.error_text =
            (status == JobRunStatus::Failed).then(|| "all title deletions failed".to_string());
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: updated.summary_text.clone(),
            })
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor,
                updated.id.clone(),
                payload,
            ))
            .await;
        Ok(())
    }

    pub(crate) async fn delete_title_logical_cleanup(
        &self,
        title: &scryer_domain::Title,
        actor: impl Into<DomainEventActor>,
        options: TitleLogicalDeleteOptions,
    ) -> AppResult<()> {
        let actor = actor.into();
        if options.explicit_download_retirement {
            self.purge_explicit_title_dependent_records(&title.id, actor.clone())
                .await?;
        } else {
            self.purge_title_logical_dependents(
                title,
                options.purge_recycle_bin_entries,
                actor.clone(),
                &mut crate::recycle_bin::TitleRecycleEntryIndex::default(),
            )
            .await?;
        }
        self.delete_title_row(
            title,
            actor,
            options.append_title_deleted_event,
            options.deleted_paths,
            options.record_recycle_purge,
        )
        .await?;
        // Last, and only once the rows are gone: a lifecycle claim is a hold on
        // a title, and there is no title left to hold (spec 0003 FR-044).
        // Releasing first would open a window in which a lifecycle action
        // could act on a title whose claim had already been withdrawn.
        self.release_lifecycle_claims_for_deleted_title(&title.id)
            .await;
        Ok(())
    }
}
impl AppUseCase {
    /// Remove the per-title settings rows ([`crate::settings::keys::TITLE_SCOPED_SETTING_KEYS`])
    /// of titles whose rows are already gone, in bind-safe chunks. Like the
    /// lifecycle-claim release, a failure is logged and left: the titles are
    /// deleted either way, and a leftover row names a title that no longer
    /// exists. The monitoring an import kept for such a title goes with them.
    pub(crate) async fn prune_title_scoped_settings(&self, title_ids: &[String]) {
        if title_ids.is_empty() {
            return;
        }
        if let Err(error) = self.delete_kept_series_monitoring_without_title().await {
            warn!(
                error = %error,
                titles = title_ids.len(),
                "could not remove the imported monitoring kept for deleted titles"
            );
        }
        match self
            .services
            .config
            .settings
            .delete_values_for_keys_and_scope_ids(
                crate::settings::keys::SETTINGS_SCOPE_SYSTEM,
                crate::settings::keys::TITLE_SCOPED_SETTING_KEYS,
                title_ids,
            )
            .await
        {
            Ok(0) => {}
            Ok(deleted) => debug!(deleted, "pruned per-title settings of deleted titles"),
            Err(error) => warn!(
                error = %error,
                titles = title_ids.len(),
                "could not prune per-title settings of deleted titles"
            ),
        }
    }

    pub(crate) async fn delete_title_row(
        &self,
        title: &scryer_domain::Title,
        actor: DomainEventActor,
        append_title_deleted_event: bool,
        deleted_paths: Vec<String>,
        record_recycle_purge: bool,
    ) -> AppResult<()> {
        self.delete_title_row_keeping_settings(
            title,
            actor,
            append_title_deleted_event,
            deleted_paths,
            record_recycle_purge,
        )
        .await?;
        self.prune_title_scoped_settings(std::slice::from_ref(&title.id))
            .await;
        Ok(())
    }

    /// `delete_title_row` without the per-title settings prune, for loops
    /// over many titles that prune the deleted ones together afterwards.
    pub(crate) async fn delete_title_row_keeping_settings(
        &self,
        title: &scryer_domain::Title,
        actor: DomainEventActor,
        append_title_deleted_event: bool,
        deleted_paths: Vec<String>,
        record_recycle_purge: bool,
    ) -> AppResult<()> {
        let title_id = title.id.as_str();

        let titles = &self.services.catalog.titles;
        if record_recycle_purge {
            titles
                .delete_recording_recycle_purge(title_id, self.runtime.environment.now())
                .await?;
        } else {
            titles.delete(title_id).await?;
        }
        // The other title of a pair keeps its name and the bytes under it.
        self.clear_film_links_for_removed(std::slice::from_ref(&title.id), None)
            .await;
        // Unconditional: `append_title_deleted_event` is false on the paths
        // that fold the delete into another event, and the row is gone either
        // way.
        self.invalidate_monitored_title_matcher().await;

        if append_title_deleted_event {
            let _ = self
                .append_domain_event(new_title_domain_event(
                    actor,
                    title,
                    DomainEventPayload::TitleDeleted(TitleDeletedEventData {
                        title: title_context_snapshot(title),
                        deleted_paths,
                    }),
                ))
                .await;
        }

        Ok(())
    }
}
impl AppUseCase {
    /// Start the delete of one media file. `stop_monitoring` says whether a
    /// delete from disk stops monitoring what the file belonged to; `None`
    /// follows the library's setting. See [`Self::after_media_files_deleted`].
    pub async fn start_delete_media_file_job(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        self.start_delete_media_file_job_with_linked_film(
            actor,
            file_id,
            delete_from_disk,
            delete_confirmation,
            None,
            stop_monitoring,
        )
        .await
    }

    /// [`Self::start_delete_media_file_job`] for a film file that may be
    /// shared with another title; see
    /// [`Self::delete_media_file_with_linked_film`].
    pub async fn start_delete_media_file_job_with_linked_film(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        self.start_media_file_deletion_job(
            actor,
            file_id,
            delete_from_disk,
            delete_confirmation,
            linked,
            None,
            MediaFileJobDisposal::Confirmed,
            stop_monitoring,
        )
        .await
    }

    /// Start the delete of one media file from disk confirmed against
    /// [`Self::preview_delete_single_media_file`], whose fingerprint records
    /// the recycle bin state. `disposal` chooses between a permanent delete
    /// and a move into the recycle bin; a bin turned on or off since the
    /// preview, or a recycle while it is off, is refused before the job
    /// starts and again when it runs. With
    /// [`crate::LinkedFilmChoice::BothNames`] the other title's film file is
    /// disposed of the same way. `stop_monitoring` is as for
    /// [`Self::start_delete_media_file_job`].
    pub async fn start_dispose_media_file_job(
        &self,
        actor: &User,
        file_id: &str,
        delete_confirmation: DeleteExecutionConfirmation,
        linked: Option<crate::LinkedFilmDelete>,
        disposal: crate::MediaFileDisposal,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        self.start_media_file_deletion_job(
            actor,
            file_id,
            true,
            Some(delete_confirmation),
            linked,
            None,
            MediaFileJobDisposal::Disposed(disposal),
            stop_monitoring,
        )
        .await
    }

    /// Start a background job that takes one media file off the disk with no
    /// preview and no dialog, for an API caller deleting a file by id.
    ///
    /// Contract:
    /// - The actor needs `ManageTitles` on the file's library. An unknown
    ///   file id is refused with `CATALOG_MEDIA_FILE_NOT_FOUND`.
    /// - Only the media file leaves the disk. With the recycle bin of its
    ///   library root turned on it moves into that bin (and can be restored
    ///   from there); with the bin off it is removed outright. Its `.nfo`,
    ///   subtitles, any download-folder copy and every other file stay. This
    ///   is strictly less than a confirmed permanent delete removes.
    /// - The bin state is read when the job runs; the caller passes none.
    /// - A media path that is a library link in the title's folder leaves as
    ///   a link, even when it names a file outside that folder; the file it
    ///   names is never read, moved or removed. A path whose own location is
    ///   outside the title's folder is refused with
    ///   `LIBRARY_RECORDED_MEDIA_PATH_OUTSIDE_TITLE_S_OWNED_FOLDER`.
    /// - A film file another title shares is refused with
    ///   `FILM_LINK_FILE_ONLY_DELETE_SHARED_FILE` and nothing changes; which
    ///   names go is the delete dialog's choice.
    /// - A second delete of the same file while one runs is refused with
    ///   `CATALOG_MEDIA_FILE_DELETION_ALREADY_RUNNING`.
    /// - These checks run before the job starts and again when it runs.
    /// - A file already gone from disk still has its row removed. The row
    ///   goes after the file, and `MediaFileDeleted` is published as for any
    ///   delete from disk.
    /// - What the file belonged to stops being monitored, or stays monitored,
    ///   as the `afterFileDelete` setting of its library says, by the same
    ///   step as every other user delete. The caller has no choice of its own
    ///   for one request.
    ///
    /// Returns the started job run; its outcome is the job's status.
    pub async fn start_remove_media_file_only_job(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        self.start_media_file_deletion_job(
            actor,
            file_id,
            true,
            None,
            None,
            None,
            MediaFileJobDisposal::FileOnly,
            None,
        )
        .await
    }

    /// Start the recycle of an approved media issue's file. The recycle moves
    /// only the reported file; a paired title's name for the same film is
    /// left as it is. Monitoring stays as it is, so a replacement is found.
    pub(crate) async fn start_media_file_removal_job(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        recycle_issue: Option<scryer_domain::MediaIssue>,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        self.start_media_file_deletion_job(
            actor,
            file_id,
            delete_from_disk,
            delete_confirmation,
            None,
            recycle_issue,
            MediaFileJobDisposal::Confirmed,
            Some(false),
        )
        .await
    }

    #[allow(clippy::too_many_arguments)] // Each entry point fixes a different subset.
    async fn start_media_file_deletion_job(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        recycle_issue: Option<scryer_domain::MediaIssue>,
        disposal: MediaFileJobDisposal,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteMediaFileJobAccepted> {
        let guard_key = format!("media-file:{file_id}");
        let deletion_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&guard_key)
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::CatalogReason::MediaFileDeletionAlreadyRunning,
                    format!("a media file deletion is already running for {file_id}"),
                )
            })?;
        let library_id = if let Some(issue) = recycle_issue.as_ref() {
            // Approved recycle work revalidates the confirmation under the
            // execution lock, or proves from its receipt that the move ran.
            self.require_library_permission(
                actor,
                &issue.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            issue.library_id.clone()
        } else {
            self.validate_delete_media_file_job_request(
                actor,
                file_id,
                delete_from_disk,
                delete_confirmation.as_ref(),
                linked.as_ref(),
                disposal,
            )
            .await?
        };

        let actor_event = DomainEventActor::from(actor);
        // Not cancellable: stopping a delete partway can leave less consistent state than finishing it.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::MediaFileDeletion,
                    JobTriggerSource::Manual,
                    actor_event.clone(),
                )
                .operation_type(format!("media_file_deletion:{library_id}:{file_id}"))
                .owner(Some(actor.id.clone()))
                .progress_json(Some(
                    serde_json::json!({
                        "status": JobRunStatus::Running.as_str(),
                        "phase": "queued",
                        "fileId": file_id,
                        "deleteFromDisk": delete_from_disk,
                    })
                    .to_string(),
                )),
            )
            .await?;
        let job_run = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();

        let app = self.clone();
        let actor = actor.clone();
        let file_id = file_id.to_string();
        self.restore_coordinator().spawn_task(async move {
            app.run_delete_media_file_job(
                run,
                actor_event,
                actor,
                file_id,
                delete_from_disk,
                delete_confirmation,
                linked,
                recycle_issue,
                disposal,
                stop_monitoring,
                deletion_guard,
            )
            .await;
        });

        Ok(DeleteMediaFileJobAccepted { job_run })
    }

    async fn validate_delete_media_file_job_request(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<&DeleteExecutionConfirmation>,
        linked: Option<&crate::LinkedFilmDelete>,
        disposal: MediaFileJobDisposal,
    ) -> AppResult<String> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::MediaFileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", media_file.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        if disposal == MediaFileJobDisposal::FileOnly {
            self.validate_remove_media_file_only(file_id).await?;
            self.refuse_shared_film_file_only(actor, &media_file)
                .await?;
            return Ok(library_id);
        }
        if let Some(DeleteExecutionConfirmation {
            preview_fingerprint,
            typed_confirmation,
        }) = delete_confirmation.filter(|_| delete_from_disk)
        {
            match disposal {
                MediaFileJobDisposal::Confirmed | MediaFileJobDisposal::FileOnly => {
                    self.validate_delete_media_file(
                        file_id,
                        preview_fingerprint,
                        typed_confirmation.as_deref(),
                    )
                    .await?;
                }
                MediaFileJobDisposal::Disposed(disposal) => {
                    let (manifest_fingerprint, previewed_recycle_bin) =
                        crate::library::user_delete::split_recycle_bin_state(preview_fingerprint)?;
                    self.validate_dispose_media_file(
                        file_id,
                        manifest_fingerprint,
                        typed_confirmation.as_deref(),
                        disposal,
                        Some(previewed_recycle_bin),
                    )
                    .await?;
                }
            }
            let other = self
                .linked_film_file_to_delete(actor, &media_file, linked, typed_confirmation.clone())
                .await?;
            if disposal == MediaFileJobDisposal::Disposed(crate::MediaFileDisposal::Recycle)
                && let Some((other, _, _)) = other.as_ref()
            {
                self.ensure_paired_film_file_recyclable(other).await?;
            }
        } else if delete_from_disk {
            return Err(AppError::validation_refused(crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk, "delete preview confirmation is required before deleting files on disk"));
        }

        Ok(library_id)
    }

    #[allow(clippy::too_many_arguments)] // The spawned job boundary owns its inputs explicitly.
    async fn run_delete_media_file_job(
        &self,
        run: JobRunRecord,
        actor_event: DomainEventActor,
        actor: User,
        file_id: String,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        recycle_issue: Option<scryer_domain::MediaIssue>,
        disposal: MediaFileJobDisposal,
        stop_monitoring: Option<bool>,
        _deletion_guard: tokio::sync::OwnedMutexGuard<()>,
    ) {
        let (result, unmonitored) = if let Some(issue) = recycle_issue {
            let result = self
                .run_media_issue_recycle(&actor, &issue, delete_confirmation.as_ref())
                .await;
            (result, UnmonitoredByDelete::default())
        } else {
            self.delete_media_file_and_follow_up(
                &actor,
                &file_id,
                delete_from_disk,
                delete_confirmation,
                linked,
                disposal,
                stop_monitoring,
            )
            .await
        };
        let (status, summary_text, error_text) = match result {
            Ok(()) => (
                JobRunStatus::Completed,
                "Deleted media file".to_string(),
                None,
            ),
            Err(error) => (
                JobRunStatus::Failed,
                "Failed to delete media file".to_string(),
                Some(error.to_string()),
            ),
        };
        if let Err(error) = self
            .finish_media_file_deletion_job(
                run,
                actor_event,
                status,
                &file_id,
                delete_from_disk,
                summary_text,
                error_text,
                unmonitored,
            )
            .await
        {
            warn!(error = %error, file_id = %file_id, "failed to finish media file deletion job");
        }
    }

    #[allow(clippy::too_many_arguments)] // Completion fields are persisted as one job outcome.
    async fn finish_media_file_deletion_job(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        status: JobRunStatus,
        file_id: &str,
        delete_from_disk: bool,
        summary_text: String,
        error_text: Option<String>,
        unmonitored: UnmonitoredByDelete,
    ) -> AppResult<()> {
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = Some(
            serde_json::json!({
                "status": status.as_str(),
                "phase": "completed",
                "fileId": file_id,
                "deleteFromDisk": delete_from_disk,
            })
            .to_string(),
        );
        run.summary_text = Some(summary_text);
        run.summary_json = scryer_codec::json::to_string(&MediaFileDeletionSummary {
            file_id: file_id.to_string(),
            delete_from_disk,
            unmonitored,
        })
        .ok();
        run.error_text = error_text;
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: updated.summary_text.clone(),
            })
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor,
                updated.id.clone(),
                payload,
            ))
            .await;
        Ok(())
    }

    /// Delete one media file and answer with what that stopped monitoring;
    /// `stop_monitoring` is as for [`Self::start_delete_media_file_job`].
    pub async fn delete_media_file(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        stop_monitoring: Option<bool>,
    ) -> AppResult<UnmonitoredByDelete> {
        self.delete_media_file_with_linked_film(
            actor,
            file_id,
            delete_from_disk,
            delete_confirmation,
            None,
            stop_monitoring,
        )
        .await
    }

    /// [`Self::delete_media_file`] for a film file that may be shared with
    /// another title. Deleting it from disk needs `linked`; with
    /// [`crate::LinkedFilmChoice::BothNames`] the other title's film file is
    /// removed after this one and both titles are kept. A failure there keeps
    /// the other file and answers with `FILM_LINK_SECOND_DELETE_FAILED`.
    pub async fn delete_media_file_with_linked_film(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        stop_monitoring: Option<bool>,
    ) -> AppResult<UnmonitoredByDelete> {
        let (result, unmonitored) = self
            .delete_media_file_and_follow_up(
                actor,
                file_id,
                delete_from_disk,
                delete_confirmation,
                linked,
                MediaFileJobDisposal::Confirmed,
                stop_monitoring,
            )
            .await;
        result.map(|()| unmonitored)
    }

    /// [`Self::delete_media_file_disposing`], then
    /// [`Self::after_media_files_deleted`] for each file it took off the
    /// disk, the first of a pair included when the second one failed.
    #[allow(clippy::too_many_arguments)] // The delete's own inputs and the monitoring choice.
    async fn delete_media_file_and_follow_up(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        disposal: MediaFileJobDisposal,
        stop_monitoring: Option<bool>,
    ) -> (AppResult<()>, UnmonitoredByDelete) {
        let mut deleted = Vec::new();
        let result = self
            .delete_media_file_disposing(
                actor,
                file_id,
                delete_from_disk,
                delete_confirmation,
                linked,
                disposal,
                None,
                &mut deleted,
            )
            .await;
        let unmonitored = self
            .after_media_files_deleted(
                actor,
                &deleted,
                &std::collections::BTreeSet::new(),
                stop_monitoring,
            )
            .await;
        (result, unmonitored)
    }

    /// Refuse a file-only delete of a film file another title shares: which
    /// names go is the delete dialog's choice, never made for the caller.
    async fn refuse_shared_film_file_only(
        &self,
        actor: &User,
        media_file: &TitleMediaFile,
    ) -> AppResult<()> {
        match self
            .linked_film_file_to_delete(actor, media_file, None, None)
            .await
        {
            Err(error)
                if error.validation_reason().and_then(crate::FilmLinkReason::parse)
                    == Some(crate::FilmLinkReason::DeleteChoiceRequired) =>
            {
                Err(AppError::validation_refused(
                    crate::FilmLinkReason::FileOnlyDeleteSharedFile,
                    "this film file is shared with another title; delete it from the delete dialog, which asks which names go",
                ))
            }
            result => result.map(|_| ()),
        }
    }

    /// Refuse to recycle a paired film file whose library root has its
    /// recycle bin turned off.
    async fn ensure_paired_film_file_recyclable(&self, other: &TitleMediaFile) -> AppResult<()> {
        let enabled = self.media_file_recycle_bin_enabled(other).await?;
        crate::library::user_delete::ensure_disposal_allowed(
            None,
            enabled,
            crate::MediaFileDisposal::Recycle,
        )
    }

    /// [`Self::delete_media_file_with_linked_film`]. With `disposal`, the
    /// confirmation is the single-file preview's, its fingerprint records the
    /// recycle bin state, and `disposal` chooses how the file (and, for
    /// [`crate::LinkedFilmChoice::BothNames`], the other title's film file)
    /// leaves the disk.
    ///
    /// Each file that left the disk is added to `deleted`, also when the
    /// delete then fails; a file kept on disk is not. `episode_ids` are the
    /// file's episodes when the caller has read them.
    #[allow(clippy::too_many_arguments)] // The delete's inputs and its outcome so far.
    async fn delete_media_file_disposing(
        &self,
        actor: &User,
        file_id: &str,
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        linked: Option<crate::LinkedFilmDelete>,
        disposal: MediaFileJobDisposal,
        episode_ids: Option<&[String]>,
        deleted: &mut Vec<DeletedMediaFile>,
    ) -> AppResult<()> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::MediaFileNotFound,
                    format!("media file {}", file_id),
                )
            })?;
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(&media_file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", media_file.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let disk_deletion = if delete_from_disk && disposal == MediaFileJobDisposal::FileOnly {
            MediaFileDiskDeletion::RemoveFileOnly
        } else if delete_from_disk {
            let confirmation = delete_confirmation.ok_or_else(|| {
                AppError::validation_refused(crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk, "delete preview confirmation is required before deleting files on disk")
            })?;
            match disposal {
                MediaFileJobDisposal::Confirmed | MediaFileJobDisposal::FileOnly => {
                    MediaFileDiskDeletion::DeleteConfirmed(confirmation)
                }
                MediaFileJobDisposal::Disposed(disposal) => {
                    let (manifest_fingerprint, previewed_recycle_bin) =
                        crate::library::user_delete::split_recycle_bin_state(
                            &confirmation.preview_fingerprint,
                        )?;
                    MediaFileDiskDeletion::DisposeConfirmed {
                        confirmation: DeleteExecutionConfirmation {
                            preview_fingerprint: manifest_fingerprint.to_string(),
                            typed_confirmation: confirmation.typed_confirmation,
                        },
                        disposal,
                        previewed_recycle_bin: Some(previewed_recycle_bin),
                    }
                }
            }
        } else {
            MediaFileDiskDeletion::Keep
        };
        let other_name = match &disk_deletion {
            MediaFileDiskDeletion::DeleteConfirmed(confirmation)
            | MediaFileDiskDeletion::DisposeConfirmed { confirmation, .. } => {
                self.linked_film_file_to_delete(
                    actor,
                    &media_file,
                    linked.as_ref(),
                    confirmation.typed_confirmation.clone(),
                )
                .await?
            }
            MediaFileDiskDeletion::RemoveFileOnly => {
                self.refuse_shared_film_file_only(actor, &media_file)
                    .await?;
                None
            }
            _ => None,
        };
        let recycle = disposal == MediaFileJobDisposal::Disposed(crate::MediaFileDisposal::Recycle);
        // The other name is checked before this one moves, so a bin that is
        // off for the other title's root refuses with nothing removed.
        if recycle && let Some((other, _, _)) = other_name.as_ref() {
            self.ensure_paired_film_file_recyclable(other).await?;
        }
        // The links go with the file rows, so they are read before either.
        let mut episode_links = HashMap::<String, Vec<String>>::new();
        if delete_from_disk {
            let mut unread = Vec::new();
            match episode_ids {
                Some(ids) => {
                    episode_links.insert(media_file.id.clone(), ids.to_vec());
                }
                None => unread.push(media_file.id.clone()),
            }
            unread.extend(other_name.iter().map(|(other, _, _)| other.id.clone()));
            if !unread.is_empty() {
                for (file_id, episode_id) in self
                    .services
                    .library
                    .media_files
                    .list_media_file_episode_ids(&unread)
                    .await?
                {
                    episode_links.entry(file_id).or_default().push(episode_id);
                }
            }
        }
        let mut as_deleted = |file: &TitleMediaFile| {
            DeletedMediaFile::of(file, episode_links.remove(&file.id).unwrap_or_default())
        };
        let this_file = as_deleted(&media_file);
        let other_file = other_name.as_ref().map(|(other, _, _)| as_deleted(other));
        // An Additional file left behind stays Additional: only the operator
        // makes a file Primary.
        self.delete_media_file_authorized(actor, media_file, disk_deletion)
            .await?;
        if delete_from_disk {
            deleted.push(this_file);
        }
        // Both titles stay and the pair's record keeps its state and reason:
        // a pair that still follows links the next import into the other
        // title, and a broken one stays broken.
        if let Some((other, confirmation, record)) = other_name {
            let other_title_id = other.title_id.clone();
            // A recycle recycles the other name too; nothing is deleted for
            // good. Its own preview recorded no bin state.
            let other_deletion = if recycle {
                MediaFileDiskDeletion::DisposeConfirmed {
                    confirmation,
                    disposal: crate::MediaFileDisposal::Recycle,
                    previewed_recycle_bin: None,
                }
            } else {
                MediaFileDiskDeletion::DeleteConfirmed(confirmation)
            };
            self.delete_media_file_authorized(actor, other, other_deletion)
                .await
            .map_err(|error| {
                crate::import_workflow::film_link::second_delete_failed(&other_title_id, error)
            })?;
            deleted.extend(other_file);
            // Both titles stay: removing their film files clears the pair, so
            // it is written back as it was, a broken pair keeping its reason.
            if let Err(error) = self
                .services
                .catalog
                .shows
                .set_film_file_link(&record)
                .await
            {
                warn!(error = %error, "could not keep the pair after removing both film names");
            }
        }
        Ok(())
    }

    /// Delete one media file's disk paths (per `disk_deletion`) and catalog
    /// row. Policy lifecycle retains parent records; other deletions also
    /// remove any matching movie collection. The caller is responsible for
    /// the `ManageTitles` permission check.
    pub(crate) async fn delete_media_file_authorized(
        &self,
        actor: &User,
        media_file: TitleMediaFile,
        disk_deletion: MediaFileDiskDeletion,
    ) -> AppResult<()> {
        let owned_file_id = media_file.id.clone();
        let file_id = owned_file_id.as_str();
        let delete_from_disk = !matches!(&disk_deletion, MediaFileDiskDeletion::Keep);
        let preserve_parent_records =
            matches!(&disk_deletion, MediaFileDiskDeletion::DeleteByPolicy { .. });
        // Removing a file (or its disk copy) under an in-flight move would
        // invalidate the plan the operation is executing (FR-084). The bulk
        // deletion job routes through here too.
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::MEDIA_FILE_DELETE_ENTRY,
                &media_file.title_id,
            )
            .await?;
        let matching_movie_collection_ids = if preserve_parent_records {
            Vec::new()
        } else {
            self.services
                .catalog
                .shows
                .list_collections_for_title(&media_file.title_id)
                .await?
                .into_iter()
                .filter(|collection| {
                    collection.ordered_path.as_deref() == Some(media_file.file_path.as_str())
                })
                .filter_map(|collection| {
                    if collection.collection_type == scryer_domain::CollectionType::Movie {
                        Some(collection.id)
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
        };

        match disk_deletion {
            MediaFileDiskDeletion::Keep => {}
            MediaFileDiskDeletion::DeleteConfirmed(DeleteExecutionConfirmation {
                preview_fingerprint,
                typed_confirmation,
            }) => {
                self.execute_delete_media_file(
                    file_id,
                    &preview_fingerprint,
                    typed_confirmation.as_deref(),
                )
                .await?;
            }
            MediaFileDiskDeletion::DisposeConfirmed {
                confirmation:
                    DeleteExecutionConfirmation {
                        preview_fingerprint,
                        typed_confirmation,
                    },
                disposal,
                previewed_recycle_bin,
            } => {
                self.execute_dispose_media_file(
                    &media_file,
                    &preview_fingerprint,
                    typed_confirmation.as_deref(),
                    disposal,
                    previewed_recycle_bin,
                )
                .await?;
            }
            MediaFileDiskDeletion::DeleteByPolicy {
                plan,
                authorization,
            } => {
                self.execute_delete_media_file_by_policy(file_id, &plan, &authorization)
                    .await?;
            }
            MediaFileDiskDeletion::DeletePreapproved => {
                self.execute_delete_media_file_preapproved(file_id).await?;
            }
            MediaFileDiskDeletion::RemoveFileOnly => {
                self.execute_remove_media_file_only(&media_file).await?;
            }
        }

        self.delete_media_file_record_with_dependents(file_id)
            .await?;
        // Only a film file can hold a pair: a series movie's file or a file
        // with no episode. An episode file costs no read here.
        if media_file.role.is_primary()
            && (!media_file.series_movie_link_ids.is_empty() || media_file.episode_id.is_none())
        {
            self.clear_film_links_for_removed(
                std::slice::from_ref(&media_file.title_id),
                Some(&media_file),
            )
            .await;
        }
        for collection_id in matching_movie_collection_ids {
            if let Err(error) = self
                .services
                .catalog
                .shows
                .delete_collection(&collection_id)
                .await
            {
                tracing::warn!(
                    error = %error,
                    file_id = %file_id,
                    collection_id = %collection_id,
                    file_path = %media_file.file_path,
                    "failed to delete matching movie collection after media file delete"
                );
            }
        }
        info!(
            file_id = %file_id,
            file_path = %media_file.file_path,
            delete_from_disk = %delete_from_disk,
            "media file deleted"
        );

        if delete_from_disk
            && let Ok(Some(title)) = self
                .services
                .catalog
                .titles
                .get_by_id(&media_file.title_id)
                .await
        {
            let _ = self
                .append_domain_event(new_title_domain_event(
                    actor,
                    &title,
                    media_file_deleted_payload(&title, &media_file),
                ))
                .await;
        }

        Ok(())
    }

    /// Start a background job deleting every media file linked to `episode_ids`
    /// on `title_id`.
    ///
    /// Everything that can fail as a whole is validated here, before the run
    /// exists, so the caller sees it as a plain error: the targets are resolved
    /// (which re-checks `ManageTitles` on the title's library and rejects an
    /// empty selection), the aggregate preview is recomputed, and when
    /// `delete_from_disk` is set its fingerprint must still match what the
    /// client confirmed. The per-file interactive guards are also taken up front
    /// for every accepted file and held for the lifetime of the run, so a batch
    /// cannot race a single-file deletion job over the same media file.
    ///
    /// Files whose preview could not be built are still accepted and recorded as
    /// failures while the run works through the rest. `stop_monitoring` is as
    /// for [`Self::start_delete_media_file_job`].
    pub async fn start_delete_episode_files_job(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: &[String],
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteEpisodeFilesJobAccepted> {
        let preview = self
            .preview_delete_episode_files(actor, title_id, episode_ids)
            .await?;

        if delete_from_disk {
            let DeleteExecutionConfirmation {
                preview_fingerprint,
                typed_confirmation,
            } = delete_confirmation.ok_or_else(|| {
                AppError::validation_refused(crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk, "delete preview confirmation is required before deleting files on disk")
            })?;
            crate::library::user_delete::ensure_aggregate_delete_confirmation(
                &preview.preview,
                &preview_fingerprint,
                typed_confirmation.as_deref(),
            )?;
        }

        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;

        let accepted_file_ids = preview
            .items
            .iter()
            .map(|item| item.file_id.clone())
            .collect::<Vec<_>>();
        // The preview names only the episodes asked for; a file takes every
        // episode it holds with it.
        let mut linked_episode_ids = HashMap::<String, Vec<String>>::new();
        for (file_id, episode_id) in self
            .services
            .library
            .media_files
            .list_media_file_episode_ids(&accepted_file_ids)
            .await?
        {
            linked_episode_ids
                .entry(file_id)
                .or_default()
                .push(episode_id);
        }
        let items = preview
            .items
            .into_iter()
            .map(|item| MediaFileBatchItem {
                title_id: title_id.to_string(),
                episode_ids: linked_episode_ids
                    .remove(&item.file_id)
                    .unwrap_or(item.episode_ids),
                file_id: item.file_id,
                preview: Some(match item.error {
                    Some(error) => Err(error),
                    None => Ok(item
                        .preview
                        .map(|preview| preview.fingerprint)
                        .unwrap_or_default()),
                }),
            })
            .collect::<Vec<_>>();
        let operation_type =
            format!("media_file_deletion:{library_id}:episodes:{}", items.len());
        let job_run = self
            .start_media_file_batch(
                actor,
                operation_type,
                MediaFileBatch::Episodes {
                    title_id: title_id.to_string(),
                },
                items,
                delete_from_disk,
                stop_monitoring,
            )
            .await?;
        Ok(DeleteEpisodeFilesJobAccepted {
            job_run,
            accepted_file_ids,
        })
    }

    /// Start a background job deleting an explicit choice of media files, which
    /// may belong to several titles of one facet.
    ///
    /// With `delete_from_disk` the choice is previewed again as
    /// [`Self::preview_delete_media_files`] does and must still match what was
    /// confirmed, file for file. Every accepted file then leaves the disk as
    /// the single-file delete takes it: validated once more against its own
    /// preview when its turn comes, and disposed of as `disposal` says.
    /// Without it only catalog records go and nothing on disk is read.
    ///
    /// A chosen file the single-file delete would refuse, and a film file
    /// another title also names, is left alone and named in the result.
    /// Refused when nothing is left to delete. `stop_monitoring` is as for
    /// [`Self::start_delete_media_file_job`]; each file follows its own
    /// library when it is `None`.
    pub async fn start_delete_media_files_job(
        &self,
        actor: &User,
        file_ids: &[String],
        delete_from_disk: bool,
        delete_confirmation: Option<DeleteExecutionConfirmation>,
        disposal: crate::MediaFileDisposal,
        stop_monitoring: Option<bool>,
    ) -> AppResult<DeleteMediaFilesJobAccepted> {
        let mut excluded = Vec::new();
        let mut items = Vec::new();
        let mut typed_confirmation = None;
        let mut library_ids = std::collections::BTreeSet::new();
        if delete_from_disk {
            let confirmation = delete_confirmation.ok_or_else(|| {
                AppError::validation_refused(crate::CatalogReason::DeletePreviewConfirmationRequiredBeforeDeletingFilesDisk, "delete preview confirmation is required before deleting files on disk")
            })?;
            let preview = self.preview_delete_media_files(actor, file_ids).await?;
            crate::library::user_delete::ensure_aggregate_delete_confirmation(
                &preview.preview,
                &confirmation.preview_fingerprint,
                confirmation.typed_confirmation.as_deref(),
            )?;
            typed_confirmation = confirmation.typed_confirmation;
            for item in preview.items {
                let accepted = match (item.title_id, item.preview, item.exclusion) {
                    (_, _, Some(reason)) => Err(reason),
                    (Some(_), Some(preview), None)
                        if disposal == crate::MediaFileDisposal::Recycle
                            && preview.recycle_bin_enabled != Some(true) =>
                    {
                        Err(crate::MediaFileDeletionExclusion::RecycleBinDisabled)
                    }
                    (Some(title_id), Some(preview), None) => Ok((title_id, preview.fingerprint)),
                    (_, _, None) => Err(crate::MediaFileDeletionExclusion::PreviewFailed),
                };
                match accepted {
                    Ok((title_id, fingerprint)) => {
                        library_ids.extend(item.library_id);
                        items.push(MediaFileBatchItem {
                            file_id: item.file_id,
                            title_id,
                            episode_ids: Vec::new(),
                            preview: Some(Ok(fingerprint)),
                        });
                    }
                    Err(reason) => excluded.push(crate::ExcludedMediaFile {
                        file_id: item.file_id,
                        reason,
                    }),
                }
            }
        } else {
            let chosen = self.resolve_chosen_media_files(actor, file_ids).await?;
            for (file_id, file) in chosen.files {
                match file {
                    Ok(file) => {
                        library_ids.extend(
                            chosen
                                .titles
                                .get(&file.title_id)
                                .map(|title| title.library_id.clone()),
                        );
                        items.push(MediaFileBatchItem {
                            file_id,
                            title_id: file.title_id,
                            episode_ids: Vec::new(),
                            preview: None,
                        });
                    }
                    Err(reason) => excluded.push(crate::ExcludedMediaFile { file_id, reason }),
                }
            }
        }
        if items.is_empty() {
            return Err(crate::MediaFileRequestRefusal::NoFileDeletable.into_error());
        }
        let accepted_file_ids = items
            .iter()
            .map(|item| item.file_id.clone())
            .collect::<Vec<_>>();
        let mut episode_ids = HashMap::<String, Vec<String>>::new();
        for (file_id, episode_id) in self
            .services
            .library
            .media_files
            .list_media_file_episode_ids(&accepted_file_ids)
            .await?
        {
            episode_ids.entry(file_id).or_default().push(episode_id);
        }
        for item in &mut items {
            item.episode_ids = episode_ids.remove(&item.file_id).unwrap_or_default();
        }

        // Who may follow the run is decided on the libraries named here.
        let operation_type = format!(
            "media_file_deletion_batch:{}:{}",
            library_ids.into_iter().collect::<Vec<_>>().join(","),
            items.len()
        );
        let job_run = self
            .start_media_file_batch(
                actor,
                operation_type,
                MediaFileBatch::Chosen {
                    disposal,
                    typed_confirmation,
                    excluded: excluded.clone(),
                },
                items,
                delete_from_disk,
                stop_monitoring,
            )
            .await?;
        Ok(DeleteMediaFilesJobAccepted {
            job_run,
            accepted_file_ids,
            excluded,
        })
    }

    /// Register and start the run of a batch delete the caller has already
    /// authorized as a whole.
    async fn start_media_file_batch(
        &self,
        actor: &User,
        operation_type: String,
        batch: MediaFileBatch,
        items: Vec<MediaFileBatchItem>,
        delete_from_disk: bool,
        stop_monitoring: Option<bool>,
    ) -> AppResult<JobRun> {
        // Take every per-file guard before the run is created. A busy file aborts
        // the whole request and the guards taken so far are dropped here, so a
        // rejected batch leaves nothing locked.
        let mut deletion_guards = Vec::with_capacity(items.len());
        for item in &items {
            let guard = self
                .runtime
                .jobs
                .interactive_operation_guards
                .try_acquire(&format!("media-file:{}", item.file_id))
                .await
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::CatalogReason::MediaFileDeletionAlreadyRunning,
                        format!(
                            "a media file deletion is already running for {}",
                            item.file_id
                        ),
                    )
                })?;
            deletion_guards.push(guard);
        }

        let actor_event = DomainEventActor::from(actor);
        // Not cancellable: stopping a delete partway can leave less consistent state than finishing it.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::MediaFileDeletion,
                    JobTriggerSource::Manual,
                    actor_event.clone(),
                )
                .operation_type(operation_type)
                .owner(Some(actor.id.clone()))
                .progress_json(
                    scryer_codec::json::to_string(&MediaFileBatchProgress {
                        status: JobRunStatus::Running,
                        phase: MediaFileBatchPhase::Queued,
                        title_id: batch.title_id().map(str::to_string),
                        delete_from_disk,
                        total: items.len(),
                        processed: 0,
                        deleted: 0,
                        failed: 0,
                        current_file_id: None,
                    })
                    .ok(),
                ),
            )
            .await?;
        let job_run = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();

        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            app.run_media_file_batch(
                run,
                actor_event,
                actor,
                batch,
                items,
                delete_from_disk,
                stop_monitoring,
                deletion_guards,
            )
            .await;
        });
        Ok(job_run)
    }

    /// Delete one file of a batch, as the batch was authorized to, and add it
    /// to `deleted` when it left the disk.
    async fn delete_media_file_batch_item(
        &self,
        actor: &User,
        batch: &MediaFileBatch,
        item: &MediaFileBatchItem,
        delete_from_disk: bool,
        deleted: &mut Vec<DeletedMediaFile>,
    ) -> AppResult<()> {
        match batch {
            MediaFileBatch::Episodes { .. } => {
                let file = self
                    .delete_preapproved_media_file(
                        actor,
                        &item.file_id,
                        &item.episode_ids,
                        delete_from_disk,
                    )
                    .await?;
                if delete_from_disk {
                    deleted.push(file);
                }
                Ok(())
            }
            MediaFileBatch::Chosen {
                disposal,
                typed_confirmation,
                ..
            } if delete_from_disk => {
                // Without a confirmation the delete itself refuses.
                let confirmation = item
                    .preview
                    .as_ref()
                    .and_then(|preview| preview.as_ref().ok())
                    .map(|fingerprint| DeleteExecutionConfirmation {
                        preview_fingerprint: fingerprint.clone(),
                        typed_confirmation: typed_confirmation.clone(),
                    });
                self.delete_media_file_disposing(
                    actor,
                    &item.file_id,
                    true,
                    confirmation,
                    None,
                    MediaFileJobDisposal::Disposed(*disposal),
                    Some(&item.episode_ids),
                    deleted,
                )
                .await
            }
            MediaFileBatch::Chosen { .. } => {
                self.delete_media_file_disposing(
                    actor,
                    &item.file_id,
                    false,
                    None,
                    None,
                    MediaFileJobDisposal::Confirmed,
                    Some(&item.episode_ids),
                    deleted,
                )
                .await
            }
        }
    }

    #[allow(clippy::too_many_arguments)] // The spawned job boundary owns its inputs explicitly.
    async fn run_media_file_batch(
        &self,
        mut run: JobRunRecord,
        actor_event: DomainEventActor,
        actor: User,
        batch: MediaFileBatch,
        items: Vec<MediaFileBatchItem>,
        delete_from_disk: bool,
        stop_monitoring: Option<bool>,
        _deletion_guards: Vec<tokio::sync::OwnedMutexGuard<()>>,
    ) {
        let total = items.len();
        let mut outcome = MediaFileBatchOutcome::default();
        let mut deleted = Vec::new();
        let mut failed_episode_ids = std::collections::BTreeSet::new();

        for item in &items {
            let _ = self
                .update_media_file_batch_progress(
                    &mut run,
                    MediaFileBatchProgress {
                        status: JobRunStatus::Running,
                        phase: if delete_from_disk {
                            MediaFileBatchPhase::DeletingFiles
                        } else {
                            MediaFileBatchPhase::CleaningCatalog
                        },
                        title_id: batch.title_id().map(str::to_string),
                        delete_from_disk,
                        total,
                        processed: outcome.deleted_file_ids.len() + outcome.failed.len(),
                        deleted: outcome.deleted_file_ids.len(),
                        failed: outcome.failed.len(),
                        current_file_id: Some(item.file_id.clone()),
                    },
                )
                .await;

            if let Some(Err(error)) = item.preview.as_ref() {
                failed_episode_ids.extend(item.episode_ids.iter().cloned());
                outcome.failed.push(MediaFileBatchFailure {
                    file_id: item.file_id.clone(),
                    error: error.clone(),
                });
                continue;
            }
            match self
                .delete_media_file_batch_item(
                    &actor,
                    &batch,
                    item,
                    delete_from_disk,
                    &mut deleted,
                )
                .await
            {
                Ok(()) => outcome.deleted_file_ids.push(item.file_id.clone()),
                Err(error) => {
                    failed_episode_ids.extend(item.episode_ids.iter().cloned());
                    warn!(
                        error = %error,
                        title_id = %item.title_id,
                        file_id = %item.file_id,
                        episode_ids = ?item.episode_ids,
                        "failed to delete media file in batch"
                    );
                    outcome.failed.push(MediaFileBatchFailure {
                        file_id: item.file_id.clone(),
                        error: error.to_string(),
                    });
                }
            }
        }

        let unmonitored = self
            .after_media_files_deleted(&actor, &deleted, &failed_episode_ids, stop_monitoring)
            .await;

        let (title_id, noun, excluded) = match batch {
            MediaFileBatch::Episodes { title_id } => (Some(title_id), "episode", Vec::new()),
            MediaFileBatch::Chosen { excluded, .. } => (None, "media", excluded),
        };
        info!(
            title_id = title_id.as_deref(),
            deleted = outcome.deleted_file_ids.len(),
            failed = outcome.failed.len(),
            excluded = excluded.len(),
            unmonitored_episodes = unmonitored.episode_ids.len(),
            unmonitored_seasons = unmonitored.collection_ids.len(),
            unmonitored_films = unmonitored.title_ids.len(),
            unmonitored_series_films = unmonitored.series_movie_link_ids.len(),
            delete_from_disk = %delete_from_disk,
            "batch of media files deleted"
        );

        let summary = MediaFileBatchSummary {
            title_id,
            delete_from_disk,
            deleted_file_ids: outcome.deleted_file_ids,
            failed: outcome.failed,
            excluded,
            unmonitored,
        };
        // Same ladder as the title-deletion job: a run that deleted nothing is
        // a failure, a partial batch is a warning.
        let status = if summary.failed.is_empty() {
            JobRunStatus::Completed
        } else if summary.deleted_file_ids.is_empty() {
            JobRunStatus::Failed
        } else {
            JobRunStatus::Warning
        };
        let summary_text = format!(
            "Deleted {} of {total} {noun} files",
            summary.deleted_file_ids.len()
        );
        let error_text = (!summary.failed.is_empty()).then(|| {
            summary
                .failed
                .iter()
                .map(|failure| format!("{}: {}", failure.file_id, failure.error))
                .collect::<Vec<_>>()
                .join("; ")
        });
        let run_id = run.id.clone();
        if let Err(error) = self
            .finish_media_file_batch(
                run,
                actor_event,
                status,
                total,
                summary_text,
                error_text,
                summary,
            )
            .await
        {
            warn!(error = %error, run_id = %run_id, "failed to finish media file deletion job");
        }
    }

    /// The one step every delete of library files a user asked for ends with:
    /// stop monitoring what `deleted`, the files that left the disk, belonged
    /// to.
    ///
    /// `stop_monitoring` is the request's own choice; `None` follows the
    /// `afterFileDelete` setting of each file's library. An episode is
    /// unmonitored once it has no file left, and its season once no episode
    /// under it is monitored; a film title, or a film linked into a series,
    /// once its last main file is gone. Two titles that name one film each
    /// follow their own files. An episode in `failed_episode_ids`, one a file
    /// of the same request could not be deleted for, stays as it is.
    ///
    /// Lifecycle rules, upgrades, recycle-bin purges, a bad file's recycle and
    /// a delete that keeps the files on disk do not come here.
    ///
    /// The files are already gone, so a failure is logged and leaves that
    /// part monitored; it never fails the delete.
    async fn after_media_files_deleted(
        &self,
        actor: &User,
        deleted: &[DeletedMediaFile],
        failed_episode_ids: &std::collections::BTreeSet<String>,
        stop_monitoring: Option<bool>,
    ) -> UnmonitoredByDelete {
        let mut unmonitored = UnmonitoredByDelete::default();
        if deleted.is_empty() || stop_monitoring == Some(false) {
            return unmonitored;
        }
        let mut stopping_titles = match self
            .titles_to_stop_monitoring(deleted, stop_monitoring)
            .await
        {
            Ok(titles) => titles,
            Err(error) => {
                warn!(
                    error = %error,
                    files = deleted.len(),
                    "failed to read what deleting files does to monitoring; everything left monitored"
                );
                return unmonitored;
            }
        };

        let mut episode_ids =
            std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        let mut film_title_ids = std::collections::BTreeSet::new();
        let mut series_movies =
            std::collections::BTreeMap::<String, std::collections::BTreeSet<String>>::new();
        for file in deleted {
            let Some(title) = stopping_titles.get(&file.title_id) else {
                continue;
            };
            let linked = file
                .episode_ids
                .iter()
                .filter(|episode_id| !failed_episode_ids.contains(*episode_id))
                .cloned()
                .collect::<Vec<_>>();
            if !linked.is_empty() {
                episode_ids
                    .entry(file.title_id.clone())
                    .or_default()
                    .extend(linked);
            }
            if !file.main_file {
                continue;
            }
            match crate::facet_definition(&title.facet).title_files {
                crate::TitleFiles::OnePrimary => {
                    if title.monitored {
                        film_title_ids.insert(file.title_id.clone());
                    }
                }
                // Titles of episodes in either facet: a film of theirs is a
                // series movie, never the title itself.
                crate::TitleFiles::OnePerEpisode => {
                    if !file.series_movie_link_ids.is_empty() {
                        series_movies
                            .entry(file.title_id.clone())
                            .or_default()
                            .extend(file.series_movie_link_ids.iter().cloned());
                    }
                }
            }
        }

        self.retain_episodes_without_files(&mut episode_ids).await;
        for (title_id, episode_ids) in &episode_ids {
            let (episodes, collections) = self
                .unmonitor_deleted_episodes(actor, title_id, episode_ids)
                .await;
            unmonitored.episode_ids.extend(episodes);
            unmonitored.collection_ids.extend(collections);
        }

        self.retain_films_without_main_files(&mut film_title_ids, &mut series_movies)
            .await;
        let series = series_movies
            .keys()
            .filter_map(|title_id| stopping_titles.remove(title_id))
            .collect::<Vec<_>>();
        match self
            .stop_monitoring_series_movies(actor, series, &series_movies)
            .await
        {
            Ok(link_ids) => unmonitored.series_movie_link_ids = link_ids,
            Err(error) => warn!(
                error = %error,
                series_movie_link_ids = ?series_movies,
                "failed to unmonitor series movies after deleting their files"
            ),
        }
        let films = film_title_ids
            .iter()
            .filter_map(|title_id| stopping_titles.remove(title_id))
            .collect::<Vec<_>>();
        match self.stop_monitoring_films(actor, films).await {
            Ok(title_ids) => unmonitored.title_ids = title_ids,
            Err(error) => warn!(
                error = %error,
                title_ids = ?film_title_ids,
                "failed to unmonitor films after deleting their files"
            ),
        }
        unmonitored
    }

    /// The titles of `deleted` whose monitoring the delete stops, by id. The
    /// titles and the setting of all their libraries are each read once.
    async fn titles_to_stop_monitoring(
        &self,
        deleted: &[DeletedMediaFile],
        stop_monitoring: Option<bool>,
    ) -> AppResult<HashMap<String, Title>> {
        let title_ids = deleted
            .iter()
            .map(|file| file.title_id.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let titles = self.services.catalog.titles.get_by_ids(&title_ids).await?;
        let choices = match stop_monitoring {
            Some(_) => None,
            None => Some(self.after_file_delete_by_library(&titles).await?),
        };
        Ok(titles
            .into_iter()
            .filter(|title| match (stop_monitoring, &choices) {
                (Some(stop), _) => stop,
                (None, choices) => {
                    let choice = choices
                        .as_ref()
                        .and_then(|choices| choices.get(&title.library_id))
                        .copied()
                        .unwrap_or_default();
                    match choice {
                        scryer_domain::AfterFileDelete::StopMonitoring => true,
                        scryer_domain::AfterFileDelete::KeepMonitoring => false,
                    }
                }
            })
            .map(|title| (title.id.clone(), title))
            .collect())
    }

    /// Keep in `title_ids`, and in `series_movies` by series title, only the
    /// films with no live main file any more. When that cannot be read none is
    /// kept, so every film stays monitored.
    async fn retain_films_without_main_files(
        &self,
        title_ids: &mut std::collections::BTreeSet<String>,
        series_movies: &mut std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    ) {
        let ids = title_ids
            .iter()
            .chain(series_movies.keys())
            .cloned()
            .collect::<Vec<_>>();
        if ids.is_empty() {
            return;
        }
        match self
            .services
            .library
            .media_files
            .list_media_files_for_titles(&ids)
            .await
        {
            Ok(remaining) => {
                for file in remaining.iter().filter(|file| file.role.is_primary()) {
                    title_ids.remove(&file.title_id);
                    if let Some(link_ids) = series_movies.get_mut(&file.title_id) {
                        for link_id in &file.series_movie_link_ids {
                            link_ids.remove(link_id);
                        }
                    }
                }
                series_movies.retain(|_, link_ids| !link_ids.is_empty());
            }
            Err(error) => {
                warn!(
                    error = %error,
                    "failed to read the files left for deleted films; films left monitored"
                );
                title_ids.clear();
                series_movies.clear();
            }
        }
    }

    /// Keep in `episode_ids`, by title, only the episodes no live file is
    /// linked to any more. When that cannot be read none is kept, so every
    /// episode stays monitored.
    async fn retain_episodes_without_files(
        &self,
        episode_ids: &mut std::collections::BTreeMap<String, std::collections::BTreeSet<String>>,
    ) {
        if episode_ids.is_empty() {
            return;
        }
        let requests = episode_ids
            .iter()
            .map(|(title_id, ids)| (title_id.clone(), ids.iter().cloned().collect::<Vec<_>>()))
            .collect::<Vec<_>>();
        match self
            .services
            .library
            .media_files
            .list_live_media_files_for_titles_episode_ids(&requests)
            .await
        {
            Ok(remaining) => {
                for (title_id, files) in remaining {
                    let Some(ids) = episode_ids.get_mut(&title_id) else {
                        continue;
                    };
                    for episode_id in files.iter().flat_map(|file| &file.episode_ids) {
                        ids.remove(episode_id);
                    }
                }
                episode_ids.retain(|_, ids| !ids.is_empty());
            }
            Err(error) => {
                warn!(
                    error = %error,
                    "failed to read the files left for deleted episodes; episodes left monitored"
                );
                episode_ids.clear();
            }
        }
    }

    /// Stop monitoring what the run actually deleted, returning the episode and
    /// season ids that were unmonitored.
    ///
    /// Deleting an episode's file is the user saying they no longer want it, so
    /// leaving it monitored would just have the next search fetch it again. A
    /// season follows once nothing under it is monitored any more, which is the
    /// state that checking a whole season and deleting its files leaves behind;
    /// a partly deleted season stays monitored for the episodes it still has.
    /// The title is deliberately untouched — the same boundary
    /// [`Self::unmonitor_lifecycle_child`] keeps for scoped deletions.
    ///
    /// This is bookkeeping on top of deletions that already happened, so every
    /// failure here is logged and skipped: the run still reports the file
    /// outcome it achieved instead of failing over monitoring it could not
    /// write.
    async fn unmonitor_deleted_episodes(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: &std::collections::BTreeSet<String>,
    ) -> (Vec<String>, Vec<String>) {
        let mut unmonitored_episode_ids = Vec::new();
        if episode_ids.is_empty() {
            return (unmonitored_episode_ids, Vec::new());
        }

        let requested = episode_ids.iter().cloned().collect::<Vec<_>>();
        for batch in requested.chunks(EPISODE_MONITOR_BATCH_MAX) {
            match self.set_episodes_monitored(actor, batch, false).await {
                Ok(_) => unmonitored_episode_ids.extend_from_slice(batch),
                Err(error) => warn!(
                    error = %error,
                    title_id = %title_id,
                    episode_ids = ?batch,
                    "failed to unmonitor episodes after deleting their files"
                ),
            }
        }

        if unmonitored_episode_ids.is_empty() {
            return (unmonitored_episode_ids, Vec::new());
        }

        // Read the title's episodes and seasons back after the writes above so
        // the "nothing left monitored" check sees persisted state, including
        // episodes this run never touched.
        let episodes = match self
            .services
            .catalog
            .shows
            .list_episodes_for_title(title_id)
            .await
        {
            Ok(episodes) => episodes,
            Err(error) => {
                warn!(
                    error = %error,
                    title_id = %title_id,
                    "failed to read episodes back; seasons left monitored"
                );
                return (unmonitored_episode_ids, Vec::new());
            }
        };
        let collections = match self
            .services
            .catalog
            .shows
            .list_collections_for_title(title_id)
            .await
        {
            Ok(collections) => collections,
            Err(error) => {
                warn!(
                    error = %error,
                    title_id = %title_id,
                    "failed to read seasons back; seasons left monitored"
                );
                return (unmonitored_episode_ids, Vec::new());
            }
        };

        // Only seasons this run emptied of monitored episodes are considered, so
        // a season that was already fully unmonitored is left alone.
        let touched_collection_ids = episodes
            .iter()
            .filter(|episode| episode_ids.contains(&episode.id))
            .filter_map(|episode| episode.collection_id.clone())
            .collect::<std::collections::BTreeSet<_>>();

        // Decided in full before the first write: no borrow of `episodes` or
        // `collections` may be alive across an await, or this future stops
        // being spawnable.
        let still_monitored_collection_ids = episodes
            .iter()
            .filter(|episode| episode.monitored)
            .filter_map(|episode| episode.collection_id.as_deref())
            .collect::<std::collections::BTreeSet<_>>();
        let drained_collection_ids = collections
            .iter()
            .filter(|collection| collection.monitored)
            .filter(|collection| touched_collection_ids.contains(&collection.id))
            .filter(|collection| !still_monitored_collection_ids.contains(collection.id.as_str()))
            .map(|collection| collection.id.clone())
            .collect::<Vec<_>>();
        drop(still_monitored_collection_ids);
        drop(episodes);
        drop(collections);

        let mut unmonitored_collection_ids = Vec::new();
        for collection_id in drained_collection_ids {
            match self
                .set_collection_monitored(
                    actor,
                    &collection_id,
                    false,
                    scryer_domain::EpisodeSkipPolicy::NONE,
                )
                .await
            {
                Ok(_) => unmonitored_collection_ids.push(collection_id),
                Err(error) => warn!(
                    error = %error,
                    title_id = %title_id,
                    collection_id = %collection_id,
                    "failed to unmonitor season after deleting its episode files"
                ),
            }
        }

        (unmonitored_episode_ids, unmonitored_collection_ids)
    }

    async fn update_media_file_batch_progress(
        &self,
        run: &mut JobRunRecord,
        progress: MediaFileBatchProgress,
    ) -> AppResult<()> {
        run.progress_json = scryer_codec::json::to_string(&progress).ok();
        run.updated_at = chrono::Utc::now();
        let updated = self.services.events.job_runs.update_job_run(run).await?;
        *run = updated.clone();
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)] // Completion fields are persisted as one job outcome.
    async fn finish_media_file_batch(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        status: JobRunStatus,
        total: usize,
        summary_text: String,
        error_text: Option<String>,
        summary: MediaFileBatchSummary,
    ) -> AppResult<()> {
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = scryer_codec::json::to_string(&MediaFileBatchProgress {
            status,
            phase: MediaFileBatchPhase::Completed,
            title_id: summary.title_id.clone(),
            delete_from_disk: summary.delete_from_disk,
            total,
            processed: total,
            deleted: summary.deleted_file_ids.len(),
            failed: summary.failed.len(),
            current_file_id: None,
        })
        .ok();
        run.summary_text = Some(summary_text);
        run.summary_json = scryer_codec::json::to_string(&summary).ok();
        run.error_text = error_text;
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: updated.summary_text.clone(),
            })
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor,
                updated.id.clone(),
                payload,
            ))
            .await;
        Ok(())
    }

    /// Delete one media file whose disk removal was already authorized by an
    /// aggregate preview. The caller holds this file's interactive guard for the
    /// lifetime of the batch job, so no guard is taken here. `episode_ids` are
    /// the episodes the file is linked to; the answer is the file as
    /// [`Self::after_media_files_deleted`] takes it.
    pub(crate) async fn delete_preapproved_media_file(
        &self,
        actor: &User,
        file_id: &str,
        episode_ids: &[String],
        delete_from_disk: bool,
    ) -> AppResult<DeletedMediaFile> {
        let media_file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::MediaFileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        // A batch carries no shared-film choice, so a film file another
        // title also names is refused here and the rest of the batch goes on.
        // An episode file costs no read.
        if delete_from_disk {
            self.linked_film_file_to_delete(actor, &media_file, None, None)
                .await?;
        }
        let disk_deletion = if delete_from_disk {
            MediaFileDiskDeletion::DeletePreapproved
        } else {
            MediaFileDiskDeletion::Keep
        };
        let deleted = DeletedMediaFile::of(&media_file, episode_ids.to_vec());
        self.delete_media_file_authorized(actor, media_file, disk_deletion)
            .await?;
        Ok(deleted)
    }

    pub(crate) async fn cleanup_media_file_subtitle_state(&self, file_id: &str) -> AppResult<()> {
        let downloads = self
            .services
            .workflow
            .subtitle_downloads
            .list_for_media_file(file_id)
            .await?;
        for download in downloads {
            self.services
                .workflow
                .subtitle_downloads
                .delete(&download.id)
                .await?;
            self.services
                .workflow
                .subtitle_downloads
                .delete_probe_cache_entry(&download.media_file_id, &download.file_path)
                .await?;
        }

        let probe_cache_entries = self
            .services
            .workflow
            .subtitle_downloads
            .list_probe_cache_for_media_file(file_id)
            .await?;
        for entry in probe_cache_entries {
            self.services
                .workflow
                .subtitle_downloads
                .delete_probe_cache_entry(&entry.media_file_id, &entry.file_path)
                .await?;
        }

        Ok(())
    }

    pub(crate) async fn delete_media_file_record_with_dependents(
        &self,
        file_id: &str,
    ) -> AppResult<()> {
        self.cleanup_media_file_subtitle_state(file_id).await?;
        self.services
            .library
            .media_files
            .delete_media_file(file_id)
            .await
    }
}

impl AppUseCase {
    pub async fn delete_collection(&self, actor: &User, collection_id: &str) -> AppResult<()> {
        self.require_collection_permission(
            actor,
            collection_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        self.services
            .catalog
            .shows
            .delete_collection(collection_id)
            .await?;
        Ok(())
    }
}
impl AppUseCase {
    pub async fn delete_episode(&self, actor: &User, episode_id: &str) -> AppResult<()> {
        self.require_episode_permission(
            actor,
            episode_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        self.services
            .catalog
            .shows
            .delete_episode(episode_id)
            .await?;
        Ok(())
    }
}

/// Keep only the paths a completed delete actually removed. The delete takes
/// the title's folder, so a catalogued file outside it — or every file of a
/// title with no folder — is still on disk and must not be reported as gone.
/// A read only; a path whose existence cannot be checked is not reported.
async fn paths_no_longer_on_disk(paths: Vec<String>) -> Vec<String> {
    let disk = crate::disk::Disk::process();
    let mut removed = Vec::with_capacity(paths.len());
    for path in paths {
        let on_disk = crate::stored_paths::stored_path_to_path_buf(&path);
        if disk.follow(on_disk).await.exists() == Some(false) {
            removed.push(path);
        }
    }
    removed
}

#[cfg(all(test, unit_test_group = "5"))]
mod title_delete_guard_tests {
    #[tokio::test]
    async fn title_delete_guard_does_not_block_imports_until_activated() {
        crate::test_wait::within_deadline("title deletion exclusion", async {
            let (app, _) = crate::lib_tests::bootstrap();
            let guard = app
                .acquire_title_delete_guard("synthetic-title")
                .await
                .unwrap();
            assert!(!app.title_is_being_deleted("synthetic-title"));
            let error = app
                .acquire_title_delete_guard("synthetic-title")
                .await
                .err()
                .unwrap();
            assert_eq!(
                error.validation_reason(),
                Some(crate::title_delete::TitleDeleteReason::InProgress.code())
            );
            guard.activate();
            assert!(app.title_is_being_deleted("synthetic-title"));
            drop(guard);
            assert!(!app.title_is_being_deleted("synthetic-title"));
        })
        .await;
    }
}

/// The deleted event for one media file removed from disk on request.
pub(crate) fn media_file_deleted_payload(
    title: &Title,
    media_file: &TitleMediaFile,
) -> DomainEventPayload {
    DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
        title: title_context_snapshot(title),
        media_updates: vec![deleted_media_update(media_file.file_path.clone())],
        file_id: Some(media_file.id.clone()),
        reason: MediaFileDeletedReason::Deleted,
        episode_ids: media_file.episode_id.iter().cloned().collect(),
        profile_slot: media_file.profile_slot.clone(),
    })
}
