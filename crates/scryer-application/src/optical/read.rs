//! Starting the read of an inspected disc. The drive's worker reads it, and
//! its stream files land in the import's own folder on Scryer, after the
//! space they need on both ends was checked and Scryer's share reserved.

use chrono::Utc;
use scryer_domain::{
    DiscImportTitle, DiscImportTitleState, LibraryPermission, OpticalCopyMode, OpticalDiscType,
    OpticalImport, OpticalImportState, OpticalReadPhase, OpticalReadQueued, OpticalReadReservation,
    OpticalReaderKind, OpticalSelectedTitle, OpticalTitleReason, User,
};

use super::{folder, refusal, settings};
use crate::transcoding::jobs::{
    OpticalRead, OpticalReadFile, TranscodeExecutorKind, TranscodeJob, TranscodeJobState,
    TranscodeLedger, TranscodeSubject, plan::TranscodePlan,
};
use crate::transcoding::local_ffmpeg;
use crate::{AppError, AppResult, AppUseCase, JobTriggerSource, RefusalFact};

impl AppUseCase {
    /// The quality profile a disc read for `title` copies its titles with:
    /// `requested`, or the profile the title resolves to everywhere else
    /// (its own, its library's, its facet's or the global one) when `None`.
    /// Refuses with `OPTICAL_NO_TRANSCODE_POLICY` when that profile names
    /// no transcode policy.
    pub(crate) async fn optical_quality_profile(
        &self,
        title: &scryer_domain::Title,
        requested: Option<&str>,
    ) -> AppResult<String> {
        let profile_id = match requested {
            Some(profile_id) => profile_id.to_owned(),
            None => self.resolve_quality_profile_for_title(title).await?.id,
        };
        let has_policy = self
            .services
            .config
            .transcode_profiles
            .list_quality_profile_transcodings()
            .await?
            .iter()
            .any(|choice| choice.quality_profile_id == profile_id);
        if !has_policy {
            return Err(AppError::validation_refused(
                refusal::NO_TRANSCODE_POLICY,
                "The quality profile has no transcode policy to copy a disc title with.",
            ));
        }
        Ok(profile_id)
    }
}

/// What the start of a disc's read copies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalReadChoice {
    /// `None` for the mode the settings name, or the whole disc where the
    /// disc or its worker does not allow reading titles alone.
    pub mode: Option<OpticalCopyMode>,
    /// The titles a read of chosen titles reads, with the episodes each
    /// holds; none for those the import already has chosen and still needs
    /// from the disc.
    pub titles: Vec<OpticalSelectedTitle>,
}

/// A read as it is about to be queued.
struct PlannedRead {
    read: OpticalRead,
    /// Bytes Scryer's scratch needs, and the worker's.
    required: u64,
    /// The titles to confirm with the start; `None` leaves the selection.
    selection: Option<Vec<OpticalSelectedTitle>>,
}

/// The facts of a space refusal.
pub const REQUIRED_BYTES_FACT: &str = "requiredBytes";
pub const AVAILABLE_BYTES_FACT: &str = "availableBytes";

impl AppUseCase {
    /// Queue the read of the inspected disc `id`, for the library title
    /// `title_id` with the quality profile `quality_profile_id`, or the
    /// title's own profile when `None`, and return the read job's id. The
    /// import's record is made with the first start. A start while the read
    /// is queued or running returns that read's job. Refuses with
    /// `OPTICAL_NO_TRANSCODE_POLICY` for a quality profile that copies no
    /// disc title.
    ///
    /// `choice` says what is read: the whole disc, or chosen titles alone,
    /// whose selection is confirmed with the start. The latter refuses as
    /// [`Self::optical_titles_mode`] does, with
    /// `OPTICAL_TITLE_SCAN_REQUIRED` before the disc was scanned for its
    /// titles, with the refusals of a selection, and with
    /// `OPTICAL_TITLE_NOT_OFFERED` for a title MakeMKV cannot deliver.
    pub async fn start_optical_import(
        &self,
        actor: &User,
        id: &str,
        title_id: &str,
        quality_profile_id: Option<&str>,
        choice: OpticalReadChoice,
    ) -> AppResult<String> {
        let library_id = self.require_library_of(actor, title_id).await?;
        if !self.optical_enabled().await? {
            return Err(AppError::validation_refused(
                refusal::DISABLED,
                "Optical imports are disabled.",
            ));
        }
        self.ensure_transcoding_allowed()?;
        let row = self
            .services
            .workflow
            .imports
            .optical_import(id)
            .await?
            .filter(|row| row.state == OpticalImportState::Open)
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::IMPORT_NOT_FOUND,
                    format!("optical import {id}"),
                )
            })?;
        match row.read_phase {
            OpticalReadPhase::Queued | OpticalReadPhase::Reading => {
                if let Some(job_id) = row.read_job_id {
                    return Ok(job_id);
                }
                return Err(not_ready());
            }
            _ if may_read(&row, title_id) => {}
            _ => return Err(not_ready()),
        }
        self.ensure_optical_worker_enabled(&row.worker_id).await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        let quality_profile_id = self
            .optical_quality_profile(&title, quality_profile_id)
            .await?;
        let quality_profile_id = quality_profile_id.as_str();
        let (Some(fingerprint), Some(disc_type)) = (row.disc_fingerprint.clone(), row.disc_type)
        else {
            return Err(not_ready());
        };
        let scratch = self
            .transcode_scratch()
            .map(std::path::Path::to_path_buf)
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::SCRATCH_INSUFFICIENT,
                    "Scryer has no transcode scratch folder for the disc.",
                )
            })?;
        let mode = self.optical_read_mode(&row, choice.mode).await?;
        let planned = match mode {
            OpticalCopyMode::WholeDisc if !choice.titles.is_empty() => {
                return Err(AppError::validation_refused(
                    refusal::SELECTION_INVALID,
                    "The titles of a whole disc are chosen after its read started.",
                ));
            }
            OpticalCopyMode::WholeDisc => {
                self.plan_whole_disc_read(&row, disc_type, fingerprint, &scratch)
                    .await?
            }
            OpticalCopyMode::SelectedTitles => {
                self.plan_titles_read(&row, title_id, fingerprint, choice.titles)
                    .await?
            }
        };
        let now = Utc::now();
        let mut read = planned.read;
        let total = read.total_bytes();
        if let Some(start) = read
            .start("", &row.id, 1, 0, now)
            .filter(|start| start.keep.is_some())
        {
            let held = self
                .services
                .config
                .transcode_worker_connections
                .held_optical_read(&start)
                .await;
            read.held_bytes = held.bytes.min(total);
            read.held_files = held.files;
        }
        let held = read.held_bytes;
        if held < total {
            self.ensure_worker_scratch(&row.worker_id, total).await?;
        }
        self.ensure_facet_enabled(&title.facet, "Importing a disc")
            .await?;
        let required = planned.required;
        let free = crate::transcoding::jobs::scratch_free_bytes(
            &scratch,
            std::time::Duration::from_secs(10),
        )
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "reading the transcode scratch's free space: {error}"
            ))
        })?;
        let job = TranscodeJob {
            id: scryer_domain::Id::new().0,
            subject: TranscodeSubject::OpticalDisc {
                optical_import_id: row.id.clone(),
            },
            title_id: title.id.clone(),
            facet: Some(title.facet.clone()),
            episode_id: None,
            profile_id: String::new(),
            profile_revision: 0,
            executor: TranscodeExecutorKind::of(&row.worker_id),
            state: TranscodeJobState::Queued,
            worker_id: None,
            run: 0,
            failed_runs: 0,
            confirmed_segments: 0,
            plan: TranscodePlan::optical_read(),
            ledger: TranscodeLedger::default(),
            disc: None,
            optical: Some(read),
            source_path: String::new(),
            source_size: 0,
            output_path: None,
            output_size: None,
            output_blake3: None,
            reason: None,
            reason_facts: Vec::new(),
            detail: None,
            failure: None,
            job_run_id: None,
            queued_by: Some(actor.id.clone()),
            queued_at: now,
            started_at: None,
            updated_at: now,
            finished_at: None,
            original: None,
            started_by: JobTriggerSource::Manual,
            started_by_ref_id: Some(row.id.clone()),
            placement_settle: false,
        };
        let reservation = OpticalReadReservation {
            id: row.id.clone(),
            job_id: job.id.clone(),
            title_id: title.id.clone(),
            library_id,
            quality_profile_id: quality_profile_id.to_string(),
            required_bytes: required,
            held_bytes: held,
            free_bytes: free,
            copy_mode: mode,
            at: now,
        };
        // Under the import's lock until the job is queued: a cancel comes
        // before the read is reserved, or after its job is queued, and so
        // ends it.
        let titles_lock = self
            .runtime
            .imports
            .optical_import_locks
            .lock(&row.id)
            .await;
        // One reservation at a time: the sum of the others' holds is read
        // and this one written in the same transaction.
        let queued = {
            let _reserving = self.runtime.imports.optical_reservations.lock().await;
            self.services
                .workflow
                .imports
                .queue_optical_read(&reservation)
                .await?
        };
        match queued {
            OpticalReadQueued::Queued => {}
            OpticalReadQueued::NotReady => return Err(not_ready()),
            OpticalReadQueued::DriveBusy => {
                return Err(AppError::validation_refused(
                    refusal::DRIVE_BUSY,
                    "Another inspection or read holds the drive.",
                ));
            }
            OpticalReadQueued::Short {
                required,
                available,
            } => return Err(short(refusal::SCRATCH_INSUFFICIENT, required, available)),
        }
        self.announce_optical_import(&row.id).await;
        let job_id = job.id.clone();
        let queued = match self
            .link_optical_import_record(&row, &title, quality_profile_id, &scratch)
            .await
        {
            Ok(import_id) => {
                let runs = if row.read_phase == OpticalReadPhase::Ready {
                    self.optical_import_record_runs_again(&import_id).await
                } else {
                    Ok(())
                };
                let runs = match (runs, planned.selection) {
                    (Ok(()), Some(titles)) => {
                        self.confirm_titles_of_read(&row.id, &import_id, titles)
                            .await
                    }
                    (runs, _) => runs,
                };
                match runs {
                    Ok(()) => self.queue_optical_read_job(job).await.map(drop),
                    Err(error) => Err(error),
                }
            }
            Err(error) => Err(error),
        };
        if let Err(error) = queued {
            // The read never queued: its import waits for a start again, or
            // is as its earlier read left it, and names no job of this one.
            let read_before = row.read_phase == OpticalReadPhase::Ready;
            if let Err(rollback) = self
                .services
                .workflow
                .imports
                .unqueue_optical_read(&row.id, &job_id, Utc::now())
                .await
            {
                // Start-up and the expiry pass end a read left with no job.
                tracing::warn!(optical_import_id = %row.id, error = %rollback, "could not let go of a read that never queued");
            }
            self.announce_optical_import(&row.id).await;
            if read_before {
                // The titles it released are held again.
                drop(titles_lock);
                self.queue_optical_titles_if_ready(&row.id).await;
            }
            return Err(error);
        }
        Ok(job_id)
    }

    /// The library of the title `title_id`, where `actor` may resolve
    /// imports.
    pub(super) async fn require_library_of(
        &self,
        actor: &User,
        title_id: &str,
    ) -> AppResult<String> {
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        Ok(library_id)
    }

    /// The mode a start reads with: the one it names, refused where it is
    /// not possible, or the settings' own where it is.
    async fn optical_read_mode(
        &self,
        row: &OpticalImport,
        named: Option<OpticalCopyMode>,
    ) -> AppResult<OpticalCopyMode> {
        match named {
            Some(OpticalCopyMode::SelectedTitles) => {
                self.optical_titles_mode(row)?;
                Ok(OpticalCopyMode::SelectedTitles)
            }
            Some(OpticalCopyMode::WholeDisc) => Ok(OpticalCopyMode::WholeDisc),
            None => Ok(match self.optical_copy_mode().await? {
                OpticalCopyMode::SelectedTitles if self.optical_titles_mode(row).is_ok() => {
                    OpticalCopyMode::SelectedTitles
                }
                OpticalCopyMode::SelectedTitles | OpticalCopyMode::WholeDisc => {
                    OpticalCopyMode::WholeDisc
                }
            }),
        }
    }

    /// The titles an earlier start or a confirmation chose.
    async fn chosen_optical_titles(&self, row: &OpticalImport) -> AppResult<Vec<DiscImportTitle>> {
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

    /// The read of every stream file of the disc.
    async fn plan_whole_disc_read(
        &self,
        row: &OpticalImport,
        disc_type: OpticalDiscType,
        fingerprint: String,
        scratch: &std::path::Path,
    ) -> AppResult<PlannedRead> {
        // The titles a confirmed selection chose, when an earlier read
        // was started.
        let selected: Vec<String> = self
            .chosen_optical_titles(row)
            .await?
            .into_iter()
            .map(|title| title.disc_title_id)
            .collect();
        let (listing, titles_bytes) = {
            let scratch = scratch.to_path_buf();
            let id = row.id.clone();
            tokio::task::spawn_blocking(move || listing_and_titles_bytes(&scratch, &id, &selected))
                .await
                .map_err(|error| AppError::Repository(format!("reading a disc listing: {error}")))?
                .map_err(|reason| {
                    AppError::validation_refused(reason, "The disc's listing could not be read.")
                })?
        };
        let files: Vec<OpticalReadFile> = listing
            .streams()
            .map(|file| OpticalReadFile {
                path: file.path.clone(),
                length: file.length,
            })
            .collect();
        if files.is_empty() {
            return Err(AppError::validation_refused(
                refusal::DISC_UNREADABLE,
                "The disc lists no stream file to read.",
            ));
        }
        let disc_bytes = listing.stream_bytes();
        let auto_fallback = self
            .read_setting_bool_value(settings::AUTO_FALLBACK, None)
            .await?
            .unwrap_or(true);
        let readers = match row.reader_choice {
            Some(reader) => vec![reader],
            None => default_readers(disc_type, auto_fallback),
        };
        // The disc once, the titles copied from it once more (the largest
        // title until a selection is confirmed), and the disc once more when
        // Scryer's own worker reads it into the same volume.
        let local = local_ffmpeg::is_local(&row.worker_id);
        let required = disc_bytes
            .saturating_add(titles_bytes)
            .saturating_add(if local { disc_bytes } else { 0 });
        Ok(PlannedRead {
            read: OpticalRead::new(
                row.worker_id.clone(),
                row.drive_id.clone(),
                fingerprint,
                readers,
                files,
            ),
            required,
            selection: None,
        })
    }

    /// The read of the titles `named` alone, or of those the import still
    /// needs from the disc when none is named.
    async fn plan_titles_read(
        &self,
        row: &OpticalImport,
        title_id: &str,
        fingerprint: String,
        named: Vec<OpticalSelectedTitle>,
    ) -> AppResult<PlannedRead> {
        let (ids, selection): (Vec<String>, _) = if named.is_empty() {
            let ids = self
                .chosen_optical_titles(row)
                .await?
                .into_iter()
                .filter(needs_the_disc)
                .map(|title| title.disc_title_id)
                .collect();
            (ids, None)
        } else {
            super::placement::check_selection(&named)?;
            self.check_optical_selection(row, title_id, &named).await?;
            let ids = named
                .iter()
                .map(|title| title.disc_title_id.clone())
                .collect();
            (ids, Some(named))
        };
        if ids.is_empty() {
            return Err(AppError::validation_refused(
                refusal::SELECTION_INVALID,
                "No title was chosen to read.",
            ));
        }
        let mut titles = Vec::with_capacity(ids.len());
        let mut not_offered = Vec::new();
        for (id, asked) in self.optical_title_requests(row, Some(ids)).await? {
            match asked {
                Ok(request) => titles.push((id, request)),
                Err(_) => not_offered.push(id),
            }
        }
        if !not_offered.is_empty() || titles.is_empty() {
            return Err(AppError::validation_refused_with_facts(
                refusal::ReadReason::TitleNotOffered.code(),
                "MakeMKV cannot deliver a chosen title alone.",
                vec![RefusalFact::list(refusal::TITLE_IDS_FACT, not_offered)],
            ));
        }
        let within = scryer_transcode_command::TitleRead {
            titles: titles.iter().map(|(_, request)| request.clone()).collect(),
        }
        .within();
        if !within {
            return Err(AppError::validation_refused(
                refusal::SELECTION_INVALID,
                "The chosen titles are the same title twice, or more than one read takes.",
            ));
        }
        let read = OpticalRead::of_titles(
            row.worker_id.clone(),
            row.drive_id.clone(),
            fingerprint,
            titles,
        );
        // Each title at its largest once, and once more when Scryer's own
        // worker reads it into the same volume.
        let bytes = read.total_bytes();
        let required = if local_ffmpeg::is_local(&row.worker_id) {
            bytes.saturating_mul(2)
        } else {
            bytes
        };
        Ok(PlannedRead {
            read,
            required,
            selection,
        })
    }

    /// Confirm the selection a read of chosen titles starts with.
    async fn confirm_titles_of_read(
        &self,
        id: &str,
        import_id: &str,
        titles: Vec<OpticalSelectedTitle>,
    ) -> AppResult<()> {
        let now = Utc::now();
        let rows: Vec<DiscImportTitle> = titles
            .into_iter()
            .map(|title| DiscImportTitle::pending(import_id.to_owned(), title, now))
            .collect();
        if self
            .services
            .workflow
            .imports
            .confirm_optical_selection(id, import_id, &rows, now)
            .await?
        {
            return Ok(());
        }
        Err(AppError::validation_refused(
            refusal::SELECTION_LOCKED,
            "A chosen title already runs or was placed; the selection stays as it is.",
        ))
    }

    /// Refuse a read the drive's worker has too little scratch for, when it
    /// reported its free space. What it keeps of earlier reads counts as
    /// free: it makes way for a job that needs the room.
    async fn ensure_worker_scratch(&self, worker_id: &str, disc_bytes: u64) -> AppResult<()> {
        let view = self.transcode_worker_view(worker_id).await?;
        let free = view
            .worker
            .check_in
            .and_then(|check_in| check_in.scratch_free_bytes)
            .map(|free| free.saturating_add(view.scratch_kept_bytes));
        match free {
            Some(free) if free < disc_bytes => Err(short(
                refusal::WORKER_SCRATCH_INSUFFICIENT,
                disc_bytes,
                free,
            )),
            _ => Ok(()),
        }
    }
}

impl AppUseCase {
    /// Name the reader the open import `id`'s reads use from now on, alone
    /// and without fallback, or go back to the default order with `None`.
    /// Only while a read could be started (`OPTICAL_IMPORT_NOT_READY`
    /// otherwise). Refuses MakeMKV for a DVD with `OPTICAL_READER_UNSUITED`,
    /// and when the import's worker reports its registration missing with
    /// `OPTICAL_READER_REGISTRATION_REQUIRED`.
    pub async fn select_optical_reader(
        &self,
        actor: &User,
        id: &str,
        reader: Option<OpticalReaderKind>,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        if row.state != OpticalImportState::Open {
            return Err(AppError::validation_refused(
                refusal::IMPORT_ENDED,
                "The optical import has already ended.",
            ));
        }
        if !may_choose_reader(&row) {
            return Err(not_ready());
        }
        if reader == Some(OpticalReaderKind::MakeMkv) {
            if row.disc_type == Some(OpticalDiscType::Dvd) {
                return Err(AppError::validation_refused(
                    refusal::READER_UNSUITED,
                    "MakeMKV reads no DVD.",
                ));
            }
            if self.optical_reader_missing_registration(&row.worker_id) {
                return Err(AppError::validation_refused(
                    refusal::READER_REGISTRATION_REQUIRED,
                    "The worker has no MakeMKV registration.",
                ));
            }
        }
        let taken = self
            .services
            .workflow
            .imports
            .select_optical_reader(id, reader, Utc::now())
            .await?;
        if !taken {
            return Err(not_ready());
        }
        self.announce_optical_import(id).await;
        self.optical_import(actor, id).await
    }

    /// Whether the worker `worker_id`, while checked in, reports MakeMKV
    /// without its registration.
    pub(crate) fn optical_reader_missing_registration(&self, worker_id: &str) -> bool {
        use scryer_transcode_link::checkin::{ReaderKind, ReaderMissing};
        self.services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .filter(|worker| worker.worker_id == worker_id)
            .filter_map(|worker| worker.optical)
            .flat_map(|optical| optical.readers)
            .any(|reader| {
                reader.kind == ReaderKind::MakeMkv && reader.missing == ReaderMissing::Registration
            })
    }
}

/// Whether the disc of `row` may be read for the library title `title_id`:
/// it was not read yet or its read failed, or its read left files it could
/// not read whole that a title waits for, for the same library title. The
/// store refuses the last while a title is being copied.
fn may_read(row: &OpticalImport, title_id: &str) -> bool {
    match row.read_phase {
        OpticalReadPhase::None | OpticalReadPhase::Failed | OpticalReadPhase::Paused => true,
        OpticalReadPhase::Ready => {
            row.unreadable_pending && row.title_id.as_deref() == Some(title_id)
        }
        OpticalReadPhase::Navigating
        | OpticalReadPhase::NavigationFailed
        | OpticalReadPhase::Queued
        | OpticalReadPhase::Reading
        | OpticalReadPhase::HeldForDisc
        | OpticalReadPhase::WaitingForWorker => false,
    }
}

/// Whether a chosen title's file has yet to come from the disc, or came
/// from a read the operator has not accepted.
fn needs_the_disc(title: &DiscImportTitle) -> bool {
    match title.state {
        DiscImportTitleState::Pending => true,
        DiscImportTitleState::Held => title.reason_code.as_deref().is_some_and(|code| {
            refusal::FILE_HOLD_CODES.contains(&code) || OpticalTitleReason::parse(code).is_some()
        }),
        DiscImportTitleState::Running
        | DiscImportTitleState::Placed
        | DiscImportTitleState::Failed
        | DiscImportTitleState::Cancelled => false,
    }
}

/// Whether the reader of the next read of `row` may be named.
fn may_choose_reader(row: &OpticalImport) -> bool {
    match row.read_phase {
        OpticalReadPhase::None | OpticalReadPhase::Failed | OpticalReadPhase::Paused => true,
        OpticalReadPhase::Ready => row.unreadable_pending,
        OpticalReadPhase::Navigating
        | OpticalReadPhase::NavigationFailed
        | OpticalReadPhase::Queued
        | OpticalReadPhase::Reading
        | OpticalReadPhase::HeldForDisc
        | OpticalReadPhase::WaitingForWorker => false,
    }
}

/// FreeMKV, then MakeMKV for a Blu-ray when fallback is on. A DVD is read
/// by FreeMKV alone.
pub(crate) fn default_readers(
    disc: OpticalDiscType,
    auto_fallback: bool,
) -> Vec<OpticalReaderKind> {
    match disc {
        OpticalDiscType::Dvd => vec![OpticalReaderKind::FreeMkv],
        _ if auto_fallback => vec![OpticalReaderKind::FreeMkv, OpticalReaderKind::MakeMkv],
        _ => vec![OpticalReaderKind::FreeMkv],
    }
}

/// The disc's listing, and the bytes its titles copied from the read need:
/// the selected titles', or the largest title's when none is selected.
#[cfg(feature = "runtime-media-analysis")]
fn listing_and_titles_bytes(
    scratch: &std::path::Path,
    id: &str,
    selected: &[String],
) -> Result<(folder::Listing, u64), &'static str> {
    let (listing, disc) = super::titles::probe_stored_navigation_blocking(scratch, id)?;
    let bytes = super::titles::titles_bytes(&disc, &listing, selected);
    Ok((listing, bytes))
}

/// Without the disc reader no title is known: the whole disc stands in for
/// the titles copied from it.
#[cfg(not(feature = "runtime-media-analysis"))]
fn listing_and_titles_bytes(
    scratch: &std::path::Path,
    id: &str,
    _selected: &[String],
) -> Result<(folder::Listing, u64), &'static str> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let bytes = listing.stream_bytes();
    Ok((listing, bytes))
}

fn not_ready() -> AppError {
    AppError::validation_refused(
        refusal::IMPORT_NOT_READY,
        "The disc is not inspected, or its read has already started.",
    )
}

fn short(code: &'static str, required: u64, available: u64) -> AppError {
    AppError::validation_refused_with_facts(
        code,
        "There is not enough scratch space to read the disc.",
        vec![
            RefusalFact::new(REQUIRED_BYTES_FACT, required.to_string()),
            RefusalFact::new(AVAILABLE_BYTES_FACT, available.to_string()),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disc is read again from its finished read only for the library
    /// title it was read for, and only while a title waits for files that
    /// read could not read whole.
    #[test]
    fn a_read_disc_is_read_again_only_for_its_unreadable_files() {
        let mut row = OpticalImport::navigating(
            "disc".into(),
            "operator".into(),
            "worker".into(),
            "drive".into(),
            Utc::now(),
        );
        row.title_id = Some("title".into());
        for (phase, pending, may) in [
            (OpticalReadPhase::Navigating, false, false),
            (OpticalReadPhase::None, false, true),
            (OpticalReadPhase::Queued, false, false),
            (OpticalReadPhase::Reading, false, false),
            (OpticalReadPhase::HeldForDisc, false, false),
            (OpticalReadPhase::Failed, false, true),
            (OpticalReadPhase::Paused, false, true),
            (OpticalReadPhase::Ready, false, false),
            (OpticalReadPhase::Ready, true, true),
        ] {
            row.read_phase = phase;
            row.unreadable_pending = pending;
            assert_eq!(may_read(&row, "title"), may, "{phase:?} {pending}");
            assert_eq!(may_choose_reader(&row), may, "{phase:?} {pending}");
        }
        // Its confirmed titles hold that library title's episodes.
        assert!(!may_read(&row, "other"));
    }
}
