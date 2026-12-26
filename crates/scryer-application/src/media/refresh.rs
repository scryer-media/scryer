use super::discs::MediaSourceVersion;
use crate::{AppResult, AppUseCase, MediaAnalysisOutcome, MediaFileAnalysis};

/// Why an attempt to renew a file's analysis failed, stored as the code of
/// the attempt's warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AnalysisRefreshFailure {
    /// The file was read and gives no analysis.
    Rejected,
    /// The file was not read to an answer, which says nothing about it.
    NotRead,
    /// Written by releases up to 0.24.0 for every failure, a share that was
    /// away included, so it says nothing about the file either. No longer
    /// written.
    Undetermined,
}

impl AnalysisRefreshFailure {
    const ALL: [Self; 3] = [Self::Rejected, Self::NotRead, Self::Undetermined];

    fn code(self) -> &'static str {
        match self {
            Self::Rejected => "refresh_rejected",
            Self::NotRead => "refresh_not_read",
            Self::Undetermined => "refresh_failed",
        }
    }

    fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|failure| failure.code() == code)
    }

    /// Whether the attempt read the file.
    fn was_read(self) -> bool {
        match self {
            Self::Rejected => true,
            Self::NotRead | Self::Undetermined => false,
        }
    }
}

/// How long a failed attempt stands before the file is read again for the
/// same revision.
const FAILED_ATTEMPT_STANDS: chrono::Duration = chrono::Duration::hours(24);

/// Whether a recent attempt read `file` as it now stands for the current
/// revision and got no complete analysis from it, so that another read now
/// would end the same. An attempt at other bytes, or one not known to have
/// read the file, does not count.
pub(crate) fn recently_failed_analysis(
    file: &crate::TitleMediaFile,
    now: chrono::DateTime<chrono::Utc>,
) -> bool {
    file.analysis_attempt.as_ref().is_some_and(|attempt| {
        !attempt.succeeded
            && file.analysis_attempt_of_this_source
            && attempt.revision == scryer_media_types::ANALYSIS_REVISION
            && chrono::DateTime::parse_from_rfc3339(&attempt.attempted_at)
                .is_ok_and(|at| now.signed_duration_since(at) < FAILED_ATTEMPT_STANDS)
            && attempt
                .report
                .warnings
                .iter()
                .filter_map(|warning| AnalysisRefreshFailure::from_code(&warning.code))
                .all(AnalysisRefreshFailure::was_read)
    })
}

impl AppUseCase {
    /// Drain a small revision queue independently of directory timestamp
    /// shortcuts. Returns how many files had a result stored.
    pub(crate) async fn refresh_stale_media_analysis(&self, library_id: &str) -> AppResult<u32> {
        let Ok(guard) = self
            .runtime
            .library
            .media_analysis_refresh_lock
            .clone()
            .try_lock_owned()
        else {
            return Ok(0);
        };
        let app = self.clone();
        let library_id = library_id.to_string();
        // Keep the single-flight guard until the blocking native reader finishes,
        // including when the caller's scan future is cancelled.
        tokio::spawn(async move {
            let _guard = guard;
            app.refresh_stale_media_analysis_batch(&library_id).await
        })
        .await
        .map_err(|error| crate::AppError::Repository(error.to_string()))?
    }

    async fn refresh_stale_media_analysis_batch(&self, library_id: &str) -> AppResult<u32> {
        let files = &self.services.library.media_files;
        let candidates = files
            .list_media_files_needing_analysis(
                library_id,
                scryer_media_types::ANALYSIS_REVISION,
                chrono::Utc::now() - FAILED_ATTEMPT_STANDS,
                20,
            )
            .await?;
        let mut progress = super::metrics::RefreshProgress::default();
        let mut seen = std::collections::HashSet::new();
        for candidate in candidates.into_iter().take(20) {
            if !seen.insert(candidate.id.clone()) {
                continue;
            }
            if self
                .runtime
                .imports
                .execution_coordinator
                .has_foreground_work()
            {
                break;
            }
            let Ok(_capacity) = self
                .runtime
                .library
                .library_scan_analysis_limit
                .clone()
                .try_acquire_owned()
            else {
                break;
            };
            let path = crate::stored_paths::stored_path_to_path_buf(&candidate.file_path);
            let Some(_destination) = self
                .runtime
                .imports
                .execution_coordinator
                .try_acquire_destination(&path)
                .await
            else {
                continue;
            };
            let Some(current) = files.get_media_file_by_id(&candidate.id).await? else {
                continue;
            };
            if current.file_path != candidate.file_path
                || current.analysis_details.revision >= scryer_media_types::ANALYSIS_REVISION
            {
                continue;
            }
            if self
                .runtime
                .imports
                .execution_coordinator
                .has_foreground_work()
            {
                break;
            }
            let started = std::time::Instant::now();
            let _flight = super::metrics::RefreshFlight::begin();
            let source_before = MediaSourceVersion::read(&path).await.ok();
            match self
                .analyze_catalogued_media_file(Some(&current.id), path.clone())
                .await
            {
                Ok(inspected) => {
                    if !MediaSourceVersion::read(&path)
                        .await
                        .is_ok_and(|source| source == inspected.source)
                    {
                        continue;
                    }
                    let expected = inspected.expected.as_ref().unwrap_or(&current);
                    match inspected.outcome {
                        MediaAnalysisOutcome::Valid(mut analysis) => {
                            if let Some(disc) = &mut analysis.details.disc {
                                let Some(title) = self
                                    .services
                                    .catalog
                                    .titles
                                    .get_by_id(&current.title_id)
                                    .await?
                                else {
                                    continue;
                                };
                                if let Err(error) =
                                    self.validate_disc_episode_mappings(&title, disc).await
                                {
                                    analysis.details.report.status =
                                        scryer_media_types::ProbeStatus::Incomplete;
                                    analysis.details.report.warnings.push(
                                        scryer_media_types::ProbeWarning {
                                            code: "disc_episode_mapping_review".into(),
                                            message: error.to_string(),
                                            ..Default::default()
                                        },
                                    );
                                    if MediaSourceVersion::read(&path)
                                        .await
                                        .is_ok_and(|source| source == inspected.source)
                                    {
                                        progress.failed += u32::from(
                                            files
                                                .record_media_analysis_attempt(expected, &analysis)
                                                .await?,
                                        );
                                    }
                                    continue;
                                }
                            }
                            if !MediaSourceVersion::read(&path)
                                .await
                                .is_ok_and(|source| source == inspected.source)
                            {
                                continue;
                            }
                            if files
                                .update_media_file_analysis_if_unchanged(expected, *analysis)
                                .await?
                            {
                                progress.updated += 1;
                            }
                        }
                        MediaAnalysisOutcome::Inconclusive(analysis) => {
                            progress.failed += u32::from(
                                files
                                    .record_media_analysis_attempt(expected, &analysis)
                                    .await?,
                            );
                        }
                        MediaAnalysisOutcome::NoVideo => {
                            progress.failed += u32::from(
                                self.record_failed_analysis_refresh(
                                    expected,
                                    AnalysisRefreshFailure::Rejected,
                                    MediaAnalysisOutcome::NO_VIDEO_MESSAGE.to_string(),
                                )
                                .await?,
                            );
                        }
                        MediaAnalysisOutcome::Invalid(message) => {
                            progress.failed += u32::from(
                                self.record_failed_analysis_refresh(
                                    expected,
                                    AnalysisRefreshFailure::Rejected,
                                    message,
                                )
                                .await?,
                            );
                        }
                        MediaAnalysisOutcome::Unreadable(unreadable) => {
                            progress.failed += u32::from(
                                self.record_failed_analysis_refresh(
                                    expected,
                                    AnalysisRefreshFailure::NotRead,
                                    unreadable.message,
                                )
                                .await?,
                            );
                        }
                    }
                }
                Err(error) => {
                    if MediaSourceVersion::read(&path).await.ok() == source_before {
                        progress.failed += u32::from(
                            self.record_failed_analysis_refresh(
                                &current,
                                AnalysisRefreshFailure::NotRead,
                                error.to_string(),
                            )
                            .await?,
                        );
                    }
                }
            }
            tracing::debug!(file_id = %current.id, elapsed_ms = started.elapsed().as_millis(), "stale media inspection finished");
            tokio::task::yield_now().await;
        }
        tracing::debug!(
            library_id,
            updated = progress.updated,
            failed = progress.failed,
            "stale media analysis batch finished"
        );
        Ok(progress.updated + progress.failed)
    }

    pub(crate) async fn record_failed_analysis_refresh(
        &self,
        expected: &crate::TitleMediaFile,
        failure: AnalysisRefreshFailure,
        message: String,
    ) -> AppResult<bool> {
        let mut analysis = MediaFileAnalysis::default();
        analysis.details.revision = scryer_media_types::ANALYSIS_REVISION;
        analysis.details.report.status = scryer_media_types::ProbeStatus::Incomplete;
        analysis
            .details
            .report
            .warnings
            .push(scryer_media_types::ProbeWarning {
                code: failure.code().into(),
                message,
                ..Default::default()
            });
        self.services
            .library
            .media_files
            .record_media_analysis_attempt(expected, &analysis)
            .await
    }
}
