//! Verify a joined transcode, then place it as the title's file.
//!
//! The joined file goes through the import's own checks (mediaprobe analysis
//! and the import gate), and is placed through the import's verified copy,
//! ownership guard and validation. What happens to the original is the
//! operator's choice on the quality profile, and only an explicit *delete*
//! removes it: then the transcode replaces it exactly as an upgrade replaces
//! a file, so the original goes the way any replaced file goes (into the
//! recycle bin when it is on). Every other case keeps the original, and a
//! failure at any step leaves it as it was.

use std::path::{Path, PathBuf};

use chrono::Utc;

use super::refusal::TranscodeJobReason;
use super::{TranscodeJob, refusal};
use crate::disk::{Disk, EntryKind, Open, PathReading};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::transcode_profiles::TranscodeOriginal;
use crate::transcode_profiles::refusal::TranscodeProfileReason;
use crate::types::TitleMediaFile;
use crate::{AppError, AppUseCase, RefusalFact};

/// What placement needs of a job: the original it was made from and the
/// joined file in scratch.
#[derive(Debug, Clone)]
pub(crate) struct PlacementRequest {
    pub job_id: String,
    pub media_file_id: String,
    pub title_id: String,
    pub episode_id: Option<String>,
    pub profile_id: String,
    pub profile_revision: i64,
    pub executor: String,
    /// The job's run the joined file came from.
    pub run: u32,
    pub source_path: String,
    pub source_size: u64,
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    /// BLAKE3 of the joined file, hex.
    pub output_blake3: Option<String>,
    /// Whether the job re-encodes the video: only such a transcode exists to
    /// make the file smaller. One that only adds or converts audio is
    /// larger by design and is never refused for its size.
    pub shrinks: bool,
    /// The Dolby Vision profile the output must have: the job encodes the
    /// video and carries the source's Dolby Vision.
    pub dolby_vision_profile: Option<u8>,
    /// Whether the job encodes the video with an Expert profile's own
    /// arguments: its output must still be AV1 or HEVC in Matroska.
    pub expert_video: bool,
    pub started_at: Option<chrono::DateTime<Utc>>,
    /// The keep or delete choice the job itself carries for its original:
    /// a lifecycle rule's, written when the job was queued. `None` leaves
    /// the choice to the quality profile the original is kept for.
    pub original: Option<TranscodeOriginal>,
    /// The quality profile that queued the job, for a job its transcode
    /// choice queued. Its delete holds only while that profile still says
    /// delete for this transcode profile when the file is placed.
    pub quality_profile_id: Option<String>,
}

impl PlacementRequest {
    pub(crate) fn of(job: &TranscodeJob) -> Self {
        Self {
            job_id: job.id.clone(),
            media_file_id: job.subject.media_file_id().unwrap_or_default().to_string(),
            title_id: job.title_id.clone(),
            episode_id: job.episode_id.clone(),
            profile_id: job.profile_id.clone(),
            profile_revision: job.profile_revision,
            executor: job.executor.as_str().to_string(),
            run: job.run,
            source_path: job.source_path.clone(),
            source_size: job.source_size,
            output_path: job.output_path.clone(),
            output_size: job.output_size,
            output_blake3: job.output_blake3.clone(),
            shrinks: job.plan.video.is_some(),
            dolby_vision_profile: expected_dolby_vision(job),
            expert_video: job
                .plan
                .video
                .as_ref()
                .is_some_and(|video| video.expert.is_some()),
            started_at: job.started_at,
            original: job.original,
            quality_profile_id: (job.started_by == crate::JobTriggerSource::QualityProfile)
                .then(|| job.started_by_ref_id.clone())
                .flatten(),
        }
    }
}

/// A placed transcode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlacedTranscode {
    pub media_file_id: String,
    pub original_removed: bool,
}

impl PlacedTranscode {
    /// The facts a placed job keeps.
    pub(crate) fn facts(&self) -> Vec<RefusalFact> {
        vec![
            RefusalFact::new(refusal::PLACED_MEDIA_FILE_FACT, self.media_file_id.clone()),
            RefusalFact::new(
                refusal::ORIGINAL_FACT,
                if self.original_removed {
                    refusal::TranscodeOriginalOutcome::Removed
                } else {
                    refusal::TranscodeOriginalOutcome::Kept
                }
                .code(),
            ),
        ]
    }
}

/// Why a transcode was not placed. The original is untouched.
#[derive(Debug)]
pub(crate) struct PlacementFailure {
    pub code: refusal::TranscodeJobReason,
    pub facts: Vec<RefusalFact>,
    pub detail: Option<String>,
    pub message: &'static str,
    /// `Some` when the failure is not a verdict about the file and may pass:
    /// the job keeps its joined file and tries again.
    pub retry: Option<PlacementRetry>,
}

/// A placement failure that may pass: a store, a library volume or share
/// that failed for now, or a setting the operator can fix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PlacementRetry {
    /// The code of what failed, when it gave one: a disk, import or store
    /// reason, or this area's own.
    pub cause: Option<String>,
    /// Whether what failed said the volume is out of space.
    pub out_of_space: bool,
}

impl PlacementRetry {
    fn of(cause: Option<&str>) -> Self {
        Self {
            out_of_space: cause.is_some_and(|cause| {
                cause == crate::error_reasons::import::DISK_FULL
                    || cause == scryer_disk::reason::DISK_NO_SPACE
            }),
            cause: cause.map(str::to_string),
        }
    }
}

/// Whether an error from a step of placement may pass when tried again:
/// a store or a volume that failed for now. A refusal, a missing record or
/// any other answer is a verdict.
pub(crate) fn placement_error_may_pass(error: &AppError) -> bool {
    matches!(
        error,
        AppError::Repository(_)
            | AppError::RepositoryFailure { .. }
            | AppError::RepositoryFailed { .. }
            | AppError::RepositoryFailedWithFacts { .. }
            | AppError::TemporaryUnavailable { .. }
            | AppError::LocationOperationBusy(_)
    )
}

impl PlacementFailure {
    pub(crate) fn new(code: refusal::TranscodeJobReason, message: &'static str) -> Self {
        Self {
            code,
            facts: Vec::new(),
            detail: None,
            message,
            retry: None,
        }
    }

    pub(crate) fn with_detail(mut self, detail: impl std::fmt::Display) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    /// Tried again later, with `cause` as what failed.
    fn retried(mut self, cause: Option<&str>) -> Self {
        self.retry = Some(PlacementRetry::of(cause));
        self
    }

    /// A step of placement failed with `error`: tried again when the error
    /// may pass, a verdict otherwise.
    pub(crate) fn placement(error: AppError) -> Self {
        let failure = Self::new(
            TranscodeJobReason::PlacementFailed,
            "the verified transcode could not be placed; the original was left as it was",
        );
        let failure = if placement_error_may_pass(&error) {
            failure.retried(error.reason())
        } else {
            failure
        };
        failure.with_detail(error)
    }
}

/// The name a transcode is placed under, in its original's folder. A
/// transcode that replaces its original takes the original's stem with the
/// Matroska extension, never a name the naming template renders. One kept
/// beside it takes the original's stem and the kept-transcode mark
/// (`<stem>.enc.mkv`); with the renamer on, the renamer then names it from
/// its own facts and keeps the mark. [`kept_destination`] chooses among the
/// numbered names when another kept encode of the same original holds this
/// one.
pub(crate) fn transcode_destination(original_path: &Path, replaces_original: bool) -> PathBuf {
    if replaces_original {
        let stem = original_path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        original_path.with_file_name(format!("{stem}.mkv"))
    } else {
        kept_transcode_path(original_path, 1)
    }
}

/// How many names a kept encode of one original may take: `<stem>.enc.mkv`,
/// then `<stem>.2.enc.mkv` up to this number.
pub(crate) const KEPT_TRANSCODE_NAMES: u32 = 5;

/// The `number`th name a kept encode of the original at `original_path`
/// may take: `<stem>.enc.mkv` for the first, `<stem>.<number>.enc.mkv`
/// after it.
pub(crate) fn kept_transcode_path(original_path: &Path, number: u32) -> PathBuf {
    let stem = original_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mark = crate::library::rename::KEPT_TRANSCODE_MARK;
    let name = if number <= 1 {
        format!("{stem}.{mark}.mkv")
    } else {
        format!("{stem}.{number}.{mark}.mkv")
    };
    original_path.with_file_name(name)
}

/// Where the job's encode of `original` is kept: the first of the kept
/// names that is free or already holds this job's own output, passing over
/// names held by another encode kept beside the same original. Any other
/// file at a name refuses the placement there with
/// [`refusal::DESTINATION_TAKEN`]; nothing is overwritten. The names are
/// tried in one order, so a run that stopped after placing its output finds
/// it again by its size and BLAKE3 instead of writing another.
///
/// Probes: one per name tried, and one catalog read for each name another
/// file holds.
async fn kept_destination(
    app: &AppUseCase,
    job: &PlacementRequest,
    original: &TitleMediaFile,
) -> Result<PathBuf, PlacementFailure> {
    let original_path = stored_path_to_path_buf(&original.file_path);
    let mut last = transcode_destination(&original_path, false);
    for number in 1..=KEPT_TRANSCODE_NAMES {
        let dest = kept_transcode_path(&original_path, number);
        match destination_holds(&dest, job).await? {
            Destination::Free | Destination::ThisTranscode => return Ok(dest),
            Destination::AnotherFile => {}
        }
        if !kept_beside_same_original(app, &dest, original).await? {
            return Err(destination_taken(&dest));
        }
        last = dest;
    }
    Err(destination_taken(&last))
}

/// Whether the file at `dest` is catalogued as another encode kept beside
/// `original`.
async fn kept_beside_same_original(
    app: &AppUseCase,
    dest: &Path,
    original: &TitleMediaFile,
) -> Result<bool, PlacementFailure> {
    let row = app
        .services
        .library
        .media_files
        .get_media_file_by_path(&path_to_stored_string(dest))
        .await
        .map_err(PlacementFailure::placement)?;
    Ok(row.is_some_and(|row| {
        row.title_id == original.title_id
            && row.source.as_deref().is_some_and(|source| {
                source.kind == crate::MediaFileSourceKind::KeptTranscode
                    && source.file_path == original.file_path
            })
    }))
}

/// What the quality profile the original is kept for chose for originals of
/// transcodes made with this job's profile: `None` when it names another
/// transcode profile or none. A row that holds no readable choice refuses
/// placement; it is never read as keep.
async fn quality_profile_original_choice(
    app: &AppUseCase,
    quality_profile_id: &str,
    job: &PlacementRequest,
) -> Result<Option<TranscodeOriginal>, PlacementFailure> {
    let choices = app
        .services
        .config
        .transcode_profiles
        .list_quality_profile_transcodings()
        .await
        .map_err(|error| {
            if error
                .validation_reason()
                .and_then(TranscodeProfileReason::from_code)
                == Some(TranscodeProfileReason::OriginalNotChosen)
            {
                PlacementFailure::new(
                    TranscodeJobReason::OriginalNotChosen,
                    "the quality profile has no keep or delete choice for the original; the original was left as it was",
                )
                .retried(Some(refusal::ORIGINAL_NOT_CHOSEN))
                .with_detail(error)
            } else {
                PlacementFailure::placement(error)
            }
        })?;
    Ok(choices
        .into_iter()
        .find(|choice| {
            choice.quality_profile_id == quality_profile_id
                && choice.transcode_profile_id == job.profile_id
        })
        .map(|choice| choice.original))
}

/// Whether placing a transcode removes its original, from what whoever asked
/// for the transcode chose for it. Only an explicit *delete* removes it; with
/// no choice (nobody asked for this profile's originals to go) it is kept.
pub(crate) fn removes_original(choice: Option<TranscodeOriginal>) -> bool {
    choice == Some(TranscodeOriginal::Delete)
}

/// The original the job was made from, as it is now: the same row, at the
/// same path, with the same size as when the job was queued.
async fn unchanged_original(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<TitleMediaFile, PlacementFailure> {
    let original = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&job.media_file_id)
        .await
        .map_err(PlacementFailure::placement)?
        .filter(|file| file.file_path == job.source_path)
        .ok_or_else(|| {
            PlacementFailure::new(
                TranscodeJobReason::SourceMoved,
                "the original was replaced, moved or deleted before its transcode was placed",
            )
        })?;
    if u64::try_from(original.size_bytes).ok() != Some(job.source_size) {
        let mut failure = PlacementFailure::new(
            TranscodeJobReason::SourceChanged,
            "the original changed before its transcode was placed",
        );
        failure.facts = vec![
            RefusalFact::new(refusal::EXPECTED_SIZE_FACT, job.source_size.to_string()),
            RefusalFact::new(refusal::FOUND_SIZE_FACT, original.size_bytes.to_string()),
        ];
        return Err(failure);
    }
    Ok(original)
}

/// Where a placement stands before anything is read or written for it: an
/// earlier run already placed the file, or it is still to place.
#[allow(clippy::large_enum_variant)]
enum PlacementStart {
    Placed(PlacedTranscode),
    ToPlace(ToPlace),
}

/// What placing a transcode that is not in the library yet goes on with.
struct ToPlace {
    output: PathBuf,
    output_size: u64,
    original: TitleMediaFile,
    title: scryer_domain::Title,
    quality_profile: crate::QualityProfile,
    remove: bool,
}

/// Whether an earlier run of this job already placed its file and stopped
/// before the job was stored as placed. Only the catalog and the
/// destination's bytes are read: no media file is parsed and nothing is
/// copied. `Ok(None)` and every failure mean it was not found placed.
pub(crate) async fn earlier_run_placed(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<Option<PlacedTranscode>, PlacementFailure> {
    Ok(match placement_start(app, job).await? {
        PlacementStart::Placed(placed) => Some(placed),
        PlacementStart::ToPlace(_) => None,
    })
}

/// The checks placement makes before it reads the joined file: the output
/// is recorded and worth placing, the original is unchanged, and the
/// original's choice. A run that already placed the file is found here.
async fn placement_start(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<PlacementStart, PlacementFailure> {
    let output = job
        .output_path
        .as_deref()
        .map(PathBuf::from)
        .ok_or_else(|| {
            PlacementFailure::new(
                TranscodeJobReason::PlacementFailed,
                "the transcode has no joined file to place",
            )
        })?;
    let output_size = job.output_size.ok_or_else(|| {
        PlacementFailure::new(
            TranscodeJobReason::PlacementFailed,
            "the transcode's joined file has no recorded size",
        )
    })?;
    if job.shrinks && output_size >= job.source_size {
        let mut failure = PlacementFailure::new(
            TranscodeJobReason::NotWorthEncoding,
            "the transcode is not smaller than its original, so it was kept out of the library",
        );
        failure.facts = vec![
            RefusalFact::new(refusal::EXPECTED_SIZE_FACT, job.source_size.to_string()),
            RefusalFact::new(refusal::FOUND_SIZE_FACT, output_size.to_string()),
        ];
        return Err(failure);
    }

    let original = match unchanged_original(app, job).await {
        Ok(original) => original,
        // A run that replaced the original and stopped before the job was
        // stored as placed finds its own file where the original was.
        Err(failure) => match already_replaced_original(app, job).await? {
            Some(placed) => return Ok(PlacementStart::Placed(placed)),
            None => return Err(failure),
        },
    };
    let (title, quality_profile, remove) = placement_choice(app, job, &original).await?;
    // A run that placed this file beside its original and stopped before the
    // job was stored as placed: finish it without probing or copying again.
    if !remove && let Some(placed) = already_kept_transcode(app, job, &title, &original).await? {
        return Ok(PlacementStart::Placed(placed));
    }
    Ok(PlacementStart::ToPlace(ToPlace {
        output,
        output_size,
        original,
        title,
        quality_profile,
        remove,
    }))
}

/// The title, the quality profile the original is kept for, and whether
/// placing the transcode removes the original. The job's own choice wins: a
/// person or rule that queued it chose keep or replace explicitly.
/// Otherwise the quality profile's choice applies.
async fn placement_choice(
    app: &AppUseCase,
    job: &PlacementRequest,
    original: &TitleMediaFile,
) -> Result<(scryer_domain::Title, crate::QualityProfile, bool), PlacementFailure> {
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&job.title_id)
        .await
        .map_err(PlacementFailure::placement)?
        .ok_or_else(|| {
            PlacementFailure::new(
                TranscodeJobReason::SourceMoved,
                "the title the transcode belongs to no longer exists",
            )
        })?;
    let quality_profile = app
        .resolve_quality_profile_for_kept_file(&title, &original.profile_slot)
        .await
        .map_err(PlacementFailure::placement)?;
    let choice = match (job.original, job.quality_profile_id.as_deref()) {
        // A quality profile's delete stands only while that profile still
        // says delete: a keep chosen after the job was queued keeps the
        // original.
        (Some(TranscodeOriginal::Delete), Some(queued_by)) => {
            match quality_profile_original_choice(app, queued_by, job).await? {
                Some(TranscodeOriginal::Delete) => Some(TranscodeOriginal::Delete),
                _ => Some(TranscodeOriginal::Keep),
            }
        }
        (Some(choice), _) => Some(choice),
        (None, _) => quality_profile_original_choice(app, &quality_profile.id, job).await?,
    };
    Ok((title, quality_profile, removes_original(choice)))
}

/// The refusal for a job whose transcode would be placed where another file
/// already is, checked before anything is encoded: when the job is queued
/// and before its first run. With no output yet, any file there is another
/// file. `None` when the place is free, the transcode takes its original's
/// own path, or the check could not be made; placement checks again.
pub(crate) async fn destination_taken_before_encode(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Option<PlacementFailure> {
    let original = unchanged_original(app, job).await.ok()?;
    let remove = match (job.original, job.quality_profile_id.as_deref()) {
        (Some(choice), None) => removes_original(Some(choice)),
        _ => match placement_choice(app, job, &original).await {
            Ok((_, _, remove)) => remove,
            Err(failure) => {
                tracing::debug!(job_id = %job.job_id, reason = failure.code.code(), "the transcode's destination is checked at placement");
                return None;
            }
        },
    };
    destination_taken_for(app, job, &original, remove).await
}

/// [`destination_taken_before_encode`] for an original already read and a
/// choice already made: one probe of the destination, more only where
/// another encode kept beside the same original holds a kept name.
pub(crate) async fn destination_taken_for(
    app: &AppUseCase,
    job: &PlacementRequest,
    original: &TitleMediaFile,
    remove: bool,
) -> Option<PlacementFailure> {
    let original_path = stored_path_to_path_buf(&original.file_path);
    let before_output = PlacementRequest {
        output_size: None,
        output_blake3: None,
        ..job.clone()
    };
    let checked = if remove {
        let dest = transcode_destination(&original_path, true);
        if dest == original_path {
            return None;
        }
        match destination_holds(&dest, &before_output).await {
            Ok(Destination::AnotherFile) => Err(destination_taken(&dest)),
            Ok(_) => Ok(()),
            Err(failure) => Err(failure),
        }
    } else {
        kept_destination(app, &before_output, original)
            .await
            .map(|_| ())
    };
    match checked {
        Ok(()) => None,
        Err(failure) if failure.code == TranscodeJobReason::DestinationTaken => Some(failure),
        Err(failure) => {
            tracing::debug!(job_id = %job.job_id, detail = ?failure.detail, "the transcode's destination is checked at placement");
            None
        }
    }
}

fn destination_taken(dest: &Path) -> PlacementFailure {
    let mut failure = PlacementFailure::new(
        TranscodeJobReason::DestinationTaken,
        "another file is where the transcode would be placed; nothing was overwritten and the original was left as it was",
    );
    failure.facts = vec![RefusalFact::new(
        refusal::DESTINATION_FACT,
        path_to_stored_string(dest),
    )];
    failure
}

/// Verify the job's joined output and place it. On success the output is in
/// the library and, only when the operator chose *delete*, the original went
/// the way a replaced file goes. On failure the original is untouched; the
/// joined output stays in scratch for the caller to remove with the job.
pub(crate) async fn place_transcode_output(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<PlacedTranscode, PlacementFailure> {
    let ToPlace {
        output,
        output_size,
        original,
        title,
        quality_profile,
        remove,
    } = match placement_start(app, job).await? {
        PlacementStart::Placed(placed) => return Ok(placed),
        PlacementStart::ToPlace(to_place) => to_place,
    };

    // The import's own checks: mediaprobe reads the file, and the gate judges
    // it for this title and quality profile exactly as an imported file.
    let original_path = stored_path_to_path_buf(&original.file_path);
    let release_name = original.scene_name.clone().unwrap_or_else(|| {
        original_path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    let parsed = crate::release_parser::parse_release_metadata(&release_name);
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&title.id);
    let mut prepared = crate::post_download_gate::prepare_import_candidate(
        app,
        &title,
        &parsed,
        &quality_profile,
        &output,
        i64::try_from(output_size).unwrap_or(i64::MAX),
        false,
        None,
        false,
        crate::post_download_gate::RuntimeSampleValidation::transcode_output(
            original.duration_seconds,
        ),
        None,
        &bad_files,
        &original.profile_slot,
    )
    .await
    .map_err(|rejection| {
        let mut failure = PlacementFailure::new(
            TranscodeJobReason::OutputRejected,
            "the transcode failed verification, so it was kept out of the library",
        )
        .with_detail(&rejection.message);
        failure.facts = vec![RefusalFact::new(
            refusal::IMPORT_REASON_FACT,
            rejection.recycle_reason,
        )];
        failure
    })?;
    verify_against_original(&original, &prepared)?;
    expert_output_kept(
        job.expert_video,
        prepared
            .accepted
            .analysis
            .as_ref()
            .map(|analysis| &analysis.details),
    )?;
    dolby_vision_kept(
        job.dolby_vision_profile,
        prepared
            .accepted
            .analysis
            .as_ref()
            .and_then(|analysis| analysis.dovi_profile),
    )?;

    // Every episode the original serves now, so a multi-episode file keeps
    // all of its links and an episode unlinked while the job was open stays
    // unlinked.
    let target_episode_ids = app
        .services
        .library
        .media_files
        .score_evaluation_episode_ids(&original)
        .await
        .map_err(PlacementFailure::placement)?;
    if job.episode_id.is_some() && target_episode_ids.is_empty() {
        return Err(PlacementFailure::new(
            TranscodeJobReason::EpisodeUnlinked,
            "the file is no longer linked to any episode, so its transcode was not placed; the original was left as it was",
        ));
    }
    let recycle_context = crate::upgrade::resolve_old_file_recycle_context(app, &title, &original)
        .await
        .map_err(PlacementFailure::placement)?;
    let media_root = Some(recycle_context.media_root.as_str());
    // An earlier run that placed this very file and stopped before the job
    // was stored as placed finds it at its name: the import finds it already
    // present (and its row, when that was written) and finishes what that
    // run began, removing only what that run would have removed.
    let dest = if remove {
        let dest = transcode_destination(&original_path, true);
        if dest != original_path && destination_holds(&dest, job).await? == Destination::AnotherFile
        {
            return Err(destination_taken(&dest));
        }
        dest
    } else {
        kept_destination(app, job, &original).await?
    };
    // What the transcode was made from, and with: written on the new row by
    // the placement itself, before the row replaces or sits beside the
    // original, so a placed file is never without it.
    let record = placed_transcode_record(app, job).await;
    prepared.produced_from = Some(crate::MediaFileSource::transcode_of(
        &original,
        "",
        job,
        !remove,
        Utc::now(),
        record,
    ));
    // A transcode that replaces a linked film's file follows into the paired
    // title only over a proven hard link of that file, proven here while
    // the original is still in place.
    if remove {
        prepared.paired_link_proof =
            crate::import_workflow::film_link::prove_paired_link(app, &title, &original).await;
    }
    let scoring_log = format!("transcode of {}", original.id);
    let new_file_id = if remove {
        let actor = scryer_domain::User::system_execution_actor();
        let score = original.acquisition_score.unwrap_or(0);
        let result = crate::upgrade::execute_upgrade(
            app,
            &actor,
            &job.job_id,
            &title,
            &original,
            &original.profile_slot,
            &output,
            &dest,
            &prepared,
            original.quality_label.as_deref(),
            score,
            score,
            Some(scoring_log),
            &target_episode_ids,
            // The encode replaces its original alone.
            &[],
            media_root,
            media_root,
            &recycle_context.recycle_config,
            scryer_domain::ImportMode::HardlinkOrCopy,
            None,
            None,
            &bad_files,
        )
        .await
        .map_err(PlacementFailure::placement)?;
        match result {
            crate::upgrade::UpgradeResult::Upgraded(outcome) => {
                let new_file_id = outcome.new_file_id.clone();
                if let Err(error) =
                    crate::upgrade::finalize_upgrade_source_cleanup(app, &outcome, None).await
                {
                    tracing::warn!(job_id = %job.job_id, error = %error, "could not finish a placed transcode's source cleanup");
                }
                new_file_id
            }
            crate::upgrade::UpgradeResult::Rejected(rejection) => {
                let mut failure = PlacementFailure::new(
                    TranscodeJobReason::OutputRejected,
                    "the transcode was refused as the original's replacement; the original was left as it was",
                )
                .with_detail(&rejection.message);
                failure.facts = vec![RefusalFact::new(
                    refusal::IMPORT_REASON_FACT,
                    rejection.recycle_reason,
                )];
                return Err(failure);
            }
        }
    } else {
        crate::upgrade::place_beside_original(
            app,
            &job.job_id,
            &title,
            &original,
            &output,
            &dest,
            &prepared,
            &target_episode_ids,
            media_root,
            &scoring_log,
        )
        .await
        .map_err(PlacementFailure::placement)?
        .new_file_id
    };

    if !remove {
        name_kept_transcode(app, job, &title, &new_file_id).await;
    }
    tracing::info!(
        job_id = %job.job_id,
        media_file_id = %new_file_id,
        destination = %path_to_stored_string(&dest),
        original_removed = remove,
        "placed a transcode in the library"
    );
    Ok(PlacedTranscode {
        media_file_id: new_file_id,
        original_removed: remove,
    })
}

/// The job's transcode record to keep beside the placed file's source row:
/// only the record of the run that made the joined file. A record of any
/// other run, or one that cannot be read, is logged and nothing is kept; the
/// file is placed either way.
async fn placed_transcode_record(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Option<crate::transcoding::record::TranscodeRecord> {
    let job_id = job.job_id.as_str();
    match app.services.config.transcode_jobs.record(job_id).await {
        // The run is over by placement: a report not in hand will not come.
        Ok(Some(record)) if record.run == job.run => Some(record.ended()),
        Ok(Some(record)) => {
            tracing::warn!(
                job_id,
                record_run = record.run,
                run = job.run,
                "a placed transcode's record is of another run; none is kept"
            );
            None
        }
        Ok(None) => None,
        Err(error) => {
            tracing::warn!(job_id, error = %error, "could not read a placed transcode's record");
            None
        }
    }
}

/// What sits where a transcode would be placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Destination {
    Free,
    /// The job's own joined file, byte for byte.
    ThisTranscode,
    AnotherFile,
}

/// Whether `dest` is free, holds this job's joined file (same size and
/// BLAKE3 as the join recorded), or holds something else. One probe of the
/// path; the file is read only when its size matches.
async fn destination_holds(
    dest: &Path,
    job: &PlacementRequest,
) -> Result<Destination, PlacementFailure> {
    let dest = dest.to_path_buf();
    let size = job.output_size;
    let blake3 = job.output_blake3.clone();
    let unread = |cause: Option<&str>, error: &dyn std::fmt::Display| {
        PlacementFailure::new(
            TranscodeJobReason::PlacementFailed,
            "the place for the transcode could not be checked; the original was left as it was",
        )
        .retried(cause)
        .with_detail(error)
    };
    let read = tokio::task::spawn_blocking(
        move || -> std::io::Result<Result<Destination, &'static str>> {
            let disk = Disk::process();
            // Asked of the disk itself: the answer decides a placement.
            let reading = disk.uncached_blocking(&dest);
            if matches!(reading, PathReading::Missing { .. }) {
                return Ok(Ok(Destination::Free));
            }
            if let Some(reason) = reading.unknown_reason() {
                return Ok(Err(reading.unreachable_cause().unwrap_or(reason)));
            }
            let (Some(size), Some(blake3)) = (size, blake3) else {
                return Ok(Ok(Destination::AnotherFile));
            };
            if !reading.is(EntryKind::File) || reading.size() != Some(size) {
                return Ok(Ok(Destination::AnotherFile));
            }
            let mut hasher = blake3::Hasher::new();
            let file = match disk.open_blocking(&dest, Open::read().sequentially()) {
                Ok(file) => file,
                Err(error) => return Ok(Err(error.reason())),
            };
            hasher.update_reader(file)?;
            Ok(Ok(if hasher.finalize().to_hex().as_str() == blake3 {
                Destination::ThisTranscode
            } else {
                Destination::AnotherFile
            }))
        },
    )
    .await;
    match read {
        Ok(Ok(Ok(destination))) => Ok(destination),
        Ok(Ok(Err(cause))) => Err(unread(Some(cause), &cause)),
        Ok(Err(error)) => Err(unread(None, &error)),
        Err(error) => Err(unread(None, &error)),
    }
}

/// A run that replaced the original (the delete choice) and stopped before
/// the job was stored as placed: the original's row is gone or changed, and
/// the replacement's path holds this job's file with its row.
async fn already_replaced_original(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<Option<PlacedTranscode>, PlacementFailure> {
    let dest = transcode_destination(&stored_path_to_path_buf(&job.source_path), true);
    let Some(row) = app
        .services
        .library
        .media_files
        .get_media_file_by_path(&path_to_stored_string(&dest))
        .await
        .map_err(PlacementFailure::placement)?
        .filter(|row| row.title_id == job.title_id)
    else {
        return Ok(None);
    };
    if destination_holds(&dest, job).await? != Destination::ThisTranscode {
        return Ok(None);
    }
    tracing::info!(job_id = %job.job_id, media_file_id = %row.id, "a transcode an earlier run placed in its original's stead was found in the library");
    Ok(Some(PlacedTranscode {
        media_file_id: row.id,
        original_removed: true,
    }))
}

/// A run that placed this job's file beside its original (the keep choice)
/// and stopped before the job was stored as placed: one of the title's files
/// is recorded as a kept transcode of this original and holds this job's
/// bytes, wherever the renamer has since put it.
async fn already_kept_transcode(
    app: &AppUseCase,
    job: &PlacementRequest,
    title: &scryer_domain::Title,
    original: &TitleMediaFile,
) -> Result<Option<PlacedTranscode>, PlacementFailure> {
    let Some(size_bytes) = job.output_size.and_then(|size| i64::try_from(size).ok()) else {
        return Ok(None);
    };
    let files = app
        .services
        .library
        .media_files
        .list_media_files_produced_from(
            &title.id,
            crate::MediaFileSourceKind::KeptTranscode,
            &original.file_path,
            size_bytes,
        )
        .await
        .map_err(PlacementFailure::placement)?;
    for (file_id, file_path) in files {
        if destination_holds(&stored_path_to_path_buf(&file_path), job).await?
            == Destination::ThisTranscode
        {
            tracing::info!(job_id = %job.job_id, media_file_id = %file_id, "a transcode an earlier run placed beside its original was found in the library");
            name_kept_transcode(app, job, title, &file_id).await;
            return Ok(Some(PlacedTranscode {
                media_file_id: file_id,
                original_removed: false,
            }));
        }
    }
    Ok(None)
}

/// With the renamer on for the title's facet, give a kept transcode the name
/// the renamer renders from its own facts, through the renamer, keeping the
/// kept-transcode mark. A file the renamer does not name, or a rename that is
/// refused or fails, leaves it at the kept name it was placed under; it is placed
/// either way.
async fn name_kept_transcode(
    app: &AppUseCase,
    job: &PlacementRequest,
    title: &scryer_domain::Title,
    file_id: &str,
) {
    match app.resolve_rename_enabled(&title.facet).await {
        Ok(true) => {}
        Ok(false) => return,
        Err(error) => {
            tracing::warn!(job_id = %job.job_id, error = %error, "could not read whether the renamer is on; the kept transcode keeps its original's stem");
            return;
        }
    }
    let actor = scryer_domain::User::system_execution_actor();
    match app
        .rename_file_moved_to_quality_profile(&actor, title, file_id)
        .await
    {
        Ok(crate::library::rename::ReassignedFileRename::Placed { file_path, .. }) => {
            tracing::info!(job_id = %job.job_id, media_file_id = %file_id, path = %file_path, "named a kept transcode by the title's naming template");
        }
        Ok(outcome) => {
            tracing::warn!(job_id = %job.job_id, media_file_id = %file_id, outcome = ?outcome, "the renamer did not name the kept transcode; it keeps its original's stem");
        }
        Err(error) => {
            tracing::warn!(job_id = %job.job_id, media_file_id = %file_id, error = %error, "could not name the kept transcode; it keeps its original's stem");
        }
    }
}

/// The Dolby Vision profile a job's output must have: the one the encode
/// that carries the source's writes.
pub(crate) fn expected_dolby_vision(job: &TranscodeJob) -> Option<u8> {
    job.plan
        .video
        .as_ref()
        .and_then(super::plan::PlannedVideo::dolby_vision_profile)
}

/// Fails an output that was to carry Dolby Vision `expected` and has
/// none, as `found` from its analysis, or another profile.
pub(crate) fn dolby_vision_kept(
    expected: Option<u8>,
    found: Option<u8>,
) -> Result<(), PlacementFailure> {
    let Some(expected) = expected else {
        return Ok(());
    };
    if found == Some(expected) {
        return Ok(());
    }
    let mut failure = PlacementFailure::new(
        TranscodeJobReason::DolbyVisionLost,
        "the transcode lost the source's Dolby Vision, so it was kept out of the library",
    );
    failure.facts.push(RefusalFact::new(
        refusal::EXPECTED_DOVI_PROFILE_FACT,
        expected.to_string(),
    ));
    if let Some(found) = found {
        failure.facts.push(RefusalFact::new(
            refusal::DOVI_PROFILE_FACT,
            found.to_string(),
        ));
    }
    Err(failure)
}

/// Fails an Expert encode's output that mediaprobe does not read as AV1,
/// HEVC or H.264 video in Matroska: the operator's arguments chose the encode, and
/// the library takes only what a transcode is for.
pub(crate) fn expert_output_kept(
    expert_video: bool,
    output: Option<&scryer_media_types::AnalysisDetails>,
) -> Result<(), PlacementFailure> {
    use scryer_media_types::{Codec, StreamKind};
    if !expert_video {
        return Ok(());
    }
    let container = output.and_then(|output| output.container_format.as_deref());
    let codec = output.and_then(|output| {
        output
            .selected_video()
            .or_else(|| {
                output
                    .streams
                    .iter()
                    .find(|stream| stream.kind == StreamKind::Video)
            })
            .and_then(|stream| stream.codec.as_ref())
    });
    let matroska = container.and_then(super::plan::PlannedSourceFormat::from_container)
        == Some(super::plan::PlannedSourceFormat::Matroska);
    if matroska && matches!(codec, Some(Codec::Av1 | Codec::Hevc | Codec::H264)) {
        return Ok(());
    }
    let mut failure = PlacementFailure::new(
        TranscodeJobReason::ExpertOutputFormat,
        "the Expert encode did not make AV1, HEVC or H.264 video in Matroska, so it was kept out of the library",
    );
    if let Some(container) = container {
        failure
            .facts
            .push(RefusalFact::new(refusal::CONTAINER_FACT, container));
    }
    if let Some(codec) = codec {
        failure
            .facts
            .push(RefusalFact::new(refusal::CODEC_FACT, codec.as_str()));
    }
    Err(failure)
}

/// The checks beyond the import gate's: the transcode still has a picture,
/// and its duration matches the original's when both are measured.
fn verify_against_original(
    original: &TitleMediaFile,
    prepared: &crate::post_download_gate::PreparedImportCandidate,
) -> Result<(), PlacementFailure> {
    let rejected = |detail: String| {
        PlacementFailure::new(
            TranscodeJobReason::OutputRejected,
            "the transcode failed verification, so it was kept out of the library",
        )
        .with_detail(detail)
    };
    let Some(analysis) = prepared.accepted.analysis.as_ref() else {
        return Err(rejected("the transcode could not be analysed".to_string()));
    };
    if analysis.video_codec.is_none() {
        return Err(rejected("the transcode has no video stream".to_string()));
    }
    if let (Some(before), Some(after)) = (original.duration_seconds, analysis.duration_seconds)
        && !crate::media_file_source::durations_match(before, after)
    {
        return Err(rejected(format!(
            "the transcode runs {after} seconds; its original runs {before}"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_output_that_lost_dolby_vision_is_rejected_with_its_profiles() {
        assert!(dolby_vision_kept(None, None).is_ok());
        assert!(dolby_vision_kept(None, Some(8)).is_ok());
        assert!(dolby_vision_kept(Some(10), Some(10)).is_ok());
        let lost = dolby_vision_kept(Some(10), None).unwrap_err();
        assert_eq!(lost.code, TranscodeJobReason::DolbyVisionLost);
        assert_eq!(
            lost.facts,
            vec![RefusalFact::new(refusal::EXPECTED_DOVI_PROFILE_FACT, "10")]
        );
        let other = dolby_vision_kept(Some(10), Some(8)).unwrap_err();
        assert_eq!(other.code, TranscodeJobReason::DolbyVisionLost);
        assert_eq!(
            other.facts,
            vec![
                RefusalFact::new(refusal::EXPECTED_DOVI_PROFILE_FACT, "10"),
                RefusalFact::new(refusal::DOVI_PROFILE_FACT, "8"),
            ]
        );
    }

    #[test]
    fn an_expert_output_must_be_av1_or_hevc_in_matroska() {
        use scryer_media_types::{AnalysisDetails, Codec, StreamDetail, StreamKind};
        let output = |container: &str, codec: Codec| {
            let stream = StreamDetail {
                kind: StreamKind::Video,
                codec: Some(codec),
                ..Default::default()
            };
            let mut details = AnalysisDetails {
                container_format: Some(container.into()),
                ..Default::default()
            };
            details.streams.push(stream);
            details
        };
        assert!(expert_output_kept(true, Some(&output("matroska", Codec::Av1))).is_ok());
        assert!(expert_output_kept(true, Some(&output("matroska", Codec::Hevc))).is_ok());
        // A modelled encode is not this check's to judge.
        assert!(expert_output_kept(false, Some(&output("mp4", Codec::H264))).is_ok());
        assert!(expert_output_kept(true, Some(&output("matroska", Codec::H264))).is_ok());
        let mpeg2 =
            expert_output_kept(true, Some(&output("matroska", Codec::Mpeg2Video))).unwrap_err();
        assert_eq!(mpeg2.code, TranscodeJobReason::ExpertOutputFormat);
        assert_eq!(
            mpeg2.facts,
            vec![
                RefusalFact::new(refusal::CONTAINER_FACT, "matroska"),
                RefusalFact::new(refusal::CODEC_FACT, "mpeg2video"),
            ]
        );
        let mp4 = expert_output_kept(true, Some(&output("mp4", Codec::Hevc))).unwrap_err();
        assert_eq!(mp4.code, TranscodeJobReason::ExpertOutputFormat);
        let unread = expert_output_kept(true, None).unwrap_err();
        assert_eq!(
            (unread.code, unread.facts.len()),
            (TranscodeJobReason::ExpertOutputFormat, 0)
        );
    }

    #[test]
    fn a_kept_original_never_shares_its_transcodes_path() {
        let original = Path::new("/library/Synthetic Film (2001)/Synthetic Film (2001).mkv");
        assert_eq!(
            transcode_destination(original, false),
            Path::new("/library/Synthetic Film (2001)/Synthetic Film (2001).enc.mkv")
        );
        assert_eq!(
            kept_transcode_path(original, 2),
            Path::new("/library/Synthetic Film (2001)/Synthetic Film (2001).2.enc.mkv")
        );
        assert_eq!(transcode_destination(original, true), original);
        assert_eq!(
            transcode_destination(Path::new("/library/Synthetic/Episode.avi"), true),
            Path::new("/library/Synthetic/Episode.mkv")
        );
    }
}
