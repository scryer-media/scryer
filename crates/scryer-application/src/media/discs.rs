use std::path::PathBuf;

use super::unreadable::MediaSourceUnreadable;
use crate::{AppError, AppResult, AppUseCase, MediaAnalysisOutcome, TitleMediaFile};
use scryer_domain::{OpticalDiscType, User};
use scryer_media_types::DiscMetadata;

/// The disc's type, from the name the disc reader gives it; `None` for a
/// disc that is neither a Blu-ray nor a DVD.
pub(crate) fn disc_type(disc: &DiscMetadata) -> Option<OpticalDiscType> {
    match disc.disc_type.as_str() {
        "bluray" => Some(OpticalDiscType::BluRay),
        "uhd_bluray" => Some(OpticalDiscType::Uhd),
        "dvd" => Some(OpticalDiscType::Dvd),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub(crate) struct MediaSourceVersion(crate::disk::Mark);

/// Equal while the disk service holds the source unchanged around the read.
/// File numbers that moved between the two reads say nothing either way, so
/// they never make the source another file. No probe.
impl PartialEq for MediaSourceVersion {
    fn eq(&self, other: &Self) -> bool {
        crate::disk::Disk::process().held_between_reads(&self.0, &other.0)
    }
}

impl Eq for MediaSourceVersion {}

impl MediaSourceVersion {
    /// Read the identity a file had at this moment.
    ///
    /// A failure here is an I/O failure for that one file and is reported as
    /// such. It must never be folded into an `Option` and compared, because a
    /// transient metadata failure would then read as "the source changed"
    /// and blame the file for a fault of the mount.
    pub(crate) async fn read(path: &std::path::Path) -> Result<Self, MediaSourceUnreadable> {
        let disk = crate::disk::Disk::process();
        disk.fingerprint_followed(path)
            .await
            .map(Self)
            .map_err(|reading| MediaSourceUnreadable::of_reading(path, reading))
    }
}

pub(crate) struct CataloguedMediaAnalysis {
    pub(crate) outcome: MediaAnalysisOutcome,
    pub(crate) expected: Option<TitleMediaFile>,
    pub(crate) source: MediaSourceVersion,
}

impl AppUseCase {
    /// Diagnose only an authorized, registered physical file using bounded native reads.
    pub async fn diagnose_media_file(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<scryer_media_types::StructuralDiagnostics> {
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaReason::FileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        self.get_title_for_management(actor, &file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", file.title_id),
                )
            })?;
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let selection = file
            .analysis_details
            .disc
            .as_ref()
            .map_or_default(|disc| disc.selection.clone());
        let result = self
            .services
            .library
            .media_analyzer
            .diagnose_file(path, selection)
            .await?;
        tracing::debug!(
            file_id,
            bytes_read = result.report.bytes_read,
            elapsed_ms = result.report.elapsed_ms,
            incomplete = result.report.status == scryer_media_types::ProbeStatus::Incomplete,
            warnings = result.report.warnings.len(),
            "bounded media diagnostics completed"
        );
        Ok(result)
    }

    /// Reuse the saved disc title choice during any refresh of a catalogued file.
    pub(crate) async fn analyze_catalogued_media_file(
        &self,
        file_id: Option<&str>,
        path: PathBuf,
    ) -> AppResult<CataloguedMediaAnalysis> {
        let expected = if let Some(id) = file_id {
            self.services
                .library
                .media_files
                .get_media_file_by_id(id)
                .await?
        } else {
            None
        };
        if let Some(id) = file_id {
            let saved = expected.as_ref().ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaReason::FileNotFound,
                    format!("media file {id}"),
                )
            })?;
            if crate::stored_paths::stored_path_to_path_buf(&saved.file_path) != path {
                return Err(AppError::validation_refused(
                    crate::MediaReason::RegisteredMediaPathChangedBeforeInspection,
                    "registered media path changed before inspection",
                ));
            }
        }
        let selection = expected
            .as_ref()
            .and_then(|file| file.analysis_details.disc.as_ref())
            .map_or_default(|disc| disc.selection.clone());
        let source = MediaSourceVersion::read(&path)
            .await
            .map_err(MediaSourceUnreadable::into_error)?;
        let outcome = self
            .services
            .library
            .media_analyzer
            .analyze_file_with_selection(path.clone(), selection)
            .await?;
        if source
            != MediaSourceVersion::read(&path)
                .await
                .map_err(MediaSourceUnreadable::into_error)?
        {
            return Err(MediaSourceUnreadable::changed().into_error());
        }
        Ok(CataloguedMediaAnalysis {
            outcome,
            expected,
            source,
        })
    }

    pub async fn media_file_disc_episode_targets(
        &self,
        actor: &User,
        file_id: &str,
    ) -> AppResult<Vec<scryer_domain::Episode>> {
        let file = self
            .services
            .library
            .media_files
            .get_media_file_summary_by_id(file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaReason::FileNotFound,
                    format!("media file {file_id}"),
                )
            })?;
        let title = self
            .get_title_for_management(actor, &file.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", file.title_id),
                )
            })?;
        if !crate::facet_definition(&title.facet).has_episodes {
            return Ok(Vec::new());
        }
        self.services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await
    }

    pub(crate) async fn validate_disc_episode_mappings(
        &self,
        title: &scryer_domain::Title,
        disc: &mut scryer_media_types::DiscMetadata,
    ) -> AppResult<()> {
        if disc.selection.episode_mappings.len() > 512 {
            return Err(AppError::validation_refused(
                crate::MediaReason::DiscEpisodeMappingLimitExceeded,
                "disc episode mapping limit exceeded",
            ));
        }
        let mut episode_ids = std::collections::HashSet::new();
        let mut title_ids = std::collections::HashSet::new();
        let mut canonical_titles = Vec::with_capacity(disc.selection.episode_mappings.len());
        for mapping in &disc.selection.episode_mappings {
            let [episode_id] = mapping.episode_ids.as_slice() else {
                return Err(AppError::validation_refused(
                    crate::MediaReason::MapEachCompleteDiscTitleOneEpisode,
                    "map each complete disc title to one episode; combined episodes require separate authored playback titles",
                ));
            };
            let authored = disc
                .titles
                .iter()
                .find(|item| {
                    item.id == mapping.disc_title_id
                        || item.aliases.contains(&mapping.disc_title_id)
                })
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::MediaReason::MappedDiscTitleNoLongerExists,
                        format!(
                            "mapped disc title {} no longer exists; review the mapping",
                            mapping.disc_title_id
                        ),
                    )
                })?;
            if authored.report.status != scryer_media_types::ProbeStatus::Complete {
                return Err(AppError::validation_refused(
                    crate::MediaReason::MappedDiscTitleIncompleteUnsupportedAnalysis,
                    format!(
                        "mapped disc title {} has incomplete or unsupported analysis",
                        authored.id
                    ),
                ));
            }
            if !episode_ids.insert(episode_id.clone()) || !title_ids.insert(authored.id.clone()) {
                return Err(AppError::validation_refused(
                    crate::MediaReason::EachEpisodeDistinctPlaybackTitleOccurOnlyOneMapping,
                    "each episode and distinct playback title can occur in only one mapping",
                ));
            }
            let episode = self
                .services
                .catalog
                .shows
                .get_episode_by_id(episode_id)
                .await?
                .filter(|episode| episode.title_id == title.id)
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::MediaReason::MappedEpisodeDoesNotBelongTitle,
                        "mapped episode does not belong to this title",
                    )
                })?;
            let special = episode
                .season_number
                .as_deref()
                .and_then(|season| season.trim().parse::<u32>().ok())
                == Some(0);
            let expected = episode
                .duration_seconds
                .filter(|value| *value > 0)
                .or_else(|| {
                    (!special)
                        .then_some(title.runtime_minutes)
                        .flatten()
                        .filter(|value| *value > 0)
                        .map(|value| i64::from(value) * 60)
                });
            let actual = authored
                .duration_seconds
                .filter(|value| value.is_finite() && *value > 0.0)
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::MediaReason::MappedDiscTitleNoEstablishedRuntime,
                        format!(
                            "mapped disc title {} has no established runtime",
                            authored.id
                        ),
                    )
                })?;
            let plausible = expected.map_or(actual >= 60.0, |expected| {
                actual >= expected as f64 / 2.0 && actual <= expected as f64 * 2.0
            });
            if !plausible {
                return Err(AppError::validation_refused(
                    crate::MediaReason::DiscTitleRuntimeSecondsImplausibleEpisode,
                    format!(
                        "disc title {} runtime ({actual:.3} seconds) is implausible for episode {episode_id}",
                        authored.id
                    ),
                ));
            }
            canonical_titles.push(authored.id.clone());
        }
        // Failed validation must retain the original saved selection so the
        // failed-attempt guard can identify the associations requiring review.
        for (mapping, canonical) in disc
            .selection
            .episode_mappings
            .iter_mut()
            .zip(canonical_titles)
        {
            mapping.disc_title_id = canonical;
        }
        Ok(())
    }

    pub(crate) async fn validate_disc_selection_update(
        &self,
        title: &scryer_domain::Title,
        expected: &TitleMediaFile,
        path: &std::path::Path,
        source: &MediaSourceVersion,
        analysis: &mut crate::MediaFileAnalysis,
    ) -> AppResult<()> {
        let disc = analysis.details.disc.as_mut().ok_or_else(|| {
            AppError::validation_refused(
                crate::MediaReason::ImageNoRecognizedDiscTitles,
                "image has no recognized disc titles",
            )
        })?;
        let validation = self.validate_disc_episode_mappings(title, disc).await;
        if *source
            != MediaSourceVersion::read(path)
                .await
                .map_err(MediaSourceUnreadable::into_error)?
        {
            return Err(MediaSourceUnreadable::changed().into_error());
        }
        if let Err(error) = validation {
            analysis.details.report.status = scryer_media_types::ProbeStatus::Incomplete;
            analysis
                .details
                .report
                .warnings
                .push(scryer_media_types::ProbeWarning {
                    code: "disc_episode_mapping_review".into(),
                    message: error.to_string(),
                    ..Default::default()
                });
            self.services
                .library
                .media_files
                .record_media_analysis_attempt(expected, analysis)
                .await?;
            return Err(error);
        }
        Ok(())
    }

    /// Replace explicit episode coverage while retaining a single physical ISO record.
    pub async fn map_media_file_disc_episodes(
        &self,
        actor: &User,
        file_id: &str,
        mappings: Vec<scryer_media_types::DiscEpisodeMapping>,
    ) -> AppResult<TitleMediaFile> {
        if mappings.len() > 512 {
            return Err(AppError::validation_refused(
                crate::MediaReason::DiscEpisodeMappingLimitExceeded,
                "disc episode mapping limit exceeded",
            ));
        }
        let files = &self.services.library.media_files;
        let expected = files.get_media_file_by_id(file_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::MediaReason::FileNotFound,
                format!("media file {file_id}"),
            )
        })?;
        let title = self
            .get_title_for_management(actor, &expected.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", expected.title_id),
                )
            })?;
        if !crate::facet_definition(&title.facet).has_episodes {
            return Err(AppError::validation_refused(
                crate::MediaReason::EpisodeMappingsRequireSeriesTitle,
                "episode mappings require a series title",
            ));
        }
        let path = crate::stored_paths::stored_path_to_path_buf(&expected.file_path);
        if !scryer_domain::is_disc_image(&path) {
            return Err(AppError::validation_refused(
                crate::MediaReason::DiscEpisodeMappingsRequireIsoImage,
                "disc episode mappings require an ISO image",
            ));
        }
        let mut selection = expected
            .analysis_details
            .disc
            .as_ref()
            .map_or_default(|disc| disc.selection.clone());
        selection.episode_mappings = mappings;
        let source = MediaSourceVersion::read(&path)
            .await
            .map_err(MediaSourceUnreadable::into_error)?;
        let outcome = self
            .services
            .library
            .media_analyzer
            .analyze_file_with_selection(path.clone(), selection)
            .await?;
        if source
            != MediaSourceVersion::read(&path)
                .await
                .map_err(MediaSourceUnreadable::into_error)?
        {
            return Err(MediaSourceUnreadable::changed().into_error());
        }
        let mut analysis = match outcome {
            MediaAnalysisOutcome::Valid(analysis) => analysis,
            MediaAnalysisOutcome::Inconclusive(analysis) => {
                files
                    .record_media_analysis_attempt(&expected, &analysis)
                    .await?;
                return Err(AppError::validation_refused(
                    crate::MediaReason::DiscAnalysisRequiresReviewBeforeEpisodesMadeAvailable,
                    "disc analysis requires review before episodes can be made available",
                ));
            }
            MediaAnalysisOutcome::NoVideo => {
                return Err(AppError::validation_refused(
                    crate::MediaReason::VideoNotFound,
                    MediaAnalysisOutcome::NO_VIDEO_MESSAGE,
                ));
            }
            MediaAnalysisOutcome::Invalid(error) => {
                return Err(AppError::validation_refused(
                    crate::MediaReason::AnalysisInvalid,
                    error,
                ));
            }
            MediaAnalysisOutcome::Unreadable(unreadable) => return Err(unreadable.into_error()),
        };
        self.validate_disc_selection_update(&title, &expected, &path, &source, &mut analysis)
            .await?;
        if !files
            .update_media_file_analysis_if_unchanged(&expected, *analysis)
            .await?
        {
            return Err(AppError::validation_refused(
                crate::MediaReason::SourceSelectionChangedDuringMapping,
                "media source or selection changed during mapping; refresh and retry",
            ));
        }
        files.get_media_file_by_id(file_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::MediaReason::FileNotFound,
                format!("media file {file_id}"),
            )
        })
    }

    /// Change a registered physical image's playback title without moving or copying it.
    pub async fn select_media_file_disc_title(
        &self,
        actor: &User,
        file_id: &str,
        title_id: Option<String>,
    ) -> AppResult<TitleMediaFile> {
        let files = &self.services.library.media_files;
        let expected = files.get_media_file_by_id(file_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::MediaReason::FileNotFound,
                format!("media file {file_id}"),
            )
        })?;
        let title = self
            .get_title_for_management(actor, &expected.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", expected.title_id),
                )
            })?;
        let path = crate::stored_paths::stored_path_to_path_buf(&expected.file_path);
        if !scryer_domain::is_disc_image(&path) {
            return Err(AppError::validation_refused(
                crate::MediaReason::DiscSelectionRequiresIsoImage,
                "disc selection requires an ISO image",
            ));
        }
        if title_id.as_deref().is_some_and(|id| {
            id.is_empty() || id.len() > 16 || !id.bytes().all(|byte| byte.is_ascii_digit())
        }) {
            return Err(AppError::validation_refused(
                crate::MediaReason::NumericDiscTitleIdentityInvalid,
                "invalid numeric disc title identity",
            ));
        }
        let mut selection = expected
            .analysis_details
            .disc
            .as_ref()
            .map_or_default(|disc| disc.selection.clone());
        selection.title_id = title_id;
        let source = MediaSourceVersion::read(&path)
            .await
            .map_err(MediaSourceUnreadable::into_error)?;
        let outcome = self
            .services
            .library
            .media_analyzer
            .analyze_file_with_selection(path.clone(), selection)
            .await?;
        if source
            != MediaSourceVersion::read(&path)
                .await
                .map_err(MediaSourceUnreadable::into_error)?
        {
            return Err(MediaSourceUnreadable::changed().into_error());
        }
        let mut analysis = match outcome {
            MediaAnalysisOutcome::Valid(analysis) => analysis,
            MediaAnalysisOutcome::Inconclusive(analysis) => {
                files
                    .record_media_analysis_attempt(&expected, &analysis)
                    .await?;
                return Err(AppError::validation_refused(
                    crate::MediaReason::RequestedDiscTitleCouldNotEstablished,
                    "the requested disc title could not be established; review its inspection status",
                ));
            }
            MediaAnalysisOutcome::NoVideo => {
                return Err(AppError::validation_refused(
                    crate::MediaReason::VideoNotFound,
                    MediaAnalysisOutcome::NO_VIDEO_MESSAGE,
                ));
            }
            MediaAnalysisOutcome::Invalid(error) => {
                return Err(AppError::validation_refused(
                    crate::MediaReason::AnalysisInvalid,
                    error,
                ));
            }
            MediaAnalysisOutcome::Unreadable(unreadable) => return Err(unreadable.into_error()),
        };
        if analysis
            .details
            .disc
            .as_ref()
            .is_none_or(|disc| disc.selected_title_id.is_none())
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::disc::DiscImportReason::RequestedTitleMissing,
                "the requested disc title does not exist",
            ));
        }
        self.validate_disc_selection_update(&title, &expected, &path, &source, &mut analysis)
            .await?;
        if !files
            .update_media_file_analysis_if_unchanged(&expected, *analysis)
            .await?
        {
            return Err(AppError::validation_refused(
                crate::MediaReason::SourceSelectionChangedDuringInspection,
                "media source or selection changed during inspection; refresh and retry",
            ));
        }
        files.get_media_file_by_id(file_id).await?.ok_or_else(|| {
            AppError::not_found_reason(
                crate::MediaReason::FileNotFound,
                format!("media file {file_id}"),
            )
        })
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod media_source_version_tests {
    use super::*;

    #[tokio::test]
    async fn read_reports_a_metadata_failure_as_an_io_error_for_that_path() {
        let dir = tempfile::tempdir().expect("tempdir");
        let missing = dir.path().join("gone.mkv");

        let error = MediaSourceVersion::read(&missing)
            .await
            .expect_err("missing file must fail");
        assert_eq!(error.cause, crate::MediaSourceUnreadableCause::Missing);

        match error.into_error() {
            AppError::Repository(message)
            | AppError::RepositoryFailure { message, .. }
            | AppError::RepositoryFailed { message, .. } => {
                assert!(
                    message.contains("failed to read media source metadata"),
                    "{message}"
                );
                assert!(message.contains("gone.mkv"), "{message}");
            }
            other => panic!("expected a repository error, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn read_returns_the_same_version_for_an_unchanged_file() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("episode.mkv");
        std::fs::write(&path, b"video").expect("write file");

        let first = MediaSourceVersion::read(&path).await.expect("first read");
        let second = MediaSourceVersion::read(&path).await.expect("second read");

        assert_eq!(first, second);

        std::fs::write(&path, b"video, rewritten").expect("rewrite file");
        let rewritten = MediaSourceVersion::read(&path).await.expect("third read");
        assert_ne!(first, rewritten);
    }
}
