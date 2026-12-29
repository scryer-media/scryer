//! Starting the read of an inspected disc. The drive's worker reads it, and
//! its stream files land in the import's own folder on Scryer, after the
//! space they need on both ends was checked and Scryer's share reserved.

use chrono::Utc;
use scryer_domain::{
    DiscImportTitle, DiscImportTitleState, LibraryPermission, OpticalAnswersGiven, OpticalCopyMode,
    OpticalDiscPlace, OpticalDiscType, OpticalDraftTarget, OpticalExistingFiles, OpticalImport,
    OpticalImportState, OpticalPlace, OpticalReadPhase, OpticalReadQueued, OpticalReadReservation,
    OpticalReaderKind, OpticalSelectedTitle, OpticalTitleReason, OpticalTitleScan,
    OpticalUploadReason, User,
};

use super::starts_waiting::ScanFirst;
use super::{folder, refusal, settings};
use crate::transcode_profiles::TranscodeProfile;
use crate::transcoding::jobs::{
    OpticalRead, OpticalReadFile, TranscodeExecutorKind, TranscodeJob, TranscodeJobState,
    TranscodeLedger, TranscodeSubject, plan::TranscodePlan,
};
use crate::transcoding::local_ffmpeg;
use crate::{AppError, AppResult, AppUseCase, JobTriggerSource, RefusalFact};

impl AppUseCase {
    /// The quality profile a disc read for `title` makes its titles with:
    /// `requested`, or the profile the title resolves to everywhere else
    /// (its own, its library's, its facet's or the global one) when `None`.
    pub(crate) async fn optical_quality_profile(
        &self,
        title: &scryer_domain::Title,
        requested: Option<&str>,
    ) -> AppResult<String> {
        Ok(match requested {
            Some(profile_id) => profile_id.to_owned(),
            None => self.resolve_quality_profile_for_title(title).await?.id,
        })
    }

    /// What the titles of a disc read for the quality profile
    /// `quality_profile_id` are made with: the transcode profile it names,
    /// or, when it names none, the built-in Remux, which copies their
    /// streams and encodes nothing. Refuses with `OPTICAL_PROFILE_NOT_FOUND`
    /// for a quality profile that does not exist, so that one deleted since
    /// the import started is not taken for one that asks for no encode.
    pub(crate) async fn optical_transcode_profile(
        &self,
        quality_profile_id: &str,
    ) -> AppResult<TranscodeProfile> {
        let transcode_profiles = &self.services.config.transcode_profiles;
        let choice = transcode_profiles
            .list_quality_profile_transcodings()
            .await?
            .into_iter()
            .find(|choice| choice.quality_profile_id == quality_profile_id);
        if let Some(choice) = choice {
            return transcode_profiles
                .get(&choice.transcode_profile_id)
                .await?
                .ok_or_else(profile_not_found);
        }
        self.load_quality_profile_settings()
            .await?
            .profiles
            .iter()
            .any(|profile| profile.id == quality_profile_id)
            .then(TranscodeProfile::built_in_remux)
            .ok_or_else(profile_not_found)
    }
}

fn profile_not_found() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::ProfileNotFound,
        "The quality profile to make the disc's titles with, or its transcode profile, does not exist.",
    )
}

/// What the start of a disc's read copies.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpticalReadChoice {
    /// `None` has Scryer decide from the titles: the whole disc when they
    /// are nearly all of it or cannot be read alone, else only them.
    pub mode: Option<OpticalCopyMode>,
    /// The titles to import, with the episodes each holds: confirmed with
    /// the start, and all that a read of chosen titles reads. None leaves
    /// the import's own selection, and a read of chosen titles then reads
    /// those of it that still need the disc.
    pub titles: Vec<OpticalSelectedTitle>,
    /// What the operator answered ahead; `None` keeps the import's answers.
    pub answers: Option<OpticalAnswersInput>,
}

/// The answers an operator gives to what an import may meet later.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalAnswersInput {
    /// Use what a reader reports nothing wrong with and cannot vouch for.
    /// Never covers damage a reader reports.
    pub accept_unvouched: bool,
    /// What becomes of a chosen episode or film that has a file already.
    pub existing_files: Option<OpticalExistingFiles>,
}

impl OpticalAnswersInput {
    pub(super) fn given_by(self, actor: &User) -> OpticalAnswersGiven {
        OpticalAnswersGiven {
            accept_unvouched: self.accept_unvouched,
            existing_files: self.existing_files,
            by: actor.id.clone(),
        }
    }
}

/// A read as it is about to be queued.
struct PlannedRead {
    read: OpticalRead,
    /// Bytes Scryer's scratch needs, and the worker's.
    required: u64,
    /// The same when what is read stays on the worker that reads it.
    required_on_worker: u64,
    /// The titles to confirm with the start; `None` leaves the selection.
    selection: Option<Vec<OpticalSelectedTitle>>,
}

impl PlannedRead {
    /// Leave what is read on the worker that reads it.
    fn stay_on_worker(&mut self) {
        self.read.place = OpticalDiscPlace::Worker;
        self.required = self.required_on_worker;
    }
}

/// A start with every check made that needs no reservation.
pub(super) enum PreparedStart {
    /// The import's read is queued or running already, as this job.
    Started(String),
    /// The titles it names have to be listed by a scan of the disc first.
    Scan(Box<ScanFirst>),
    Ready(Box<ReadyStart>),
}

/// What a start did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OpticalStartOutcome {
    /// The read is queued or running, as this job.
    Queued(String),
    /// The disc is scanned for the chosen titles, and the read is queued
    /// once the scan ends.
    WaitsForScan,
}

pub(super) struct ReadyStart {
    row: OpticalImport,
    title: scryer_domain::Title,
    library_id: String,
    quality_profile_id: String,
    scratch: std::path::PathBuf,
    mode: OpticalCopyMode,
    place: OpticalPlace,
    planned: PlannedRead,
    answers: Option<OpticalAnswersGiven>,
    free: u64,
}

impl ReadyStart {
    /// The refusal of a start with less free scratch than its read needs,
    /// before what other reads reserved is counted.
    pub(super) fn short_of_scratch(&self) -> Option<AppError> {
        let needed = self
            .planned
            .required
            .saturating_sub(self.planned.read.held_bytes);
        (needed > self.free).then(|| {
            short(
                refusal::OpticalReason::ScratchInsufficient,
                needed,
                self.free,
            )
        })
    }
}

/// The facts of a space refusal.
pub const REQUIRED_BYTES_FACT: &str = "requiredBytes";
pub const AVAILABLE_BYTES_FACT: &str = "availableBytes";

impl AppUseCase {
    /// Queue the read of the inspected disc `id`, for the library title
    /// `title_id` with the quality profile `quality_profile_id`. With `None` that is the profile the import was
    /// started with before, else the title's own. The
    /// import's record is made with the first start. A start while the read
    /// is queued or running gives that read's job. A quality profile that
    /// names a transcode profile has the titles made with it; any other has
    /// their streams copied. Refuses with `OPTICAL_PROFILE_NOT_FOUND` for a
    /// quality profile that does not exist.
    ///
    /// `choice` says what is read, the whole disc or chosen titles alone,
    /// with the titles to import and the operator's answers, which are
    /// stored before the read is queued: once the read ends, the titles are
    /// copied with nothing more asked. Refuses, starting nothing, with the
    /// refusals of a selection; `OPTICAL_EXISTING_FILES_UNANSWERED` for a
    /// chosen episode or film with a file and no answer for it, given now or
    /// with an earlier start;
    /// `OPTICAL_DOLBY_VISION_LOST` and `OPTICAL_PROFILE_NOT_ENCODABLE` for a
    /// profile that does not fit; what no reader of the read has; and too
    /// little scratch space. A read of chosen titles also refuses as
    /// [`Self::optical_titles_mode`] does, and with
    /// `OPTICAL_TITLE_NOT_OFFERED` for a title MakeMKV cannot deliver.
    ///
    /// A read of chosen titles needs the disc scanned for them. When it was
    /// not, or while it is, the start is kept on the import, the disc is
    /// scanned, and the read is queued once the scan ends, with no one
    /// waiting for it and across a restart; a scan that fails has the whole
    /// disc read. A start of an import never started before that names no
    /// titles is of those picked in it, and titles taken out of the import
    /// are left out of what it names.
    pub async fn start_optical_import(
        &self,
        actor: &User,
        id: &str,
        title_id: &str,
        quality_profile_id: Option<&str>,
        choice: OpticalReadChoice,
    ) -> AppResult<OpticalStartOutcome> {
        let ready = match self
            .prepare_optical_start(actor, id, title_id, quality_profile_id, choice)
            .await?
        {
            PreparedStart::Started(job_id) => return Ok(OpticalStartOutcome::Queued(job_id)),
            PreparedStart::Scan(scan) => {
                self.start_after_scan(actor, *scan).await?;
                return Ok(OpticalStartOutcome::WaitsForScan);
            }
            PreparedStart::Ready(ready) => *ready,
        };
        let picked = ready.planned.selection.clone();
        let job_id = self.start_prepared_read(actor, ready).await?;
        if let Some(titles) = picked {
            let target = OpticalDraftTarget {
                title_id: Some(title_id.to_owned()),
                quality_profile_id: quality_profile_id.map(str::to_owned),
            };
            self.settle_optical_draft(id, Some(target), &titles).await;
        }
        Ok(OpticalStartOutcome::Queued(job_id))
    }

    /// Every check of a start that needs no reservation, changing nothing.
    pub(super) async fn prepare_optical_start(
        &self,
        actor: &User,
        id: &str,
        title_id: &str,
        quality_profile_id: Option<&str>,
        choice: OpticalReadChoice,
    ) -> AppResult<PreparedStart> {
        let library_id = self.require_library_of(actor, title_id).await?;
        if !self.optical_enabled().await? {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::Disabled,
                "Optical imports are disabled.",
            ));
        }
        self.ensure_transcoding_allowed()?;
        let row = Some(self.optical_import(actor, id).await?)
            .filter(|row| row.state == OpticalImportState::Open)
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::OpticalReason::ImportNotFound,
                    format!("optical import {id}"),
                )
            })?;
        let scanning = row.title_scan == OpticalTitleScan::Scanning;
        let titles = self
            .optical_titles_named(&row, title_id, choice.titles)
            .await?;
        match row.read_phase {
            OpticalReadPhase::Queued | OpticalReadPhase::Reading => {
                if let Some(job_id) = row.read_job_id {
                    return Ok(PreparedStart::Started(job_id));
                }
                return Err(not_ready());
            }
            OpticalReadPhase::Navigating if scanning && !titles.is_empty() => {}
            _ if may_read(&row, title_id) => {}
            _ => return Err(not_ready()),
        }
        self.ensure_optical_worker_reads(&row.worker_id).await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        // A disc read again keeps the profile it was started with.
        let named_profile_id = quality_profile_id;
        let quality_profile_id = self
            .optical_quality_profile(
                &title,
                quality_profile_id.or(row.quality_profile_id.as_deref()),
            )
            .await?;
        let transcode_profile = self.optical_transcode_profile(&quality_profile_id).await?;
        let (Some(fingerprint), Some(disc_type)) = (row.disc_fingerprint.clone(), row.disc_type)
        else {
            return Err(not_ready());
        };
        let scratch = self
            .transcode_scratch()
            .map(std::path::Path::to_path_buf)
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OpticalReason::ScratchInsufficient,
                    "Scryer has no transcode scratch folder for the disc.",
                )
            })?;
        let mode = self.optical_read_mode(&row, choice.mode, &titles).await?;
        let answers = choice.answers.map(|answers| answers.given_by(actor));
        // While the scan runs its drive is taken: a start then waits for its
        // end whatever it reads.
        let planned = if scanning {
            super::placement::check_selection(&titles)?;
            self.check_optical_selection(&row, title_id, &titles)
                .await?;
            None
        } else {
            match mode {
                OpticalCopyMode::WholeDisc => Some(
                    self.plan_whole_disc_read(
                        &row,
                        title_id,
                        fingerprint,
                        &scratch,
                        titles.clone(),
                    )
                    .await?,
                ),
                OpticalCopyMode::SelectedTitles => {
                    let planned = self
                        .plan_titles_read(&row, title_id, fingerprint, titles.clone())
                        .await;
                    match planned {
                        Ok(planned) => Some(planned),
                        Err(error) if !titles.is_empty() && scan_may_answer(&row, &error) => None,
                        Err(error) => return Err(error),
                    }
                }
            }
        };
        let Some(mut planned) = planned else {
            let existing_files = match &answers {
                Some(given) => given.existing_files,
                None => row.answers.existing_files,
            };
            self.ensure_existing_files_answered(&title, &titles, existing_files)
                .await?;
            self.ensure_dolby_vision_kept(&row, &transcode_profile, &titles)
                .await?;
            self.ensure_optical_profile_encodable(&transcode_profile)
                .await?;
            self.ensure_facet_enabled(&title.facet, "Importing a disc")
                .await?;
            return Ok(PreparedStart::Scan(Box::new(ScanFirst {
                row,
                target: OpticalDraftTarget {
                    title_id: Some(title.id),
                    quality_profile_id: named_profile_id.map(str::to_owned),
                },
                mode: choice.mode,
                titles,
                answers,
            })));
        };
        let titles = match &planned.selection {
            Some(titles) => titles.clone(),
            None => self.optical_titles_to_read(&row).await?,
        };
        if !titles.is_empty() {
            let existing_files = match &answers {
                Some(given) => given.existing_files,
                None => row.answers.existing_files,
            };
            self.ensure_existing_files_answered(&title, &titles, existing_files)
                .await?;
            self.ensure_dolby_vision_kept(&row, &transcode_profile, &titles)
                .await?;
        }
        self.ensure_optical_profile_encodable(&transcode_profile)
            .await?;
        if mode == OpticalCopyMode::WholeDisc {
            self.ensure_optical_reader_ready(&row, &planned.read.readers)?;
        }
        let place = self
            .optical_disc_place(
                &row,
                disc_type,
                &transcode_profile,
                !titles.is_empty(),
                &planned.read,
            )
            .await?;
        if place.place == OpticalDiscPlace::Worker {
            planned.stay_on_worker();
        }
        let read = &mut planned.read;
        let total = read.total_bytes();
        if let Some(start) = read
            .start("", &row.id, 1, 0, Utc::now())
            .filter(|start| start.keep.is_some() && !read.stays_on_worker())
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
        if read.held_bytes < total {
            self.ensure_worker_scratch(&row.worker_id, total).await?;
        }
        self.ensure_facet_enabled(&title.facet, "Importing a disc")
            .await?;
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
        Ok(PreparedStart::Ready(Box::new(ReadyStart {
            row,
            title,
            library_id,
            quality_profile_id,
            scratch,
            mode,
            place,
            planned,
            answers,
            free,
        })))
    }

    /// Reserve the space of a prepared read, store its answers and titles,
    /// and queue it.
    pub(super) async fn start_prepared_read(
        &self,
        actor: &User,
        ready: ReadyStart,
    ) -> AppResult<String> {
        let ReadyStart {
            row,
            title,
            library_id,
            quality_profile_id,
            scratch,
            mode,
            place,
            planned,
            answers,
            free,
        } = ready;
        let quality_profile_id = quality_profile_id.as_str();
        let now = Utc::now();
        let (read, required) = (planned.read, planned.required);
        let held = read.with_inspected(read.held_bytes);
        let chosen_bytes = read.chosen_bytes();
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
            chosen_bytes,
            required_bytes: required,
            held_bytes: held,
            free_bytes: free,
            copy_mode: mode,
            disc_place: place,
            answers,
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
                    refusal::OpticalReason::DriveBusy,
                    "Another inspection or read holds the drive.",
                ));
            }
            OpticalReadQueued::Short {
                required,
                available,
            } => {
                return Err(short(
                    refusal::OpticalReason::ScratchInsufficient,
                    required,
                    available,
                ));
            }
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
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
        self.require_library_permission(actor, &library_id, LibraryPermission::ResolveImports)
            .await?;
        Ok(library_id)
    }

    /// The mode a start reads with: the one it names, refused where it is
    /// not possible, or the one the titles it names call for
    /// ([`super::chosen_titles::copy_mode_for`]). A start that names no
    /// titles goes on as the import was read before, and reads the whole disc
    /// the first time. FreeMKV and libdvdcss, when the operator chose one for
    /// the disc, read only whole discs, and so does libdvdcss as the first
    /// reader of a DVD.
    pub(crate) async fn optical_read_mode(
        &self,
        row: &OpticalImport,
        named: Option<OpticalCopyMode>,
        titles: &[OpticalSelectedTitle],
    ) -> AppResult<OpticalCopyMode> {
        match named {
            Some(OpticalCopyMode::SelectedTitles) => {
                if !self.optical_ranges_mode(row) {
                    self.optical_titles_mode(row)?;
                }
                Ok(OpticalCopyMode::SelectedTitles)
            }
            Some(OpticalCopyMode::WholeDisc) => Ok(OpticalCopyMode::WholeDisc),
            None => {
                // A DVD its worker reads with libdvdcss is read whole by
                // it, unless the operator named another reader.
                let by_dvdcss = row.reader_choice.is_none()
                    && self.optical_reads_with_dvdcss(&row.worker_id, row.disc_type);
                let available = !by_dvdcss
                    && self.optical_reads_titles_alone(row)
                    && row.reader_choice.is_none_or(reads_titles_alone);
                if !available {
                    return Ok(OpticalCopyMode::WholeDisc);
                }
                if titles.is_empty() {
                    return Ok(row.copy_mode);
                }
                let chosen = self.optical_chosen_on_disc(row, titles).await;
                Ok(super::chosen_titles::copy_mode_for(
                    available,
                    chosen.as_ref(),
                ))
            }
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

    /// The titles chosen already that a read of the disc is for: those a
    /// start that names none goes on with.
    pub(super) async fn optical_titles_to_read(
        &self,
        row: &OpticalImport,
    ) -> AppResult<Vec<OpticalSelectedTitle>> {
        Ok(self
            .chosen_optical_titles(row)
            .await?
            .into_iter()
            .filter(needs_the_disc)
            .map(|title| OpticalSelectedTitle {
                disc_title_id: title.disc_title_id,
                episode_ids: title.episode_ids,
            })
            .collect())
    }

    /// Whether the last read of `row` ended without its files and the chosen
    /// title `disc_title_id`, or any when it is `None`, still waits for them.
    pub(super) async fn waits_for_an_ended_read(
        &self,
        row: &OpticalImport,
        disc_title_id: Option<&str>,
    ) -> AppResult<bool> {
        match row.read_phase {
            OpticalReadPhase::Failed | OpticalReadPhase::Paused => {}
            OpticalReadPhase::None
            | OpticalReadPhase::Navigating
            | OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::Queued
            | OpticalReadPhase::Reading
            | OpticalReadPhase::HeldForDisc
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Ready => return Ok(false),
        }
        Ok(self
            .optical_titles_to_read(row)
            .await?
            .iter()
            .any(|title| disc_title_id.is_none_or(|id| id == title.disc_title_id)))
    }

    /// The read of every stream file of the disc, for the titles `named`,
    /// or for those the import has chosen already when none is named.
    async fn plan_whole_disc_read(
        &self,
        row: &OpticalImport,
        title_id: &str,
        fingerprint: String,
        scratch: &std::path::Path,
        named: Vec<OpticalSelectedTitle>,
    ) -> AppResult<PlannedRead> {
        let (selected, selection): (Vec<String>, _) = if named.is_empty() {
            let selected = self
                .chosen_optical_titles(row)
                .await?
                .into_iter()
                .map(|title| title.disc_title_id)
                .collect();
            (selected, None)
        } else {
            super::placement::check_selection(&named)?;
            self.check_optical_selection(row, title_id, &named).await?;
            let selected = named
                .iter()
                .map(|title| title.disc_title_id.clone())
                .collect();
            (selected, Some(named))
        };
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
                refusal::OpticalReason::DiscUnreadable,
                "The disc lists no stream file to read.",
            ));
        }
        let disc_bytes = listing.stream_bytes();
        let inspected_bytes = listing.other_bytes();
        let auto_fallback = self
            .read_setting_bool_value(settings::AUTO_FALLBACK, None)
            .await?
            .unwrap_or(true);
        let readers = match row.reader_choice {
            Some(reader) => vec![reader],
            None => self.default_optical_readers(row, auto_fallback),
        };
        // The disc once, the titles copied from it once more (the largest
        // title until a selection is confirmed), and the disc once more when
        // Scryer's own worker reads it into the same volume.
        let local = local_ffmpeg::is_local(&row.worker_id);
        let required_on_worker = titles_bytes.saturating_add(if local { disc_bytes } else { 0 });
        let required = disc_bytes.saturating_add(required_on_worker);
        // What is received counts the inspected files too, so what is taken
        // for the read does as well.
        let required = required.saturating_add(inspected_bytes);
        let mut read = OpticalRead::new(
            row.worker_id.clone(),
            row.drive_id.clone(),
            fingerprint,
            readers,
            files,
        );
        read.inspected_bytes = inspected_bytes;
        Ok(PlannedRead {
            read,
            required,
            required_on_worker,
            selection,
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
                .optical_titles_to_read(row)
                .await?
                .into_iter()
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
                refusal::OpticalReason::SelectionInvalid,
                "No title was chosen to read.",
            ));
        }
        if let Some(planned) = self
            .plan_titles_as_ranges(row, &fingerprint, &ids, &selection)
            .await?
        {
            return Ok(planned);
        }
        self.optical_titles_mode(row)?;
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
                refusal::OpticalReason::TitleNotOffered,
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
                refusal::OpticalReason::SelectionInvalid,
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
            required_on_worker: required,
            selection,
        })
    }

    /// The read of the titles `ids` as the clip stretches they play, where
    /// the drive's worker takes one and every title is made of them.
    #[cfg(feature = "runtime-media-analysis")]
    async fn plan_titles_as_ranges(
        &self,
        row: &OpticalImport,
        fingerprint: &str,
        ids: &[String],
        selection: &Option<Vec<OpticalSelectedTitle>>,
    ) -> AppResult<Option<PlannedRead>> {
        let Some(ranges) = self.plan_optical_ranges(row, ids).await? else {
            return Ok(None);
        };
        let Some(read) = OpticalRead::of_ranges(
            row.worker_id.clone(),
            row.drive_id.clone(),
            fingerprint.to_owned(),
            ranges.read,
        ) else {
            return Ok(None);
        };
        // The stretches once, the titles copied from them once more, and the
        // stretches once more when Scryer's own worker reads them into the
        // same volume.
        let bytes = read.total_bytes();
        let local = local_ffmpeg::is_local(&row.worker_id);
        let required_on_worker = ranges
            .titles_bytes
            .saturating_add(if local { bytes } else { 0 });
        Ok(Some(PlannedRead {
            required: bytes.saturating_add(required_on_worker),
            required_on_worker,
            read,
            selection: selection.clone(),
        }))
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    async fn plan_titles_as_ranges(
        &self,
        _row: &OpticalImport,
        _fingerprint: &str,
        _ids: &[String],
        _selection: &Option<Vec<OpticalSelectedTitle>>,
    ) -> AppResult<Option<PlannedRead>> {
        Ok(None)
    }

    /// Confirm the selection a read starts with. Its answers were stored
    /// with the read.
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
            .confirm_optical_selection(id, import_id, &rows, None, now)
            .await?
        {
            return Ok(());
        }
        Err(AppError::validation_refused(
            refusal::OpticalReason::SelectionLocked,
            "A chosen title already runs or was placed; the selection stays as it is.",
        ))
    }

    /// Where a read leaves what it reads, the whole disc or the clip
    /// stretches the chosen titles play: on the worker that reads it whenever
    /// that worker can make the titles from it, whether it encodes them or
    /// another worker does, else with Scryer, and then why. A title MakeMKV writes as a file of its own is always sent, for no
    /// reason: that file is the title, and nothing is made from it.
    pub(crate) async fn optical_disc_place(
        &self,
        row: &OpticalImport,
        disc_type: OpticalDiscType,
        profile: &TranscodeProfile,
        titles_chosen: bool,
        read: &OpticalRead,
    ) -> AppResult<OpticalPlace> {
        if read.reads_titles() {
            return Ok(OpticalPlace::default());
        }
        // A DVD's title is stretches of sectors only its own files place.
        if disc_type == OpticalDiscType::Dvd {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::DiscFormat));
        }
        // Titles are chosen from a disc Scryer can show.
        if !titles_chosen {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::TitlesNotChosen));
        }
        let connections = &self.services.config.transcode_worker_connections;
        let holds_reads = connections
            .optical_workers()
            .into_iter()
            .filter(|worker| worker.worker_id == row.worker_id)
            .filter_map(|worker| worker.optical)
            .any(|optical| optical.hold_reads);
        if !holds_reads {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::WorkerTooOld));
        }
        let view = self.transcode_worker_view(&row.worker_id).await?;
        // A worker that reads discs may still be given no title: what it held
        // would wait for it, and no other worker can read that.
        let Some(check_in) = view
            .worker
            .check_in
            .as_ref()
            .filter(|_| view.given_jobs_unpaused())
        else {
            return Ok(OpticalPlace::uploaded(
                OpticalUploadReason::WorkerGetsNoJobs,
            ));
        };
        if check_in.scratch_below_floor {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::WorkerLacksRoom));
        }
        if profile.is_remux() {
            if !crate::transcoding::jobs::copies_disc_titles(check_in) {
                return Ok(OpticalPlace::uploaded(
                    OpticalUploadReason::WorkerCannotCopy,
                ));
            }
        } else {
            use crate::transcoding::jobs::HeldTitleWork;
            // Its titles are encoded where the disc is, by that worker, or are
            // copied there and encoded by another: only the title crosses.
            match self.held_title_work(&row.worker_id, check_in, profile)? {
                HeldTitleWork::Encodes | HeldTitleWork::Copies => {}
                HeldTitleWork::Neither => {
                    return Ok(OpticalPlace::uploaded(OpticalUploadReason::ProfileEncodes));
                }
            }
            // It makes each title's file beside what it read.
            let room = read.title_room().is_none_or(|room| {
                free_scratch(&view)
                    .is_none_or(|free| free >= read.total_bytes().saturating_add(room))
            });
            if !room {
                return Ok(OpticalPlace::uploaded(OpticalUploadReason::WorkerLacksRoom));
            }
        }
        // What Scryer has of the disc is not read and sent for nothing.
        if row.disc_is_here() {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::AlreadyStarted));
        }
        if let Some(start) = read
            .start("", &row.id, 1, 0, Utc::now())
            .filter(|start| start.keep.is_some())
            && connections.held_optical_read(&start).await.bytes > 0
        {
            return Ok(OpticalPlace::uploaded(OpticalUploadReason::AlreadyStarted));
        }
        Ok(OpticalPlace::WORKER)
    }

    /// Refuse a read the drive's worker has too little scratch for, when it
    /// reported its free space. What it keeps of earlier reads counts as
    /// free: it makes way for a job that needs the room.
    async fn ensure_worker_scratch(&self, worker_id: &str, disc_bytes: u64) -> AppResult<()> {
        let view = self.transcode_worker_view(worker_id).await?;
        match free_scratch(&view) {
            Some(free) if free < disc_bytes => Err(short(
                refusal::OpticalReason::WorkerScratchInsufficient,
                disc_bytes,
                free,
            )),
            _ => Ok(()),
        }
    }
}

/// The bytes a worker's scratch has for a read, when it reported them. What it
/// keeps of earlier reads makes way.
fn free_scratch(view: &crate::transcoding::workers::TranscodeWorkerView) -> Option<u64> {
    let free = view.worker.check_in.as_ref()?.scratch_free_bytes?;
    Some(free.saturating_add(view.scratch_kept_bytes))
}

impl AppUseCase {
    /// Name the reader the open import `id`'s reads use from now on, alone
    /// and without fallback, or go back to the default order with `None`.
    /// Only while a read could be started (`OPTICAL_IMPORT_NOT_READY`
    /// otherwise). Refuses MakeMKV when the import's worker reports its
    /// registration missing with `OPTICAL_READER_REGISTRATION_REQUIRED`, and
    /// libdvdcss for anything but a DVD on a worker that reports it ready
    /// with `OPTICAL_READER_UNAVAILABLE`.
    pub async fn select_optical_reader(
        &self,
        actor: &User,
        id: &str,
        reader: Option<OpticalReaderKind>,
    ) -> AppResult<OpticalImport> {
        let row = self.optical_import(actor, id).await?;
        if row.state != OpticalImportState::Open {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::ImportEnded,
                "The optical import has already ended.",
            ));
        }
        if !may_choose_reader(&row) {
            return Err(not_ready());
        }
        if reader == Some(OpticalReaderKind::MakeMkv)
            && self.optical_reader_missing_registration(&row.worker_id)
        {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::ReaderRegistrationRequired,
                "The worker has no MakeMKV registration.",
            ));
        }
        if reader == Some(OpticalReaderKind::DvdCss)
            && !self.optical_reads_with_dvdcss(&row.worker_id, row.disc_type)
        {
            return Err(AppError::validation_refused(
                refusal::OpticalReason::ReaderUnavailable,
                "libdvdcss reads DVDs only, on a worker that has it built in.",
            ));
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

    /// The one of `readers` that can be what reads a disc on the worker
    /// `worker_id`: the only one asked for, or the only one of them the
    /// worker says is ready. `None` when it may be either.
    pub(crate) fn optical_only_reader(
        &self,
        worker_id: &str,
        readers: &[OpticalReaderKind],
    ) -> Option<OpticalReaderKind> {
        if let [only] = readers {
            return Some(*only);
        }
        let reported = self.reported_optical_readers(worker_id);
        let mut able = readers.iter().filter(|reader| {
            let kind = super::preflight::checked_in_kind(**reader);
            reported.iter().any(|said| said.ready && said.kind == kind)
        });
        able.next().filter(|_| able.next().is_none()).copied()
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

/// Whether `error` refuses a read of chosen titles of `row` for want of a
/// scan of the disc that a start can wait for: a read finished before is
/// read again only with the scan it had.
fn scan_may_answer(row: &OpticalImport, error: &AppError) -> bool {
    let waits = match row.read_phase {
        OpticalReadPhase::None | OpticalReadPhase::Failed | OpticalReadPhase::Paused => true,
        OpticalReadPhase::Navigating
        | OpticalReadPhase::NavigationFailed
        | OpticalReadPhase::Queued
        | OpticalReadPhase::Reading
        | OpticalReadPhase::HeldForDisc
        | OpticalReadPhase::WaitingForWorker
        | OpticalReadPhase::Ready => false,
    };
    waits
        && error.reason().and_then(refusal::OpticalReason::parse)
            == Some(refusal::OpticalReason::TitleScanRequired)
}

/// Whether a chosen title's file has yet to come from the disc, or came
/// from a read the operator has not accepted.
fn needs_the_disc(title: &DiscImportTitle) -> bool {
    match title.state {
        DiscImportTitleState::Pending => true,
        DiscImportTitleState::Held => title.reason_code.as_deref().is_some_and(|code| {
            refusal::OpticalReason::parse(code)
                .is_some_and(|reason| refusal::FILE_HOLD_REASONS.contains(&reason))
                || OpticalTitleReason::parse(code).is_some()
                || refusal::CopyLost::parse(code).is_some()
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

/// Whether `reader` can read chosen titles alone.
pub(super) fn reads_titles_alone(reader: OpticalReaderKind) -> bool {
    match reader {
        OpticalReaderKind::DvdCss | OpticalReaderKind::FreeMkv => false,
        OpticalReaderKind::MakeMkv => true,
    }
}

/// libdvdcss first when `with_dvdcss`, which holds only for a DVD on a worker
/// that has it; then FreeMKV, then MakeMKV when fallback is on.
pub(crate) fn default_readers(with_dvdcss: bool, auto_fallback: bool) -> Vec<OpticalReaderKind> {
    [
        (OpticalReaderKind::DvdCss, with_dvdcss),
        (OpticalReaderKind::FreeMkv, true),
        (OpticalReaderKind::MakeMkv, auto_fallback),
    ]
    .into_iter()
    .filter_map(|(reader, used)| used.then_some(reader))
    .collect()
}

/// The disc's listing, and the bytes its titles copied from the read need:
/// the selected titles', or the largest title's when none is selected.
#[cfg(feature = "runtime-media-analysis")]
fn listing_and_titles_bytes(
    scratch: &std::path::Path,
    id: &str,
    selected: &[String],
) -> Result<(folder::Listing, u64), refusal::OpticalReason> {
    let (listing, disc) = super::titles::probe_stored_titles_blocking(
        scratch,
        id,
        selected.iter().map(String::as_str),
    )?;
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
) -> Result<(folder::Listing, u64), refusal::OpticalReason> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let bytes = listing.stream_bytes();
    Ok((listing, bytes))
}

pub(super) fn not_ready() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::ImportNotReady,
        "The disc is not inspected, or its read has already started.",
    )
}

fn short(reason: refusal::OpticalReason, required: u64, available: u64) -> AppError {
    AppError::validation_refused_with_facts(
        reason,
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

    #[test]
    fn the_default_order_is_libdvdcss_freemkv_makemkv() {
        use OpticalReaderKind::{DvdCss, FreeMkv, MakeMkv};
        assert_eq!(default_readers(false, true), [FreeMkv, MakeMkv]);
        assert_eq!(default_readers(false, false), [FreeMkv]);
        assert_eq!(default_readers(true, true), [DvdCss, FreeMkv, MakeMkv]);
        assert_eq!(default_readers(true, false), [DvdCss, FreeMkv]);
    }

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
