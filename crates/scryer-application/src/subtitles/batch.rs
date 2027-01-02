use super::*;
use crate::{DomainEventActor, JobRun, JobRunRecord, JobRunRegistration, JobRunStatus};
use scryer_domain::LibraryPermission;

const MAX_EPISODES: usize = 1000;

/// What a subtitle batch searches.
enum SubtitleBatchPlan {
    /// The files of these episodes of one series.
    Episodes {
        title_id: String,
        episode_ids: Vec<String>,
    },
    /// These files of the Wanted list.
    Missing { files: Vec<BatchFile> },
    /// The first files of the Wanted list in these libraries that the OCR
    /// filter keeps.
    MissingAll {
        library_ids: Vec<String>,
        ocr: crate::subtitles::missing::SubtitleMissingOcrFilter,
    },
}

/// One file a batch searches, and its title.
pub(crate) struct BatchFile {
    title_id: String,
    media_file_id: String,
}

/// The batch's actor, with authorization read once, and whether it may
/// manage subtitles in each library met so far.
struct BatchAccess {
    actor: User,
    libraries: HashMap<String, bool>,
}

impl BatchAccess {
    /// The refusal `require_library_permission` gives, from one check per
    /// library.
    async fn require(&mut self, app: &AppUseCase, library_id: &str) -> AppResult<()> {
        let allowed = match self.libraries.get(library_id) {
            Some(allowed) => *allowed,
            None => {
                let allowed = app
                    .has_library_permission(
                        &self.actor,
                        library_id,
                        LibraryPermission::ManageSubtitles,
                    )
                    .await?;
                self.libraries.insert(library_id.to_string(), allowed);
                allowed
            }
        };
        if allowed {
            Ok(())
        } else {
            Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ))
        }
    }
}

fn normalize_episode_selection(mut ids: Vec<String>) -> AppResult<Vec<String>> {
    if ids.is_empty() || ids.len() > MAX_EPISODES || ids.iter().any(|id| id.trim().is_empty()) {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::BatchSelectionInvalid,
            "Select between one and 1000 episodes from the same series",
        ));
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

fn normalize_file_selection(mut ids: Vec<String>) -> AppResult<Vec<String>> {
    if ids.is_empty() || ids.len() > MAX_EPISODES || ids.iter().any(|id| id.trim().is_empty()) {
        return Err(AppError::validation_refused(
            crate::SubtitleReason::BatchSelectionInvalid,
            "Select between one and 1000 files missing a subtitle in libraries you manage",
        ));
    }
    ids.sort();
    ids.dedup();
    Ok(ids)
}

#[derive(serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum ItemStatus {
    Downloaded,
    AlreadySatisfied,
    MissingMedia,
    NoMatch,
    Deferred,
    Failed,
    Disabled,
}

#[derive(serde::Serialize)]
struct ItemResult {
    id: String,
    status: ItemStatus,
    #[serde(flatten)]
    outcome: AutomaticSubtitleOutcome,
    reason: Option<String>,
}

impl ItemResult {
    fn simple(id: String, status: ItemStatus) -> Self {
        Self {
            id,
            status,
            outcome: AutomaticSubtitleOutcome::default(),
            reason: None,
        }
    }
    fn failed(id: String, error: AppError) -> Self {
        // Subtitle-only users can read the result, but repository and provider diagnostics
        // can contain paths or configuration they are not authorized to inspect.
        warn!(%error, media_file_id = %id, "subtitle batch item failed");
        let status = if crate::SubtitleReason::of(&error)
            == Some(crate::SubtitleReason::MediaFileNotFound)
        {
            ItemStatus::MissingMedia
        } else if error
            .validation_reason()
            .and_then(crate::SubtitleReason::parse)
            == Some(crate::SubtitleReason::BatchDisabled)
        {
            ItemStatus::Disabled
        } else if matches!(error, AppError::TemporaryUnavailable { .. }) {
            ItemStatus::Deferred
        } else {
            ItemStatus::Failed
        };
        Self {
            id,
            status,
            outcome: AutomaticSubtitleOutcome::default(),
            reason: error.validation_reason().map(str::to_owned),
        }
    }
    fn warning(&self) -> bool {
        matches!(
            self.status,
            ItemStatus::Failed | ItemStatus::Deferred | ItemStatus::Disabled
        ) || self.outcome.failed > 0
            || self.outcome.deferred > 0
            || self.outcome.sync_warnings > 0
    }
}

fn batch_completion_status(items: &[ItemResult]) -> JobRunStatus {
    if !items.is_empty()
        && items
            .iter()
            .all(|item| matches!(item.status, ItemStatus::Failed))
        && !items.iter().any(|item| item.outcome.downloaded > 0)
    {
        JobRunStatus::Failed
    } else if items.iter().any(ItemResult::warning) {
        JobRunStatus::Warning
    } else {
        JobRunStatus::Completed
    }
}

impl AppUseCase {
    pub async fn start_episode_subtitle_search(
        &self,
        actor: &User,
        title_id: &str,
        episode_ids: Vec<String>,
    ) -> AppResult<JobRun> {
        let episode_ids = normalize_episode_selection(episode_ids)?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(crate::SubtitleReason::TitleNotFound, "Title not found")
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            LibraryPermission::ManageSubtitles,
        )
        .await?;
        self.ensure_facet_enabled(&title.facet, "Subtitle search")
            .await?;
        let episodes = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(&episode_ids)
            .await?;
        if !is_series_title(&title)
            || episodes.len() != episode_ids.len()
            || episodes.iter().any(|episode| episode.title_id != title.id)
        {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::BatchSelectionInvalid,
                "Select between one and 1000 episodes from the same series",
            ));
        }
        let settings = self.subtitle_settings().await?;
        if !settings.enabled {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::BatchDisabled,
                "Subtitle handling is disabled",
            ));
        }
        if self
            .subtitle_profile_for_title(&title)
            .await?
            .items
            .is_empty()
        {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::BatchLanguagesRequired,
                "No wanted subtitle languages are configured",
            ));
        }
        self.ensure_subtitle_provider_set_up().await?;
        let guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire("episode-subtitle-batch")
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::BatchAlreadyRunning,
                    "An episode subtitle batch is already running",
                )
            })?;
        let event_actor = DomainEventActor::from(actor);
        // Cancellable between files, where a shutdown already stops it: a
        // file's search and write finish first.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::SubtitleSearch,
                    JobTriggerSource::Manual,
                    event_actor.clone(),
                )
                .operation_type(
                    crate::subtitles::run_scope::SubtitleRunScope::EpisodeSearch {
                        library_id: title.library_id.clone(),
                        title_id: title.id.clone(),
                    }
                    .to_stored(),
                )
                .owner(Some(actor.id.clone()))
                .progress_json(Some(
                    serde_json::json!({
                        "kind": "episode_subtitle_search", "status": "running", "phase": "queued",
                        "completed": 0, "total": episode_ids.len(), "episodeIds": episode_ids,
                    })
                    .to_string(),
                ))
                .summary_json(Some(
                    serde_json::json!({"kind": "episode_subtitle_search"}).to_string(),
                ))
                .cancellable()
                .cancellation(self.restore_coordinator().shutdown_workers.child_token()),
            )
            .await?;
        let accepted = self.registered_run_payload(&handle).await;
        self.spawn_subtitle_batch(
            handle,
            guard,
            actor,
            "episode_subtitle_search",
            SubtitleBatchPlan::Episodes {
                title_id: title.id.clone(),
                episode_ids,
            },
        );
        Ok(accepted)
    }

    /// Queue a subtitle search for files of the Wanted list: the files given,
    /// or, with none given, the first files of the list in the libraries
    /// and facets given that `ocr` keeps. One batch covers at most 1000
    /// files.
    pub async fn start_subtitle_missing_search(
        &self,
        actor: &User,
        media_file_ids: Vec<String>,
        facets: Vec<scryer_domain::MediaFacet>,
        library_ids: Vec<String>,
        ocr: crate::subtitles::missing::SubtitleMissingOcrFilter,
    ) -> AppResult<JobRun> {
        let libraries = self
            .subtitle_managed_library_ids(actor, &facets, &library_ids)
            .await?
            .into_ids();
        if libraries.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You cannot manage subtitles in these libraries",
            ));
        }
        let plan = if media_file_ids.is_empty() {
            SubtitleBatchPlan::MissingAll {
                library_ids: libraries,
                ocr,
            }
        } else {
            let ids = normalize_file_selection(media_file_ids)?;
            let rows = self
                .services
                .workflow
                .subtitle_wanted
                .list_subtitle_missing_for_files(&ids)
                .await?;
            // A selected file must be on the list, in a library the actor
            // manages subtitles in.
            let allowed = libraries.iter().collect::<HashSet<_>>();
            if rows.len() != ids.len() || rows.iter().any(|row| !allowed.contains(&row.library_id))
            {
                return Err(AppError::validation_refused(
                    crate::SubtitleReason::BatchSelectionInvalid,
                    "Select between one and 1000 files missing a subtitle in libraries you manage",
                ));
            }
            // A file of a facet turned off for the instance is refused, as
            // the whole-list search leaves it out.
            let disabled = self.disabled_facets().await?;
            if let Some(facet) = rows
                .iter()
                .filter_map(|row| scryer_domain::MediaFacet::parse(&row.facet))
                .find(|facet| disabled.contains(facet))
            {
                self.ensure_facet_enabled(&facet, "Subtitle search").await?;
            }
            SubtitleBatchPlan::Missing {
                files: rows
                    .into_iter()
                    .map(|row| BatchFile {
                        title_id: row.title_id,
                        media_file_id: row.media_file_id,
                    })
                    .collect(),
            }
        };
        if !self.subtitle_settings().await?.enabled {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::BatchDisabled,
                "Subtitle handling is disabled",
            ));
        }
        self.ensure_subtitle_provider_set_up().await?;
        let guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire("episode-subtitle-batch")
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::SubtitleReason::BatchAlreadyRunning,
                    "A subtitle batch is already running",
                )
            })?;
        let event_actor = DomainEventActor::from(actor);
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::SubtitleSearch,
                    JobTriggerSource::Manual,
                    event_actor,
                )
                .operation_type("subtitle_missing_search".to_string())
                .owner(Some(actor.id.clone()))
                .progress_json(Some(
                    serde_json::json!({
                        "kind": "subtitle_missing_search", "status": "running", "phase": "queued",
                        "completed": 0,
                    })
                    .to_string(),
                ))
                .summary_json(Some(
                    serde_json::json!({"kind": "subtitle_missing_search"}).to_string(),
                ))
                .cancellable()
                .cancellation(self.restore_coordinator().shutdown_workers.child_token()),
            )
            .await?;
        let accepted = self.registered_run_payload(&handle).await;
        self.spawn_subtitle_batch(handle, guard, actor, "subtitle_missing_search", plan);
        Ok(accepted)
    }

    /// Run a registered subtitle batch in the background and write its end.
    fn spawn_subtitle_batch(
        &self,
        handle: crate::JobRunHandle,
        guard: tokio::sync::OwnedMutexGuard<()>,
        actor: &User,
        kind: &'static str,
        plan: SubtitleBatchPlan,
    ) {
        let event_actor = DomainEventActor::from(actor);
        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            let mut run = handle.record().clone();
            let cancel = handle.cancellation();
            let result = app
                .run_subtitle_batch(&actor, plan, kind, &mut run, &cancel)
                .await;
            drop(guard);
            let cancelled = handle.is_cancel_requested();
            // The batch writes its own end below.
            handle.release();
            match result {
                Ok(items) => {
                    let warnings = items.iter().filter(|item| item.warning()).count();
                    let failed = items.iter().filter(|item| matches!(item.status, ItemStatus::Failed)).count();
                    let status = if cancelled {
                        JobRunStatus::Cancelled
                    } else {
                        batch_completion_status(&items)
                    };
                    if cancelled {
                        run.activity.outcome_reason =
                            Some(crate::JobsReason::RunCancelled.code().to_string());
                    }
                    let downloaded: u32 = items.iter().map(|item| item.outcome.downloaded).sum();
                    let summary = serde_json::json!({
                        "kind": kind, "total": items.len(), "completed": items.len(),
                        "downloaded": downloaded, "warnings": warnings, "failed": failed, "items": items,
                    });
                    let text = if cancelled {
                        format!("Subtitle batch cancelled: {downloaded} downloaded, {warnings} item(s) with warnings")
                    } else {
                        format!("Subtitle batch completed: {downloaded} downloaded, {warnings} item(s) with warnings")
                    };
                    if let Err(error) = app.finish_job_run(
                        run, event_actor, Some(text), Some(summary.to_string()), None, Some(status),
                    ).await {
                        warn!(%error, "failed to finish subtitle batch");
                    }
                }
                Err(error) => {
                    run.summary_json = run.progress_json.clone();
                    warn!(%error, run_id = %run.id, "subtitle batch failed");
                    if let Err(error) = app.fail_job_run(run, event_actor,
                        "Subtitle batch could not finish. Retry the selected files.".to_string()).await {
                        warn!(%error, "failed to record subtitle batch failure");
                    }
                }
            }
        });
    }

    /// Work out a batch's files, then search them one at a time.
    async fn run_subtitle_batch(
        &self,
        actor: &User,
        plan: SubtitleBatchPlan,
        kind: &'static str,
        run: &mut JobRunRecord,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> AppResult<Vec<ItemResult>> {
        let (results, files) = match plan {
            SubtitleBatchPlan::Episodes {
                title_id,
                episode_ids,
            } => self.episode_batch_files(&title_id, &episode_ids).await?,
            SubtitleBatchPlan::Missing { files } => (Vec::new(), files),
            SubtitleBatchPlan::MissingAll { library_ids, ocr } => (
                Vec::new(),
                self.missing_batch_files(&library_ids, ocr).await?,
            ),
        };
        self.search_batch_files(actor, kind, results, files, run, cancel)
            .await
    }

    /// The files of the selected episodes, and a result for each episode
    /// with none.
    async fn episode_batch_files(
        &self,
        title_id: &str,
        episode_ids: &[String],
    ) -> AppResult<(Vec<ItemResult>, Vec<BatchFile>)> {
        let files = self
            .services
            .library
            .media_files
            .list_live_media_file_summaries_for_episode_ids(title_id, episode_ids)
            .await?;
        let covered: HashSet<_> = files
            .iter()
            .flat_map(|file| file.episode_ids.iter().cloned())
            .collect();
        let results: Vec<_> = episode_ids
            .iter()
            .filter(|id| !covered.contains(*id))
            .map(|id| ItemResult::simple(id.clone(), ItemStatus::MissingMedia))
            .collect();
        let ids: std::collections::BTreeSet<_> =
            files.into_iter().map(|file| file.media_file.id).collect();
        // Keep both the persisted progress and work bounded even with many editions per episode.
        if results.len() + ids.len() > MAX_EPISODES {
            return Err(AppError::validation_refused(
                crate::SubtitleReason::BatchSelectionInvalid,
                "The selection contains more than 1000 media files",
            ));
        }
        Ok((
            results,
            ids.into_iter()
                .map(|media_file_id| BatchFile {
                    title_id: title_id.to_string(),
                    media_file_id,
                })
                .collect(),
        ))
    }

    /// The first files of the Wanted list in these libraries that `ocr`
    /// keeps, in list order, at most one batch's worth. A facet turned off
    /// for the instance is left out.
    pub(crate) async fn missing_batch_files(
        &self,
        library_ids: &[String],
        ocr: crate::subtitles::missing::SubtitleMissingOcrFilter,
    ) -> AppResult<Vec<BatchFile>> {
        let disabled = self.disabled_facets().await?;
        let repo = self.services.workflow.subtitle_wanted.clone();
        let mut files = Vec::new();
        let mut after = None;
        while files.len() < MAX_EPISODES {
            let page = repo
                .list_subtitle_missing_page(
                    library_ids,
                    ocr,
                    after.as_ref(),
                    crate::subtitles::missing::SUBTITLE_MISSING_PAGE_MAX,
                )
                .await?;
            let Some(last) = page.last() else {
                break;
            };
            after = Some(crate::subtitles::missing::SubtitleMissingPageCursor::from(
                &last.row,
            ));
            let full = page.len() == crate::subtitles::missing::SUBTITLE_MISSING_PAGE_MAX;
            files.extend(
                page.into_iter()
                    .filter(|entry| {
                        scryer_domain::MediaFacet::parse(&entry.row.facet)
                            .is_some_and(|facet| !disabled.contains(&facet))
                    })
                    .map(|entry| BatchFile {
                        title_id: entry.row.title_id,
                        media_file_id: entry.row.media_file_id,
                    }),
            );
            if !full {
                break;
            }
        }
        files.truncate(MAX_EPISODES);
        Ok(files)
    }

    /// Search each file of a batch in turn, after `results` already known.
    async fn search_batch_files(
        &self,
        actor: &User,
        kind: &'static str,
        mut results: Vec<ItemResult>,
        files: Vec<BatchFile>,
        run: &mut JobRunRecord,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> AppResult<Vec<ItemResult>> {
        let total = results.len() + files.len();
        let mut title_ids = files
            .iter()
            .map(|file| file.title_id.clone())
            .collect::<Vec<_>>();
        title_ids.sort();
        title_ids.dedup();
        // Settings and profiles are read once for the batch.
        let mut search = AutomaticSubtitleSearch {
            settings: Some(self.subtitle_settings().await?),
            profiles: Some(
                crate::subtitles::missing::SubtitleProfileResolver::load(self, &title_ids).await?,
            ),
            ..Default::default()
        };
        // Titles, files and the actor's authorization are read once for the
        // batch. The search of each file reads them again under its guard, so
        // a file moved or a permission revoked while it waited still counts.
        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids)
            .await?
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>();
        let file_ids = files
            .iter()
            .map(|file| file.media_file_id.clone())
            .collect::<Vec<_>>();
        let mut media_files = self
            .services
            .library
            .media_files
            .list_media_files_by_ids(&file_ids)
            .await?
            .into_iter()
            .map(|file| (file.id.clone(), file))
            .collect::<HashMap<_, _>>();
        let mut access = BatchAccess {
            actor: self.attach_user_authorization(actor.clone()).await?,
            libraries: HashMap::new(),
        };
        for file in files {
            let BatchFile {
                title_id,
                media_file_id: id,
            } = file;
            let shutdown = self.restore_coordinator().shutdown_workers.clone();
            if shutdown.is_cancelled() {
                return Err(AppError::temporary_unavailable(
                    "Subtitle batch interrupted by shutdown",
                    None,
                ));
            }
            if cancel.is_cancelled() {
                // A cancel of the run: stop before the next file and report
                // the files done so far.
                break;
            }
            // Do not cancel a file write halfway through. Existing provider deadlines bound each file;
            // shutdown stops the next file and the provider pacing wait below is cancellation-aware.
            let item = self
                .search_selected_file(
                    &mut access,
                    titles.get(&title_id),
                    &id,
                    media_files.remove(&id),
                    &mut search,
                )
                .await;
            results.push(match item {
                Ok(item) => item,
                Err(error) => ItemResult::failed(id, error),
            });
            run.progress_json = Some(
                serde_json::json!({"kind": kind, "status": "running", "phase": "running",
                "completed": results.len(), "total": total, "items": results})
                .to_string(),
            );
            run.updated_at = Utc::now();
            // A cancel or pause in effect holds over the work's own write.
            run.status = self
                .runtime
                .jobs
                .job_run_tracker
                .status_for_job_write(&run.id, run.status)
                .await;
            *run = self.services.events.job_runs.update_job_run(run).await?;
            self.runtime
                .jobs
                .job_run_tracker
                .upsert_active_run(JobRun::from_record(run, None))
                .await;
        }
        if self.restore_coordinator().shutdown_workers.is_cancelled() {
            return Err(AppError::temporary_unavailable(
                "Subtitle batch interrupted by shutdown",
                None,
            ));
        }
        Ok(results)
    }

    /// Search one file of a batch, from the batch's own reads of its title
    /// and file. The search checks the file on disk and the permission again
    /// under the file's guard.
    async fn search_selected_file(
        &self,
        access: &mut BatchAccess,
        title: Option<&Title>,
        id: &str,
        mf: Option<TitleMediaFile>,
        search: &mut AutomaticSubtitleSearch,
    ) -> AppResult<ItemResult> {
        let title = title.ok_or_else(|| {
            AppError::not_found_reason(crate::SubtitleReason::TitleNotFound, "Title not found")
        })?;
        access.require(self, &title.library_id).await?;
        let Some(mf) = mf.filter(|mf| mf.title_id == title.id) else {
            return Ok(ItemResult::simple(id.to_owned(), ItemStatus::MissingMedia));
        };
        if !search.settings(self).await?.enabled
            || search.profile_for(self, title).await?.items.is_empty()
        {
            return Ok(ItemResult::simple(id.to_owned(), ItemStatus::Disabled));
        }
        let outcome = match search_automatic_subtitles_for_file(
            self,
            title,
            &mf,
            None,
            Some(&access.actor),
            search,
        )
        .await
        {
            Ok(outcome) => outcome,
            Err(error)
                if crate::SubtitleReason::of(&error)
                    == Some(crate::SubtitleReason::MediaFileNotFound) =>
            {
                return Ok(ItemResult::simple(id.to_owned(), ItemStatus::MissingMedia));
            }
            Err(error) => return Err(error),
        };
        let status = if outcome.failed > 0 {
            ItemStatus::Failed
        } else if outcome.deferred > 0 {
            ItemStatus::Deferred
        } else if outcome.downloaded > 0 {
            ItemStatus::Downloaded
        } else if outcome.searched > 0 {
            ItemStatus::NoMatch
        } else {
            ItemStatus::AlreadySatisfied
        };
        Ok(ItemResult {
            id: id.to_owned(),
            status,
            outcome,
            reason: None,
        })
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    #[test]
    fn subtitle_batch_diagnostics_do_not_expose_repository_details() {
        let result = ItemResult::failed(
            "file-1".into(),
            AppError::Repository("private diagnostic".into()),
        );
        let value = serde_json::to_value(result).unwrap();
        assert_eq!(value["status"], "failed");
        assert!(value.get("error").is_none());
        assert!(!value.to_string().contains("private diagnostic"));
    }

    #[test]
    fn subtitle_batch_preserves_partial_language_success() {
        let mut item = ItemResult::simple("file-1".into(), ItemStatus::Failed);
        item.outcome.failed = 1;
        assert_eq!(
            batch_completion_status(std::slice::from_ref(&item)),
            JobRunStatus::Failed
        );
        item.outcome.downloaded = 1;
        assert_eq!(batch_completion_status(&[item]), JobRunStatus::Warning);
    }

    #[test]
    fn subtitle_batch_deferrals_are_distinct_from_failures() {
        let mut outcome = AutomaticSubtitleOutcome::default();
        outcome.record_error(&AppError::temporary_unavailable(
            "deferred",
            Some(Duration::from_mins(1)),
        ));
        assert_eq!(outcome.deferred, 1);
        assert_eq!(outcome.failed, 0);
        let result = ItemResult::failed(
            "file-1".into(),
            AppError::temporary_unavailable("deferred", None),
        );
        assert!(matches!(result.status, ItemStatus::Deferred));
        assert!(result.warning());
    }
}
