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

use super::{TranscodeJob, refusal};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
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
    pub source_path: String,
    pub source_size: u64,
    pub output_path: Option<String>,
    pub output_size: Option<u64>,
    pub started_at: Option<chrono::DateTime<Utc>>,
}

impl PlacementRequest {
    pub(crate) fn of(job: &TranscodeJob) -> Self {
        Self {
            job_id: job.id.clone(),
            media_file_id: job.media_file_id.clone(),
            title_id: job.title_id.clone(),
            episode_id: job.episode_id.clone(),
            profile_id: job.profile_id.clone(),
            profile_revision: job.profile_revision,
            executor: job.executor.as_str().to_string(),
            source_path: job.source_path.clone(),
            source_size: job.source_size,
            output_path: job.output_path.clone(),
            output_size: job.output_size,
            started_at: job.started_at,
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
                    refusal::ORIGINAL_REMOVED
                } else {
                    refusal::ORIGINAL_KEPT
                },
            ),
        ]
    }
}

/// Why a transcode was not placed. The original is untouched.
#[derive(Debug)]
pub(crate) struct PlacementFailure {
    pub code: &'static str,
    pub facts: Vec<RefusalFact>,
    pub detail: Option<String>,
    pub message: &'static str,
}

impl PlacementFailure {
    fn new(code: &'static str, message: &'static str) -> Self {
        Self {
            code,
            facts: Vec::new(),
            detail: None,
            message,
        }
    }

    fn with_detail(mut self, detail: impl std::fmt::Display) -> Self {
        self.detail = Some(detail.to_string());
        self
    }

    fn placement(error: AppError) -> Self {
        Self::new(
            refusal::PLACEMENT_FAILED,
            "the verified transcode could not be placed; the original was left as it was",
        )
        .with_detail(error)
    }
}

/// The name a transcode is placed under, in its original's folder. A
/// transcode that replaces its original takes the original's name with the
/// Matroska extension; one kept beside it gets a `.transcode` mark so the
/// two never share a path.
pub(crate) fn transcode_destination(original_path: &Path, replaces_original: bool) -> PathBuf {
    let stem = original_path
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let name = if replaces_original {
        format!("{stem}.mkv")
    } else {
        format!("{stem}.transcode.mkv")
    };
    original_path.with_file_name(name)
}

/// Whether the quality profile the original is kept for says to delete
/// originals of transcodes made with this job's profile. Anything else,
/// including a choice saved before one was required, keeps the original.
async fn removes_original(
    app: &AppUseCase,
    quality_profile_id: &str,
    job: &PlacementRequest,
) -> Result<bool, PlacementFailure> {
    let choices = app
        .services
        .config
        .transcode_profiles
        .list_quality_profile_transcodings()
        .await
        .map_err(PlacementFailure::placement)?;
    Ok(choices
        .iter()
        .find(|choice| choice.quality_profile_id == quality_profile_id)
        .is_some_and(|choice| {
            choice.transcode_profile_id == job.profile_id && choice.removes_original()
        }))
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
                refusal::SOURCE_MOVED,
                "the original was replaced, moved or deleted before its transcode was placed",
            )
        })?;
    if u64::try_from(original.size_bytes).ok() != Some(job.source_size) {
        let mut failure = PlacementFailure::new(
            refusal::SOURCE_CHANGED,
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

/// Verify the job's joined output and place it. On success the output is in
/// the library and, only when the operator chose *delete*, the original went
/// the way a replaced file goes. On failure the original is untouched; the
/// joined output stays in scratch for the caller to remove with the job.
pub(crate) async fn place_transcode_output(
    app: &AppUseCase,
    job: &PlacementRequest,
) -> Result<PlacedTranscode, PlacementFailure> {
    let output = job
        .output_path
        .as_deref()
        .map(PathBuf::from)
        .ok_or_else(|| {
            PlacementFailure::new(
                refusal::PLACEMENT_FAILED,
                "the transcode has no joined file to place",
            )
        })?;
    let output_size = job.output_size.unwrap_or(0);
    if output_size >= job.source_size {
        let mut failure = PlacementFailure::new(
            refusal::NOT_WORTH_ENCODING,
            "the transcode is not smaller than its original, so it was kept out of the library",
        );
        failure.facts = vec![
            RefusalFact::new(refusal::EXPECTED_SIZE_FACT, job.source_size.to_string()),
            RefusalFact::new(refusal::FOUND_SIZE_FACT, output_size.to_string()),
        ];
        return Err(failure);
    }

    let original = unchanged_original(app, job).await?;
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&job.title_id)
        .await
        .map_err(PlacementFailure::placement)?
        .ok_or_else(|| {
            PlacementFailure::new(
                refusal::SOURCE_MOVED,
                "the title the transcode belongs to no longer exists",
            )
        })?;
    let quality_profile = app
        .resolve_quality_profile_for_kept_file(&title, &original.profile_slot)
        .await
        .map_err(PlacementFailure::placement)?;
    let remove = removes_original(app, &quality_profile.id, job).await?;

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
    let prepared = crate::post_download_gate::prepare_import_candidate(
        app,
        &title,
        &parsed,
        &quality_profile,
        &output,
        i64::try_from(output_size).unwrap_or(i64::MAX),
        false,
        None,
        false,
        crate::post_download_gate::RuntimeSampleValidation::automatic(original.duration_seconds),
        None,
        &bad_files,
        &original.profile_slot,
    )
    .await
    .map_err(|rejection| {
        let mut failure = PlacementFailure::new(
            refusal::OUTPUT_REJECTED,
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

    let target_episode_ids: Vec<String> = job.episode_id.iter().cloned().collect();
    let recycle_context = crate::upgrade::resolve_old_file_recycle_context(app, &title, &original)
        .await
        .map_err(PlacementFailure::placement)?;
    let media_root = Some(recycle_context.media_root.as_str());
    let dest = transcode_destination(&original_path, remove);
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
                    refusal::OUTPUT_REJECTED,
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

    // What the transcode was made from. The file is placed either way; a
    // missing source row is logged, not undone.
    let source = crate::MediaFileSource::transcode_of(&original, &new_file_id, job, Utc::now());
    if let Err(error) = app
        .services
        .library
        .media_files
        .record_media_file_source(&source)
        .await
    {
        tracing::warn!(job_id = %job.job_id, media_file_id = %new_file_id, error = %error, "could not record a placed transcode's source");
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

/// The checks beyond the import gate's: the transcode still has a picture,
/// and its duration matches the original's when both are measured.
fn verify_against_original(
    original: &TitleMediaFile,
    prepared: &crate::post_download_gate::PreparedImportCandidate,
) -> Result<(), PlacementFailure> {
    let rejected = |detail: String| {
        PlacementFailure::new(
            refusal::OUTPUT_REJECTED,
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
    fn a_kept_original_never_shares_its_transcodes_path() {
        let original = Path::new("/library/Synthetic Film (2001)/Synthetic Film (2001).mkv");
        assert_eq!(
            transcode_destination(original, false),
            Path::new("/library/Synthetic Film (2001)/Synthetic Film (2001).transcode.mkv")
        );
        assert_eq!(transcode_destination(original, true), original);
        assert_eq!(
            transcode_destination(Path::new("/library/Synthetic/Episode.avi"), true),
            Path::new("/library/Synthetic/Episode.mkv")
        );
    }
}
