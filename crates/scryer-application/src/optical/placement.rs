//! The titles chosen from a read disc go into the library: each is copied
//! from the import's folder by its own job and placed on its own, and the
//! import ends once every one has ended. Copies queue once the folder is
//! ready and the selection is confirmed, whichever comes last.

use std::collections::HashSet;

use chrono::Utc;
use scryer_domain::{
    DiscImportTitle, ImportRecord, ImportStatus, ImportType, LibraryPermission,
    MAX_OPTICAL_SELECTED_TITLES, MAX_OPTICAL_TITLE_EPISODES, OpticalImport, OpticalImportState,
    OpticalSelectedTitle, User,
};
#[cfg(feature = "runtime-media-analysis")]
use scryer_domain::{
    DiscImportTitleChange, DiscImportTitleState, OpticalCopyMode, OpticalDiscPlace,
    OpticalExistingFiles, OpticalReadPhase, OpticalSelectionPhase,
};
use tracing::{info, warn};

use super::{OPTICAL_SOURCE_SYSTEM, OpticalAnswersInput, folder, refusal};
use crate::import::workflow::disc_import::OpticalImportPayload;
#[cfg(feature = "runtime-media-analysis")]
use crate::media::disc_selection::DiscHold;
use crate::{AppError, AppResult, AppUseCase, RefusalFact};

fn invalid(message: &str) -> AppError {
    AppError::validation_refused(refusal::SELECTION_INVALID, message.to_string())
}

fn not_ready() -> AppError {
    AppError::validation_refused(
        refusal::IMPORT_NOT_READY,
        "The disc's read has not been started for a title.",
    )
}

fn title_not_found(title_id: &str) -> AppError {
    AppError::not_found_reason(
        crate::error_reasons::catalog::TITLE_NOT_FOUND,
        format!("title {title_id}"),
    )
}

/// A selection's own shape: at least one title, none twice, and no more
/// titles or episodes than one import places.
pub(crate) fn check_selection(titles: &[OpticalSelectedTitle]) -> AppResult<()> {
    if titles.is_empty() {
        return Err(invalid("Choose at least one title of the disc."));
    }
    if titles.len() > MAX_OPTICAL_SELECTED_TITLES {
        return Err(AppError::validation_refused_with_facts(
            refusal::SELECTION_TOO_LARGE,
            format!("At most {MAX_OPTICAL_SELECTED_TITLES} titles of a disc can be chosen."),
            vec![RefusalFact::new(
                "limit",
                MAX_OPTICAL_SELECTED_TITLES.to_string(),
            )],
        ));
    }
    let mut seen = HashSet::new();
    for title in titles {
        if title.disc_title_id.is_empty() || !seen.insert(title.disc_title_id.as_str()) {
            return Err(invalid("Each title of the disc can be chosen once."));
        }
        if title.episode_ids.len() > MAX_OPTICAL_TITLE_EPISODES {
            return Err(invalid("A title carries too many episodes."));
        }
        let mut episodes = HashSet::new();
        if !title.episode_ids.iter().all(|id| episodes.insert(id)) {
            return Err(invalid("An episode is named twice for one title."));
        }
    }
    Ok(())
}

impl AppUseCase {
    /// The import record of the optical import `row` for the library title
    /// `title`: the one linked already, else a new one, running.
    pub(crate) async fn link_optical_import_record(
        &self,
        row: &OpticalImport,
        title: &scryer_domain::Title,
        quality_profile_id: &str,
        scratch: &std::path::Path,
    ) -> AppResult<String> {
        // An import with no folder of its own can be neither read nor copied.
        folder::tree_folder(scratch, &row.id).ok_or_else(not_ready)?;
        let payload = OpticalImportPayload {
            optical_import_id: row.id.clone(),
            worker_id: row.worker_id.clone(),
            title_id: title.id.clone(),
            facet: title.facet.as_str().to_string(),
            quality_profile_id: quality_profile_id.to_string(),
            disc_type: row
                .disc_type
                .map(|disc| disc.as_str().to_string())
                .unwrap_or_default(),
        };
        let now = Utc::now().to_rfc3339();
        let record = ImportRecord {
            id: scryer_domain::Id::new().0,
            source_client_id: Some(row.worker_id.clone()),
            source_system: OPTICAL_SOURCE_SYSTEM.to_string(),
            source_ref: row.id.clone(),
            import_type: ImportType::OpticalDisc,
            status: ImportStatus::Running,
            payload_json: serde_json::to_string(&payload).map_err(|error| {
                AppError::Repository(format!("writing an optical import's record: {error}"))
            })?,
            result_json: None,
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: Some(now.clone()),
            finished_at: None,
            created_at: now.clone(),
            updated_at: now,
        };
        self.services
            .workflow
            .imports
            .link_optical_import_record(&row.id, &record)
            .await?
            .ok_or_else(not_ready)
    }

    /// The titles chosen from the read disc `id`, with the state of each.
    pub async fn optical_import_titles(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Vec<DiscImportTitle>> {
        let row = self.optical_import(actor, id).await?;
        match row.import_id.as_deref() {
            Some(import_id) => {
                self.services
                    .workflow
                    .imports
                    .disc_import_titles(import_id)
                    .await
            }
            None => Ok(Vec::new()),
        }
    }

    /// How many chosen titles of each of `rows` stand in each state, by the
    /// id of the row, for rows this caller was already given. One read for
    /// all of them.
    pub async fn optical_title_counts(
        &self,
        rows: &[OpticalImport],
    ) -> AppResult<std::collections::HashMap<String, Vec<(scryer_domain::DiscImportTitleState, u64)>>>
    {
        let optical_ids: std::collections::HashMap<&str, &str> = rows
            .iter()
            .filter_map(|row| Some((row.import_id.as_deref()?, row.id.as_str())))
            .collect();
        let mut counts = std::collections::HashMap::new();
        if optical_ids.is_empty() {
            return Ok(counts);
        }
        let import_ids: Vec<String> = optical_ids.keys().map(|id| (*id).to_owned()).collect();
        for (import_id, state, count) in self
            .services
            .workflow
            .imports
            .disc_import_title_counts(&import_ids)
            .await?
        {
            if let Some(id) = optical_ids.get(import_id.as_str()) {
                counts
                    .entry((*id).to_owned())
                    .or_insert_with(Vec::new)
                    .push((state, count));
            }
        }
        Ok(counts)
    }

    /// How far each running copy of the read disc `id` has come, by disc
    /// title, as its job last reported it. Read from memory with the
    /// import's own permission; a title not copying now has none.
    pub async fn optical_import_title_progress(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Vec<(String, crate::JobRunProgress)>> {
        let titles = self.optical_import_titles(actor, id).await?;
        let running: Vec<(&str, &str)> = titles
            .iter()
            .filter(|title| title.state == scryer_domain::DiscImportTitleState::Running)
            .filter_map(|title| Some((title.disc_title_id.as_str(), title.job_id.as_deref()?)))
            .collect();
        let job_ids: Vec<&str> = running.iter().map(|(_, job)| *job).collect();
        let mut progress = self.transcode_jobs_progress(&job_ids).await;
        Ok(running
            .into_iter()
            .filter_map(|(title, job)| Some((title.to_string(), progress.remove(job)?)))
            .collect())
    }

    /// Confirm which titles of the disc `id` go into the library, and the
    /// episodes each carries. Nothing is copied by the confirmation
    /// itself: the copies queue once the read has left the disc ready.
    ///
    /// Refuses with `OPTICAL_SELECTION_INVALID` or
    /// `OPTICAL_SELECTION_TOO_LARGE` for a selection of the wrong shape or
    /// one naming a title the disc does not have, `OPTICAL_IMPORT_NOT_READY`
    /// before the read was started for a library title, and
    /// `OPTICAL_SELECTION_LOCKED` once a chosen title runs or was placed.
    /// `answers` replace the import's, `None` keeps them; a chosen episode
    /// or film with a file needs one (`OPTICAL_EXISTING_FILES_UNANSWERED`).
    pub async fn confirm_optical_import(
        &self,
        actor: &User,
        id: &str,
        titles: Vec<OpticalSelectedTitle>,
        answers: Option<OpticalAnswersInput>,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        let library_id = row.library_id.clone().ok_or_else(not_ready)?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        if row.state != OpticalImportState::Open {
            return Err(AppError::validation_refused(
                refusal::IMPORT_ENDED,
                "The optical import has ended.",
            ));
        }
        let import_id = row.import_id.clone().ok_or_else(not_ready)?;
        check_selection(&titles)?;
        let title_id = row.title_id.as_deref().ok_or_else(not_ready)?;
        self.check_optical_selection(&row, title_id, &titles)
            .await?;
        let answers = answers.map(|answers| answers.given_by(actor));
        let existing_files = match &answers {
            Some(given) => given.existing_files,
            None => row.answers.existing_files,
        };
        if existing_files.is_none() {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| title_not_found(title_id))?;
            self.ensure_existing_files_answered(&title, &titles, existing_files)
                .await?;
        }
        let now = Utc::now();
        let rows: Vec<DiscImportTitle> = titles
            .into_iter()
            .map(|title| DiscImportTitle::pending(import_id.clone(), title, now))
            .collect();
        if !self
            .services
            .workflow
            .imports
            .confirm_optical_selection(&row.id, &import_id, &rows, answers.as_ref(), now)
            .await?
        {
            return Err(AppError::validation_refused(
                refusal::SELECTION_LOCKED,
                "A chosen title already runs or was placed; the selection stays as it is.",
            ));
        }
        self.announce_optical_import(&row.id).await;
        self.queue_optical_titles_if_ready(&row.id).await;
        self.eject_disc_once_settled(&row);
        self.optical_import(actor, id).await
    }

    /// Change what was answered ahead for the open import `id`. A title held
    /// for an answer that is now given goes on. Refuses with
    /// `OPTICAL_IMPORT_ENDED` once the import has ended.
    pub async fn answer_optical_import(
        &self,
        actor: &User,
        id: &str,
        answers: OpticalAnswersInput,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        let library_id = row.library_id.clone().ok_or_else(not_ready)?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        let released = self
            .services
            .workflow
            .imports
            .answer_optical_import(&row.id, &answers.given_by(actor), Utc::now())
            .await?
            .ok_or_else(|| {
                AppError::validation_refused(refusal::IMPORT_ENDED, "The optical import has ended.")
            })?;
        if released > 0
            && let Some(import_id) = row.import_id.as_deref()
        {
            self.optical_import_record_runs_again(import_id).await?;
        }
        self.announce_optical_import(&row.id).await;
        if released > 0 {
            self.queue_optical_titles_if_ready(&row.id).await;
        }
        self.eject_disc_once_settled(&row);
        self.optical_import(actor, id).await
    }

    /// Try again the title `disc_title_id` of the disc `id`, or every title
    /// that ended without a file when it is `None`. Refuses with
    /// `OPTICAL_TITLE_NOT_RETRYABLE` when there is none such.
    pub async fn retry_optical_titles(
        &self,
        actor: &User,
        id: &str,
        disc_title_id: Option<&str>,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        let library_id = row.library_id.clone().ok_or_else(not_ready)?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        if row.state != OpticalImportState::Open {
            return Err(AppError::validation_refused(
                refusal::IMPORT_ENDED,
                "The optical import has ended.",
            ));
        }
        let import_id = row.import_id.clone().ok_or_else(not_ready)?;
        let imports = &self.services.workflow.imports;
        let reset = imports
            .reset_disc_import_titles(&import_id, disc_title_id, Utc::now())
            .await?;
        if reset == 0 {
            return Err(AppError::validation_refused(
                refusal::TITLE_NOT_RETRYABLE,
                "No chosen title ended without its file.",
            ));
        }
        self.optical_import_record_runs_again(&import_id).await?;
        self.announce_optical_import(&row.id).await;
        self.queue_optical_titles_if_ready(&row.id).await;
        self.eject_disc_once_settled(&row);
        self.optical_import(actor, id).await
    }

    /// An import's record runs again while its disc is read again or a
    /// title of it is copied again.
    pub(super) async fn optical_import_record_runs_again(&self, import_id: &str) -> AppResult<()> {
        self.services
            .workflow
            .imports
            .update_import_status(import_id, ImportStatus::Running, None)
            .await?;
        self.refresh_import_record_queue_snapshot(import_id).await;
        Ok(())
    }

    /// Accept the read of the disc `id` for the title `disc_title_id`, or
    /// for every title held because it plays a file the read could not
    /// read whole when it is `None`. Places nothing itself: the titles go
    /// back to the import's own flow, and are not held for those files
    /// again. Accepting what is accepted already changes nothing. Refuses
    /// with `OPTICAL_READ_NOT_ACCEPTABLE` when no such title is held or was
    /// accepted.
    pub async fn accept_optical_read(
        &self,
        actor: &User,
        id: &str,
        disc_title_id: Option<&str>,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        let library_id = row.library_id.clone().ok_or_else(not_ready)?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        if row.state != OpticalImportState::Open {
            return Err(AppError::validation_refused(
                refusal::IMPORT_ENDED,
                "The optical import has ended.",
            ));
        }
        let import_id = row.import_id.clone().ok_or_else(not_ready)?;
        let imports = &self.services.workflow.imports;
        let accepted = imports
            .accept_unreadable_disc_import_titles(&import_id, disc_title_id, &actor.id, Utc::now())
            .await?;
        if accepted == 0 {
            let already = imports
                .disc_import_titles(&import_id)
                .await?
                .iter()
                .any(|title| {
                    title.unreadable_accepted
                        && disc_title_id.is_none_or(|id| id == title.disc_title_id)
                });
            if already {
                return Ok(row);
            }
            return Err(AppError::validation_refused(
                refusal::ReadReason::NotAcceptable.code(),
                "No chosen title is held for a file the disc's read could not read whole.",
            ));
        }
        info!(
            optical_import_id = %row.id,
            titles = accepted,
            "the disc's read was accepted for titles with unreadable files"
        );
        self.optical_import_record_runs_again(&import_id).await?;
        self.announce_optical_import(&row.id).await;
        self.queue_optical_titles_if_ready(&row.id).await;
        self.eject_disc_once_settled(&row);
        self.optical_import(actor, id).await
    }

    /// Check a selection against the disc's stored navigation and the
    /// library title: every chosen title is the disc's and one the reader
    /// could describe; a film's carry no
    /// episodes; a series' each carry episodes of that title, no episode
    /// twice, and none is a play-all or a duplicate of another chosen one.
    /// The episodes are read in one call.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn check_optical_selection(
        &self,
        row: &OpticalImport,
        title_id: &str,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<()> {
        use super::episodes;
        use crate::media::disc_selection;
        let disc = self.optical_navigation_disc(row).await?;
        let known: HashSet<&str> = disc.titles.iter().map(|title| title.id.as_str()).collect();
        if let Some(unknown) = titles
            .iter()
            .find(|title| !known.contains(title.disc_title_id.as_str()))
        {
            return Err(AppError::validation_refused_with_facts(
                refusal::SELECTION_INVALID,
                "The disc has no such title.",
                vec![RefusalFact::list(
                    refusal::TITLE_IDS_FACT,
                    vec![unknown.disc_title_id.clone()],
                )],
            ));
        }
        let unsupported: HashSet<&str> = disc
            .titles
            .iter()
            .filter(|title| title.report.status == scryer_media_types::ProbeStatus::Unsupported)
            .map(|title| title.id.as_str())
            .collect();
        episodes::check_supported_titles(titles, &unsupported)?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| title_not_found(title_id))?;
        if title.facet == scryer_domain::MediaFacet::Movie {
            return episodes::check_film_assignment(titles);
        }
        let chosen: HashSet<&str> = titles
            .iter()
            .map(|title| title.disc_title_id.as_str())
            .collect();
        let ranges = disc
            .titles
            .iter()
            .filter(|title| chosen.contains(title.id.as_str()))
            .map(|title| (title.id.clone(), disc_selection::played_ranges(title)))
            .collect();
        let play_alls: HashSet<&str> = disc
            .titles
            .iter()
            .filter_map(|title| title.part_of.as_ref())
            .map(|part| part.title_id.as_str())
            .filter(|id| chosen.contains(id))
            .collect();
        // The series list offers no play-all; one is never chosen.
        let floor_seconds = disc_selection::episode_floor_seconds(
            &self
                .services
                .catalog
                .shows
                .shortest_episode_runtime_by_season(&title.id)
                .await?,
        );
        let offered: Vec<&scryer_media_types::DiscTitle> =
            disc_selection::episode_titles(&disc, floor_seconds).collect();
        let listed = disc_selection::series_play_alls(&offered);
        episodes::check_series_assignment(titles, &ranges, &play_alls, &listed)?;
        let ids: Vec<String> = titles
            .iter()
            .flat_map(|title| title.episode_ids.iter().cloned())
            .collect();
        let found = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(&ids)
            .await?;
        episodes::check_assigned_episodes(&title.id, titles, &found)
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    pub(super) async fn check_optical_selection(
        &self,
        _row: &OpticalImport,
        _title_id: &str,
        _titles: &[OpticalSelectedTitle],
    ) -> AppResult<()> {
        Err(AppError::validation_refused(
            refusal::DISABLED,
            "This build of Scryer does not read discs.",
        ))
    }

    /// The disc as its stored navigation lists it.
    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn optical_navigation_disc(
        &self,
        row: &OpticalImport,
    ) -> AppResult<scryer_media_types::DiscMetadata> {
        let scratch = self
            .transcode_scratch()
            .ok_or_else(not_ready)?
            .to_path_buf();
        let id = row.id.clone();
        let disc = tokio::task::spawn_blocking(move || {
            super::titles::probe_stored_navigation_blocking(&scratch, &id).map(|(_, disc)| disc)
        })
        .await
        .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
        .map_err(|reason| {
            AppError::validation_refused(reason, "The disc's titles could not be read.")
        })?;
        Ok(disc)
    }

    /// Queue the copies of the confirmed titles of the disc `id` waiting
    /// for one, once its read left it ready. The titles are checked against
    /// what the read assembled first: a title whose navigation differs is
    /// held with `OPTICAL_SELECTION_STALE`, and when every one differs the
    /// import goes back to review with it. A title the copy cannot be made
    /// of is held with its own reason; the others still queue.
    ///
    /// Boxed: a read's end queues the copies, and a copy's queueing is
    /// part of what a read's end can await.
    pub(crate) fn queue_optical_titles_if_ready<'a>(
        &'a self,
        id: &'a str,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>> {
        Box::pin(async move {
            if let Err(error) = self.queue_optical_titles(id).await {
                warn!(optical_import_id = id, error = %error, "could not queue a read disc's titles");
            }
        })
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    async fn queue_optical_titles(&self, _id: &str) -> AppResult<()> {
        Ok(())
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn queue_optical_titles(&self, id: &str) -> AppResult<()> {
        // One queueing of an import at a time, and none while it is
        // cancelled.
        let _titles = self.runtime.imports.optical_import_locks.lock(id).await;
        let imports = &self.services.workflow.imports;
        let Some(row) = imports.optical_import(id).await? else {
            return Ok(());
        };
        let (Some(import_id), Some(title_id)) = (row.import_id.clone(), row.title_id.clone())
        else {
            return Ok(());
        };
        if row.state != OpticalImportState::Open
            || row.read_phase != OpticalReadPhase::Ready
            || row.selection_phase != OpticalSelectionPhase::Confirmed
        {
            return Ok(());
        }
        let titles = imports.disc_import_titles(&import_id).await?;
        let chosen = titles.len();
        let pending: Vec<DiscImportTitle> = titles
            .into_iter()
            .filter(|title| title.state == DiscImportTitleState::Pending)
            .collect();
        if pending.is_empty() {
            return Ok(());
        }
        let Some(record) = imports.get_import_by_id(&import_id).await? else {
            return Ok(());
        };
        let payload: OpticalImportPayload =
            serde_json::from_str(&record.payload_json).map_err(|error| {
                AppError::Repository(format!("reading an optical import's record: {error}"))
            })?;
        let Some(scratch) = self.transcode_scratch().map(std::path::Path::to_path_buf) else {
            return Ok(());
        };
        let assembled = {
            let (scratch, id) = (scratch.clone(), row.id.clone());
            let (mode, place) = (row.copy_mode, row.disc_place.place);
            tokio::task::spawn_blocking(move || {
                let (listing, before) =
                    super::titles::probe_stored_navigation_blocking(&scratch, &id)?;
                let read = match (mode, place) {
                    (OpticalCopyMode::WholeDisc, OpticalDiscPlace::Scryer) => {
                        ReadDisc::Whole(super::titles::probe_tree_blocking(&scratch, &id)?)
                    }
                    (OpticalCopyMode::WholeDisc, OpticalDiscPlace::Worker) => {
                        ReadDisc::Kept(super::held_copy::read_blocking(&scratch, &id)?)
                    }
                    (OpticalCopyMode::SelectedTitles, _) => {
                        ReadDisc::Titles(super::chosen_titles::titles_read_blocking(&scratch, &id)?)
                    }
                };
                Ok::<_, &'static str>((before, read, listing))
            })
            .await
            .map_err(|error| AppError::Repository(format!("reading a disc's titles: {error}")))?
        };
        let (before, read, listing) = match assembled {
            Ok(discs) => discs,
            Err(reason) => {
                self.hold_optical_titles(&import_id, &pending, &DiscHold::new(reason))
                    .await;
                self.announce_optical_import(&row.id).await;
                crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
                return Ok(());
            }
        };
        let confirmed: Vec<String> = pending
            .iter()
            .map(|title| title.disc_title_id.clone())
            .collect();
        // Chosen titles, and those of a disc its worker holds, come from the
        // navigation the operator chose from: nothing else of the disc is
        // here to differ from it.
        let stale = match &read {
            ReadDisc::Whole(after) => super::titles::stale_titles(&before, after, &confirmed),
            ReadDisc::Kept(_) | ReadDisc::Titles(_) => Vec::new(),
        };
        if stale.len() >= chosen {
            let facts = serde_json::json!({ refusal::TITLE_IDS_FACT: stale }).to_string();
            imports
                .return_optical_selection(
                    &row.id,
                    refusal::SELECTION_STALE,
                    Some(facts),
                    Utc::now(),
                )
                .await?;
            self.announce_optical_import(&row.id).await;
            return Ok(());
        }
        let (stale, pending): (Vec<_>, Vec<_>) = pending
            .into_iter()
            .partition(|title| stale.contains(&title.disc_title_id));
        self.hold_optical_titles(&import_id, &stale, &DiscHold::new(refusal::SELECTION_STALE))
            .await;
        let title = self.services.catalog.titles.get_by_id(&title_id).await?;
        let keeps = row.answers.existing_files == Some(OpticalExistingFiles::Keep);
        // Nothing of the read is used for a title whose episode or film keeps
        // its file, so that is settled before what the read is held for.
        let pending = if let Some(title) = title.as_ref().filter(|_| keeps) {
            let selected: Vec<OpticalSelectedTitle> = pending
                .iter()
                .map(|title| OpticalSelectedTitle {
                    disc_title_id: title.disc_title_id.clone(),
                    episode_ids: title.episode_ids.clone(),
                })
                .collect();
            let with_files = self.optical_titles_with_files(title, &selected).await?;
            let (kept, pending): (Vec<_>, Vec<_>) = pending
                .into_iter()
                .partition(|title| with_files.contains(&title.disc_title_id));
            self.hold_optical_titles(
                &import_id,
                &kept,
                &DiscHold::new(refusal::ImportReason::ExistingFileKept.code()),
            )
            .await;
            pending
        } else {
            pending
        };
        if pending.is_empty() {
            self.announce_optical_import(&row.id).await;
            crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
            return Ok(());
        }
        // A chosen title whose file did not arrive is held with why: only
        // the disc has it.
        let pending = match &read {
            ReadDisc::Whole(_) | ReadDisc::Kept(_) => pending,
            ReadDisc::Titles(read) => {
                let (arrived, missing): (Vec<_>, Vec<_>) = pending
                    .into_iter()
                    .partition(|title| read.of(&title.disc_title_id).is_ok());
                let missing: Vec<(DiscImportTitle, DiscHold)> = missing
                    .into_iter()
                    .filter_map(|title| {
                        let reason = read.of(&title.disc_title_id).err()?;
                        Some((title, DiscHold::new(reason.as_str())))
                    })
                    .collect();
                for (hold, titles) in group_by_hold(missing) {
                    self.hold_optical_titles(&import_id, &titles, &hold).await;
                }
                arrived
            }
        };
        // A title that plays a file with reported damage, or one two attempts
        // at the read differ on, is held, with the files named, until the
        // operator accepts the read for it; the other titles proceed. A title
        // that plays only files nobody vouches for, as every one after a read
        // by MakeMKV, is held so too unless the operator accepted those ahead.
        let every = row.copy_mode == OpticalCopyMode::SelectedTitles
            || row.reader_kind == Some(scryer_domain::OpticalReaderKind::MakeMkv);
        let unreadable = super::titles::UnreadableFiles::new(
            imports.optical_unreadable_files(&row.id).await?,
            listing
                .streams()
                .map(|file| file.path.clone())
                .collect::<Vec<String>>(),
        );
        let accepted_ahead = row.answers.unvouched_accepted.is_some();
        let mut unreadable_held = Vec::new();
        let pending: Vec<DiscImportTitle> = pending
            .into_iter()
            .filter_map(|title| {
                if title.unreadable_accepted {
                    return Some(title);
                }
                let doubts = unreadable.played_by(&before, &title.disc_title_id, every);
                let Some((code, files)) = doubts.hold(accepted_ahead) else {
                    return Some(title);
                };
                unreadable_held.push((title, code, files));
                None
            })
            .collect();
        if !unreadable_held.is_empty() {
            self.hold_unreadable_optical_titles(&import_id, &unreadable_held)
                .await;
        }
        if pending.is_empty() {
            self.announce_optical_import(&row.id).await;
            crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
            return Ok(());
        }
        let title = title.ok_or_else(|| title_not_found(&title_id))?;
        let policy = self
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?
            .into_iter()
            .find(|choice| choice.quality_profile_id == payload.quality_profile_id);
        let Some(policy) = policy else {
            self.hold_optical_titles(
                &import_id,
                &pending,
                &DiscHold::new(refusal::NO_TRANSCODE_POLICY),
            )
            .await;
            self.announce_optical_import(&row.id).await;
            crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
            return Ok(());
        };
        let root = folder::tree_folder(&scratch, &row.id).ok_or_else(not_ready)?;
        // The tree's stream folder is listed once for every title it holds.
        // What a worker holds is as the navigation listed it.
        let folder = match &read {
            ReadDisc::Titles(_) => Ok(None),
            ReadDisc::Kept(_) => listed_stream_folder(&listing).map(Some),
            ReadDisc::Whole(disc) => {
                let root = root.clone();
                let dvd = crate::media::disc_selection::is_dvd(disc);
                tokio::task::spawn_blocking(move || read_stream_folder_blocking(&root, dvd))
                    .await
                    .unwrap_or_else(|_| Err(DiscHold::new(refusal::READ_INCOMPLETE)))
                    .map(Some)
            }
        };
        let folder = match folder {
            Ok(folder) => folder,
            Err(hold) => {
                self.hold_optical_titles(&import_id, &pending, &hold).await;
                self.announce_optical_import(&row.id).await;
                crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
                return Ok(());
            }
        };
        let mut running = Vec::new();
        let mut held = Vec::new();
        for pending_title in &pending {
            let disc_title_id = pending_title.disc_title_id.as_str();
            let source = match (&read, &folder) {
                (ReadDisc::Whole(disc), Some(folder)) => Ok(TitleSource::Disc { disc, folder }),
                (ReadDisc::Kept(copy), Some(folder)) => Ok(TitleSource::Kept {
                    disc: &before,
                    folder,
                    copy,
                }),
                (ReadDisc::Whole(_) | ReadDisc::Kept(_), None) => {
                    Err(DiscHold::new(refusal::READ_INCOMPLETE))
                }
                (ReadDisc::Titles(titles), _) => titles
                    .of(disc_title_id)
                    .map_err(|reason| DiscHold::new(reason.as_str()))
                    .and_then(|title| {
                        super::chosen_titles::title_path(&scratch, &row.id, disc_title_id)
                            .map(|path| TitleSource::File {
                                disc: &before,
                                file: crate::transcoding::jobs::DeliveredTitle {
                                    path: crate::stored_paths::path_to_stored_string(&path),
                                    size: title.size,
                                    blake3: title.blake3.clone(),
                                },
                            })
                            .ok_or_else(|| DiscHold::new(refusal::READ_INCOMPLETE))
                    }),
            };
            let queued = match source {
                Ok(source) => {
                    self.queue_optical_title(
                        &import_id,
                        &title,
                        source,
                        &root,
                        disc_title_id,
                        &policy,
                    )
                    .await
                }
                Err(hold) => Err(hold),
            };
            match queued {
                Ok(job_id) => running.push(DiscImportTitleChange {
                    import_id: import_id.clone(),
                    disc_title_id: pending_title.disc_title_id.clone(),
                    from: vec![DiscImportTitleState::Pending],
                    state: DiscImportTitleState::Running,
                    job_id: Some(job_id),
                    reason_code: None,
                    reason_facts_json: None,
                    result_json: None,
                    at: Utc::now(),
                }),
                Err(hold) => held.push((pending_title.clone(), hold)),
            }
        }
        if !running.is_empty() {
            let changed = imports.change_disc_import_titles(&running).await;
            // A title that left pending meanwhile, as a deleted title's do,
            // does not keep the copy queued for it; nor does one whose
            // change could not be written.
            let lost: Vec<&str> = match &changed {
                Ok(changed) => running
                    .iter()
                    .zip(changed)
                    .filter(|(_, changed)| !**changed)
                    .filter_map(|(change, _)| change.job_id.as_deref())
                    .collect(),
                Err(_) => running
                    .iter()
                    .filter_map(|change| change.job_id.as_deref())
                    .collect(),
            };
            for job_id in lost {
                warn!(import_id = %import_id, job_id, "a read disc's title left pending while its copy queued; the copy is cancelled");
                if let Err(error) = self.cancel_transcode_job_now(job_id).await {
                    warn!(import_id = %import_id, job_id, error = %error, "could not cancel a read disc's copy");
                }
            }
            let changed = changed?;
            // Nothing copies a title that arrived as its own file: its job
            // goes on once the title says it runs.
            if matches!(read, ReadDisc::Titles(_)) {
                self.go_on_with_delivered_titles(
                    running
                        .iter()
                        .zip(&changed)
                        .filter(|(_, changed)| **changed)
                        .filter_map(|(change, _)| change.job_id.as_deref()),
                );
            }
        }
        for (hold, titles) in group_by_hold(held) {
            self.hold_optical_titles(&import_id, &titles, &hold).await;
        }
        self.announce_optical_import(&row.id).await;
        crate::import::workflow::disc_import::finish_optical_import(self, &import_id).await;
        Ok(())
    }

    /// Queue the copy of one title of the assembled disc, or why it is held.
    #[cfg(feature = "runtime-media-analysis")]
    async fn queue_optical_title(
        &self,
        import_id: &str,
        title: &scryer_domain::Title,
        source: TitleSource<'_>,
        root: &std::path::Path,
        disc_title_id: &str,
        policy: &crate::transcode_profiles::QualityProfileTranscoding,
    ) -> Result<String, DiscHold> {
        use crate::media::disc_selection::{self, DiscEvidence};
        // A film's runtime checks its title; an episode's title is the one
        // the operator assigned, and no runtime judges it.
        let evidence = DiscEvidence {
            runtime_seconds: (title.facet == scryer_domain::MediaFacet::Movie)
                .then(|| crate::import::workflow::disc_import::title_runtime_seconds(title))
                .flatten(),
            lookup: None,
        };
        let root = crate::stored_paths::path_to_stored_string(root);
        let (remux, delivered) = match source {
            TitleSource::Disc { disc, folder } => {
                let choice = disc_selection::film_title(disc, &evidence, Some(disc_title_id))?;
                let remux = disc_selection::remux(disc, &choice, root, &folder.dir, &folder.files)?;
                (remux, None)
            }
            // Only the navigation is here to say what the title plays; the
            // worker reads the clips it names from its own copy.
            TitleSource::Kept { disc, folder, copy } => {
                let choice = disc_selection::film_title(disc, &evidence, Some(disc_title_id))?;
                let mut remux =
                    disc_selection::remux(disc, &choice, root, &folder.dir, &folder.files)?;
                remux.read_from_worker(copy).map_err(|clip| {
                    DiscHold::new(refusal::CopyLost::Gone.code())
                        .fact(refusal::FILES_FACT, serde_json::json!([clip]))
                })?;
                (remux, None)
            }
            // MakeMKV made the operator's title into this file; nothing of
            // the disc is left to judge it by.
            TitleSource::File { disc, file } => {
                let remux = disc_selection::delivered_title(disc, disc_title_id, root)?;
                (remux, Some(file))
            }
        };
        if remux.has_dolby_vision()
            && let Ok(Some(profile)) = self
                .services
                .config
                .transcode_profiles
                .get(&policy.transcode_profile_id)
                .await
            && crate::transcoding::jobs::disc::dolby_vision_lost_by(&profile)
        {
            return Err(DiscHold::new(
                crate::error_reasons::import::DISC_DOLBY_VISION_NEEDS_REMUX,
            ));
        }
        let job = self
            .queue_disc_import_job(
                crate::transcoding::jobs::DiscImportJob {
                    import_id: import_id.to_string(),
                    title_id: title.id.clone(),
                    facet: Some(title.facet.clone()),
                    disc: remux,
                    sole_copy: false,
                    delivered,
                },
                &policy.transcode_profile_id,
                crate::transcoding::jobs::TranscodeJobOrigin {
                    queued_by: None,
                    // A read disc is Scryer's own copy: nothing of it is
                    // the operator's to keep.
                    original: Some(crate::transcode_profiles::TranscodeOriginal::Keep),
                    trigger: crate::JobTriggerSource::QualityProfile,
                    trigger_ref_id: Some(policy.quality_profile_id.clone()),
                },
            )
            .await;
        match job {
            Ok(job) => Ok(job.id),
            // A copy queued for the title before is its copy.
            Err(error)
                if error.validation_reason()
                    == Some(crate::transcoding::jobs::refusal::ALREADY_QUEUED) =>
            {
                match self
                    .open_disc_import_title_job(import_id, disc_title_id)
                    .await
                {
                    Ok(Some(job_id)) => Ok(job_id),
                    _ => Err(DiscHold::new(refusal::READ_INCOMPLETE)),
                }
            }
            Err(error) => {
                warn!(import_id, disc_title_id, error = %error, "could not queue a read disc's title");
                Err(match error.validation_reason() {
                    Some(reason)
                        if reason == crate::transcoding::jobs::refusal::SOURCE_UNREADABLE =>
                    {
                        let hold =
                            DiscHold::new(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE);
                        match unrecorded_clip(&error) {
                            Some(clip) => hold.fact(refusal::FILES_FACT, serde_json::json!([clip])),
                            None => hold,
                        }
                    }
                    _ => DiscHold::new(refusal::READ_INCOMPLETE),
                })
            }
        }
    }

    /// Hold each pending title with its reason, one of
    /// [`refusal::FILE_HOLD_CODES`], and the files it plays that the reason
    /// is about as its `files` fact, in one write.
    #[cfg(feature = "runtime-media-analysis")]
    async fn hold_unreadable_optical_titles(
        &self,
        import_id: &str,
        titles: &[(DiscImportTitle, &'static str, Vec<String>)],
    ) {
        let at = Utc::now();
        let changes: Vec<DiscImportTitleChange> = titles
            .iter()
            .map(|(title, code, files)| DiscImportTitleChange {
                import_id: import_id.to_string(),
                disc_title_id: title.disc_title_id.clone(),
                from: vec![DiscImportTitleState::Pending],
                state: DiscImportTitleState::Held,
                job_id: None,
                reason_code: Some((*code).to_string()),
                reason_facts_json: Some(
                    serde_json::json!({ refusal::FILES_FACT: files }).to_string(),
                ),
                result_json: None,
                at,
            })
            .collect();
        if let Err(error) = self
            .services
            .workflow
            .imports
            .change_disc_import_titles(&changes)
            .await
        {
            warn!(import_id, titles = changes.len(), error = %error, "could not hold a read disc's titles");
        }
    }

    /// Hold the pending `titles` with the reason and facts of `hold`, in one
    /// write and with one log line.
    #[cfg(feature = "runtime-media-analysis")]
    async fn hold_optical_titles(
        &self,
        import_id: &str,
        titles: &[DiscImportTitle],
        hold: &DiscHold,
    ) {
        if titles.is_empty() {
            return;
        }
        let facts = hold.facts_json();
        warn!(
            import_id,
            reason = hold.reason,
            facts = facts.as_deref().unwrap_or_default(),
            titles = titles.len(),
            "a read disc's titles are held"
        );
        let at = Utc::now();
        let changes: Vec<DiscImportTitleChange> = titles
            .iter()
            .map(|title| DiscImportTitleChange {
                import_id: import_id.to_string(),
                disc_title_id: title.disc_title_id.clone(),
                from: vec![DiscImportTitleState::Pending],
                state: DiscImportTitleState::Held,
                job_id: None,
                reason_code: Some(hold.reason.to_string()),
                reason_facts_json: facts.clone(),
                result_json: None,
                at,
            })
            .collect();
        if let Err(error) = self
            .services
            .workflow
            .imports
            .change_disc_import_titles(&changes)
            .await
        {
            warn!(import_id, titles = changes.len(), error = %error, "could not hold a read disc's titles");
        }
    }
}

/// What a disc's read left to import from.
#[cfg(feature = "runtime-media-analysis")]
enum ReadDisc {
    /// The whole disc, as its folder now lists it.
    Whole(scryer_media_types::DiscMetadata),
    /// The whole disc, on the worker that read it.
    Kept(scryer_domain::OpticalHeldCopy),
    /// The chosen titles' own files.
    Titles(super::chosen_titles::TitlesRead),
}

/// Where a title's job takes the title from.
#[cfg(feature = "runtime-media-analysis")]
enum TitleSource<'a> {
    /// The disc's stream files.
    Disc {
        disc: &'a scryer_media_types::DiscMetadata,
        folder: &'a crate::media::disc_folder::StreamFolder,
    },
    /// The stream files its worker holds; `disc` and `folder` are what the
    /// navigation says of them.
    Kept {
        disc: &'a scryer_media_types::DiscMetadata,
        folder: &'a crate::media::disc_folder::StreamFolder,
        copy: &'a scryer_domain::OpticalHeldCopy,
    },
    /// The title's own file; `disc` is what the navigation says of it.
    File {
        disc: &'a scryer_media_types::DiscMetadata,
        file: crate::transcoding::jobs::DeliveredTitle,
    },
}

/// The stream folder of the read disc at `root`, or the hold its titles
/// get. A read tree with no stream folder holds no title a copy can read:
/// the hold names the folder that is missing.
#[cfg(feature = "runtime-media-analysis")]
fn read_stream_folder_blocking(
    root: &std::path::Path,
    dvd: bool,
) -> Result<crate::media::disc_folder::StreamFolder, DiscHold> {
    match crate::media::disc_folder::stream_folder_blocking(root) {
        Ok(Some(folder)) => Ok(folder),
        Ok(None) => {
            let missing = if dvd { "VIDEO_TS" } else { "BDMV/STREAM" };
            Err(
                DiscHold::new(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE)
                    .fact(refusal::FILES_FACT, serde_json::json!([missing])),
            )
        }
        Err(error) => {
            warn!(error = %error, "could not list a read disc's stream folder");
            Err(DiscHold::new(refusal::READ_INCOMPLETE))
        }
    }
}

/// A Blu-ray's stream folder as the navigation listed it, or the hold its
/// titles get when it lists none.
#[cfg(feature = "runtime-media-analysis")]
fn listed_stream_folder(
    listing: &folder::Listing,
) -> Result<crate::media::disc_folder::StreamFolder, DiscHold> {
    let mut found: Option<crate::media::disc_folder::StreamFolder> = None;
    for file in listing.streams() {
        let Some((dir, name)) = file.path.rsplit_once('/') else {
            continue;
        };
        // Not the stereo streams' own folder below it.
        if !dir.eq_ignore_ascii_case("BDMV/STREAM") {
            continue;
        }
        found
            .get_or_insert_with(|| crate::media::disc_folder::StreamFolder {
                dir: dir.to_owned(),
                files: Vec::new(),
            })
            .files
            .push((name.to_owned(), file.length));
    }
    found.ok_or_else(|| {
        DiscHold::new(crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE)
            .fact(refusal::FILES_FACT, serde_json::json!(["BDMV/STREAM"]))
    })
}

/// The clip a queue refusal says it could not record, by its path in the
/// disc folder.
#[cfg(feature = "runtime-media-analysis")]
fn unrecorded_clip(error: &AppError) -> Option<&str> {
    error
        .refusal_facts()
        .iter()
        .find(|fact| fact.key == crate::transcoding::jobs::refusal::DISC_CLIP_FACT)
        .and_then(|fact| match &fact.value {
            crate::RefusalFactValue::Text(clip) => Some(clip.as_str()),
            crate::RefusalFactValue::List(_) => None,
        })
}

/// The held titles, grouped by why they are held, in the order the holds
/// first appear. A selection is small, and has few distinct holds.
#[cfg(feature = "runtime-media-analysis")]
fn group_by_hold(held: Vec<(DiscImportTitle, DiscHold)>) -> Vec<(DiscHold, Vec<DiscImportTitle>)> {
    let mut groups: Vec<(DiscHold, Vec<DiscImportTitle>)> = Vec::new();
    for (title, hold) in held {
        match groups.iter_mut().find(|(group, _)| *group == hold) {
            Some((_, titles)) => titles.push(title),
            None => groups.push((hold, vec![title])),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pick(id: &str, episodes: &[&str]) -> OpticalSelectedTitle {
        OpticalSelectedTitle {
            disc_title_id: id.into(),
            episode_ids: episodes.iter().map(|e| e.to_string()).collect(),
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn a_read_with_no_stream_folder_is_held_with_the_folder_named() {
        for (dvd, missing) in [(false, "BDMV/STREAM"), (true, "VIDEO_TS")] {
            let root = tempfile::tempdir().unwrap();
            let hold = read_stream_folder_blocking(root.path(), dvd).unwrap_err();
            assert_eq!(
                hold.reason,
                crate::error_reasons::import::DISC_NAVIGATION_INCOMPLETE
            );
            assert_eq!(
                hold.facts_json(),
                Some(serde_json::json!({ "files": [missing] }).to_string())
            );
            std::fs::create_dir_all(root.path().join(missing)).unwrap();
            let folder = read_stream_folder_blocking(root.path(), dvd).unwrap();
            assert_eq!(folder.dir, missing);
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn a_clip_that_could_not_be_recorded_is_named() {
        let clip = "BDMV/STREAM/00001.m2ts";
        let refused = |facts| {
            AppError::validation_refused_with_facts(
                crate::transcoding::jobs::refusal::SOURCE_UNREADABLE,
                "unreadable",
                facts,
            )
        };
        let error = refused(vec![RefusalFact::new(
            crate::transcoding::jobs::refusal::DISC_CLIP_FACT,
            clip,
        )]);
        assert_eq!(unrecorded_clip(&error), Some(clip));
        assert_eq!(unrecorded_clip(&refused(Vec::new())), None);
    }

    #[test]
    fn a_selection_has_a_title_each_once_within_its_limits() {
        let reason = |titles: &[OpticalSelectedTitle]| {
            check_selection(titles)
                .err()
                .and_then(|error| error.validation_reason().map(str::to_owned))
        };
        assert_eq!(reason(&[]).as_deref(), Some(refusal::SELECTION_INVALID));
        assert_eq!(
            reason(&[pick("00800", &[]), pick("00800", &[])]).as_deref(),
            Some(refusal::SELECTION_INVALID)
        );
        assert_eq!(
            reason(&[pick("00800", &["e1", "e1"])]).as_deref(),
            Some(refusal::SELECTION_INVALID)
        );
        let many: Vec<_> = (0..=MAX_OPTICAL_SELECTED_TITLES)
            .map(|i| pick(&format!("{i:05}"), &[]))
            .collect();
        assert_eq!(reason(&many).as_deref(), Some(refusal::SELECTION_TOO_LARGE));
        assert_eq!(reason(&[pick("00800", &[]), pick("00801", &["e1"])]), None);
    }
}
