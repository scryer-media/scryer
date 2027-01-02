use super::lookup::find_completed_download;
use super::*;

pub(super) enum ExpectedEpisodeResolution {
    NotApplicable,
    Unresolved,
    Resolved(HashSet<String>),
    AtLeastOne(HashSet<String>),
}

pub(super) enum SourceVideoEpisodeResolution {
    Unavailable,
    NoVisibleVideos,
    Unmapped,
    Resolved(HashSet<String>),
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ArtifactSourceDisposition {
    Successful,
    Ignored,
    Rejected,
    Undisposed,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum ArtifactMemberCompletion {
    Incomplete,
    Terminal,
    AllIntentionallyIgnored,
}

#[derive(Clone, Copy)]
enum ImportVerificationMode {
    Automatic,
    Retry,
    Manual {
        expected_mapping_count: Option<usize>,
    },
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
enum ImportArtifactSourceKey {
    RelativePath(String),
    /// A source extracted into the download's archive workspace, by its path
    /// there, so same-named files in different workspace folders stay apart.
    WorkspacePath(String),
    NormalizedFileName(String),
}

/// Phase 1: evaluate a tracked download whose client reports completion.
///
/// Called every poll cycle for downloads in Downloading or ImportBlocked state.
/// Transitions to ImportPending if all validations pass, or ImportBlocked with
/// warnings if auto-import is not safe.
pub async fn verify_import(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
) -> AppResult<bool> {
    verify_import_inner(app, td, files_imported_this_pass, None).await
}

pub async fn verify_manual_import(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    expected_mapping_count: Option<usize>,
) -> AppResult<bool> {
    verify_import_with_mode(
        app,
        td,
        files_imported_this_pass,
        None,
        None,
        ImportVerificationMode::Manual {
            expected_mapping_count,
        },
        false,
    )
    .await
}

pub(super) async fn verify_import_inner(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
) -> AppResult<bool> {
    verify_import_inner_with_release_evidence(app, td, files_imported_this_pass, completed, None)
        .await
}

pub(crate) async fn verify_import_inner_with_release_evidence(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> AppResult<bool> {
    verify_import_with_mode(
        app,
        td,
        files_imported_this_pass,
        completed,
        release_evidence,
        ImportVerificationMode::Automatic,
        false,
    )
    .await
}

pub(crate) async fn verify_retry_import_with_release_evidence(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: &CompletedDownload,
    release_evidence: &crate::import_workflow::ReleaseEvidence,
) -> AppResult<bool> {
    verify_import_with_mode(
        app,
        td,
        files_imported_this_pass,
        Some(completed),
        Some(release_evidence),
        ImportVerificationMode::Retry,
        false,
    )
    .await
}

pub(crate) async fn verify_skipped_import_with_release_evidence(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> AppResult<bool> {
    verify_import_with_mode(
        app,
        td,
        files_imported_this_pass,
        completed,
        release_evidence,
        ImportVerificationMode::Automatic,
        true,
    )
    .await
}

async fn verify_import_with_mode(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
    mode: ImportVerificationMode,
    require_terminal_artifact_members: bool,
) -> AppResult<bool> {
    Ok(verify_import_outcome_with_mode(
        app,
        td,
        files_imported_this_pass,
        completed,
        release_evidence,
        mode,
        require_terminal_artifact_members,
    )
    .await?
    .is_success())
}

/// How a verification reached its verdict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum VerificationOutcome {
    /// Every expected unit was imported (or, for a movie, the movie was).
    Proven,
    /// Accepted without that proof: the expected units could not be
    /// established, were only partly covered, or only the files visible in
    /// the download folder were accounted for.
    Fallback,
    /// Not shown complete.
    NotProven,
}

impl VerificationOutcome {
    fn fallback_if(accepted: bool) -> Self {
        if accepted {
            Self::Fallback
        } else {
            Self::NotProven
        }
    }

    pub(crate) fn is_success(self) -> bool {
        !matches!(self, Self::NotProven)
    }
}

/// Verification of a released hold, reporting how the verdict was reached.
pub(crate) async fn verify_released_hold_outcome(
    app: &AppUseCase,
    td: &TrackedDownload,
    completed: &CompletedDownload,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
    manual_expected_mapping_count: Option<usize>,
) -> AppResult<VerificationOutcome> {
    let mode = match manual_expected_mapping_count {
        Some(count) => ImportVerificationMode::Manual {
            expected_mapping_count: Some(count),
        },
        None => ImportVerificationMode::Automatic,
    };
    verify_import_outcome_with_mode(app, td, 0, Some(completed), release_evidence, mode, false)
        .await
}

async fn verify_import_outcome_with_mode(
    app: &AppUseCase,
    td: &TrackedDownload,
    files_imported_this_pass: usize,
    completed: Option<&CompletedDownload>,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
    mode: ImportVerificationMode,
    require_terminal_artifact_members: bool,
) -> AppResult<VerificationOutcome> {
    use VerificationOutcome::{Fallback, NotProven, Proven};
    let mut artifacts = import_artifacts_for_completed_download(app, td, completed).await?;
    if matches!(mode, ImportVerificationMode::Retry) {
        let Some(title_id) = tracked_title_id(td) else {
            return Ok(NotProven);
        };
        // Reassignment must not turn an earlier title's artifacts into success.
        artifacts.retain(|artifact| artifact_matches_tracked_title(artifact, title_id));
    }

    if artifacts.is_empty() {
        return Ok(NotProven);
    }

    let artifact_members = artifact_member_completion(&artifacts, td);
    if require_terminal_artifact_members && artifact_members == ArtifactMemberCompletion::Incomplete
    {
        return Ok(NotProven);
    }

    let largest_video_only = imports_largest_video_only(app, td, release_evidence).await;
    let current_visible_files = match mode {
        ImportVerificationMode::Manual {
            expected_mapping_count: Some(count),
        } => count,
        _ => {
            let count = current_visible_video_file_count(app, td, completed).await;
            if largest_video_only {
                count.min(1)
            } else {
                count
            }
        }
    };
    // The reconcile reports one success per mapped file that landed, so when
    // the count reaches the mapping count, every file of this manual pass
    // landed. A source still left with only a rejection was then not mapped
    // in this pass: it is the earlier automatic pass's complaint about a file
    // the operator chose to leave (an extra, a creditless OP, an episode they
    // did not want), the very complaint that sent the pack to manual import.
    // It must not keep the download blocked once the operator's mapping
    // landed. A released hold verifies with no pass of its own and keeps
    // treating any rejection as blocking.
    let manual_pass_landed = matches!(
        mode,
        ImportVerificationMode::Manual {
            expected_mapping_count: Some(expected),
        } if expected > 0 && files_imported_this_pass >= expected
    );
    let source_video_units = visible_source_episode_units(app, td, &artifacts, completed).await;
    // A retry may have moved part of the source before it was interrupted, so
    // the units its artifacts record for this download's sources count as
    // source units alongside the visible files. That only widens what must
    // have landed; it never lets fewer files narrow the advertised set.
    let source_video_units = match (mode, source_video_units) {
        (ImportVerificationMode::Retry, SourceVideoEpisodeResolution::Resolved(mut units)) => {
            units.extend(artifacts.iter().filter_map(|artifact| {
                artifact
                    .episode_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)
            }));
            SourceVideoEpisodeResolution::Resolved(units)
        }
        (_, units) => units,
    };
    let visible_sources_terminal = visible_source_files_have_terminal_dispositions_in_scope(
        app,
        td,
        &artifacts,
        completed,
        matches!(mode, ImportVerificationMode::Manual { .. }),
        manual_pass_landed,
        largest_video_only,
    )
    .await;
    if visible_sources_terminal == Some(false) {
        return Ok(NotProven);
    }
    let mut successful_units = HashSet::new();
    let mut successful_source_files = HashSet::new();
    let mut rejected_units = HashSet::new();

    for artifact in &artifacts {
        let logical_unit = import_artifact_logical_unit(artifact);

        match artifact.result.as_str() {
            "imported" | "already_present" => {
                successful_units.insert(logical_unit);
                if let Some(source_key) = import_artifact_source_key(artifact) {
                    successful_source_files.insert(source_key);
                }
            }
            "rejected" => {
                rejected_units.insert(logical_unit);
            }
            _ => {}
        }
    }

    let all_sources_intentionally_ignored = matches!(
        mode,
        ImportVerificationMode::Automatic | ImportVerificationMode::Retry
    ) && artifact_members
        == ArtifactMemberCompletion::AllIntentionallyIgnored;
    if successful_units.is_empty() && !all_sources_intentionally_ignored {
        return Ok(NotProven);
    }

    if td.facet.is_movie() {
        return Ok(if successful_units.is_empty() {
            NotProven
        } else {
            Proven
        });
    }

    let manual_source_coverage = match mode {
        ImportVerificationMode::Automatic | ImportVerificationMode::Retry => None,
        ImportVerificationMode::Manual {
            expected_mapping_count,
        } => expected_mapping_count
            .map(|expected| expected > 0 && successful_source_files.len() >= expected),
    };
    if manual_source_coverage == Some(false) {
        return Ok(NotProven);
    }
    // A manual mapping is the operator's statement of what this download
    // holds for the title. Once every mapped file landed and nothing recorded
    // for the download is left undisposed, episode videos the operator chose
    // not to map (a seeding pack keeps them in its folder) do not make the
    // import incomplete, and neither do earlier rejections of files this pass
    // did not map. This deliberately accepts less than the whole advertised
    // pack; it stays a fallback unless every expected episode did land. A
    // released hold verifies with no pass of its own, so the pass count is
    // checked only when the reconcile reports one, and there any rejection
    // still blocks.
    let manual_members = if manual_pass_landed {
        artifact_member_completion_with_rejections(
            &artifacts,
            td,
            RejectedSources::NotMappedThisPass,
        )
    } else {
        artifact_members
    };
    let manual_scope_satisfied = manual_source_coverage == Some(true)
        && manual_members == ArtifactMemberCompletion::Terminal
        && match mode {
            ImportVerificationMode::Manual {
                expected_mapping_count: Some(expected),
            } => files_imported_this_pass == 0 || files_imported_this_pass >= expected,
            _ => false,
        };

    match expected_episode_units_with_release_evidence(app, td, release_evidence).await {
        ExpectedEpisodeResolution::Resolved(expected_episode_units) => {
            let expected_episode_units = if matches!(
                mode,
                ImportVerificationMode::Automatic | ImportVerificationMode::Retry
            ) {
                expected_episode_units_after_ignored_unmonitored(
                    app,
                    td,
                    &artifacts,
                    expected_episode_units,
                )
                .await?
            } else {
                expected_episode_units
            };
            if expected_episode_units.is_empty() {
                return Ok(VerificationOutcome::fallback_if(
                    all_sources_intentionally_ignored,
                ));
            }
            if successful_units.is_empty() {
                return Ok(NotProven);
            }
            let every_expected_unit_imported = expected_episode_units
                .iter()
                .all(|unit| successful_units.contains(unit));

            if manual_scope_satisfied {
                return Ok(if every_expected_unit_imported {
                    Proven
                } else {
                    Fallback
                });
            }

            // Retry reads the same evidence as the automatic import; its source
            // units also carry what its artifacts recorded (see above). With no
            // video left in the folder its units are those artifacts alone, and
            // a retry interrupted after moving part of the pack must not let
            // them narrow the advertised set.
            let source_units_can_narrow =
                !matches!(mode, ImportVerificationMode::Retry) || current_visible_files > 0;
            if source_units_can_narrow
                && let Some(source_units_complete) = source_video_expected_units_are_complete(
                    &source_video_units,
                    &successful_units,
                    &expected_episode_units,
                )
            {
                // Complete for the videos visible in the download folder, but
                // only every expected unit imported is proof of the whole.
                return Ok(if !source_units_complete {
                    NotProven
                } else if every_expected_unit_imported {
                    Proven
                } else {
                    Fallback
                });
            }

            return Ok(if every_expected_unit_imported {
                Proven
            } else {
                NotProven
            });
        }
        ExpectedEpisodeResolution::AtLeastOne(expected_episode_units) => {
            let expected_episode_units = if matches!(
                mode,
                ImportVerificationMode::Automatic | ImportVerificationMode::Retry
            ) {
                expected_episode_units_after_ignored_unmonitored(
                    app,
                    td,
                    &artifacts,
                    expected_episode_units,
                )
                .await?
            } else {
                expected_episode_units
            };
            if expected_episode_units.is_empty() {
                return Ok(VerificationOutcome::fallback_if(
                    all_sources_intentionally_ignored,
                ));
            }
            if successful_units.is_empty() {
                return Ok(NotProven);
            }

            return Ok(VerificationOutcome::fallback_if(
                expected_episode_units
                    .iter()
                    .any(|unit| successful_units.contains(unit)),
            ));
        }
        ExpectedEpisodeResolution::Unresolved => {
            if successful_units.is_empty() {
                return Ok(NotProven);
            }
            // A retry accepts what the automatic import accepts, once every
            // source its artifacts record has a terminal disposition.
            if matches!(mode, ImportVerificationMode::Retry)
                && artifact_members == ArtifactMemberCompletion::Incomplete
            {
                return Ok(NotProven);
            }
            if matches!(
                mode,
                ImportVerificationMode::Automatic | ImportVerificationMode::Retry
            ) && successful_units_cover_visible_files(
                successful_units.len(),
                current_visible_files,
            ) {
                return Ok(Fallback);
            }

            return Ok(VerificationOutcome::fallback_if(match mode {
                ImportVerificationMode::Automatic | ImportVerificationMode::Retry => {
                    files_imported_this_pass > 0 && rejected_units.is_empty()
                }
                ImportVerificationMode::Manual { .. } => manual_source_coverage.unwrap_or(false),
            }));
        }
        ExpectedEpisodeResolution::NotApplicable => {}
    }

    if successful_units.is_empty() {
        return Ok(NotProven);
    }

    Ok(VerificationOutcome::fallback_if(match mode {
        ImportVerificationMode::Automatic | ImportVerificationMode::Retry => {
            !successful_units.is_empty()
        }
        ImportVerificationMode::Manual { .. } => manual_source_coverage.unwrap_or(false),
    }))
}

fn source_video_expected_units_are_complete(
    source_video_units: &SourceVideoEpisodeResolution,
    successful_units: &HashSet<String>,
    expected_episode_units: &HashSet<String>,
) -> Option<bool> {
    match source_video_units {
        SourceVideoEpisodeResolution::Resolved(units) if !units.is_empty() => {
            let expected_source_units = units
                .iter()
                .filter(|unit| expected_episode_units.contains(*unit))
                .collect::<Vec<_>>();
            (!expected_source_units.is_empty()).then(|| {
                expected_source_units
                    .into_iter()
                    .all(|unit| successful_units.contains(unit))
            })
        }
        SourceVideoEpisodeResolution::Unmapped
        | SourceVideoEpisodeResolution::Resolved(_)
        | SourceVideoEpisodeResolution::NoVisibleVideos
        | SourceVideoEpisodeResolution::Unavailable => None,
    }
}

fn successful_units_cover_visible_files(
    successful_unit_count: usize,
    current_visible_files: usize,
) -> bool {
    current_visible_files > 0 && successful_unit_count >= current_visible_files
}

async fn expected_episode_units_after_ignored_unmonitored(
    app: &AppUseCase,
    td: &TrackedDownload,
    artifacts: &[crate::ImportArtifact],
    expected_episode_units: HashSet<String>,
) -> AppResult<HashSet<String>> {
    let ignored_unmonitored =
        ignored_unmonitored_expected_episode_ids(app, td, artifacts, &expected_episode_units)
            .await?;
    Ok(expected_episode_units
        .difference(&ignored_unmonitored)
        .cloned()
        .collect())
}

async fn ignored_unmonitored_expected_episode_ids(
    app: &AppUseCase,
    td: &TrackedDownload,
    artifacts: &[crate::ImportArtifact],
    expected_episode_units: &HashSet<String>,
) -> AppResult<HashSet<String>> {
    let Some(title_id) = tracked_title_id(td) else {
        return Ok(HashSet::new());
    };
    let ignored_episode_ids = artifacts
        .iter()
        .filter(|artifact| artifact.result == "ignored")
        .filter(|artifact| artifact_matches_tracked_title(artifact, title_id))
        .filter_map(|artifact| artifact.episode_id.as_deref())
        .map(str::trim)
        .filter(|episode_id| expected_episode_units.contains(*episode_id))
        .map(str::to_string)
        .collect::<HashSet<_>>();
    if ignored_episode_ids.is_empty() {
        return Ok(HashSet::new());
    }

    let ignored_episode_ids = ignored_episode_ids.into_iter().collect::<Vec<_>>();
    Ok(app
        .services
        .catalog
        .shows
        .get_episodes_by_ids(&ignored_episode_ids)
        .await?
        .into_iter()
        .filter(|episode| episode.title_id == title_id && !episode.monitored)
        .map(|episode| episode.id)
        .collect())
}

#[cfg(test)]
pub(super) async fn expected_episode_units(
    app: &AppUseCase,
    td: &TrackedDownload,
) -> ExpectedEpisodeResolution {
    expected_episode_units_with_release_evidence(app, td, None).await
}

async fn expected_episode_units_with_release_evidence(
    app: &AppUseCase,
    td: &TrackedDownload,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> ExpectedEpisodeResolution {
    let Some(title_id) = td.title_id.as_deref() else {
        return ExpectedEpisodeResolution::Unresolved;
    };
    let Some(title) = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await
        .ok()
        .flatten()
    else {
        return ExpectedEpisodeResolution::Unresolved;
    };

    if let Some(evidence) = release_evidence {
        match crate::import_workflow::expected_episode_ids_from_verified_pack(app, &title, evidence)
            .await
        {
            Ok(Some(expected)) => return ExpectedEpisodeResolution::Resolved(expected),
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, %title_id, "failed to verify completed download pack scope");
                return ExpectedEpisodeResolution::Unresolved;
            }
        }
    }

    if let Some(scope) = release_evidence.and_then(crate::import_workflow::ReleaseEvidence::scope)
        && let Some(expected) = crate::import_workflow::expected_episode_ids_from_submission_scope(
            app, &title, scope, true,
        )
        .await
    {
        return ExpectedEpisodeResolution::Resolved(expected);
    }

    let Some(release_title) = expected_episode_release_title(td, release_evidence) else {
        return ExpectedEpisodeResolution::NotApplicable;
    };
    let parse_context =
        crate::build_release_parse_context(&title, None, None, td.facet.as_stored());
    let parsed = crate::parse_release_metadata_for_target(&release_title, &parse_context);
    let Some(ep_meta) = parsed.episode.as_ref() else {
        return ExpectedEpisodeResolution::NotApplicable;
    };
    let season_str = ep_meta.season.unwrap_or(1).to_string();
    let episodes =
        crate::import_workflow::resolve_target_episodes(app, &title, ep_meta, &season_str).await;

    if episodes.is_empty() {
        return ExpectedEpisodeResolution::Unresolved;
    }

    let expected_lookup_count = if ep_meta.season.is_some() && !ep_meta.episode_numbers.is_empty() {
        ep_meta
            .episode_numbers
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .len()
    } else if !ep_meta.absolute_episode_numbers.is_empty() {
        ep_meta
            .absolute_episode_numbers
            .iter()
            .copied()
            .collect::<HashSet<_>>()
            .len()
    } else if ep_meta.absolute_episode.is_some() {
        if ep_meta.episode_numbers.is_empty() {
            1
        } else {
            ep_meta
                .episode_numbers
                .iter()
                .copied()
                .collect::<HashSet<_>>()
                .len()
        }
    } else {
        0
    };

    if expected_lookup_count > 0 && episodes.len() < expected_lookup_count {
        return ExpectedEpisodeResolution::Unresolved;
    }

    let all_expected_episode_ids = episodes
        .iter()
        .map(|episode| episode.id.clone())
        .collect::<HashSet<_>>();
    let monitored_expected_episode_ids = episodes
        .into_iter()
        .filter(|episode| episode.monitored)
        .map(|episode| episode.id)
        .collect::<HashSet<_>>();
    let expected_episode_ids = if monitored_expected_episode_ids.is_empty() {
        all_expected_episode_ids
    } else {
        monitored_expected_episode_ids
    };

    if ep_meta.release_type == crate::ParsedEpisodeReleaseType::SeasonPack
        && ep_meta.is_partial_season
        && ep_meta.episode_numbers.is_empty()
        && ep_meta.absolute_episode_numbers.is_empty()
        && ep_meta.special_absolute_episode_numbers.is_empty()
    {
        return ExpectedEpisodeResolution::AtLeastOne(expected_episode_ids);
    }

    ExpectedEpisodeResolution::Resolved(expected_episode_ids)
}

/// The release name used to derive the expected episode units when the
/// submission scope does not name them outright: the grab-history name on the
/// tracked download, then the durable release evidence (the indexer release
/// title for a Scryer grab, else the client's release name). Never the download
/// client's mutable display label — verification must not expect episodes a
/// relabelled item merely appears to hold; with no real name it is simply not
/// applicable.
fn expected_episode_release_title(
    td: &TrackedDownload,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> Option<String> {
    td.source_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .or_else(|| {
            release_evidence
                .and_then(|evidence| evidence.release_title(None))
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty())
        })
}

pub(super) async fn current_visible_video_file_count(
    app: &AppUseCase,
    td: &TrackedDownload,
    completed: Option<&CompletedDownload>,
) -> usize {
    let completed_lookup;
    let completed = match completed {
        Some(completed) => completed,
        None => {
            let Some(found) = find_completed_download(app, td, None).await else {
                return 0;
            };
            completed_lookup = found;
            &completed_lookup
        }
    };

    let source = crate::import::source::ImportSource::of(completed);
    let filter_samples = !td.facet.is_movie();
    crate::import_workflow::find_video_files(&source, filter_samples)
        .map_or_default(|files| files.len())
}

#[cfg(test)]
pub(super) async fn visible_source_files_have_terminal_dispositions(
    app: &AppUseCase,
    td: &TrackedDownload,
    artifacts: &[crate::ImportArtifact],
    completed: Option<&CompletedDownload>,
    skip_unrecorded_episode_sources: bool,
) -> Option<bool> {
    visible_source_files_have_terminal_dispositions_in_scope(
        app,
        td,
        artifacts,
        completed,
        skip_unrecorded_episode_sources,
        false,
        td.facet.is_movie(),
    )
    .await
}

/// Whether the import of this download places only its largest video: a
/// movie, or a film linked to a series special. The import picks the
/// series-movie path from the grab's submission scope, and so does this.
async fn imports_largest_video_only(
    app: &AppUseCase,
    td: &TrackedDownload,
    release_evidence: Option<&crate::import_workflow::ReleaseEvidence>,
) -> bool {
    if td.facet.is_movie() {
        return true;
    }
    match release_evidence.and_then(crate::import_workflow::ReleaseEvidence::scope) {
        Some(crate::SubmissionScope::SeriesMovie { .. }) => true,
        // A grab recorded before series-movie links names the film by a
        // legacy collection id; the import resolves it to the link.
        Some(crate::SubmissionScope::Collection { collection_id }) => matches!(
            app.services
                .catalog
                .shows
                .find_series_movie_link_by_legacy_collection_id(collection_id)
                .await,
            Ok(Some(_))
        ),
        _ => false,
    }
}

async fn visible_source_files_have_terminal_dispositions_in_scope(
    app: &AppUseCase,
    td: &TrackedDownload,
    artifacts: &[crate::ImportArtifact],
    completed: Option<&CompletedDownload>,
    skip_unrecorded_episode_sources: bool,
    skip_rejected_episode_sources: bool,
    largest_video_only: bool,
) -> Option<bool> {
    let completed_lookup;
    let completed = match completed {
        Some(completed) => completed,
        None => {
            let found = find_completed_download(app, td, None).await?;
            completed_lookup = found;
            &completed_lookup
        }
    };
    let is_movie = td.facet.is_movie();
    let filter_samples = !is_movie;
    let mut files = crate::import_workflow::find_video_files(
        &crate::import::source::ImportSource::of(completed),
        filter_samples,
    )
    .ok()?;
    // The import picks the largest video among the download's extracted
    // archive contents and its loose files. When the recorded success came
    // out of the extraction workspace, every loose video here was smaller and
    // never a candidate, so one with no rows (a trailer, a sample) cannot
    // block; one that does have rows must still be terminal. Decided from the
    // rows alone: a success is required, so nothing settles without one.
    let imported_from_workspace = largest_video_only
        && artifacts.iter().any(|artifact| {
            matches!(artifact.result.as_str(), "imported" | "already_present")
                && artifact.workspace_relative_path.is_some()
        });
    if largest_video_only && !imported_from_workspace && files.len() > 1 {
        // The movie and series-movie import paths select exactly one video,
        // the largest, and record an artifact only for it. Samples, proofs,
        // and extras beside it never get a disposition, so demanding one for
        // every visible video can never be satisfied and sent the download
        // back to ImportPending on every poll, re-importing the same movie
        // each time. Verify what the import could actually have imported. A
        // series movie lists its videos with the series sample filter, as its
        // import does, so the largest here is the file it picked.
        if let Ok(largest) = crate::import_workflow::pick_largest_file(&files) {
            files.retain(|file| *file == largest);
        }
    }
    if files.is_empty() {
        return Some(
            artifact_member_completion(artifacts, td) != ArtifactMemberCompletion::Incomplete,
        );
    }

    // A manual import records rows only for the files the operator mapped.
    // Featurettes, alternate cuts, and files left unselected beside them never
    // get a disposition, so demanding one can never be satisfied and left the
    // download blocked after every mapping landed. Those unrecorded leftovers
    // are not part of what was imported; the mapping count and expected-episode
    // coverage in the caller still decide completeness. A file that does have
    // rows (a rejected or failed mapping) must still be terminal. Automatic and
    // retry passes keep demanding a disposition: the automatic importer skips
    // unparseable files without a row, and there that missing row is the only
    // evidence an episode was never imported.
    let skip_unrecorded = skip_unrecorded_episode_sources && !is_movie;
    let skip_rejected = skip_rejected_episode_sources && !is_movie;
    let mut visible_file_name_counts: HashMap<String, usize> = HashMap::new();
    for file in &files {
        *visible_file_name_counts
            .entry(normalized_source_file_name(file))
            .or_default() += 1;
    }
    for file in files {
        let normalized_file_name = normalized_source_file_name(&file);
        let allow_filename_fallback = visible_file_name_counts
            .get(&normalized_file_name)
            .copied()
            .unwrap_or_default()
            == 1;
        let Some(rows) = import_artifact_rows_for_source_file(
            &file,
            completed,
            artifacts,
            allow_filename_fallback,
        ) else {
            if skip_unrecorded || imported_from_workspace {
                continue;
            }
            return Some(false);
        };
        if skip_rejected
            && artifact_source_disposition(&rows) == ArtifactSourceDisposition::Rejected
        {
            continue;
        }
        if !artifact_source_is_terminal(&rows, td) {
            return Some(false);
        }
    }

    Some(true)
}

pub(super) async fn visible_source_episode_units(
    app: &AppUseCase,
    td: &TrackedDownload,
    artifacts: &[crate::ImportArtifact],
    completed: Option<&CompletedDownload>,
) -> SourceVideoEpisodeResolution {
    let completed_lookup;
    let completed = match completed {
        Some(completed) => completed,
        None => {
            let Some(found) = find_completed_download(app, td, None).await else {
                return SourceVideoEpisodeResolution::Unavailable;
            };
            completed_lookup = found;
            &completed_lookup
        }
    };

    let Some(title_id) = td.title_id.as_deref() else {
        return SourceVideoEpisodeResolution::Unavailable;
    };
    let Some(title) = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await
        .ok()
        .flatten()
    else {
        return SourceVideoEpisodeResolution::Unavailable;
    };

    let source = crate::import::source::ImportSource::of(&completed);
    let filter_samples = !td.facet.is_movie();
    let files = match crate::import_workflow::find_video_files(&source, filter_samples) {
        Ok(files) => files,
        Err(_) => {
            return artifact_source_episode_units(artifacts)
                .unwrap_or(SourceVideoEpisodeResolution::Unavailable);
        }
    };
    if files.is_empty() {
        return artifact_source_episode_units(artifacts)
            .unwrap_or(SourceVideoEpisodeResolution::NoVisibleVideos);
    }

    let parse_context =
        crate::build_release_parse_context(&title, None, None, td.facet.as_stored());
    let mut visible_file_name_counts: HashMap<String, usize> = HashMap::new();
    for file in &files {
        *visible_file_name_counts
            .entry(normalized_source_file_name(file))
            .or_default() += 1;
    }
    let mut units = HashSet::new();
    for file in files {
        let normalized_file_name = normalized_source_file_name(&file);
        let allow_filename_fallback = visible_file_name_counts
            .get(&normalized_file_name)
            .copied()
            .unwrap_or_default()
            == 1;
        if let Some(artifact_units) = episode_units_from_import_artifacts_for_source_file(
            &file,
            completed,
            artifacts,
            allow_filename_fallback,
        ) {
            units.extend(artifact_units);
            continue;
        }

        let file_name = file
            .file_name()
            .and_then(|value| value.to_str())
            .map(str::to_string)
            .unwrap_or_else(|| file.to_string_lossy().into_owned());
        let parsed = crate::parse_release_metadata_for_target(&file_name, &parse_context);
        let Some(ep_meta) = parsed.episode.as_ref() else {
            tracing::debug!(
                file = %file.display(),
                source = %completed.name,
                "verify_import: visible source video did not parse to an episode"
            );
            return SourceVideoEpisodeResolution::Unmapped;
        };
        let season_str = ep_meta.season.unwrap_or(1).to_string();
        let episodes =
            crate::import_workflow::resolve_target_episodes(app, &title, ep_meta, &season_str)
                .await;
        if episodes.is_empty() {
            tracing::debug!(
                file = %file.display(),
                title_id = %title.id,
                source = %completed.name,
                "verify_import: visible source video did not resolve to catalog episodes"
            );
            return SourceVideoEpisodeResolution::Unmapped;
        }
        units.extend(episodes.into_iter().map(|episode| episode.id));
    }

    if units.is_empty() {
        SourceVideoEpisodeResolution::NoVisibleVideos
    } else {
        SourceVideoEpisodeResolution::Resolved(units)
    }
}

fn artifact_source_episode_units(
    artifacts: &[crate::ImportArtifact],
) -> Option<SourceVideoEpisodeResolution> {
    let mut grouped_units: HashMap<ImportArtifactSourceKey, HashSet<String>> = HashMap::new();
    for artifact in artifacts {
        let Some(source_key) = import_artifact_source_key(artifact) else {
            return Some(SourceVideoEpisodeResolution::Unmapped);
        };
        let group = grouped_units.entry(source_key).or_default();
        if let Some(episode_id) = artifact
            .episode_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            group.insert(episode_id.to_string());
        }
    }

    if grouped_units.is_empty() {
        return None;
    }

    let mut units = HashSet::new();
    for group_units in grouped_units.into_values() {
        if group_units.is_empty() {
            return Some(SourceVideoEpisodeResolution::Unmapped);
        }
        units.extend(group_units);
    }

    if units.is_empty() {
        Some(SourceVideoEpisodeResolution::Unmapped)
    } else {
        Some(SourceVideoEpisodeResolution::Resolved(units))
    }
}

/// How member completion treats a source whose rows are only rejections.
#[derive(Clone, Copy, Eq, PartialEq)]
enum RejectedSources {
    /// The rejection stands: the download is incomplete.
    Blocking,
    /// Every mapping of the current manual pass landed, so the rejected
    /// source was not part of it and is left out of the verdict.
    NotMappedThisPass,
}

fn artifact_member_completion(
    artifacts: &[crate::ImportArtifact],
    td: &TrackedDownload,
) -> ArtifactMemberCompletion {
    artifact_member_completion_with_rejections(artifacts, td, RejectedSources::Blocking)
}

fn artifact_member_completion_with_rejections(
    artifacts: &[crate::ImportArtifact],
    td: &TrackedDownload,
    rejected_sources: RejectedSources,
) -> ArtifactMemberCompletion {
    let Some(groups) = import_artifact_source_groups(artifacts) else {
        return ArtifactMemberCompletion::Incomplete;
    };
    if groups.is_empty() {
        return ArtifactMemberCompletion::Incomplete;
    }

    let mut all_ignored = true;
    for rows in groups.values() {
        match artifact_source_disposition(rows) {
            ArtifactSourceDisposition::Successful => all_ignored = false,
            ArtifactSourceDisposition::Ignored
                if ignored_artifact_rows_match_tracked_title(rows, td) => {}
            ArtifactSourceDisposition::Rejected
                if rejected_sources == RejectedSources::NotMappedThisPass => {}
            ArtifactSourceDisposition::Ignored
            | ArtifactSourceDisposition::Rejected
            | ArtifactSourceDisposition::Undisposed => {
                return ArtifactMemberCompletion::Incomplete;
            }
        }
    }

    if all_ignored {
        ArtifactMemberCompletion::AllIntentionallyIgnored
    } else {
        ArtifactMemberCompletion::Terminal
    }
}

fn artifact_source_is_terminal(artifacts: &[&crate::ImportArtifact], td: &TrackedDownload) -> bool {
    match artifact_source_disposition(artifacts) {
        ArtifactSourceDisposition::Successful => true,
        ArtifactSourceDisposition::Ignored => {
            ignored_artifact_rows_match_tracked_title(artifacts, td)
        }
        ArtifactSourceDisposition::Rejected | ArtifactSourceDisposition::Undisposed => false,
    }
}

fn import_artifact_source_groups(
    artifacts: &[crate::ImportArtifact],
) -> Option<HashMap<ImportArtifactSourceKey, Vec<&crate::ImportArtifact>>> {
    let mut groups: HashMap<ImportArtifactSourceKey, Vec<&crate::ImportArtifact>> = HashMap::new();
    for artifact in artifacts {
        let source_key = import_artifact_source_key(artifact)?;
        groups.entry(source_key).or_default().push(artifact);
    }

    Some(groups)
}

fn tracked_title_id(td: &TrackedDownload) -> Option<&str> {
    td.title_id
        .as_deref()
        .map(str::trim)
        .filter(|id| !id.is_empty())
}

fn artifact_matches_tracked_title(artifact: &crate::ImportArtifact, title_id: &str) -> bool {
    artifact.title_id.as_deref().map(str::trim) == Some(title_id)
}

fn ignored_artifact_rows_match_tracked_title(
    artifacts: &[&crate::ImportArtifact],
    td: &TrackedDownload,
) -> bool {
    let Some(title_id) = tracked_title_id(td) else {
        return false;
    };
    artifacts
        .iter()
        .filter(|artifact| artifact.result == "ignored")
        .all(|artifact| artifact_matches_tracked_title(artifact, title_id))
}

fn artifact_source_disposition(artifacts: &[&crate::ImportArtifact]) -> ArtifactSourceDisposition {
    let mut has_ignored = false;
    let mut has_rejected = false;
    let mut has_undisposed = false;
    for artifact in artifacts {
        match artifact.result.as_str() {
            "imported" | "already_present" => return ArtifactSourceDisposition::Successful,
            "ignored" => has_ignored = true,
            "rejected" => has_rejected = true,
            _ => has_undisposed = true,
        }
    }

    if has_rejected {
        ArtifactSourceDisposition::Rejected
    } else if has_ignored && !has_undisposed {
        ArtifactSourceDisposition::Ignored
    } else {
        ArtifactSourceDisposition::Undisposed
    }
}

fn episode_units_from_import_artifacts_for_source_file(
    file: &Path,
    completed: &CompletedDownload,
    artifacts: &[crate::ImportArtifact],
    allow_filename_fallback: bool,
) -> Option<HashSet<String>> {
    let relative_path = file
        .strip_prefix(&completed.dest_dir)
        .ok()
        .map(path_to_stored_string)
        .filter(|path| !path.is_empty());
    if let Some(relative_path) = relative_path.as_deref() {
        let relative_matches = artifacts.iter().filter(|artifact| {
            artifact.relative_path.as_deref().map(str::trim) == Some(relative_path)
        });
        if let Some(units) = episode_units_from_artifact_rows(relative_matches) {
            return Some(units);
        }
    }

    if !allow_filename_fallback {
        return None;
    }

    let normalized_file_name = normalized_source_file_name(file);
    let file_name_matches = artifacts.iter().filter(|artifact| {
        artifact
            .normalized_file_name
            .trim()
            .eq_ignore_ascii_case(&normalized_file_name)
    });
    let file_name_matches = file_name_matches.collect::<Vec<_>>();
    if !artifact_rows_have_unique_source_key(&file_name_matches) {
        return None;
    }

    episode_units_from_artifact_rows(file_name_matches.into_iter())
}

fn import_artifact_rows_for_source_file<'a>(
    file: &Path,
    completed: &CompletedDownload,
    artifacts: &'a [crate::ImportArtifact],
    allow_filename_fallback: bool,
) -> Option<Vec<&'a crate::ImportArtifact>> {
    let relative_path = file
        .strip_prefix(&completed.dest_dir)
        .ok()
        .map(path_to_stored_string)
        .filter(|path| !path.is_empty());
    if let Some(relative_path) = relative_path.as_deref() {
        let rows = artifacts
            .iter()
            .filter(|artifact| {
                artifact.relative_path.as_deref().map(str::trim) == Some(relative_path)
            })
            .collect::<Vec<_>>();
        if !rows.is_empty() {
            return Some(rows);
        }
    }

    if !allow_filename_fallback {
        return None;
    }

    let normalized_file_name = normalized_source_file_name(file);
    let rows = artifacts
        .iter()
        .filter(|artifact| {
            artifact
                .normalized_file_name
                .trim()
                .eq_ignore_ascii_case(&normalized_file_name)
        })
        .collect::<Vec<_>>();
    (!rows.is_empty() && artifact_rows_have_unique_source_key(&rows)).then_some(rows)
}

fn episode_units_from_artifact_rows<'a>(
    artifacts: impl Iterator<Item = &'a crate::ImportArtifact>,
) -> Option<HashSet<String>> {
    let mut units = HashSet::new();
    for artifact in artifacts {
        if let Some(episode_id) = artifact
            .episode_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            units.insert(episode_id.to_string());
        }
    }

    (!units.is_empty()).then_some(units)
}

/// The library unit an artifact accounts for: its episode when known,
/// otherwise its media kind and file name.
fn import_artifact_logical_unit(artifact: &crate::ImportArtifact) -> String {
    artifact
        .episode_id
        .clone()
        .unwrap_or_else(|| format!("{}:{}", artifact.media_kind, artifact.normalized_file_name))
}

/// One distinct success recorded for a download: a source file landing as a
/// library unit.
type SuccessfulImportUnit = (Option<ImportArtifactSourceKey>, String);

/// Successes the artifacts record as imported or already present: every
/// such row, and the distinct source-and-unit pairs those rows cover.
pub(super) struct RecordedImportSuccesses {
    success_rows: usize,
    units: HashSet<SuccessfulImportUnit>,
}

impl RecordedImportSuccesses {
    pub(super) fn from_artifacts(artifacts: &[crate::ImportArtifact]) -> Self {
        let mut success_rows = 0;
        let mut units = HashSet::new();
        for artifact in artifacts
            .iter()
            .filter(|artifact| matches!(artifact.result.as_str(), "imported" | "already_present"))
        {
            success_rows += 1;
            units.insert((
                import_artifact_source_key(artifact),
                import_artifact_logical_unit(artifact),
            ));
        }
        Self {
            success_rows,
            units,
        }
    }

    /// Success rows recorded since `before`, including another row for a
    /// source and unit that had already succeeded. Verification reads this.
    pub(super) fn success_rows_added_since(&self, before: &Self) -> usize {
        self.success_rows.saturating_sub(before.success_rows)
    }

    /// Source-and-unit pairs whose first success was recorded since
    /// `before`. Only this is progress for the execution backoff.
    pub(super) fn new_units_since(&self, before: &Self) -> usize {
        self.units.difference(&before.units).count()
    }
}

/// The source file an artifact was recorded for: its path relative to the
/// completed download's folder when known, then its path in the archive
/// workspace, otherwise its file name.
fn import_artifact_source_key(artifact: &crate::ImportArtifact) -> Option<ImportArtifactSourceKey> {
    if let Some(relative_path) = artifact
        .relative_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(ImportArtifactSourceKey::RelativePath(
            relative_path.to_string(),
        ));
    }
    if let Some(workspace_path) = artifact
        .workspace_relative_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return Some(ImportArtifactSourceKey::WorkspacePath(
            workspace_path.to_string(),
        ));
    }

    let normalized_file_name = artifact.normalized_file_name.trim();
    if normalized_file_name.is_empty() {
        None
    } else {
        Some(ImportArtifactSourceKey::NormalizedFileName(
            normalized_file_name.to_ascii_lowercase(),
        ))
    }
}

fn artifact_rows_have_unique_source_key(artifacts: &[&crate::ImportArtifact]) -> bool {
    let mut source_keys = artifacts
        .iter()
        .filter_map(|artifact| import_artifact_source_key(artifact))
        .collect::<HashSet<_>>();
    if source_keys.len() <= 1 {
        return true;
    }

    source_keys.retain(|key| {
        matches!(
            key,
            ImportArtifactSourceKey::RelativePath(_) | ImportArtifactSourceKey::WorkspacePath(_)
        )
    });
    source_keys.len() <= 1
}

fn normalized_source_file_name(file: &Path) -> String {
    file.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_ascii_lowercase())
        .unwrap_or_else(|| file.to_string_lossy().to_ascii_lowercase())
}

#[cfg(all(test, unit_test_group = "2"))]
mod expected_episode_release_title_tests {
    use super::*;
    use scryer_domain::Id;

    fn tracked_download(source_title: Option<&str>, display_label: &str) -> TrackedDownload {
        TrackedDownload {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            id: "client-1:dl-1".to_string(),
            client_id: "client-1".to_string(),
            client_type: "qbittorrent".to_string(),
            client_item: DownloadQueueItem {
                post_processing_stage: None,
                supports_pause: true,
                supports_resume: true,
                client_job_protocol: None,
                id: Id::new().0,
                title_id: Some("title-1".to_string()),
                episode_id: None,
                title_name: display_label.to_string(),
                facet: Some("series".to_string()),
                category: None,
                client_id: "client-1".to_string(),
                client_name: "qBittorrent".to_string(),
                client_type: "qbittorrent".to_string(),
                state: DownloadQueueState::Completed,
                progress_percent: 100,
                import_transfer_phase: None,
                import_transfer_bytes: None,
                import_transfer_total_bytes: None,
                import_transfer_started_at: None,
                import_transfer_updated_at: None,
                size_bytes: None,
                downloaded_bytes: None,
                remaining_seconds: None,
                queued_at: None,
                last_updated_at: None,
                attention_required: false,
                attention_reason_code: None,
                attention_reason: None,
                download_client_item_id: "dl-1".to_string(),
                download_id: None,
                import_status: None,
                import_type: None,
                import_error_code: None,
                import_error_message: None,
                imported_at: None,
                delete_status: None,
                delete_error_message: None,
                source_provider: None,
                is_scryer_origin: false,
                tracked_state: None,
                tracked_status: None,
                tracked_status_messages: vec![],
                tracked_match_type: None,
                tracked_import_retry_at: None,
                seeding: None,
                attention_declared_extent: None,
                attention_source_fault: None,
            },
            completed_source: None,
            state: TrackedDownloadState::ImportPending,
            status: TrackedDownloadStatus::Ok,
            status_messages: vec![],
            title_id: Some("title-1".to_string()),
            facet: crate::RecordedFacet::Known(scryer_domain::MediaFacet::Series),
            source_title: source_title.map(str::to_string),
            indexer: None,
            job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
            added_at: None,
            notified_manual_interaction: false,
            match_type: TitleMatchType::TitleParse,
            is_trackable: true,
            import_attempted: false,
            waiting_for_completed_history: false,
            path_missing_since: None,
            no_video_import_retry: None,
            import_execution_retry: None,
            stalled_import_passes: 0,
            import_hold: None,
            skip_reacquire_on_failure: false,
            manual_failure_cleanup: false,
            blocklist_confirmation_failed: false,
            burned_by_import_gate: false,
            snapshot_missing_since: None,
            retained_in_client_after_cleanup: false,
            failed_without_grab_recheck: None,
        }
    }

    #[test]
    fn expected_episode_release_title_prefers_release_evidence_over_display_label() {
        let td = tracked_download(None, "Renamed by the user in the client");
        let evidence = crate::import_workflow::ReleaseEvidence::DownloaderObservation {
            release_name: Some("Harbor.Pals.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb".to_string()),
            profile_slot: scryer_domain::ProfileSlot::main(),
        };

        assert_eq!(
            expected_episode_release_title(&td, Some(&evidence)).as_deref(),
            Some("Harbor.Pals.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb")
        );
    }

    #[test]
    fn expected_episode_release_title_keeps_grab_history_first_and_never_uses_display_label() {
        let td = tracked_download(
            Some("Harbor.Pals.S01E02.1080p.WEB-DL.H264-GRP"),
            "Renamed by the user in the client",
        );
        let evidence = crate::import_workflow::ReleaseEvidence::DownloaderObservation {
            release_name: Some("Harbor.Pals.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb".to_string()),
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        assert_eq!(
            expected_episode_release_title(&td, Some(&evidence)).as_deref(),
            Some("Harbor.Pals.S01E02.1080p.WEB-DL.H264-GRP")
        );

        // No grab history and no release evidence: the display label is not a
        // release name, so the expectation is simply not applicable.
        let no_evidence = tracked_download(Some("  "), "Renamed by the user in the client");
        let empty_evidence = crate::import_workflow::ReleaseEvidence::DownloaderObservation {
            release_name: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        assert_eq!(
            expected_episode_release_title(&no_evidence, Some(&empty_evidence)),
            None
        );
        assert_eq!(expected_episode_release_title(&no_evidence, None), None);
    }
}
