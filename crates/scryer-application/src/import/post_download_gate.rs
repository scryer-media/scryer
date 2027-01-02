use std::collections::HashSet;
use std::path::Path;

use crate::domain_events::{DomainEventActor, new_title_domain_event, title_context_snapshot};
use crate::media::release_labels::{
    parse_analysis_audio_codec, resolve_release_labels_from_analysis,
};
use crate::release_parser::AudioCodec;
use crate::{
    AppError, AppUseCase, NewBlocklistEntry, ReleaseDownloadAttemptOutcome,
    acquisition::convergence::CoverageReopen, normalize_release_attempt_hint,
    normalize_release_name,
};
use scryer_domain::{
    DomainEventPayload, ImportRejectedEventData, ImportSkipReason, ImportStatus, MediaFacet, Title,
};
use tracing::warn;

use crate::reason_codes::IntoReasonCode;

crate::reason_codes! {
    /// Why the import gate held or refused a file.
    pub enum ImportGateReason {
        /// The source changed after its probe. Kept beside the hold as its narrower code.
        SourceChangedAfterProbe => "source_changed_after_probe",
        /// The source changed between its probe and the import.
        ImportSourceChangedAfterProbe => "import_source_changed_after_probe",
        /// The source could not be read to notice a later change.
        SourceSnapshotUnavailable => "import_source_snapshot_unavailable",
        /// A disc waits for a decision.
        DiscReviewRequired => "disc_review_required",
        /// The media analysis did not settle what the file is.
        MediaAnalysisReviewRequired => "media_analysis_review_required",
        /// A post-download rule failed to evaluate. The gate cannot tell whether the
        /// failing rule would have refused the file, so the import is held for the
        /// operator instead of proceeding as though every rule had passed.
        PostDownloadRuleError => "post_download_rule_error",
        /// The probe reports no running time.
        SampleRuntimeZero => "sample_runtime_zero",
        /// The file is too short to be more than a sample.
        SampleRuntimeTooShort => "sample_runtime_too_short",
        /// The running time could not be read.
        SampleRuntimeIndeterminate => "sample_runtime_indeterminate",
        /// The file is too small for its codec and running time.
        SampleSizeImplausibleForRuntime => "sample_size_implausible_for_runtime",
        /// The running time is too far from the expected one.
        RuntimeOutOfBand => "runtime_out_of_band",
        /// An automatic replacement held back for manual resolution because the
        /// incoming file's duration is implausible against the file it would
        /// overwrite.
        ReplaceBlockedRuntimeMismatch => "replace_blocked_runtime_mismatch",
        /// The analyzed pass vetoed the import outright.
        TruthBlocked => "truth_blocked",
        /// The release landed in a worse quality tier than it advertised.
        TruthQualityDowngrade => "truth_quality_downgrade",
        /// The profile vetoes the file over a property its release name never
        /// disclosed. This is burned so convergence can seek another candidate.
        TruthVetoed => "truth_vetoed",
        /// The file is not a valid video.
        InvalidFile => "invalid_file",
        /// A required audio language is missing.
        LanguageMismatch => "language_mismatch",
        /// A post-download rule refused the file.
        PostDownloadRuleBlocked => "post_download_rule_blocked",
        /// The file is in another quality tier than the release announced.
        QualityMismatch => "quality_mismatch",
        /// The library or the quality profile does not let this import land.
        PolicyMismatch => "policy_mismatch",
        /// The library already holds a file as good or better.
        AlreadyImported => "already_imported",
        /// An additional-file import names more than one episode.
        AdditionalFileMultiEpisode => "additional_file_multi_episode",
        /// The file is too short for the episodes the release claims.
        CoverageRuntimeMismatch => "coverage_runtime_mismatch",
        /// A movie download holds several episodes. Recorded on the held import's
        /// artifact.
        MovieDownloadHoldsEpisodes => "movie_download_holds_episodes",
    }
}

crate::reason_codes! {
    /// Why a file of a series download was ignored or held before any episode
    /// could take it.
    pub enum EpisodeResolutionReason {
        /// The pack's exact catalog scope could not be proven.
        UnresolvedPackScope => "unresolved_pack_scope",
        /// The release holds a season's extras, not its episodes.
        SeasonExtrasRelease => "season_extras_release",
        /// The file resolves to no episode of the title.
        EpisodeNotFoundForTitle => "episode_not_found_for_title",
        /// The file resolves to an episode outside the grabbed release.
        EpisodeOutsideGrabbedRelease => "episode_outside_grabbed_release",
        /// The release numbering has several equally good readings.
        AnimeNumberingAmbiguous => "anime_numbering_ambiguous",
        /// The pack's alternate numbering has several readings.
        AmbiguousPackAlternateNumbering => "ambiguous_pack_alternate_numbering",
        /// A pack member's number has several readings.
        AmbiguousPackNumbering => "ambiguous_pack_numbering",
        /// The member belongs to a disc folder.
        DiscLayoutMember => "disc_layout_member",
        /// The member names another title.
        MemberTitleMismatch => "member_title_mismatch",
        /// The member is an extra, not an episode.
        AuxiliaryVideo => "auxiliary_video",
        /// The member's folders name different seasons.
        ConflictingSeasonFolders => "conflicting_season_folders",
        /// The member's name says no episode.
        UnparseablePackMember => "unparseable_pack_member",
        /// The member's folder and name give different seasons.
        MemberSeasonConflict => "member_season_conflict",
        /// The member's name gives conflicting episodes.
        MemberIdentityConflict => "member_identity_conflict",
        /// Several members map to one episode.
        DuplicatePackEpisodeMapping => "duplicate_pack_episode_mapping",
        /// The member's episode is outside the seasons the pack declares.
        EpisodeOutsideDeclaredPackSeasons => "episode_outside_declared_pack_seasons",
    }
}

crate::reason_union! {
    /// Why an import did not take a file.
    pub enum ImportRejectionReason {
        /// The import gate's own reasons.
        Gate(ImportGateReason),
        /// What the media areas say about the file.
        Media(crate::MediaReason),
        /// What the import area says about the download.
        Import(crate::ImportReason),
        /// What the comparison with the library says.
        Admission(crate::GrabAdmissionReason),
        /// What naming the file's episode came to.
        Episode(EpisodeResolutionReason),
    }
}

pub(crate) enum ImportedFileGateDecision {
    Accepted(Box<ImportedFileAcceptance>),
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    Rejected(ImportedFileRejection),
}

pub(crate) struct ImportedFileAcceptance {
    pub analysis: Option<crate::MediaFileAnalysis>,
    pub scan_error: Option<String>,
    pub rule_file_doc: Option<scryer_rules::FileDoc>,
    /// Set when the file was accepted but a required audio language could not be
    /// verified (untagged tracks, or the requirement could not be resolved).
    /// Currently emitted as an operator `warn!` log line at import time; the
    /// durable/UI review surface is deferred.
    pub audio_language_warning: Option<String>,
    /// Set when an operator-chosen file was imported although it is shorter
    /// than its container declares. The import result carries it as a
    /// warning with [`crate::MediaReason::ProbeContainerTruncated`].
    pub container_truncation: Option<ContainerTruncation>,
}

/// A file imported although it is shorter than its container declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ContainerTruncation {
    /// The structure behind the warning, its declared end and the file's
    /// length; `None` when the probe could not name them.
    pub declared_extent: Option<scryer_media_types::DeclaredExtent>,
}

pub(crate) struct PreparedImportCandidate {
    pub parsed: crate::ParsedReleaseMetadata,
    pub accepted: Box<ImportedFileAcceptance>,
    pub rescore_changes: Vec<String>,
    pub source_snapshot: scryer_domain::ImportSourceSnapshot,
    /// The listing snapshot of the Scryer grab this file came from; `None`
    /// for scans and adopted downloads.
    pub release_listing_json: Option<String>,
    /// The file this one was made from, for a transcode Scryer places. The
    /// placement writes it on the new row before the row takes any role or
    /// replaces any file, and gives the new row's id to `media_file_id`.
    pub produced_from: Option<crate::MediaFileSource>,
    /// For a transcode that replaces its original: what was proven, before
    /// the original went, about the paired title's file for the same film.
    pub(crate) paired_link_proof: Option<crate::import_workflow::film_link::PairedLinkProof>,
}

pub(crate) struct PostDownloadAcquisitionDecision {
    pub parsed: crate::ParsedReleaseMetadata,
    pub score: i32,
    /// Where the imported file's quality sits in the profile's ordering.
    /// Admission compares this before it looks at the score.
    pub tier_index: Option<usize>,
    /// PROPER/REPACK rank of the release, compared between tier and score (D9).
    /// From the same scoring pass as `score`, so the import side cannot read a
    /// different revision than the grab side did for the same release.
    pub revision: i32,
    /// Standing against the title's audio language preferences, from the same
    /// pass as `score`: the probed tracks when the file was measured.
    pub language: crate::AudioLanguageRank,
    /// Whether the analyzed evidence contradicted the announcement.
    ///
    /// Acted on before admission by [`resolve_truth_verdict_action`], which is
    /// the only place that turns a verdict into an import decision.
    pub truth_verdict: crate::canonical_scoring::TruthVerdict,
    pub scoring_log: Option<String>,
}

/// The title's bad-file content identities for one import unit of work.
///
/// Only entries that gate imports: content a wrong-content report marked may
/// be right for another episode, so it still imports. Read at most once, by the first file the gate prepares, so a season pack
/// costs one indexed read rather than one per episode. A failed read is not
/// kept: that file is held, and the next file tries again.
pub(crate) struct TitleBadFiles {
    title_id: String,
    identities: tokio::sync::OnceCell<Vec<scryer_domain::BlocklistContentIdentity>>,
}

impl TitleBadFiles {
    pub(crate) fn for_title(title_id: &str) -> Self {
        Self {
            title_id: title_id.to_string(),
            identities: tokio::sync::OnceCell::new(),
        }
    }

    /// Whether the proven content matches one of the title's bad files.
    pub(crate) async fn matches(
        &self,
        app: &AppUseCase,
        title_id: &str,
        proof: &scryer_domain::ImportContentProof,
    ) -> crate::AppResult<bool> {
        if title_id != self.title_id {
            // A caller handed another title's set; never judge one title's
            // file by another's entries.
            let identity = crate::media_issues::content_identity(proof);
            return Ok(app
                .services
                .workflow
                .blocklist_repo
                .find_content_block(title_id, &identity)
                .await?
                .is_some());
        }
        Ok(self
            .identities(app)
            .await?
            .iter()
            .any(|identity| crate::media_issues::content_matches_proof(identity, proof)))
    }

    async fn identities<'a>(
        &'a self,
        app: &AppUseCase,
    ) -> crate::AppResult<&'a [scryer_domain::BlocklistContentIdentity]> {
        Ok(self
            .identities
            .get_or_try_init(|| async {
                app.services
                    .workflow
                    .blocklist_repo
                    .list_import_blocking_identities_for_title(&self.title_id)
                    .await
                    .map(|rows| rows.into_iter().map(|(_, identity)| identity).collect())
            })
            .await?
            .as_slice())
    }

    /// Hold an upgrade that would replace a file marked bad.
    ///
    /// `incumbents` are the files the upgrade would retire. A mark holds the
    /// upgrade whether or not its report blocks imports of the same content,
    /// so the marks are read for every upgrade: one indexed read by file id.
    /// A failed read holds the upgrade.
    pub(crate) async fn upgrade_refusal(
        &self,
        app: &AppUseCase,
        incumbents: &[&crate::TitleMediaFile],
    ) -> Option<ImportedFileRejection> {
        let first = incumbents.first()?;
        let first_path = crate::stored_paths::stored_path_to_path_buf(&first.file_path);
        let ids: Vec<String> = incumbents.iter().map(|file| file.id.clone()).collect();
        match app
            .services
            .workflow
            .blocklist_repo
            .marked_bad_file_ids(&ids)
            .await
        {
            Ok(marked) => incumbents
                .iter()
                .find(|file| marked.contains(&file.id))
                .map(|file| {
                    bad_incumbent_rejection(&crate::stored_paths::stored_path_to_path_buf(
                        &file.file_path,
                    ))
                }),
            Err(error) => Some(content_block_lookup_rejection(&first_path, error)),
        }
    }

    /// Why a film file must not follow into this title, which shares the
    /// film with its paired title: the follow would retire `incumbent` while
    /// it is marked bad, or place content this title refuses. A follow
    /// passes the same bad-file checks as an import into this title, and
    /// neither title's marks apply to the other. A title with no bad-file
    /// entries costs one indexed read, and one more when the follow retires a
    /// file; the new file is sampled only when the title has entries.
    pub(crate) async fn follow_refusal(
        &self,
        app: &AppUseCase,
        incumbent: Option<&crate::TitleMediaFile>,
        new_file: &Path,
    ) -> Option<ImportRejectionReason> {
        if let Some(incumbent) = incumbent
            && let Some(rejection) = self.upgrade_refusal(app, &[incumbent]).await
        {
            return Some(rejection.recycle_reason);
        }
        let identities = match self.identities(app).await {
            Ok([]) => return None,
            Ok(identities) => identities.iter().collect::<Vec<_>>(),
            Err(_) => return Some(crate::MediaReason::BadFileLookupFailed.into()),
        };
        match crate::media_issues::reported_content_among(new_file, &identities).await {
            Ok(Some(_)) => Some(crate::MediaReason::ImportMatchesBadFile.into()),
            Ok(None) => None,
            Err(_) => Some(crate::MediaReason::BadFileLookupFailed.into()),
        }
    }
}

#[derive(Debug)]
pub struct ImportedFileRejection {
    pub message: String,
    pub recycle_reason: ImportRejectionReason,
    pub skip_reason: Option<ImportSkipReason>,
    pub blocking_rule_codes: Vec<String>,
    /// For a [`crate::MediaReason::ProbeContainerTruncated`] hold,
    /// the structure that declares the file reaches further than it does,
    /// with its declared end and the file's length; `None` otherwise.
    pub declared_extent: Option<scryer_media_types::DeclaredExtent>,
    /// Why the source could not be read, when that is what stopped the file.
    pub source_fault: Option<scryer_domain::ImportSourceFault>,
}

impl ImportedFileRejection {
    pub(crate) fn requires_review(&self) -> bool {
        let reason_requires_review = match self.recycle_reason {
            ImportRejectionReason::Gate(reason) => match reason {
                ImportGateReason::RuntimeOutOfBand
                | ImportGateReason::SourceSnapshotUnavailable
                | ImportGateReason::DiscReviewRequired
                | ImportGateReason::MediaAnalysisReviewRequired
                | ImportGateReason::PostDownloadRuleError => true,
                ImportGateReason::SourceChangedAfterProbe
                | ImportGateReason::ImportSourceChangedAfterProbe
                | ImportGateReason::SampleRuntimeZero
                | ImportGateReason::SampleRuntimeTooShort
                | ImportGateReason::SampleRuntimeIndeterminate
                | ImportGateReason::SampleSizeImplausibleForRuntime
                | ImportGateReason::ReplaceBlockedRuntimeMismatch
                | ImportGateReason::TruthBlocked
                | ImportGateReason::TruthQualityDowngrade
                | ImportGateReason::TruthVetoed
                | ImportGateReason::InvalidFile
                | ImportGateReason::LanguageMismatch
                | ImportGateReason::PostDownloadRuleBlocked
                | ImportGateReason::QualityMismatch
                | ImportGateReason::PolicyMismatch
                | ImportGateReason::AlreadyImported
                | ImportGateReason::AdditionalFileMultiEpisode
                | ImportGateReason::CoverageRuntimeMismatch
                | ImportGateReason::MovieDownloadHoldsEpisodes => false,
            },
            ImportRejectionReason::Media(reason) => matches!(
                reason,
                crate::MediaReason::BadFileLookupFailed
                    | crate::MediaReason::UpgradeReplacesBadFile
                    | crate::MediaReason::UnverifiedReplacement
                    | crate::MediaReason::ReferencesRequireReview
                    | crate::MediaReason::ProbeIoFailed
                    | crate::MediaReason::ProbeMalformed
                    | crate::MediaReason::ProbeEncrypted
                    | crate::MediaReason::ProbeContainerTruncated
            ),
            ImportRejectionReason::Import(_)
            | ImportRejectionReason::Admission(_)
            | ImportRejectionReason::Episode(_) => false,
        };
        reason_requires_review || self.names_source_change()
    }

    /// Whether the rejection's narrower codes say the source changed after its
    /// probe.
    fn names_source_change(&self) -> bool {
        self.blocking_rule_codes.iter().any(|code| {
            ImportGateReason::parse(code) == Some(ImportGateReason::SourceChangedAfterProbe)
        })
    }

    /// The skip reason a review hold reports.
    ///
    /// A rule-error hold keeps `PostDownloadRuleBlocked` so the result is routed
    /// by its code: its message quotes operator-authored rule text and must never
    /// be read as a transient failure. Source races retain their retryable
    /// reasons; other review holds report `PolicyMismatch`.
    pub(crate) fn review_hold_skip_reason(&self) -> ImportSkipReason {
        review_hold_skip_reason_for(self.recycle_reason)
    }
}

/// [`ImportedFileRejection::review_hold_skip_reason`] for a hold that only
/// carries the rejection's reason.
pub(crate) fn review_hold_skip_reason_for(
    reason: impl Into<ImportRejectionReason>,
) -> ImportSkipReason {
    match reason.into() {
        ImportRejectionReason::Gate(ImportGateReason::PostDownloadRuleError) => {
            ImportSkipReason::PostDownloadRuleBlocked
        }
        ImportRejectionReason::Gate(
            ImportGateReason::SourceChangedAfterProbe
            | ImportGateReason::ImportSourceChangedAfterProbe,
        ) => ImportSkipReason::SourceChanged,
        ImportRejectionReason::Gate(ImportGateReason::SourceSnapshotUnavailable)
        | ImportRejectionReason::Media(crate::MediaReason::BadFileLookupFailed) => {
            ImportSkipReason::SourceUnavailable
        }
        ImportRejectionReason::Gate(_)
        | ImportRejectionReason::Media(_)
        | ImportRejectionReason::Import(_)
        | ImportRejectionReason::Admission(_)
        | ImportRejectionReason::Episode(_) => ImportSkipReason::PolicyMismatch,
    }
}

fn disc_review_rejection(message: impl Into<String>) -> ImportedFileRejection {
    ImportedFileRejection {
        message: message.into(),
        recycle_reason: ImportGateReason::DiscReviewRequired.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![ImportGateReason::DiscReviewRequired.to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

/// A disc review hold whose cause travels as `reason`, a `media` code.
fn coded_disc_review_rejection(
    reason: impl IntoReasonCode,
    message: impl Into<String>,
) -> ImportedFileRejection {
    ImportedFileRejection {
        blocking_rule_codes: vec![reason.into_reason_code().to_string()],
        ..disc_review_rejection(message)
    }
}

/// What kind of disc a source with a disc selection is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DiscSelectionSource {
    /// An ISO image; its title is checked when the image is probed.
    Image,
    /// A file in the `BDMV/STREAM` or `VIDEO_TS` directory of a disc folder whose
    /// titles include the chosen one.
    DiscFolder,
}

/// Whether `selection` can apply to `path`: the source must be a disc image
/// or a file of a disc folder, and a title chosen on a folder must be one
/// of the folder's. A folder is read once, off the async runtime; an image
/// is not read here.
pub(crate) async fn disc_selection_source(
    path: &Path,
    selection: &scryer_media_types::DiscSelection,
) -> Result<DiscSelectionSource, ImportedFileRejection> {
    if scryer_domain::is_disc_image(path) {
        return Ok(DiscSelectionSource::Image);
    }
    let Some(root) = crate::import::disc_folder_pick::disc_folder_root(path) else {
        return Err(coded_disc_review_rejection(
            crate::MediaReason::DiscSelectionRequiresDisc,
            "a disc title can only be chosen for an ISO image or a Blu-ray or DVD folder",
        ));
    };
    if !selection.episode_mappings.is_empty() {
        return Err(coded_disc_review_rejection(
            crate::MediaReason::DiscEpisodeMappingsRequireIsoImage,
            "disc titles can be mapped to episodes only on an ISO image",
        ));
    }
    let Some(title_id) = selection.title_id.as_deref() else {
        // The automatic choice: the folder itself decides.
        return Ok(DiscSelectionSource::DiscFolder);
    };
    #[cfg(feature = "runtime-media-analysis")]
    {
        let Some(disc) = crate::import::disc_folder_pick::read_disc(root).await else {
            return Err(coded_disc_review_rejection(
                crate::MediaReason::RequestedDiscTitleCouldNotEstablished,
                "the disc folder could not be read to find the chosen title",
            ));
        };
        if crate::media::disc_selection::find_title(&disc, title_id).is_none() {
            return Err(coded_disc_review_rejection(
                crate::error_reasons::disc::DiscImportReason::RequestedTitleMissing,
                format!("the disc folder has no title {title_id}"),
            ));
        }
        Ok(DiscSelectionSource::DiscFolder)
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (root, title_id);
        Err(coded_disc_review_rejection(
            crate::MediaReason::RequestedDiscTitleCouldNotEstablished,
            "native disc inspection is not available in this build; the chosen title cannot be checked",
        ))
    }
}

fn import_source_changed_rejection(
    path: &Path,
    detail: impl std::fmt::Display,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "import source changed after validation probe: {} ({detail})",
            path.display()
        ),
        recycle_reason: ImportGateReason::ImportSourceChangedAfterProbe.into(),
        skip_reason: Some(ImportSkipReason::SourceChanged),
        blocking_rule_codes: vec![ImportGateReason::SourceChangedAfterProbe.to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

fn import_source_snapshot_unavailable_rejection(
    path: &Path,
    error: &AppError,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "import source snapshot temporarily unavailable: {} ({error})",
            path.display()
        ),
        recycle_reason: ImportGateReason::SourceSnapshotUnavailable.into(),
        skip_reason: Some(ImportSkipReason::SourceUnavailable),
        blocking_rule_codes: vec![ImportGateReason::SourceSnapshotUnavailable.to_string()],
        declared_extent: None,
        source_fault: error.import_source_fault(),
    }
}

/// The file is a copy of one the operator confirmed bad. The import is refused
/// and the file left where it is; the release is blocklisted when its name is
/// known.
fn content_block_rejection(path: &Path) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "import content matches a file confirmed bad for this title: {}",
            path.display()
        ),
        recycle_reason: crate::MediaReason::ImportMatchesBadFile.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![crate::MediaReason::ImportMatchesBadFile.code().to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

/// The bad-file entries could not be read, so the import is held rather than
/// let through unchecked.
fn content_block_lookup_rejection(
    path: &Path,
    detail: impl std::fmt::Display,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "could not check {} against the title's bad files: {detail}",
            path.display()
        ),
        recycle_reason: crate::MediaReason::BadFileLookupFailed.into(),
        skip_reason: Some(ImportSkipReason::SourceUnavailable),
        blocking_rule_codes: vec![crate::MediaReason::BadFileLookupFailed.code().to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

/// The upgrade would replace a file marked bad. A marked file leaves the
/// library only through the operator's confirmed recycle, so the upgrade is
/// held and both files stay where they are.
fn bad_incumbent_rejection(path: &Path) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "the upgrade would replace a file marked bad for this title: {}",
            path.display()
        ),
        recycle_reason: crate::MediaReason::UpgradeReplacesBadFile.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![
            crate::MediaReason::UpgradeReplacesBadFile
                .code()
                .to_string(),
        ],
        declared_extent: None,
        source_fault: None,
    }
}

fn source_snapshot_change_detail(
    before: &scryer_domain::ImportSourceSnapshot,
    after: &scryer_domain::ImportSourceSnapshot,
) -> String {
    let mut changed = Vec::new();
    if before.identity.file.len != after.identity.file.len {
        changed.push("size");
    }
    if before.identity.file.modified != after.identity.file.modified {
        changed.push("modification time");
    }
    if before.identity.kind != after.identity.kind {
        changed.push("source kind or symlink target");
    }
    if before.proof != after.proof {
        changed.push("sampled content proof");
    }
    format!("changed fields: {}", changed.join(", "))
}

/// Whether two snapshots of an import source are one version of it, decided
/// on content: one sampled content proof, which carries the length, and one
/// kind and link target. Neither file numbers nor the modification time
/// decide: a volume that numbers a file anew, or a writer that only stamps
/// its time, has not changed what was probed.
fn same_source_snapshot(
    before: &scryer_domain::ImportSourceSnapshot,
    after: &scryer_domain::ImportSourceSnapshot,
) -> bool {
    before.identity.kind == after.identity.kind && before.proof == after.proof
}

/// Whether the source's modification time moved between two snapshots. It
/// never makes the source another version; it says the validation that ran in
/// between may have read it while it was written, so it runs again.
fn source_written_between(
    before: &scryer_domain::ImportSourceSnapshot,
    after: &scryer_domain::ImportSourceSnapshot,
) -> bool {
    before.identity.file.modified != after.identity.file.modified
}

/// Longest engine error text quoted per failing rule in the operator message.
const RULE_ERROR_DETAIL_MAX_CHARS: usize = 240;
/// Failing rules named individually before the rest are summarised as a count.
const RULE_ERROR_MAX_LISTED: usize = 3;

/// Collapse every run of whitespace, newlines included, to one space.
fn single_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The engine's own error sentence, on one line and bounded.
///
/// Regorus reports a runtime error as a source excerpt (path, the offending
/// line, a caret padded to the column) followed by a final `error: <message>`
/// line. The excerpt is noise in an Activity status and would push the real
/// error past the cap, so only that last line is kept.
fn truncate_rule_error_detail(detail: &str) -> String {
    let last_line = detail
        .lines()
        .map(str::trim)
        .rfind(|line| !line.is_empty())
        .unwrap_or_default();
    let last_line = last_line.trim_prefix("error:");
    let detail = single_line(last_line);
    let mut chars = detail.chars();
    let truncated: String = chars.by_ref().take(RULE_ERROR_DETAIL_MAX_CHARS).collect();
    if chars.next().is_some() {
        format!("{truncated}…")
    } else {
        truncated
    }
}

fn post_download_rule_error_rejection(message: String) -> ImportedFileRejection {
    ImportedFileRejection {
        message,
        recycle_reason: ImportGateReason::PostDownloadRuleError.into(),
        skip_reason: Some(ImportSkipReason::PostDownloadRuleBlocked),
        blocking_rule_codes: vec![ImportGateReason::PostDownloadRuleError.to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

/// The rule entries to score, or the review hold when a user rule failed to
/// run.
///
/// Fails closed on user-written rules: a user rule that errored might have been
/// the one refusing this file, so none of the other rules' entries are scored
/// when any user rule errored. The message names each failing user rule with
/// the engine's error text, because it is what the operator sees on the blocked
/// import.
///
/// A managed (built-in or pack-provided) rule that errors is logged and
/// skipped instead: the operator cannot edit it, so holding every import on it
/// would leave nothing to act on. An errored rule contributes no entries, so the
/// remaining rules' entries are scored without it.
pub(crate) fn post_download_rule_entries(
    outcome: Result<scryer_rules::EvalResult, scryer_rules::RulesError>,
) -> Result<Vec<scryer_rules::UserRuleEntry>, ImportedFileRejection> {
    let result = match outcome {
        Ok(result) => result,
        Err(error) => {
            return Err(post_download_rule_error_rejection(format!(
                "post-download rules could not be evaluated; import held for review: {}",
                truncate_rule_error_detail(&error.to_string())
            )));
        }
    };
    let (managed_errors, user_errors): (Vec<_>, Vec<_>) = result
        .errors
        .into_iter()
        .partition(|error| error.origin == scryer_rules::PolicyOrigin::System);
    for error in &managed_errors {
        warn!(
            rule_set_id = %error.rule_set_id,
            rule_set_name = %error.rule_set_name,
            error = %truncate_rule_error_detail(&error.message),
            "managed post-download rule failed to evaluate; skipping it"
        );
    }
    if user_errors.is_empty() {
        return Ok(result.entries);
    }
    let mut failures = user_errors
        .iter()
        .take(RULE_ERROR_MAX_LISTED)
        .map(|error| {
            format!(
                "{} ({}): {}",
                single_line(&error.rule_set_name),
                single_line(&error.rule_set_id),
                truncate_rule_error_detail(&error.message)
            )
        })
        .collect::<Vec<_>>();
    let unlisted = user_errors.len().saturating_sub(RULE_ERROR_MAX_LISTED);
    if unlisted > 0 {
        failures.push(format!("{unlisted} more rule(s) failed"));
    }
    Err(post_download_rule_error_rejection(format!(
        "post-download rule failed to evaluate; import held for review: {}",
        failures.join("; ")
    )))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RuntimeSampleValidationMode {
    EnforceAutomatic,
    BypassRuntimeSampleCheck,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RuntimeSampleValidation {
    pub mode: RuntimeSampleValidationMode,
    pub expected_runtime_seconds: Option<i32>,
    /// Whether the file is judged as a release as well as a file: by the
    /// user's download rules and score thresholds, and by the bitrate a
    /// release of its codec should have. Only a transcode Scryer made is not:
    /// its release was judged as its original's.
    pub judges_release: bool,
    /// The file is a member of a pack that holds fewer videos than its
    /// regular season lists episodes, and is named as exactly one episode.
    /// An automatic import then holds it to the tighter upper limit
    /// [`SHORT_PACK_SINGLE_EPISODE_MAX_PERCENT`].
    pub short_pack_single_episode: bool,
}

impl RuntimeSampleValidation {
    pub(crate) fn automatic(expected_runtime_seconds: Option<i32>) -> Self {
        Self {
            mode: RuntimeSampleValidationMode::EnforceAutomatic,
            expected_runtime_seconds,
            judges_release: true,
            short_pack_single_episode: false,
        }
    }

    pub(crate) fn manual_override(expected_runtime_seconds: Option<i32>) -> Self {
        Self {
            mode: RuntimeSampleValidationMode::BypassRuntimeSampleCheck,
            expected_runtime_seconds,
            judges_release: true,
            short_pack_single_episode: false,
        }
    }

    /// Marks the file as a single-episode-named member of a pack with fewer
    /// videos than its regular season has episodes.
    pub(crate) fn with_short_pack_single_episode(self, short_pack_single_episode: bool) -> Self {
        Self {
            short_pack_single_episode,
            ..self
        }
    }

    /// The upper end of the runtime band, as a percentage of the expected
    /// runtime.
    #[cfg(any(feature = "runtime-media-analysis", test))]
    fn band_max_percent(self) -> i32 {
        if self.mode == RuntimeSampleValidationMode::EnforceAutomatic
            && self.short_pack_single_episode
        {
            SHORT_PACK_SINGLE_EPISODE_MAX_PERCENT
        } else {
            RUNTIME_BAND_MAX_PERCENT
        }
    }

    /// A transcode Scryer made: every check on the file itself, as for an
    /// automatic import (readable, whole, a picture, the expected length,
    /// the required audio, the bad-file records), and none on its release.
    pub(crate) fn transcode_output(expected_runtime_seconds: Option<i32>) -> Self {
        Self {
            judges_release: false,
            ..Self::automatic(expected_runtime_seconds)
        }
    }
}

/// Whether the user's download rules, and the score thresholds they finish
/// with, judge the file: an automatic import of a release. An operator's
/// pick lands as chosen, and a transcode's release was judged as its
/// original's.
fn user_rules_judge(validation: RuntimeSampleValidation) -> bool {
    validation.mode == RuntimeSampleValidationMode::EnforceAutomatic && validation.judges_release
}

#[cfg(any(feature = "runtime-media-analysis", test))]
const MIN_EXPECTED_RUNTIME_FOR_SAMPLE_RATIO_SECONDS: i32 = 5 * 60;
#[cfg(any(feature = "runtime-media-analysis", test))]
const MIN_UNKNOWN_RUNTIME_SAMPLE_SECONDS: i32 = 60;
#[cfg(any(feature = "runtime-media-analysis", test))]
const MIN_RATIO_SAMPLE_SECONDS: i32 = 90;
#[cfg(any(feature = "runtime-media-analysis", test))]
const SAMPLE_RUNTIME_PERCENT: i32 = 10;
/// Coarse plausibility band around the expected runtime. Deliberately wide (2x
/// each way) so extended pilots, omnibus cuts, and padded encodes stay
/// importable while a file that is plainly a different episode is rejected.
/// Shared with the replace guard, which reuses the same band against the
/// incumbent file's stored duration when no expected runtime exists.
const RUNTIME_BAND_MIN_PERCENT: i32 = 50;
const RUNTIME_BAND_MAX_PERCENT: i32 = 200;
/// Upper band for an automatically imported pack member named as one episode
/// when the pack holds fewer videos than its regular season has episodes.
/// Such a pack often carries two episodes per file under single-episode
/// names, and a two-episode file sits just under twice the expected runtime,
/// inside the wide band. Scryer never maps a file to more episodes than its
/// name gives, so the file is held for manual import instead.
#[cfg(any(feature = "runtime-media-analysis", test))]
const SHORT_PACK_SINGLE_EPISODE_MAX_PERCENT: i32 = 150;

/// A probed duration as a clock reading (`19:35`, or `1:02:05` past an hour),
/// so a rejection can be checked against the expected runtime at a glance.
fn runtime_clock(seconds: i32) -> String {
    let seconds = seconds.max(0);
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

pub(crate) fn facet_to_category_hint(facet: &MediaFacet) -> &'static str {
    facet.as_str()
}

#[cfg(any(feature = "runtime-media-analysis", test))]
fn runtime_sample_rejection(
    validation: RuntimeSampleValidation,
    actual_runtime_seconds: Option<i32>,
) -> Option<ImportedFileRejection> {
    if validation.mode == RuntimeSampleValidationMode::BypassRuntimeSampleCheck {
        return None;
    }

    let Some(actual_seconds) = actual_runtime_seconds else {
        return Some(imported_runtime_sample_rejection(
            ImportGateReason::SampleRuntimeIndeterminate,
            "video file could not be read to verify its duration; it may be incomplete or corrupted. Download it again and retry the import".to_string(),
        ));
    };

    if actual_seconds <= 0 {
        return Some(imported_runtime_sample_rejection(
            ImportGateReason::SampleRuntimeZero,
            "imported file runtime is zero for automatic import".to_string(),
        ));
    }

    if let Some(expected_seconds) = validation.expected_runtime_seconds
        && expected_seconds >= MIN_EXPECTED_RUNTIME_FOR_SAMPLE_RATIO_SECONDS
    {
        let threshold_seconds = MIN_RATIO_SAMPLE_SECONDS
            .max(expected_seconds.saturating_mul(SAMPLE_RUNTIME_PERCENT) / 100);
        if actual_seconds < threshold_seconds {
            return Some(imported_runtime_sample_rejection(
                ImportGateReason::SampleRuntimeTooShort,
                format!(
                    "imported file runtime is too short for automatic import: expected about {} minutes, probed file is {}",
                    (expected_seconds + 59) / 60,
                    runtime_clock(actual_seconds)
                ),
            ));
        }

        // Past the sample detector, hold the file to a coarse plausibility band.
        // `expected_seconds` already arrives episode-count-normalized, so a
        // multi-episode file is compared against the summed expectation and is
        // never re-multiplied here. Band endpoints pass; only a duration strictly
        // outside them rejects.
        let band_min_seconds = expected_seconds.saturating_mul(RUNTIME_BAND_MIN_PERCENT) / 100;
        let band_max_seconds = expected_seconds.saturating_mul(validation.band_max_percent()) / 100;
        if actual_seconds < band_min_seconds {
            return Some(imported_runtime_sample_rejection(
                ImportGateReason::RuntimeOutOfBand,
                format!(
                    "imported file runtime is too short for the expected runtime: expected about {} minutes, probed file is {}",
                    (expected_seconds + 59) / 60,
                    runtime_clock(actual_seconds)
                ),
            ));
        }
        if actual_seconds > band_max_seconds {
            return Some(imported_runtime_sample_rejection(
                ImportGateReason::RuntimeOutOfBand,
                format!(
                    "imported file runtime is too long for the expected runtime: expected about {} minutes, probed file is {}",
                    (expected_seconds + 59) / 60,
                    runtime_clock(actual_seconds)
                ),
            ));
        }

        return None;
    }

    if validation.expected_runtime_seconds.is_none()
        && actual_seconds < MIN_UNKNOWN_RUNTIME_SAMPLE_SECONDS
    {
        return Some(imported_runtime_sample_rejection(
            ImportGateReason::SampleRuntimeTooShort,
            format!(
                "imported file runtime is too short for automatic import: probed file is {}",
                runtime_clock(actual_seconds)
            ),
        ));
    }

    None
}

/// Runtime is authoritative when available from the catalog. Without that
/// expectation, use the file's own duration and the shared codec/resolution
/// bitrate floor instead of a fixed byte threshold for episodic media.
#[cfg(any(feature = "runtime-media-analysis", test))]
fn sample_rejection(
    validation: RuntimeSampleValidation,
    facet: &MediaFacet,
    parsed_from_probe: &crate::ParsedReleaseMetadata,
    size_bytes: i64,
    actual_runtime_seconds: Option<i32>,
) -> Option<ImportedFileRejection> {
    // Treat nonpositive catalog durations as unavailable metadata.
    let validation = RuntimeSampleValidation {
        expected_runtime_seconds: validation
            .expected_runtime_seconds
            .filter(|seconds| *seconds > 0),
        ..validation
    };
    if let Some(rejection) = runtime_sample_rejection(validation, actual_runtime_seconds) {
        return Some(rejection);
    }
    if validation.mode == RuntimeSampleValidationMode::BypassRuntimeSampleCheck
        || crate::facet_definition(facet).sample_rule == crate::SampleRule::Name
    {
        return None;
    }
    let actual = actual_runtime_seconds.filter(|seconds| *seconds > 0)?;
    if let Some(expected) = validation.expected_runtime_seconds {
        // The general runtime gate already enforces this band at five minutes
        // and up. Short episodes need the same comparison without the fixed
        // 90-second sample floor used for conventional television runtimes.
        if expected < MIN_EXPECTED_RUNTIME_FOR_SAMPLE_RATIO_SECONDS
            && (actual < expected.saturating_mul(RUNTIME_BAND_MIN_PERCENT) / 100
                || actual > expected.saturating_mul(validation.band_max_percent()) / 100)
        {
            return Some(imported_runtime_sample_rejection(
                ImportGateReason::RuntimeOutOfBand,
                format!(
                    "episode runtime is outside expectations: expected {}, probed file is {}",
                    runtime_clock(expected),
                    runtime_clock(actual)
                ),
            ));
        }
        return None;
    }

    // The bitrate floor judges whether a release is plausible for its codec;
    // a transcode is smaller than its original by design.
    if !validation.judges_release {
        return None;
    }
    let minimum = crate::quality_profile::minimum_plausible_bitrate_mbps(parsed_from_probe)?;
    let actual_mbps = size_bytes as f64 * 8.0 / 1_000_000.0 / f64::from(actual);
    if actual_mbps < minimum {
        return Some(imported_runtime_sample_rejection(
            ImportGateReason::SampleSizeImplausibleForRuntime,
            format!(
                "episode file size is implausible for its probed codec and duration: {size_bytes} bytes over {} ({actual_mbps:.3} Mbps; minimum {minimum:.3} Mbps); catalog runtime is unavailable",
                runtime_clock(actual)
            ),
        ));
    }
    None
}

#[cfg(any(feature = "runtime-media-analysis", test))]
fn imported_runtime_sample_rejection(
    code: ImportGateReason,
    message: String,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message,
        recycle_reason: code.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![code.to_string()],
        declared_extent: None,
        source_fault: None,
    }
}

/// Total stored duration of the primary files an automatic import would
/// overwrite. Mirrors `expected_runtime_seconds_for_episode_import`: the sum
/// only counts when *every* incumbent carries a positive stored duration, so a
/// partially scanned library leaves the replace guard inert rather than
/// comparing against a short-changed denominator.
pub(crate) fn incumbent_replace_runtime_seconds(
    durations: impl IntoIterator<Item = Option<i32>>,
) -> Option<i32> {
    let mut total: i32 = 0;
    let mut counted = false;
    for duration in durations {
        let duration = duration.filter(|seconds| *seconds > 0)?;
        total = total.saturating_add(duration);
        counted = true;
    }
    counted.then_some(total)
}

/// Replacing an existing primary file is held to a stricter standard than
/// filling an empty slot. When the expected-runtime band could not run because
/// the catalog has no runtime for the target, fall back to the incumbent file's
/// stored duration and hold an incoming file outside the same band for manual
/// resolution instead of overwriting the library copy.
///
/// Permissive by construction: without both a probed duration and a stored
/// incumbent duration the guard cannot run, so unscanned incumbents and builds
/// without media analysis keep today's behavior. Manual imports bypass it for
/// the same reason they bypass the sample check — the operator picked the file.
pub(crate) fn replace_runtime_band_block(
    validation: RuntimeSampleValidation,
    accepted: &ImportedFileAcceptance,
    incumbent_runtime_seconds: Option<i32>,
) -> Option<String> {
    if validation.mode == RuntimeSampleValidationMode::BypassRuntimeSampleCheck {
        return None;
    }
    // Only the no-expected-runtime case reaches here; when an expected runtime
    // exists the band already ran against it during the gate.
    if validation.expected_runtime_seconds.is_some() {
        return None;
    }

    let incumbent_seconds = incumbent_runtime_seconds.filter(|seconds| *seconds > 0)?;
    let actual_seconds = accepted
        .analysis
        .as_ref()
        .and_then(|analysis| analysis.duration_seconds)
        .filter(|seconds| *seconds > 0)?;

    let band_min_seconds = incumbent_seconds.saturating_mul(RUNTIME_BAND_MIN_PERCENT) / 100;
    let band_max_seconds = incumbent_seconds.saturating_mul(RUNTIME_BAND_MAX_PERCENT) / 100;
    // A runtime mismatch is a policy hold, independent of its wording.
    if actual_seconds < band_min_seconds {
        return Some(format!(
            "imported file runtime is too short to replace the existing file: existing file is about {} minutes, probed file is {}; held for manual resolution",
            (incumbent_seconds + 59) / 60,
            runtime_clock(actual_seconds)
        ));
    }
    if actual_seconds > band_max_seconds {
        return Some(format!(
            "imported file runtime is too long to replace the existing file: existing file is about {} minutes, probed file is {}; held for manual resolution",
            (incumbent_seconds + 59) / 60,
            runtime_clock(actual_seconds)
        ));
    }

    None
}

/// The profile decision handed to the import-time **rule** input.
///
/// Not a score: `total` comes from [`crate::canonical_scoring::score_release`]
/// on both sides of every comparison. This exists only because
/// `build_rule_input` wants a `QualityProfileDecision` to expose to rules, and
/// it is built from the same terms the canonical pass uses.
fn resolved_import_profile(
    profile: &crate::QualityProfile,
    required_audio_languages: &[String],
    persona: &crate::ScoringPersona,
) -> crate::QualityProfile {
    let mut resolved_profile = profile.clone();
    resolved_profile.criteria.required_audio_languages = required_audio_languages.to_vec();
    resolved_profile.criteria.scoring_persona = persona.clone();
    resolved_profile.criteria.facet_persona_overrides.clear();
    resolved_profile
}

pub(crate) fn build_import_profile_decision(
    profile: &crate::QualityProfile,
    parsed: &crate::ParsedReleaseMetadata,
    category_hint: &str,
    size_basis: crate::quality_profile::CoverageSizeBasis,
    size_bytes: Option<i64>,
    has_existing_file: bool,
) -> crate::QualityProfileDecision {
    let mut decision = crate::quality_profile::evaluate_profile_requirements(
        profile,
        parsed,
        has_existing_file,
        Some(category_hint),
    );
    crate::quality_profile::apply_size_requirement(
        &mut decision,
        profile,
        parsed,
        size_bytes,
        Some(category_hint),
        size_basis,
    );
    decision
}

fn finalize_post_download_rule_scores(
    profile: &crate::QualityProfile,
    decision: &mut crate::QualityProfileDecision,
    entries: Vec<scryer_rules::UserRuleEntry>,
) -> Vec<String> {
    // This legacy stage enforces rule-induced refusals. Existing built-in
    // grab failures belong to the canonical, origin-aware import decision;
    // installing an unrelated rule must not remove those policy exceptions.
    let mut builtin_decision = decision.clone();
    crate::quality_profile::apply_min_score_gate(profile, &mut builtin_decision);
    let builtin_score_rejections: HashSet<_> = builtin_decision
        .scoring_log
        .iter()
        .filter(|entry| entry.kind == crate::quality_profile::ScoringEntryKind::FinalScoreRejection)
        .map(|entry| entry.code.as_str())
        .collect();
    let rules_reduce_score =
        crate::quality_profile::sum_score_deltas(entries.iter().map(|entry| entry.delta)) < 0;
    let contributing_rule_codes: Vec<_> = entries
        .iter()
        .filter(|entry| entry.delta < 0)
        .map(|entry| entry.code.clone())
        .collect();
    for entry in entries {
        let source = match entry.origin {
            scryer_rules::PolicyOrigin::User => crate::quality_profile::ScoringSource::UserRule {
                id: entry.rule_set_id,
                name: entry.rule_set_name,
            },
            scryer_rules::PolicyOrigin::System => {
                crate::quality_profile::ScoringSource::SystemRule {
                    id: entry.rule_set_id,
                    name: entry.rule_set_name,
                }
            }
        };
        decision.log_with_source(&entry.code, entry.delta, source);
    }
    crate::quality_profile::apply_min_score_gate(profile, decision);
    // Mandatory checks retain their existing origin-aware import paths.
    let mut blocking_codes: Vec<_> = decision
        .scoring_log
        .iter()
        .filter(|entry| entry.kind == crate::quality_profile::ScoringEntryKind::FinalScoreRejection)
        .filter(|entry| {
            rules_reduce_score || !builtin_score_rejections.contains(entry.code.as_str())
        })
        .map(|entry| entry.code.clone())
        .collect();
    // Keep the rule provenance in import failures and blocklist reasons, but
    // only after the completed score fails a gate. A recovered penalty is not
    // itself a rejection.
    if !blocking_codes.is_empty() {
        for code in contributing_rule_codes {
            if !blocking_codes.contains(&code) {
                blocking_codes.push(code);
            }
        }
    }
    blocking_codes
}

/// What is known of a `.strm` file's streams: nothing, at the current
/// revision. The file only points at a stream, so reading it again never
/// tells more, and it is never stale.
fn stream_pointer_details() -> scryer_media_types::AnalysisDetails {
    scryer_media_types::AnalysisDetails {
        revision: scryer_media_types::ANALYSIS_REVISION,
        ..Default::default()
    }
}

pub(crate) fn build_stream_pointer_media_file_analysis() -> crate::MediaFileAnalysis {
    crate::MediaFileAnalysis {
        details: stream_pointer_details(),
        video_codec: None,
        video_width: None,
        video_height: None,
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: None,
        audio_profile: None,
        audio_channels: None,
        audio_bitrate_kbps: None,
        audio_languages: Vec::new(),
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: None,
        num_chapters: None,
        container_format: Some("strm".to_string()),
    }
}

/// An analysis derived from the release name, for a file whose streams were
/// not read. It has no revision, so a real file it stands in for is still
/// analysed later.
fn build_synthetic_media_file_analysis(
    parsed: &crate::ParsedReleaseMetadata,
    container_format: Option<String>,
) -> crate::MediaFileAnalysis {
    let (video_width, video_height) = infer_video_dimensions(parsed.quality.as_deref());

    crate::MediaFileAnalysis {
        details: Default::default(),
        video_codec: None,
        video_width,
        video_height,
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: None,
        audio_profile: None,
        audio_channels: None,
        audio_bitrate_kbps: None,
        audio_languages: Vec::new(),
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: None,
        num_chapters: None,
        container_format,
    }
}

/// [`build_stream_pointer_media_file_analysis`] with the picture size the
/// release name gives.
fn build_stream_pointer_media_file_analysis_from_parsed(
    parsed: &crate::ParsedReleaseMetadata,
) -> crate::MediaFileAnalysis {
    crate::MediaFileAnalysis {
        details: stream_pointer_details(),
        ..build_synthetic_media_file_analysis(parsed, Some("strm".to_string()))
    }
}

fn infer_video_dimensions(quality: Option<&str>) -> (Option<i32>, Option<i32>) {
    match quality
        .map(str::trim)
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("2160p") => (Some(3840), Some(2160)),
        Some("1080p") => (Some(1920), Some(1080)),
        Some("720p") => (Some(1280), Some(720)),
        Some("480p") => (Some(854), Some(480)),
        _ => (None, None),
    }
}

fn inferred_container_format_for_path(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(str::trim)
        .filter(|ext| !ext.is_empty())
        .map(|ext| ext.to_ascii_lowercase())
}

/// Mount backends (nzbdav, decypharr, altmount) expose payloads as symlinks
/// whose targets the native probe often cannot read.
#[cfg(feature = "runtime-media-analysis")]
fn path_is_symlink(path: &Path) -> bool {
    crate::disk::Disk::process().fresh_blocking(path).kind()
        == Some(crate::disk::EntryKind::Symlink)
}

fn media_review_hold(
    code: impl Into<ImportRejectionReason>,
    message: impl Into<String>,
) -> ImportedFileGateDecision {
    let code = code.into();
    ImportedFileGateDecision::Rejected(ImportedFileRejection {
        message: message.into(),
        recycle_reason: code,
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![code.to_string()],
        declared_extent: None,
        source_fault: None,
    })
}

/// What a probe found when the file is shorter than its container declares,
/// from the probe already in hand; `None` when it found no such structure.
#[cfg(feature = "runtime-media-analysis")]
fn container_truncation(report: &scryer_media_types::ProbeReport) -> Option<ContainerTruncation> {
    report
        .warnings
        .iter()
        .find(|warning| warning.code == scryer_media_types::warning::CONTAINER_TRUNCATED)
        .map(|warning| ContainerTruncation {
            declared_extent: warning.declared_extent,
        })
}

/// The hold for a file shorter than its container declares. An automatic
/// import is held: part of the file is missing, so it is never imported as
/// it stands without the operator. The hold stops the import only; the file
/// stays where it is. An operator's manual import releases it, the way it
/// releases a probe that could not read the file.
#[cfg(feature = "runtime-media-analysis")]
fn container_truncation_hold(truncation: ContainerTruncation) -> ImportedFileRejection {
    let code = crate::MediaReason::ProbeContainerTruncated;
    let message = match truncation.declared_extent {
        Some(extent) => format!(
            "the container declares {} bytes but the file has {}; {} bytes are missing, so the file is held for review",
            extent.declared_end,
            extent.file_length,
            extent.missing_bytes()
        ),
        None => {
            "the file is shorter than its container declares, so it is held for review".to_string()
        }
    };
    ImportedFileRejection {
        message,
        recycle_reason: code.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![code.to_string()],
        declared_extent: truncation.declared_extent,
        source_fault: None,
    }
}

/// Probe a file at the given path and validate it against the quality profile and user rules.
/// The file does NOT need to be at its final destination — this can probe a file in-place
/// at its download location before any move/copy.
#[expect(
    clippy::too_many_arguments,
    reason = "probe-and-validate carries the full import gate context through one decision point"
)]
#[cfg(feature = "runtime-media-analysis")]
pub(crate) async fn probe_and_validate_with_disc_selection(
    app: &AppUseCase,
    title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    quality_profile: &crate::QualityProfile,
    path: &Path,
    size_bytes: i64,
    has_existing_file: bool,
    existing_score: Option<i32>,
    is_filler: bool,
    runtime_sample_validation: RuntimeSampleValidation,
    disc_selection: Option<&scryer_media_types::DiscSelection>,
    release_listing_json: Option<&str>,
    profile_slot: &scryer_domain::ProfileSlot,
) -> ImportedFileGateDecision {
    // Before anything touches the file, and on the calling thread (the override
    // is thread-local, and the real probe hands off to `spawn_blocking`).
    #[cfg(test)]
    if let Some(acceptance) = probe_override::take() {
        return ImportedFileGateDecision::Accepted(Box::new(acceptance));
    }

    if scryer_domain::canonical_video_extension(path) == Some("strm") {
        return ImportedFileGateDecision::Accepted(Box::new(ImportedFileAcceptance {
            analysis: Some(build_stream_pointer_media_file_analysis_from_parsed(parsed)),
            scan_error: None,
            rule_file_doc: None,
            audio_language_warning: None,
            container_truncation: None,
        }));
    }

    use scryer_media_types::formats::{MediaHandling, media_format_for_path};
    let handling = media_format_for_path(path).map(|entry| entry.handling);
    if handling == Some(MediaHandling::Companion) {
        return media_review_hold(
            crate::MediaReason::ReferencesRequireReview,
            "disc companion files require review with their referenced media",
        );
    }
    use crate::media::unreadable::{CatalogProbeError, ProbeFault};
    let probe = match crate::media::analyzer::probe_native_catalog(
        path.to_path_buf(),
        disc_selection.cloned().unwrap_or_default(),
        crate::media::metrics::ProbeOperation::Import,
        None,
    )
    .await
    {
        Ok(probe) => probe,
        Err(CatalogProbeError::Unreadable(unreadable))
            if unreadable.cause == crate::MediaSourceUnreadableCause::Changed =>
        {
            return ImportedFileGateDecision::Rejected(import_source_changed_rejection(
                path,
                unreadable.into_error(),
            ));
        }
        // A coded refusal is held under its own reason.
        Err(CatalogProbeError::Worker(error)) if let Some(reason) = error.validation_reason() => {
            return ImportedFileGateDecision::Rejected(ImportedFileRejection {
                message: error.to_string(),
                recycle_reason: ImportGateReason::MediaAnalysisReviewRequired.into(),
                skip_reason: Some(ImportSkipReason::PolicyMismatch),
                blocking_rule_codes: vec![reason.to_string()],
                declared_extent: None,
                source_fault: None,
            });
        }
        // An uncoded failure (a metadata read through a mount symlink, a probe
        // worker that died) is an I/O failure of the probe, handled below.
        Err(error) => Err(mediaprobe::ProbeError::Io {
            kind: std::io::ErrorKind::Other,
            message: match error {
                CatalogProbeError::Unreadable(unreadable) => unreadable.into_error(),
                CatalogProbeError::Worker(error) => error,
            }
            .to_string(),
        }),
    };
    let mut details = match probe {
        Ok(details) => details,
        Err(error) => {
            warn!(error = %error, path = %path.display(), "media analysis failed");
            if scryer_domain::is_disc_image(path) {
                return ImportedFileGateDecision::Rejected(disc_review_rejection(format!(
                    "disc inspection could not complete: {error}; the source image has been preserved"
                )));
            }
            if handling == Some(MediaHandling::Playlist)
                && matches!(error, mediaprobe::ProbeError::Unsupported(_))
            {
                return media_review_hold(
                    crate::MediaReason::ReferencesRequireReview,
                    error.to_string(),
                );
            }
            if runtime_sample_validation.mode == RuntimeSampleValidationMode::EnforceAutomatic {
                let code: ImportRejectionReason = match ProbeFault::of(&error) {
                    ProbeFault::Unreadable(_) | ProbeFault::EndsEarly => {
                        crate::MediaReason::ProbeIoFailed.into()
                    }
                    ProbeFault::Malformed => crate::MediaReason::ProbeMalformed.into(),
                    ProbeFault::Unsupported => ImportGateReason::MediaAnalysisReviewRequired.into(),
                };
                return media_review_hold(code, error.to_string());
            }
            // An operator override imports what the probe could not read, as
            // before the typed holds. A symlinked payload from a mount backend
            // keeps an analysis derived from the release name so the library
            // entry still carries its quality.
            let synthetic_analysis = path_is_symlink(path).then(|| {
                build_synthetic_media_file_analysis(
                    parsed,
                    inferred_container_format_for_path(path),
                )
            });
            return ImportedFileGateDecision::Accepted(Box::new(ImportedFileAcceptance {
                analysis: synthetic_analysis,
                scan_error: Some(error.to_string()),
                rule_file_doc: None,
                audio_language_warning: None,
                container_truncation: None,
            }));
        }
    };
    use crate::media::analysis_summary as summary;
    use scryer_media_types::ProbeStatus;
    match details.report.status {
        ProbeStatus::Encrypted => {
            return media_review_hold(
                crate::MediaReason::ProbeEncrypted,
                "encrypted media requires review",
            );
        }
        ProbeStatus::Malformed => {
            return media_review_hold(
                crate::MediaReason::ProbeMalformed,
                "malformed media requires review",
            );
        }
        _ => {}
    }
    let container_truncation = container_truncation(&details.report);
    if let Some(truncation) = container_truncation
        && runtime_sample_validation.mode == RuntimeSampleValidationMode::EnforceAutomatic
    {
        return ImportedFileGateDecision::Rejected(container_truncation_hold(truncation));
    }
    let unavailable = details.report.status == ProbeStatus::Unsupported;
    let has_video_codec = details
        .selected_video()
        .is_some_and(|video| video.codec.is_some());
    let duration_seconds = summary::duration_seconds(&details);
    // A replacement needs the facts the probe actually resolved, not a complete
    // inventory: an MKV prefix inventory stops at its coverage limit
    // (`budget_exhausted`) on every real file while still resolving duration and
    // codec. Sonarr's UpgradeSpecification compares quality only and never
    // blocks on partial media info. An operator override skips the runtime
    // check, so it needs only the codec, as release-0.22.0 allowed.
    let operator_override =
        runtime_sample_validation.mode == RuntimeSampleValidationMode::BypassRuntimeSampleCheck;
    let unverified =
        unavailable || !has_video_codec || (duration_seconds.is_none() && !operator_override);
    if unverified && has_existing_file {
        return media_review_hold(
            crate::MediaReason::UnverifiedReplacement,
            "unavailable media analysis cannot authorize replacing an existing file",
        );
    }

    if details.container_format.as_deref() == Some("iso") {
        if details.report.status != scryer_media_types::ProbeStatus::Complete
            || !details.is_playable_video()
        {
            return ImportedFileGateDecision::Rejected(disc_review_rejection(format!(
                "disc inspection requires review ({:?}); the source image has been preserved",
                details.report.status
            )));
        }
        if crate::facet_definition(&title.facet).has_episodes
            && details
                .disc
                .as_ref()
                .is_none_or(|disc| disc.selection.episode_mappings.is_empty())
        {
            return ImportedFileGateDecision::Rejected(disc_review_rejection(
                "episodic disc imports require explicit disc-title-to-episode mappings",
            ));
        }
        if let Some(disc) = &mut details.disc
            && let Err(error) = app.validate_disc_episode_mappings(title, disc).await
        {
            return ImportedFileGateDecision::Rejected(disc_review_rejection(error.to_string()));
        }
    }

    if !has_video_codec && !unavailable {
        // A video stream whose codec the probe could not resolve is held, not
        // imported as if it were verified.
        if details.selected_video_id.is_some()
            || details.report.budget_exhausted
            || matches!(
                details.report.status,
                scryer_media_types::ProbeStatus::Unsupported
                    | scryer_media_types::ProbeStatus::Encrypted
            )
        {
            return ImportedFileGateDecision::Rejected(ImportedFileRejection {
                message: "video analysis is inconclusive; source preserved for review".to_string(),
                recycle_reason: ImportGateReason::MediaAnalysisReviewRequired.into(),
                skip_reason: Some(ImportSkipReason::PolicyMismatch),
                blocking_rule_codes: vec![
                    ImportGateReason::MediaAnalysisReviewRequired.to_string(),
                ],
                declared_extent: None,
                source_fault: None,
            });
        }
        return ImportedFileGateDecision::Rejected(ImportedFileRejection {
            message: "imported file is not a valid video".to_string(),
            recycle_reason: ImportGateReason::InvalidFile.into(),
            skip_reason: None,
            blocking_rule_codes: Vec::new(),
            declared_extent: None,
            source_fault: None,
        });
    }

    let without_episode_mappings = details
        .disc
        .as_ref()
        .is_none_or(|disc| disc.selection.episode_mappings.is_empty());
    let accepted_analysis = summary::summarize(details);
    let (parsed_from_probe, _) = rescore_parsed_from_analysis(parsed, Some(&accepted_analysis));
    if without_episode_mappings
        && let Some(rejection) = sample_rejection(
            runtime_sample_validation,
            &title.facet,
            &parsed_from_probe,
            size_bytes,
            duration_seconds,
        )
    {
        warn!(
            path = %path.display(),
            reason = %rejection.message,
            "automatic import rejected by sample validation"
        );
        return ImportedFileGateDecision::Rejected(rejection);
    }

    match evaluate_import_analysis(
        app,
        title,
        parsed,
        quality_profile,
        size_bytes,
        has_existing_file,
        existing_score,
        is_filler,
        runtime_sample_validation,
        release_listing_json,
        accepted_analysis,
        profile_slot,
    )
    .await
    {
        // Reached with a truncation only by an operator's import, which
        // releases it: the acceptance carries it as a warning.
        ImportedFileGateDecision::Accepted(mut accepted) => {
            accepted.container_truncation = container_truncation;
            ImportedFileGateDecision::Accepted(accepted)
        }
        rejected => rejected,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "import policy shares the same context with or without native probing"
)]
async fn evaluate_import_analysis(
    app: &AppUseCase,
    title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    quality_profile: &crate::QualityProfile,
    size_bytes: i64,
    has_existing_file: bool,
    existing_score: Option<i32>,
    is_filler: bool,
    runtime_sample_validation: RuntimeSampleValidation,
    release_listing_json: Option<&str>,
    accepted_analysis: crate::MediaFileAnalysis,
    profile_slot: &scryer_domain::ProfileSlot,
) -> ImportedFileGateDecision {
    let category_hint = facet_to_category_hint(&title.facet);
    let required_audio_resolution = app.resolve_required_audio_languages_for_title(title).await;
    let required_audio_resolution_failed = required_audio_resolution.is_err();
    let required_audio_languages = required_audio_resolution.unwrap_or_else(|error| {
        warn!(
            error = %error,
            title_id = %title.id,
            "failed to resolve required audio languages; importing without language verification"
        );
        Vec::new()
    });

    let mut scoring_analyses = accepted_analysis
        .details
        .disc
        .as_ref()
        .map_or_default(|disc| {
            disc.selection
                .episode_mappings
                .iter()
                .filter_map(|mapping| {
                    disc.titles.iter().find(|item| {
                        item.id == mapping.disc_title_id
                            || item.aliases.contains(&mapping.disc_title_id)
                    })
                })
                .map(|item| crate::media::disc_analysis::for_title(&accepted_analysis, item))
                .collect::<Vec<_>>()
        });
    if scoring_analyses.is_empty() {
        scoring_analyses.push(accepted_analysis.clone());
    }
    let quality_size_bytes = accepted_analysis
        .details
        .disc
        .is_none()
        .then_some(size_bytes);

    // Required audio language gate (post-download, file truth). Distinguishes a
    // provable absence (reject) from an untagged/indeterminate result (accept +
    // flag), so a correctly-dubbed file with "und"/untagged tracks is not falsely
    // rejected. Uses the same title context + release hints as the search gate.
    //
    // Manual imports (operator-chosen files) always land: they bypass this gate
    // entirely, exactly as they bypass the runtime-sample check.
    let mut audio_language_warning: Option<String> = None;
    let enforce_required_audio =
        runtime_sample_validation.mode == RuntimeSampleValidationMode::EnforceAutomatic;
    if enforce_required_audio && required_audio_resolution_failed {
        audio_language_warning = Some(
            "required audio languages could not be resolved; imported without language verification"
                .to_string(),
        );
    }
    if enforce_required_audio && !required_audio_languages.is_empty() {
        let title_audio_context = crate::title_audio_language_context(
            title.language.as_deref(),
            title.country.as_deref(),
            Some(category_hint),
            &title.tags,
        );
        let release_audio_hints = crate::release_audio_language_hints_for_title(
            parsed,
            None,
            Some(&title_audio_context),
            false,
        );
        for scoped_analysis in &scoring_analyses {
            match crate::classify_required_audio(
                &required_audio_languages,
                &crate::media::release_labels::eligible_audio_streams(scoped_analysis),
                &release_audio_hints,
            ) {
                crate::RequiredAudioVerdict::Satisfied => {}
                crate::RequiredAudioVerdict::Missing(missing) => {
                    return ImportedFileGateDecision::Rejected(ImportedFileRejection {
                        message: format!(
                            "imported file is missing required audio language(s): {}",
                            missing.join(", ")
                        ),
                        recycle_reason: ImportGateReason::LanguageMismatch.into(),
                        skip_reason: None,
                        blocking_rule_codes: Vec::new(),
                        declared_extent: None,
                        source_fault: None,
                    });
                }
                crate::RequiredAudioVerdict::Indeterminate(unverified) => {
                    // Neither provably present nor provably absent (untagged tracks):
                    // accept rather than bury a possibly-good release, but flag it.
                    audio_language_warning = Some(format!(
                        "audio language(s) {} could not be verified from file metadata (untagged track(s)); imported for review",
                        unverified.join(", ")
                    ));
                }
            }
        }
    }

    let persona = app
        .resolve_scoring_persona(Some(title.library_id.as_str()), Some(category_hint))
        .await
        .unwrap_or_else(|error| {
            warn!(
                error = %error,
                title_id = %title.id,
                "failed to resolve scoring persona, using canonical default"
            );
            crate::ScoringPersona::default()
        });

    // **One FileDoc constructor** (D5). Built from `accepted_analysis` — the
    // same `MediaFileAnalysis` this import persists on the row — so the document
    // a rule sees at import is byte-for-byte the one it sees when the bar is
    // re-derived from that row. The import path used to build its doc straight
    // from the parser's output, whose video codec is the raw
    // probe string (`"h264"`), while re-derivation goes through
    // `VideoCodec::as_str()` (`"H.264"`): any rule reading
    // `input.file.video_codec` scored differently on the two sides, permanently.
    let rule_file_doc = crate::user_rule_input::file_doc_from_analysis(&accepted_analysis);

    let user_rules_engine = app
        .services
        .customization
        .user_rules
        .read()
        .map(|guard| guard.clone())
        .unwrap_or_else(|_| scryer_rules::UserRulesEngine::empty());
    if user_rules_judge(runtime_sample_validation) && !user_rules_engine.is_empty() {
        let library_name = match app
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await
        {
            Ok(Some(library)) => Some(library.name),
            Ok(None) => None,
            Err(error) => {
                warn!(
                    error = %error,
                    library_id = %title.library_id,
                    "failed to resolve library name for post-download rule context"
                );
                None
            }
        };
        let resolved_profile =
            resolved_import_profile(quality_profile, &required_audio_languages, &persona);
        // The grab's frozen listing facts, aged at the grab instant.
        let listing =
            crate::canonical_scoring::ListingFacts::grabbed_from_json(release_listing_json);
        for scoped_analysis in &scoring_analyses {
            let scoped_file_doc = crate::user_rule_input::file_doc_from_analysis(scoped_analysis);
            let (rescored_for_rules, _) =
                rescore_parsed_from_analysis(parsed, Some(scoped_analysis));
            let mut decision = build_import_profile_decision(
                &resolved_profile,
                &rescored_for_rules,
                category_hint,
                // The probe knows the title and the file, not the scope: no
                // coverage reaches here, so this is the single-member basis the
                // lane has always used. The canonical score — the number anything
                // is compared by — is built in
                // [`compute_post_download_acquisition_decision`], from the scope's
                // real basis.
                crate::quality_profile::CoverageSizeBasis::single(title.runtime_minutes),
                quality_size_bytes,
                has_existing_file,
            );
            let input = crate::user_rule_input::build_rule_input(
                &rescored_for_rules,
                &resolved_profile,
                &decision,
                crate::user_rule_input::ReleaseRuntimeInfo::from_listing(
                    quality_size_bytes,
                    listing.as_ref(),
                ),
                crate::user_rule_input::RuleContextInfo {
                    title_id: Some(&title.id),
                    library_name: library_name.as_deref(),
                    category: Some(facet_to_category_hint(&title.facet)),
                    original_language: title.language.as_deref(),
                    original_country: title.country.as_deref(),
                    title_tags: &title.tags,
                    has_existing_file,
                    existing_score,
                    search_mode: "post_download",
                    runtime_minutes: title.runtime_minutes,
                    coverage_total_runtime_minutes: title.runtime_minutes,
                    coverage_member_runtime_minutes: title.runtime_minutes,
                    coverage_member_count: Some(1),
                    is_filler,
                    profile_main: profile_slot.is_main(),
                },
                Some(scoped_file_doc),
            );
            let mut evaluator = user_rules_engine.evaluator();
            let entries = match post_download_rule_entries(
                evaluator.evaluate(&input, facet_to_category_hint(&title.facet)),
            ) {
                Ok(entries) => entries,
                Err(rejection) => {
                    warn!(
                        title_id = %title.id,
                        reason = %rejection.message,
                        "post-download rule evaluation failed; holding import for review"
                    );
                    return ImportedFileGateDecision::Rejected(rejection);
                }
            };

            let blocking_rule_codes =
                finalize_post_download_rule_scores(&resolved_profile, &mut decision, entries);

            if !blocking_rule_codes.is_empty() {
                return ImportedFileGateDecision::Rejected(ImportedFileRejection {
                    message: format!(
                        "post-download score {} rejected import: {}",
                        decision.release_score,
                        blocking_rule_codes.join(", ")
                    ),
                    recycle_reason: ImportGateReason::PostDownloadRuleBlocked.into(),
                    skip_reason: Some(ImportSkipReason::PostDownloadRuleBlocked),
                    blocking_rule_codes,
                    declared_extent: None,
                    source_fault: None,
                });
            }
        }
    }

    ImportedFileGateDecision::Accepted(Box::new(ImportedFileAcceptance {
        analysis: Some(accepted_analysis),
        scan_error: None,
        rule_file_doc: Some(rule_file_doc),
        audio_language_warning,
        container_truncation: None,
    }))
}

#[expect(
    clippy::too_many_arguments,
    reason = "probe-and-validate carries the full import gate context through one decision point"
)]
#[cfg(not(feature = "runtime-media-analysis"))]
pub(crate) async fn probe_and_validate_with_disc_selection(
    _app: &AppUseCase,
    _title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    _quality_profile: &crate::QualityProfile,
    path: &Path,
    _size_bytes: i64,
    _has_existing_file: bool,
    _existing_score: Option<i32>,
    _is_filler: bool,
    _runtime_sample_validation: RuntimeSampleValidation,
    _disc_selection: Option<&scryer_media_types::DiscSelection>,
    _release_listing_json: Option<&str>,
    profile_slot: &scryer_domain::ProfileSlot,
) -> ImportedFileGateDecision {
    if scryer_domain::is_disc_image(path) {
        return ImportedFileGateDecision::Rejected(disc_review_rejection(
            "native disc inspection is not available in this build; the image requires review",
        ));
    }
    #[cfg(test)]
    if let Some(acceptance) = probe_override::take() {
        return ImportedFileGateDecision::Accepted(Box::new(acceptance));
    }

    use scryer_media_types::formats::{MediaHandling, media_format_for_path};
    let handling = media_format_for_path(path).map(|entry| entry.handling);
    if handling == Some(MediaHandling::Companion) {
        return media_review_hold(
            crate::MediaReason::ReferencesRequireReview,
            "disc companion files require review with their referenced media",
        );
    }
    if handling == Some(MediaHandling::Playlist) {
        match crate::media_references::playlist_is_relocatable(path) {
            Ok(true) => {}
            Ok(false) => {
                return media_review_hold(
                    crate::MediaReason::ReferencesRequireReview,
                    "playlist references cannot safely survive relocation",
                );
            }
            Err(error) => {
                return media_review_hold(crate::MediaReason::ProbeIoFailed, error.to_string());
            }
        }
    }
    if _has_existing_file && handling != Some(MediaHandling::StreamLink) {
        return media_review_hold(
            crate::MediaReason::UnverifiedReplacement,
            "unavailable media analysis cannot authorize replacing an existing file",
        );
    }
    let mut analysis = if handling == Some(MediaHandling::StreamLink) {
        build_stream_pointer_media_file_analysis_from_parsed(parsed)
    } else {
        crate::MediaFileAnalysis {
            container_format: inferred_container_format_for_path(path),
            ..Default::default()
        }
    };
    analysis.details.report.status = scryer_media_types::ProbeStatus::Unsupported;
    evaluate_import_analysis(
        _app,
        _title,
        parsed,
        _quality_profile,
        _size_bytes,
        _has_existing_file,
        _existing_score,
        _is_filler,
        _runtime_sample_validation,
        _release_listing_json,
        analysis,
        profile_slot,
    )
    .await
}

/// Test hook: what the probe reports for the next file.
///
/// Without it, `Blocked`, `Vetoed` and `Contradicted` are unreachable end to
/// end in the default test build. `scryer-application`'s `default = []` leaves
/// `runtime-media-analysis` off, so `probe_and_validate` returns
/// [`build_synthetic_media_file_analysis`] — an analysis derived *from the
/// release name*, which by construction agrees with it. Every truth-verdict
/// consequence (blocklist rows, reopened scopes, the disposition table) was
/// therefore only ever tested against hand-built verdicts, never through the
/// real import path.
///
/// **Both** `probe_and_validate` bodies consult it, feature-on and feature-off,
/// because which one compiles is not the test's choice: Cargo unifies features
/// across a workspace build, and `crates/scryer` depends on this crate with
/// `runtime`, which pulls in `runtime-media-analysis`. So
/// `cargo test -p scryer-application --lib` builds the synthetic body while
/// `cargo test --workspace --lib` builds the mediainfo one, and a hook on only
/// one of them makes the same test pass or fail depending on how it was invoked
/// — the mediainfo body would run a real probe against a sparse fixture and
/// reject it for having no readable duration.
///
/// Thread-local rather than a global: `#[tokio::test]` bodies run on the
/// current thread and lib tests run in parallel, so a shared cell would
/// cross-contaminate. That is also why the feature-on body reads it as its very
/// first statement, before the real probe hands the file to `spawn_blocking`.
/// Consumed once per probe, and the RAII guard clears it on drop, so a test that
/// panics mid-import cannot leak an override into whatever runs next on that
/// thread.
#[cfg(test)]
pub(crate) mod probe_override {
    use super::ImportedFileAcceptance;
    use std::cell::RefCell;
    use std::collections::VecDeque;

    thread_local! {
        static NEXT: RefCell<VecDeque<ImportedFileAcceptance>> = const { RefCell::new(VecDeque::new()) };
    }

    /// Install the analysis the next probe on this thread will report.
    #[must_use = "the override is cleared when the guard drops"]
    pub(crate) fn install(acceptance: ImportedFileAcceptance) -> ProbeOverrideGuard {
        install_sequence([acceptance])
    }

    /// Install the analyses successive probes on this thread will report.
    #[must_use = "the override is cleared when the guard drops"]
    pub(crate) fn install_sequence(
        acceptances: impl IntoIterator<Item = ImportedFileAcceptance>,
    ) -> ProbeOverrideGuard {
        NEXT.with(|slot| {
            let mut queued = slot.borrow_mut();
            queued.clear();
            queued.extend(acceptances);
        });
        ProbeOverrideGuard
    }

    pub(super) fn take() -> Option<ImportedFileAcceptance> {
        NEXT.with(|slot| slot.borrow_mut().pop_front())
    }

    pub(crate) struct ProbeOverrideGuard;

    impl Drop for ProbeOverrideGuard {
        fn drop(&mut self) {
            NEXT.with(|slot| slot.borrow_mut().clear());
        }
    }
}

/// Probe a source file once, apply the existing gate, and merge detected media
/// facts back into parsed metadata so downstream rename and scoring decisions
/// use the same resolved view that will later be persisted.
///
/// `parsed` is the canonical import parse of the release evidence — the same
/// title-aware parse the grab path scored (see
/// `import_workflow::parse_import_release_for_title`) — and is consumed as is:
/// re-parsing here would either double-parse or diverge from what was grabbed.
#[expect(
    clippy::too_many_arguments,
    reason = "prepared import candidates need the full gate context plus caller scoring state"
)]
pub(crate) async fn prepare_import_candidate(
    app: &AppUseCase,
    title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    quality_profile: &crate::QualityProfile,
    path: &Path,
    size_bytes: i64,
    has_existing_file: bool,
    existing_score: Option<i32>,
    is_filler: bool,
    runtime_sample_validation: RuntimeSampleValidation,
    release_listing_json: Option<&str>,
    bad_files: &TitleBadFiles,
    profile_slot: &scryer_domain::ProfileSlot,
) -> Result<PreparedImportCandidate, ImportedFileRejection> {
    prepare_import_candidate_with_disc_selection(
        app,
        title,
        parsed,
        quality_profile,
        path,
        size_bytes,
        has_existing_file,
        existing_score,
        is_filler,
        runtime_sample_validation,
        None,
        release_listing_json,
        bad_files,
        profile_slot,
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "disc choices accompany the existing import validation context"
)]
pub(crate) async fn prepare_import_candidate_with_disc_selection(
    app: &AppUseCase,
    title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    quality_profile: &crate::QualityProfile,
    path: &Path,
    size_bytes: i64,
    has_existing_file: bool,
    existing_score: Option<i32>,
    is_filler: bool,
    runtime_sample_validation: RuntimeSampleValidation,
    disc_selection: Option<&scryer_media_types::DiscSelection>,
    release_listing_json: Option<&str>,
    bad_files: &TitleBadFiles,
    profile_slot: &scryer_domain::ProfileSlot,
) -> Result<PreparedImportCandidate, ImportedFileRejection> {
    if let Some(selection) = disc_selection {
        match disc_selection_source(path, selection).await? {
            DiscSelectionSource::Image => {}
            // The film of a disc folder is never one of its files: the
            // pick is honoured by importing the title itself, not this file.
            DiscSelectionSource::DiscFolder => {
                return Err(disc_review_rejection(
                    "a title chosen on a disc folder is not imported from one of its files; the disc folder has been preserved",
                ));
            }
        }
    }
    // The snapshot a second validation starts from, once one is needed.
    let mut revalidated = None;
    loop {
        let source_snapshot_before = app
            .services
            .workflow
            .file_importer
            .snapshot_import_source(path)
            .await
            .map_err(|err| import_source_snapshot_unavailable_rejection(path, &err))?;
        if let Some(expected) = revalidated.as_ref()
            && (!same_source_snapshot(expected, &source_snapshot_before)
                || source_written_between(expected, &source_snapshot_before))
        {
            return Err(import_source_changed_rejection(
                path,
                source_snapshot_change_detail(expected, &source_snapshot_before),
            ));
        }

        let decision = probe_and_validate_with_disc_selection(
            app,
            title,
            parsed,
            quality_profile,
            path,
            size_bytes,
            has_existing_file,
            existing_score,
            is_filler,
            runtime_sample_validation,
            disc_selection,
            release_listing_json,
            profile_slot,
        )
        .await;
        let accepted = match decision {
            ImportedFileGateDecision::Rejected(rejection) if rejection.names_source_change() => {
                Err(rejection)
            }
            ImportedFileGateDecision::Rejected(rejection) => return Err(rejection),
            ImportedFileGateDecision::Accepted(accepted) => Ok(accepted),
        };
        let source_snapshot_after = app
            .services
            .workflow
            .file_importer
            .snapshot_import_source(path)
            .await
            .map_err(|err| import_source_snapshot_unavailable_rejection(path, &err))?;
        if !same_source_snapshot(&source_snapshot_before, &source_snapshot_after) {
            // Other sampled content, or another kind or link target, is
            // another version than the one probed, and defers the import.
            return Err(import_source_changed_rejection(
                path,
                source_snapshot_change_detail(&source_snapshot_before, &source_snapshot_after),
            ));
        }
        if source_written_between(&source_snapshot_before, &source_snapshot_after) {
            // The sample matches, but the file was stamped while it was
            // probed, as a client finishing a download does. Validate it once
            // more; a second stamp defers the import.
            if revalidated.is_some() {
                return Err(import_source_changed_rejection(
                    path,
                    source_snapshot_change_detail(&source_snapshot_before, &source_snapshot_after),
                ));
            }
            tracing::info!(path = %path.display(), "import source modification time changed; validating it once more");
            revalidated = Some(source_snapshot_after);
            continue;
        }
        let accepted = accepted?;
        // The proof is the stable snapshot's own sample; no extra read of the
        // file. The entries are read once per unit of work.
        match bad_files
            .matches(app, &title.id, &source_snapshot_after.proof)
            .await
        {
            Ok(true) => return Err(content_block_rejection(path)),
            Ok(false) => {}
            Err(error) => return Err(content_block_lookup_rejection(path, error)),
        }

        let (parsed, rescore_changes) = rescore_from_mediainfo(parsed, accepted.as_ref());
        if !rescore_changes.is_empty() {
            tracing::debug!(
                title = %title.name,
                path = %path.display(),
                changes = ?rescore_changes,
                "mediainfo rescore prepared import candidate"
            );
        }
        // Surface a required-audio "could not verify" flag (untagged tracks):
        // the file was accepted for review rather than falsely rejected.
        if let Some(warning) = accepted.audio_language_warning.as_deref() {
            warn!(
                title_id = %title.id,
                title = %title.name,
                path = %path.display(),
                warning,
                "imported file accepted with unverified required audio language(s) for review"
            );
        }

        return Ok(PreparedImportCandidate {
            parsed,
            accepted,
            rescore_changes,
            source_snapshot: source_snapshot_after,
            release_listing_json: release_listing_json.map(str::to_string),
            produced_from: None,
            paired_link_proof: None,
        });
    }
}

/// Merge mediainfo-detected values into a release-name-parsed metadata struct.
/// Prefers mediainfo when it detects a concrete value that differs from the release name.
/// Returns the merged metadata and a log of what changed.
pub(crate) fn rescore_from_mediainfo(
    parsed: &crate::ParsedReleaseMetadata,
    acceptance: &ImportedFileAcceptance,
) -> (crate::ParsedReleaseMetadata, Vec<String>) {
    rescore_parsed_from_analysis(parsed, acceptance.analysis.as_ref())
}

/// The same rescore, reachable from a bare `MediaFileAnalysis`.
///
/// Canonical scoring re-derives an incumbent's bar from a media row, which
/// carries the stored analysis but no import-time acceptance. Keeping one body
/// behind both entry points is what makes the re-derived score identical to the
/// one the import originally wrote.
pub(crate) fn rescore_parsed_from_analysis(
    parsed: &crate::ParsedReleaseMetadata,
    analysis: Option<&crate::MediaFileAnalysis>,
) -> (crate::ParsedReleaseMetadata, Vec<String>) {
    let Some(analysis) = analysis else {
        return (parsed.clone(), vec![]);
    };

    let mut merged = parsed.clone();
    let mut changes = Vec::new();
    let resolved = resolve_release_labels_from_analysis(
        analysis.video_width,
        analysis.video_height,
        analysis.video_codec.as_ref(),
        analysis.audio_codec.as_deref(),
        analysis.audio_profile.as_deref(),
        analysis.audio_channels,
        &analysis.audio_streams,
        &analysis.details,
    );

    // Override resolution from video height
    if let Some(ref detected) = resolved.quality
        && merged.quality.as_deref() != Some(detected.as_str())
    {
        changes.push(format!(
            "resolution: {} → {}",
            merged.quality.as_deref().unwrap_or("?"),
            detected
        ));
        merged.quality = Some(detected.clone());
    }

    // Override video codec (map mediainfo names → release parser names)
    if let Some(ref normalized) = resolved.video_codec
        && let Some(parsed_codec) = crate::release_parser::VideoCodec::parse(normalized.as_str())
        && merged.video_codec.as_ref() != Some(&parsed_codec)
    {
        changes.push(format!(
            "video_codec: {} → {}",
            merged
                .video_codec
                .as_ref()
                .map(ToString::to_string)
                .as_deref()
                .unwrap_or("?"),
            normalized
        ));
        merged.video_codec = Some(parsed_codec);
    }

    if analysis.video_bit_depth.unwrap_or_default() >= 10 && !merged.is_10bit {
        changes.push("video_bit_depth: detected 10-bit".to_string());
        merged.is_10bit = true;
    }

    // Override HDR format
    if let Some(ref hdr_format) = analysis.video_hdr_format {
        let hdr_upper = hdr_format.to_ascii_uppercase();
        if hdr_upper.contains("DOLBY VISION") && !merged.is_dolby_vision {
            changes.push("hdr: detected Dolby Vision".to_string());
            merged.is_dolby_vision = true;
        }
        if hdr_upper.contains("HDR10") && !merged.has_hdr_fallback {
            changes.push("hdr: detected HDR fallback".to_string());
            merged.has_hdr_fallback = true;
        }
        if (hdr_upper.contains("HDR10+") || hdr_upper.contains("HDR10PLUS")) && !merged.is_hdr10plus
        {
            changes.push("hdr: detected HDR10+".to_string());
            merged.is_hdr10plus = true;
        }
        if hdr_upper.contains("HDR10") && !merged.detected_hdr {
            changes.push("hdr: detected HDR10".to_string());
            merged.detected_hdr = true;
        }
    }

    let audio_codec = resolved
        .audio_codec
        .as_deref()
        .and_then(parse_analysis_audio_codec);
    // Explicit track evidence must not borrow missing fields from release-name audio.
    if !analysis.audio_streams.is_empty() {
        if audio_codec.is_none() && merged.audio.take().is_some() {
            changes.push("audio: primary track codec unknown".to_string());
        }
        if resolved.audio_channels.is_none() && merged.audio_channels.take().is_some() {
            changes.push("audio_channels: primary track channel count unknown".to_string());
        }
    }

    if let Some(ref normalized) = resolved.audio_codec
        && let Some(codec) = audio_codec
        && merged.audio.as_ref() != Some(&codec)
    {
        changes.push(format!(
            "audio: {} → {}",
            merged.audio.as_ref().map(AudioCodec::as_str).unwrap_or("?"),
            normalized
        ));
        merged.audio = Some(codec);
    }

    if let Some(ref ch_str) = resolved.audio_channels
        && merged.audio_channels.as_deref() != Some(ch_str.as_str())
    {
        changes.push(format!(
            "audio_channels: {} → {}",
            merged.audio_channels.as_deref().unwrap_or("?"),
            ch_str
        ));
        merged.audio_channels = Some(ch_str.clone());
    }

    if !analysis.audio_streams.is_empty() {
        // Several tracks are multi audio; dual audio needs two languages.
        if analysis.audio_streams.len() > 1 && !merged.is_multi_audio {
            changes.push("multi_audio: detected multiple audio tracks".to_string());
            merged.is_multi_audio = true;
        }
        if !merged.is_dual_audio
            && crate::media::language_preference::file_has_dual_language_audio(
                &analysis.audio_streams,
            )
        {
            changes.push("dual_audio: detected two audio languages".to_string());
            merged.is_dual_audio = true;
        }

        if resolved.is_atmos && !merged.is_atmos {
            changes.push("atmos: detected from audio streams".to_string());
            merged.is_atmos = true;
        }
    }

    (merged, changes)
}

/// Prefix of the verdict code [`crate::canonical_scoring::score_release`] emits
/// when the landed quality differs from the announced one.
const QUALITY_CONTRADICTED_PREFIX: &str = "quality_contradicted:";

/// What a truth verdict means for the import in front of it.
///
/// One enum, one resolver, three call sites (episode, title, series-movie link)
/// — the decision is the release's, not the scope's, so it must not be spelled
/// three ways.
#[derive(Debug)]
pub(crate) enum TruthVerdictAction {
    /// Nothing the verdict says stops this import.
    Import,
    /// Preserve the source until its playback facts can be reviewed.
    Hold(ImportedFileRejection),
    /// Import it — the scope is empty and an honest file at its real tier beats
    /// nothing — but blocklist the release for this title so the next upgrade
    /// search cannot re-grab the same lie and "upgrade" the scope to the tier it
    /// already has. Sonarr loops here; we do not.
    ImportAndBlocklist {
        code: ImportGateReason,
        reason: String,
    },
    /// Refuse it: recycle the bytes, blocklist the release for this title, and
    /// reopen the scope's search so it seeks a different candidate.
    Reject(ImportedFileRejection),
}

/// The `(announced, landed)` pair from a quality-contradiction code, if one is
/// present.
fn quality_contradiction(codes: &[String]) -> Option<(&str, &str)> {
    codes.iter().find_map(|code| {
        code.strip_prefix(QUALITY_CONTRADICTED_PREFIX)
            .and_then(|pair| pair.split_once("->"))
    })
}

/// Whether the landed quality sits below the announced one in this profile's
/// ordering. A quality the profile does not list ranks below every quality it
/// does, matching [`crate::admission`]'s tier comparison.
fn landed_tier_is_worse(
    criteria: &crate::QualityProfileCriteria,
    announced: &str,
    landed: &str,
) -> bool {
    let announced_index = crate::quality_profile::quality_tier_index(criteria, Some(announced));
    let landed_index = crate::quality_profile::quality_tier_index(criteria, Some(landed));
    match (announced_index, landed_index) {
        (Some(announced_index), Some(landed_index)) => landed_index > announced_index,
        // Announced a tier the profile ranks, landed something it does not.
        (Some(_), None) => true,
        // The announcement was already unranked; landing somewhere ranked, or
        // somewhere equally unranked, is not a downgrade.
        (None, _) => false,
    }
}

/// Turn a truth verdict into an action. **The only place that decision is made.**
///
/// Two things earn a blocklist, and they are matched on explicitly rather than
/// inferred from the size of a number:
///
/// 1. [`crate::canonical_scoring::TruthVerdict::Blocked`] — the announcement
///    asserted a field and the file contradicts it: a stated codec that is not
///    the stream's codec and is on the profile's blocklist. Resolution-only
///    refusals are held for review instead, preserving the source.
/// 2. A `quality_contradicted:<announced>-><landed>` code whose landed tier is
///    *worse* than the announced one. An occupied scope holds it for review;
///    an empty scope keeps the file
///    (an honest 720p beats no episode) but must never be offered the same
///    release again as an upgrade.
///
/// A probe veto is an import failure. [`crate::canonical_scoring::TruthVerdict::Vetoed`]
/// means the downloaded file carries something this quality profile refuses,
/// even though the name did not state it. Blocklist the release and reopen the
/// scope: the next search excludes the burned release, deliberately walking
/// codec-silent releases into the blocklist one at a time until an import
/// succeeds.
///
/// A score-only `Contradicted` is deliberately **not** a blocklist: one size
/// bucket of drift is the ordinary case for usenet (par2/RAR overhead, a short
/// episode), and treating it as a lie would burn good releases. This is where
/// Radarr gave up and removed its equivalent check — its quality comparison
/// folded in WEBDL-vs-WEBRip source noise, so honest releases tripped it. Ours
/// cannot: [`crate::quality_profile::normalize_quality_tier`] keys on the
/// resolution alone, so a source relabel never reads as a tier change.
pub(crate) fn resolve_truth_verdict_action_for_origin(
    verdict: &crate::canonical_scoring::TruthVerdict,
    criteria: &crate::QualityProfileCriteria,
    scope_is_occupied: bool,
    origin: crate::import_decide::ImportOrigin,
) -> TruthVerdictAction {
    use crate::canonical_scoring::TruthVerdict;

    match verdict {
        TruthVerdict::Consistent => TruthVerdictAction::Import,
        TruthVerdict::ReviewRequired { codes } => {
            let mut rejection = disc_review_rejection(format!(
                "disc playback facts require review; the source image has been preserved: {}",
                codes.join(", ")
            ));
            rejection.blocking_rule_codes = codes.clone();
            TruthVerdictAction::Hold(rejection)
        }
        TruthVerdict::Blocked { codes }
            if quality_contradiction(codes).is_some()
                && codes.iter().all(|code| {
                    code == "quality_not_in_profile_tiers"
                        || code.starts_with(QUALITY_CONTRADICTED_PREFIX)
                }) =>
        {
            let (announced, landed) = quality_contradiction(codes).expect("matched above");
            quality_mismatch_hold(criteria, announced, landed, codes)
        }
        TruthVerdict::Blocked { codes } => TruthVerdictAction::Reject(ImportedFileRejection {
            message: format!(
                "the downloaded file contradicts what the release advertised and cannot be imported: {}",
                if codes.is_empty() {
                    "file evidence blocked by the quality profile".to_string()
                } else {
                    codes.join(", ")
                }
            ),
            recycle_reason: ImportGateReason::TruthBlocked.into(),
            skip_reason: Some(ImportSkipReason::PolicyMismatch),
            blocking_rule_codes: codes.clone(),
            declared_extent: None,
            source_fault: None,
        }),
        // The profile refuses the file over something the name never claimed.
        // A proven tier downgrade still takes the dedicated path first; every
        // other veto is burned so convergence can seek another candidate.
        TruthVerdict::Vetoed { codes } => {
            if let Some((announced, landed)) = quality_contradiction(codes)
                && landed_tier_is_worse(criteria, announced, landed)
            {
                return TruthVerdictAction::Reject(quality_downgrade_rejection(announced, landed));
            }
            TruthVerdictAction::Reject(ImportedFileRejection {
                message: format!(
                    "the downloaded file does not meet the completed scoring policy: {}",
                    if codes.is_empty() {
                        "file evidence blocked by the quality profile".to_string()
                    } else {
                        codes.join(", ")
                    }
                ),
                recycle_reason: ImportGateReason::TruthVetoed.into(),
                skip_reason: Some(ImportSkipReason::PolicyMismatch),
                blocking_rule_codes: codes.clone(),
                declared_extent: None,
                source_fault: None,
            })
        }
        TruthVerdict::Contradicted { codes } => {
            let Some((announced, landed)) = quality_contradiction(codes) else {
                // Size-only drift. Accept it and score it honestly.
                return TruthVerdictAction::Import;
            };
            if !landed_tier_is_worse(criteria, announced, landed) {
                return TruthVerdictAction::Import;
            }
            if origin.is_operator_grab() || scope_is_occupied {
                quality_mismatch_hold(criteria, announced, landed, codes)
            } else {
                TruthVerdictAction::ImportAndBlocklist {
                    code: ImportGateReason::TruthQualityDowngrade,
                    reason: format!(
                        "release advertised {announced} but the file is {landed}; imported at its \
                         real quality and blocklisted so it is never re-grabbed as an upgrade"
                    ),
                }
            }
        }
    }
}

fn quality_mismatch_hold(
    criteria: &crate::QualityProfileCriteria,
    announced: &str,
    landed: &str,
    codes: &[String],
) -> TruthVerdictAction {
    let requirement = if criteria.quality_tiers.iter().any(|tier| tier == landed) {
        "the detected quality ranks below the advertised quality"
    } else {
        "the detected quality is not in the profile's allowed tiers"
    };
    TruthVerdictAction::Hold(ImportedFileRejection {
        message: format!(
            "release advertised {announced} but the file is {landed}; {requirement}. \
             Current profile preference: {}. Source preserved for review; retry after correcting \
             the profile or use manual import",
            criteria.quality_tiers.join(" > ")
        ),
        recycle_reason: ImportGateReason::QualityMismatch.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: codes.to_vec(),
        declared_extent: None,
        source_fault: None,
    })
}

/// The refusal for a release whose file landed in a worse tier than it claimed.
/// One shape, so the `Contradicted` and `Vetoed` paths cannot word the same
/// finding two ways.
fn quality_downgrade_rejection(announced: &str, landed: &str) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "release advertised {announced} but the file is {landed}; refusing the import and \
             looking for another release"
        ),
        recycle_reason: ImportGateReason::TruthQualityDowngrade.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: vec![format!(
            "{QUALITY_CONTRADICTED_PREFIX}{announced}->{landed}"
        )],
        declared_extent: None,
        source_fault: None,
    }
}

/// Which scope a blocklisted release belongs to.
///
/// The same three fields every grab-side failure writer persists
/// (`crate::decision_helpers::blocklist_entry_data`), so an import rejection and
/// a grab failure for the same release group together in the UI instead of the
/// import one filing itself under the linked episode.
#[derive(Clone, Copy, Default)]
pub(crate) struct BlocklistAttribution<'a> {
    pub episode_ids: &'a [String],
    /// Season-pack scope. Always `None` from import today: a pack is imported
    /// member by member, so each rejection is attributed to its episodes.
    pub collection_id: Option<&'a str>,
    pub series_movie_link_id: Option<&'a str>,
}

/// Blocklist a release for one title. The single writer, shared by the rejection
/// path and by an accepted-but-mis-advertised import.
///
/// No indexer is recorded. A release rejected here failed on its *content* --
/// it is not what it advertised -- so it is equally bad whoever served it, and
/// the empty indexer blocks it on all of them.
///
/// The same content argument keys the row on the grab-time infohash when the
/// title has a submission for this release name: a content-bad torrent is the
/// same bad content under any name on any indexer, and the hash is the one key
/// that follows it there. The lookup degrading to `None` degrades the block to
/// the name, which was the whole behaviour before the hash existed.
pub(crate) async fn blocklist_release_for_title(
    app: &AppUseCase,
    title: &Title,
    release_title: &str,
    reason: Option<String>,
) {
    let Some(release_name) = normalize_release_name(Some(release_title)) else {
        return;
    };
    let info_hash = app
        .services
        .workflow
        .download_submissions
        .find_info_hash_for_title_release(&title.id, &release_name)
        .await
        .unwrap_or_else(|error| {
            warn!(
                error = %error,
                title_id = %title.id,
                release_name = release_name.as_str(),
                "failed to resolve grab-time infohash for rejected import; blocking by name only"
            );
            None
        });
    if let Err(error) = app
        .services
        .workflow
        .blocklist_repo
        .block(&NewBlocklistEntry {
            title_id: title.id.clone(),
            release_name: release_name.clone(),
            indexer_id: String::new(),
            info_hash,
            reason,
        })
        .await
    {
        warn!(
            error = %error,
            title_id = %title.id,
            release_name = release_name.as_str(),
            "failed to persist blocklist entry for rejected import"
        );
    }
}

/// Score an imported file, canonically.
///
/// Delegates to [`crate::canonical_scoring::score_release`] — the same function
/// and the same resolved context the grab path uses. That shared calculator is
/// what stops grab and import disagreeing about the same release; this function
/// only assembles the evidence and shapes the result for the import flow.
///
/// Note what is *not* here: `has_existing_file` and `existing_score` are gone.
/// What is already on disk is an admission question, decided in
/// [`crate::admission`] against the real incumbent set. A score that moved with
/// the state of the library could never serve as the next comparison's bar.
///
/// `announced_size_bytes` is the landed size: by import time the advertised size
/// is no longer plumbed here. The variance therefore still catches a release
/// whose *streams* contradict its name — the anime case — but not one that lied
/// about its size. Plumbing the advertised size through the download record is a
/// prerequisite for acting on `truth_verdict`, not for scoring.
/// `context` is resolved by the caller and reused: the first-import paths score
/// twice (once to decide, once over the size that actually landed), and
/// resolving the profile, weights, rules and language requirements for each of
/// those was a database round trip buying nothing. With the context handed in,
/// this function is a pure term-pipeline run — which is also what makes
/// [`crate::import_decide::rescore_landed_size`] free.
#[allow(
    clippy::too_many_arguments,
    reason = "import scoring needs the full file context; the incumbent-state \
              arguments are already gone"
)]
pub(crate) fn compute_post_download_acquisition_decision(
    context: &crate::quality::canonical_context::ResolvedScoringContext,
    title: &Title,
    parsed: &crate::ParsedReleaseMetadata,
    acceptance: &ImportedFileAcceptance,
    size_basis: crate::quality_profile::CoverageSizeBasis,
    size_bytes: i64,
    prior_rescore_changes: &[String],
    is_filler: bool,
    listing: Option<crate::canonical_scoring::ListingFacts>,
) -> PostDownloadAcquisitionDecision {
    let (rescored, changes) = rescore_from_mediainfo(parsed, acceptance);
    let mut rescore_changes = prior_rescore_changes.to_vec();
    for change in changes {
        if !rescore_changes
            .iter()
            .any(|existing_change| existing_change == &change)
        {
            rescore_changes.push(change);
        }
    }

    let view = context.view(size_basis, is_filler);

    // The raw parse: the scorer fills in audio languages itself, from the
    // listing snapshot and the title, exactly as it does for the grab.
    let announced_parsed = parsed.clone();

    // The grab's frozen listing snapshot, anchored at the grab: the same
    // listing facts the grab scored, and the same ones the row will carry.
    let mut evidence =
        crate::canonical_scoring::ReleaseEvidence::announced(announced_parsed, Some(size_bytes))
            .with_listing(listing);
    if let Some(analysis) = acceptance.analysis.as_ref() {
        evidence = evidence.with_analysis(crate::canonical_scoring::AnalyzedFacts {
            analysis: analysis.clone(),
            actual_size_bytes: size_bytes,
            rule_file_doc: acceptance.rule_file_doc.clone(),
        });
    }

    let scored = crate::canonical_scoring::score_release(&evidence, &view);
    let score = scored.total;

    if !rescore_changes.is_empty() {
        tracing::debug!(
            title = %title.name,
            score,
            changes = ?rescore_changes,
            "mediainfo rescore applied to acquisition score"
        );
    }

    // Log the pass that set the number: with analysis present that is the
    // analyzed pass, otherwise the announced one is all there was.
    let logged = scored
        .analyzed_decision
        .as_ref()
        .unwrap_or(&scored.announced_decision);
    let scoring_log = serialize_post_download_scoring_log(logged, &rescore_changes);

    let tier_index = crate::quality_profile::quality_tier_index(
        &context.profile().criteria,
        scored.parsed_quality.as_deref(),
    );

    PostDownloadAcquisitionDecision {
        parsed: rescored,
        score,
        tier_index,
        revision: scored.revision,
        language: scored.language,
        truth_verdict: scored.truth_verdict,
        scoring_log,
    }
}

pub(crate) fn serialize_post_download_scoring_log(
    decision: &crate::QualityProfileDecision,
    rescore_changes: &[String],
) -> Option<String> {
    let scoring_log = decision
        .scoring_log
        .iter()
        .map(|entry| {
            serde_json::json!({
                "code": entry.code,
                "delta": entry.delta,
                "source": scoring_source_json(&entry.source),
                "kind": entry.kind,
            })
        })
        .collect::<Vec<_>>();
    scryer_codec::json::to_string(&serde_json::json!({
        "kind": "post_download_acquisition_score",
        "release_score": decision.release_score,
        "preference_score": decision.preference_score,
        "allowed": decision.allowed,
        "block_codes": decision.block_codes,
        "rescore_changes": rescore_changes,
        "scoring_log": scoring_log,
    }))
    .ok()
}

fn scoring_source_json(source: &crate::ScoringSource) -> serde_json::Value {
    match source {
        crate::ScoringSource::Builtin => {
            serde_json::json!({"kind": "builtin"})
        }
        crate::ScoringSource::UserRule { id, name } => {
            serde_json::json!({"kind": "user_rule", "id": id, "name": name})
        }
        crate::ScoringSource::SystemRule { id, name } => {
            serde_json::json!({"kind": "system_rule", "id": id, "name": name})
        }
    }
}

pub(crate) async fn persist_media_analysis_result(
    media_files: &std::sync::Arc<dyn crate::MediaFileRepository>,
    file_id: &str,
    accepted: &ImportedFileAcceptance,
) -> crate::AppResult<()> {
    if let Some(ref analysis) = accepted.analysis {
        let stored = if analysis.details.disc.is_some() {
            async {
                let current = media_files
                    .get_media_file_by_id(file_id)
                    .await?
                    .ok_or_else(|| {
                        crate::AppError::not_found_reason(
                            crate::ImportReason::MediaFileNotFound,
                            format!("media file {file_id}"),
                        )
                    })?;
                if current.analysis_details.revision > 0
                    && current.analysis_details.disc.as_ref().is_some_and(|disc| {
                        Some(&disc.selection)
                            != analysis.details.disc.as_ref().map(|next| &next.selection)
                    })
                {
                    return Err(crate::AppError::validation_refused(
                        crate::ImportReason::SavedDiscSelectionChangedBeforeImportMetadataPublished,
                        "saved disc selection changed before import metadata was published",
                    ));
                }
                if !media_files
                    .update_media_file_analysis_if_unchanged(&current, analysis.clone())
                    .await?
                {
                    return Err(crate::AppError::validation_refused(
                        crate::ImportReason::MediaFileChangedBeforeImportMetadataPublished,
                        "media file changed before import metadata was published",
                    ));
                }
                Ok(())
            }
            .await
        } else {
            media_files
                .update_media_file_analysis(file_id, analysis.clone())
                .await
        };
        if let Err(error) = stored {
            warn!(error = %error, file_id = %file_id, "failed to store media analysis");
            let _ = media_files
                .mark_scan_failed(file_id, &error.to_string())
                .await;
            if analysis.details.disc.is_some() {
                return Err(crate::AppError::ManualReconciliationRequired(format!(
                    "disc image was placed in the library but its title metadata could not be saved: {error}; review media file {file_id} before completing the import"
                )));
            }
        }
        return Ok(());
    }

    if let Some(ref error) = accepted.scan_error {
        let _ = media_files.mark_scan_failed(file_id, error).await;
    }
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "a refusal needs the actor, the title, the release name and path, the blocklist \
              attribution, the narrower reopen set and the rejection itself; bundling them would \
              only move the same eight facts into a struct every caller builds once"
)]
pub(crate) async fn reject_source_file_before_import(
    app: &AppUseCase,
    actor: impl Into<DomainEventActor>,
    title: &Title,
    completed_name: &str,
    path: &Path,
    attribution: BlocklistAttribution<'_>,
    // `Some` narrows the reopen to these episode scopes while the blocklist row
    // keeps the full `attribution`: a pack that imported some members and
    // refused others names the whole release on the row but may only reopen
    // the refused members — the imported ones are already marked completed.
    // `None` reopens whatever the attribution names.
    reopen_episode_ids: Option<&[String]>,
    rejection: &ImportedFileRejection,
) {
    finalize_import_rejection(
        app,
        actor,
        title,
        completed_name,
        path,
        attribution,
        reopen_episode_ids,
        rejection,
    )
    .await;
}

#[expect(
    clippy::too_many_arguments,
    reason = "mirrors `reject_source_file_before_import`, which is its only caller"
)]
async fn finalize_import_rejection(
    app: &AppUseCase,
    actor: impl Into<DomainEventActor>,
    title: &Title,
    completed_name: &str,
    path: &Path,
    attribution: BlocklistAttribution<'_>,
    reopen_episode_ids: Option<&[String]>,
    rejection: &ImportedFileRejection,
) {
    if rejection.requires_review() {
        return;
    }
    let episode_ids = attribution.episode_ids;
    let normalized_source_title = normalize_release_name(Some(completed_name));
    let failure_reason = Some(rejection.message.clone());
    let _ = app
        .services
        .workflow
        .release_attempts
        .record_release_attempt(
            Some(title.id.clone()),
            normalize_release_attempt_hint(None),
            normalized_source_title.clone(),
            ReleaseDownloadAttemptOutcome::Failed,
            failure_reason,
            None,
        )
        .await;

    let reason = Some(format!(
        "{}{}",
        rejection.message,
        if rejection.blocking_rule_codes.is_empty() {
            String::new()
        } else {
            format!(" [{}]", rejection.blocking_rule_codes.join(", "))
        }
    ));
    blocklist_release_for_title(app, title, completed_name, reason.clone()).await;

    // Re-open the refused scopes under their existing coverage: the cursor
    // walks each scope's saved search results before it would spend an indexer
    // query (the burned release is excluded by the blocklist row written above),
    // and a scope whose saved results are exhausted stays converged.
    let coverage = CoverageReopen::Keep;
    match reopen_episode_ids {
        // A pack reopens only the members that were refused; the row written
        // above is still attributed to every member the download covered.
        Some(episode_ids) => {
            reset_scopes_for_retry(
                app,
                &title.id,
                BlocklistAttribution {
                    episode_ids,
                    collection_id: None,
                    series_movie_link_id: None,
                },
                &coverage,
            )
            .await;
        }
        None => reset_scopes_for_retry(app, &title.id, attribution, &coverage).await,
    }
    // A download that matched a file marked bad carries its code in its own
    // field, and its reason is the explanation alone.
    let reason_code = (rejection.recycle_reason
        == ImportRejectionReason::Media(crate::MediaReason::ImportMatchesBadFile))
    .then(|| rejection.recycle_reason.to_string());
    let reason = if reason_code.is_some() {
        Some(rejection.message.clone())
    } else {
        reason
    };
    let _ = app
        .append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ImportRejected(ImportRejectedEventData {
                title: Some(title_context_snapshot(title)),
                status: ImportStatus::Skipped,
                import_id: None,
                source_system: None,
                source_ref: None,
                source_title: Some(completed_name.to_string()),
                source_path: Some(path.display().to_string()),
                dest_path: None,
                quality: None,
                reason,
                // The rejection's own reason: a truth-verdict blocklist and a
                // quality lie are not rule blocks, and D17 makes the reason
                // load-bearing for whoever reads the event.
                skip_reason: rejection.skip_reason.clone(),
                episode_ids: episode_ids.to_vec(),
                reason_code,
                source_fault: None,
            }),
        ))
        .await;
}

/// Re-open the scopes a rejected import belongs to, so convergence looks for a
/// different candidate.
///
/// Only the `Blocklist` disposition reaches here (see
/// [`crate::import::decide::RejectionDisposition`]): the release has been burned
/// for this title, so the re-opened search seeks a *different* candidate rather
/// than re-grabbing the same lie. `Skip` and `Hold` deliberately do not reopen —
/// nothing about the scope changed and the next search would fetch the same
/// class of file.
///
/// **Which** scopes is read from the same [`BlocklistAttribution`] the blocklist
/// entry is filed under, so the row that is reopened and the row the operator
/// sees the blocklist against are the same row. Before this, a rejection with no
/// episode ids always reopened the *title* scope: correct for a movie, a no-op
/// for a series-movie link (whose scope row carries a link id), and wrong for a
/// season pack (whose members are episode scopes). Both gaps were live — a
/// refused link import left the link permanently un-searched.
///
/// `coverage` is the convergence-coverage invalidation applied to each re-opened
/// scope: only the indexer the burned release came from (so just that indexer is
/// re-queried), or the whole scope when the grab cannot be attributed.
async fn reset_scopes_for_retry(
    app: &AppUseCase,
    title_id: &str,
    attribution: BlocklistAttribution<'_>,
    coverage: &CoverageReopen,
) {
    if !attribution.episode_ids.is_empty() {
        reopen_episode_scopes(app, title_id, attribution.episode_ids, coverage).await;
        return;
    }

    if let Some(series_movie_link_id) = attribution.series_movie_link_id {
        reopen_series_movie_link_scope(app, title_id, series_movie_link_id, coverage).await;
        return;
    }

    if let Some(collection_id) = attribution.collection_id {
        match app
            .services
            .catalog
            .shows
            .list_episodes_for_collection(collection_id)
            .await
        {
            Ok(episodes) => {
                let episode_ids: Vec<String> = episodes
                    .into_iter()
                    .filter(|episode| episode.title_id == title_id)
                    .map(|episode| episode.id)
                    .collect();
                reopen_episode_scopes(app, title_id, &episode_ids, coverage).await;
            }
            Err(error) => {
                warn!(
                    error = %error,
                    title_id = %title_id,
                    collection_id,
                    "failed to resolve collection members while re-opening scopes"
                );
            }
        }
        return;
    }

    reopen_episode_scope(app, title_id, None, coverage).await;
}

async fn reopen_episode_scopes(
    app: &AppUseCase,
    title_id: &str,
    episode_ids: &[String],
    coverage: &CoverageReopen,
) {
    let mut seen = HashSet::new();
    for episode_id in episode_ids {
        if !seen.insert(episode_id.as_str()) {
            continue;
        }
        reopen_episode_scope(app, title_id, Some(episode_id.as_str()), coverage).await;
    }
}

async fn reopen_episode_scope(
    app: &AppUseCase,
    title_id: &str,
    episode_id: Option<&str>,
    coverage: &CoverageReopen,
) {
    match app
        .services
        .workflow
        .acquisition_scope_states
        .get_acquisition_scope_state_for_title(title_id, episode_id)
        .await
    {
        Ok(Some(item)) => {
            app.reopen_wanted_scope_for_acquisition(&item, coverage.clone())
                .await;
        }
        Ok(None) => {}
        Err(error) => {
            warn!(error = %error, title_id = %title_id, "failed to reset wanted item")
        }
    }
}

/// A link scope has no episode id of its own, so it can only be found by
/// listing the title's series-movie scope rows and matching the link.
///
/// `limit: i64::MAX` on purpose: the paged default of 100 silently truncates a
/// title with many linked movies, and a truncated page here is a scope that is
/// never searched again. No `statuses` filter either — the row this rejection
/// belongs to is whatever state the grab left it in (`grabbed`, not `wanted`),
/// and the per-episode lookup above does not filter on status either.
async fn reopen_series_movie_link_scope(
    app: &AppUseCase,
    title_id: &str,
    series_movie_link_id: &str,
    coverage: &CoverageReopen,
) {
    match app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states(crate::AcquisitionScopeStatesQuery {
            media_types: vec!["series_movie".into()],
            title_id: Some(title_id.to_string()),
            limit: i64::MAX,
            ..crate::AcquisitionScopeStatesQuery::default()
        })
        .await
    {
        Ok(items) => {
            for item in items {
                if item.series_movie_link_id.as_deref() == Some(series_movie_link_id) {
                    app.reopen_wanted_scope_for_acquisition(&item, coverage.clone())
                        .await;
                    return;
                }
            }
        }
        Err(error) => {
            warn!(
                error = %error,
                title_id = %title_id,
                series_movie_link_id,
                "failed to look up series-movie link scope while re-opening it"
            );
        }
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;
    use scryer_domain::Episode;
    use std::assert_matches;

    fn snapshot_of(len: u64, numbers: u64, sample: &str) -> scryer_domain::ImportSourceSnapshot {
        let _ = numbers;
        scryer_domain::ImportSourceSnapshot {
            identity: scryer_domain::ImportSourceIdentity {
                file: scryer_domain::ImportFileIdentity {
                    len,
                    modified: Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(7)),
                    #[cfg(unix)]
                    dev: numbers,
                    #[cfg(unix)]
                    ino: numbers + 1,
                },
                kind: scryer_domain::ImportSourceIdentityKind::Regular,
            },
            proof: scryer_domain::ImportContentProof {
                size_bytes: len,
                sample_bytes: len,
                sample_blake3: sample.to_string(),
            },
        }
    }

    /// Two reads of one source that differ only in the file numbers the
    /// volume gave, or in the modification time, are one version, as a
    /// snapshot an earlier build stored with numbers is; a changed length or
    /// sample is not.
    #[test]
    fn source_snapshots_that_differ_only_in_file_numbers_are_one_version() {
        let probed = snapshot_of(9, 41, "harbour-sample");
        let renumbered = snapshot_of(9, 977, "harbour-sample");
        assert!(same_source_snapshot(&probed, &renumbered));
        assert_eq!(
            source_snapshot_change_detail(&probed, &renumbered),
            "changed fields: "
        );

        assert!(!same_source_snapshot(
            &probed,
            &snapshot_of(10, 41, "harbour-sample")
        ));
        assert!(!same_source_snapshot(
            &probed,
            &snapshot_of(9, 41, "other-sample")
        ));
        // A source whose time alone moved holds the content probed.
        let mut touched = renumbered.clone();
        touched.identity.file.modified =
            Some(std::time::UNIX_EPOCH + std::time::Duration::from_secs(8));
        assert!(same_source_snapshot(&probed, &touched));
        assert!(source_written_between(&probed, &touched));
        assert!(!source_written_between(&probed, &renumbered));
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn missing_probe_source_holds_with_io_reason_and_preserves_incumbent() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &user,
                crate::NewTitle {
                    name: "Probe Failure".into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let directory = tempfile::tempdir().unwrap();
        let incumbent = directory.path().join("existing.mkv");
        std::fs::write(&incumbent, b"preserve incumbent").unwrap();
        let missing = directory.path().join("missing.wtv");
        let parsed = crate::parse_release_metadata("Probe.Failure.2024.2160p.WEB-DL");
        let profile = crate::QualityProfile::default();
        let decision = tokio::time::timeout(
            crate::test_wait::TEST_WAIT_DEADLINE,
            probe_and_validate_with_disc_selection(
                &app,
                &title,
                &parsed,
                &profile,
                &missing,
                100,
                true,
                Some(0),
                false,
                automatic(Some(7200)),
                None,
                None,
                &scryer_domain::ProfileSlot::main(),
            ),
        )
        .await
        .unwrap();
        let ImportedFileGateDecision::Rejected(rejection) = decision else {
            panic!("missing source must never be accepted");
        };
        assert_eq!(
            rejection.recycle_reason.code(),
            crate::MediaReason::ProbeIoFailed.code()
        );
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![crate::MediaReason::ProbeIoFailed.code()]
        );
        assert_eq!(std::fs::read(&incumbent).unwrap(), b"preserve incumbent");
        assert!(!missing.exists());
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn gate_movie_title(app: &AppUseCase, user: &crate::User, name: &str) -> Title {
        app.add_title(
            user,
            crate::NewTitle {
                name: name.into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .unwrap()
    }

    #[cfg(feature = "runtime-media-analysis")]
    async fn gate_decision(
        app: &AppUseCase,
        title: &Title,
        release: &str,
        path: &Path,
        has_existing_file: bool,
        validation: RuntimeSampleValidation,
    ) -> ImportedFileGateDecision {
        let parsed = crate::parse_release_metadata(release);
        let profile = crate::QualityProfile::default();
        let size = std::fs::metadata(path).map_or_default(|metadata| metadata.len() as i64);
        tokio::time::timeout(
            crate::test_wait::TEST_WAIT_DEADLINE,
            probe_and_validate_with_disc_selection(
                app,
                title,
                &parsed,
                &profile,
                path,
                size,
                has_existing_file,
                has_existing_file.then_some(0),
                false,
                validation,
                None,
                None,
                &scryer_domain::ProfileSlot::main(),
            ),
        )
        .await
        .unwrap()
    }

    /// An MKV whose segment carries more top-level elements than the prefix
    /// inventory walks, as every real-size MKV does.
    #[cfg(feature = "runtime-media-analysis")]
    fn coverage_limited_mkv(path: &Path) {
        let mut bytes = include_bytes!("../../test-fixtures/media/h264_aac.mkv").to_vec();
        // Segment header at 0x28: ID 18 53 80 67, then an 8-byte size vint.
        assert_eq!(&bytes[0x28..0x2c], &[0x18, 0x53, 0x80, 0x67]);
        assert_eq!(bytes[0x2c], 0x01);
        let size =
            u64::from_be_bytes(*bytes[0x2c..0x34].as_array().unwrap()) & 0x00ff_ffff_ffff_ffff;
        assert_eq!(0x34 + size, bytes.len() as u64);
        const VOIDS: u64 = 200;
        let grown = (size + 2 * VOIDS) | 0x0100_0000_0000_0000;
        bytes[0x2c..0x34].copy_from_slice(&grown.to_be_bytes());
        for _ in 0..VOIDS {
            bytes.extend([0xec, 0x80]);
        }
        std::fs::write(path, bytes).unwrap();
    }

    /// A valid MKV cut short: its Segment still declares the original length.
    #[cfg(feature = "runtime-media-analysis")]
    fn truncated_mkv(path: &Path) -> (u64, u64) {
        let bytes = include_bytes!("../../test-fixtures/media/h264_aac.mkv");
        let cut = &bytes[..bytes.len() - 8];
        std::fs::write(path, cut).unwrap();
        (bytes.len() as u64, cut.len() as u64)
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn truncated_container_is_held_for_review_with_its_declared_extent() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Short Container").await;
        let directory = tempfile::tempdir().unwrap();
        let candidate = directory.path().join("Short.Container.2024.mkv");
        let (declared_end, file_length) = truncated_mkv(&candidate);
        let before = std::fs::read(&candidate).unwrap();

        let expected = scryer_media_types::DeclaredExtent {
            structure: scryer_media_types::ExtentStructure::MatroskaSegment,
            declared_end,
            file_length,
        };
        let decision = gate_decision(
            &app,
            &title,
            "Short.Container.2024",
            &candidate,
            false,
            automatic(None),
        )
        .await;
        let ImportedFileGateDecision::Rejected(rejection) = decision else {
            panic!("an automatic import of a truncated container must be held");
        };
        assert_eq!(
            rejection.recycle_reason.code(),
            crate::MediaReason::ProbeContainerTruncated.code()
        );
        assert!(rejection.requires_review());
        assert_eq!(rejection.declared_extent, Some(expected));
        assert_eq!(expected.missing_bytes(), 8);

        // An operator's manual import releases the hold: the file is accepted
        // and carries the code's extent as a warning.
        let decision = gate_decision(
            &app,
            &title,
            "Short.Container.2024",
            &candidate,
            false,
            manual(None),
        )
        .await;
        let ImportedFileGateDecision::Accepted(accepted) = decision else {
            panic!("an operator's manual import releases the truncation hold");
        };
        assert_eq!(
            accepted.container_truncation,
            Some(ContainerTruncation {
                declared_extent: Some(expected)
            })
        );
        // Neither decision touches the file: it is where it was, unchanged.
        assert_eq!(std::fs::read(&candidate).unwrap(), before);
        let entries = std::fs::read_dir(directory.path()).unwrap().count();
        assert_eq!(entries, 1);
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn complete_container_is_not_held_as_truncated() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Whole Container").await;
        let directory = tempfile::tempdir().unwrap();
        let candidate = directory.path().join("Whole.Container.2024.mkv");
        std::fs::write(
            &candidate,
            include_bytes!("../../test-fixtures/media/h264_aac.mkv"),
        )
        .unwrap();
        let decision = gate_decision(
            &app,
            &title,
            "Whole.Container.2024",
            &candidate,
            false,
            manual(None),
        )
        .await;
        match decision {
            ImportedFileGateDecision::Rejected(rejection) => {
                assert_ne!(
                    rejection.recycle_reason,
                    ImportRejectionReason::Media(crate::MediaReason::ProbeContainerTruncated)
                );
                assert_eq!(rejection.declared_extent, None);
            }
            ImportedFileGateDecision::Accepted(accepted) => {
                assert_eq!(accepted.container_truncation, None);
            }
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn coverage_limited_mkv_upgrade_is_not_an_unverified_replacement() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Coverage Limit").await;
        let directory = tempfile::tempdir().unwrap();
        let candidate = directory.path().join("Coverage.Limit.2024.mkv");
        coverage_limited_mkv(&candidate);
        let probed = mediaprobe::probe(&candidate).unwrap();
        assert!(probed.report.budget_exhausted, "{:?}", probed.report);
        assert!(
            probed
                .selected_video()
                .is_some_and(|video| video.codec.is_some())
        );
        let duration = crate::media::analysis_summary::duration_seconds(&probed)
            .expect("fixture duration resolves");

        let decision = gate_decision(
            &app,
            &title,
            "Coverage.Limit.2024",
            &candidate,
            true,
            automatic(Some(duration)),
        )
        .await;
        match decision {
            ImportedFileGateDecision::Accepted(acceptance) => {
                let analysis = acceptance.analysis.expect("probed analysis");
                assert_eq!(analysis.duration_seconds, Some(duration));
                assert!(analysis.video_codec.is_some());
            }
            ImportedFileGateDecision::Rejected(rejection) => {
                panic!("a coverage-limited probe must not block the upgrade: {rejection:?}")
            }
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn unreadable_runtime_rejects_automatic_import_and_imports_on_override() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Unreadable Runtime").await;
        let directory = tempfile::tempdir().unwrap();
        let candidate = directory.path().join("Unreadable.Runtime.2024.wtv");
        std::fs::write(&candidate, b"unsupported recorder container").unwrap();

        let ImportedFileGateDecision::Rejected(rejection) = gate_decision(
            &app,
            &title,
            "Unreadable.Runtime.2024",
            &candidate,
            false,
            automatic(Some(7200)),
        )
        .await
        else {
            panic!("an automatic import with no readable runtime must be rejected");
        };
        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeIndeterminate.code()
        );

        let decision = gate_decision(
            &app,
            &title,
            "Unreadable.Runtime.2024",
            &candidate,
            false,
            manual(Some(7200)),
        )
        .await;
        if let ImportedFileGateDecision::Rejected(rejection) = decision {
            panic!("an operator override imports the file: {rejection:?}");
        }
        assert_eq!(
            std::fs::read(&candidate).unwrap(),
            b"unsupported recorder container"
        );
    }

    #[cfg(all(unix, feature = "runtime-media-analysis"))]
    #[tokio::test]
    async fn unreadable_symlinked_payload_imports_on_override_with_release_analysis() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Mount Backend").await;
        let directory = tempfile::tempdir().unwrap();
        // A mount backend's link whose target the probe cannot reach.
        let link = directory.path().join("Mount.Backend.2024.1080p.WEB-DL.mkv");
        std::os::unix::fs::symlink(directory.path().join("unmounted-target"), &link).unwrap();
        let release = "Mount.Backend.2024.1080p.WEB-DL";

        let ImportedFileGateDecision::Rejected(rejection) =
            gate_decision(&app, &title, release, &link, false, automatic(Some(7200))).await
        else {
            panic!("an automatic import must not accept an unreadable payload");
        };
        assert_eq!(
            rejection.recycle_reason.code(),
            crate::MediaReason::ProbeIoFailed.code()
        );

        let ImportedFileGateDecision::Accepted(acceptance) =
            gate_decision(&app, &title, release, &link, false, manual(Some(7200))).await
        else {
            panic!("an operator override imports a symlinked payload the probe cannot read");
        };
        assert!(acceptance.scan_error.is_some());
        let analysis = acceptance
            .analysis
            .expect("a symlinked payload keeps a release-derived analysis");
        assert_eq!(analysis.container_format.as_deref(), Some("mkv"));
        assert_eq!(
            (analysis.video_width, analysis.video_height),
            (Some(1920), Some(1080))
        );
        assert!(std::fs::symlink_metadata(&link).is_ok());
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[tokio::test]
    async fn unreadable_regular_payload_imports_on_override_without_inventing_analysis() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = gate_movie_title(&app, &user, "Regular Payload").await;
        let directory = tempfile::tempdir().unwrap();
        let candidate = directory.path().join("Regular.Payload.2024.1080p.mkv");
        std::fs::write(&candidate, b"not a matroska file").unwrap();
        let decision = gate_decision(
            &app,
            &title,
            "Regular.Payload.2024.1080p",
            &candidate,
            false,
            manual(Some(7200)),
        )
        .await;
        match decision {
            ImportedFileGateDecision::Accepted(acceptance) => {
                assert!(acceptance.analysis.is_none());
                assert!(acceptance.scan_error.is_some());
            }
            ImportedFileGateDecision::Rejected(rejection) => {
                panic!("an operator override imports an unreadable payload: {rejection:?}")
            }
        }
        assert_eq!(std::fs::read(&candidate).unwrap(), b"not a matroska file");
    }

    #[test]
    fn resolution_boundaries_keep_cropped_analysis_and_rescoring_in_the_announced_tier() {
        for (width, height, tier) in [
            (1916, 800, "1080p"),
            (1276, 536, "720p"),
            (3836, 1600, "2160p"),
            (2556, 1068, "1440p"),
            (2560, 1080, "1440p"),
            (7680, 3200, "4320p"),
            (720, 576, "576p"),
            (640, 360, "480p"),
        ] {
            let analysis = crate::MediaFileAnalysis {
                video_width: Some(width),
                video_height: Some(height),
                ..Default::default()
            };
            let mut parsed = crate::parse_release_metadata("Fixture.Show.S01E01.WEB-DL");
            parsed.quality = Some(tier.into());

            assert_eq!(analysis.derived_labels().resolution.as_deref(), Some(tier));
            let (rescored, changes) = rescore_parsed_from_analysis(&parsed, Some(&analysis));
            assert_eq!(rescored.quality.as_deref(), Some(tier), "{width}x{height}");
            assert!(
                !changes
                    .iter()
                    .any(|change| change.starts_with("resolution:")),
                "{changes:?}"
            );
        }
    }

    #[test]
    fn resolution_boundaries_still_correct_a_genuine_lower_tier() {
        let analysis = crate::MediaFileAnalysis {
            video_width: Some(1280),
            video_height: Some(720),
            ..Default::default()
        };
        let parsed = crate::parse_release_metadata("Fixture.Show.S01E01.1080p.WEB-DL");
        assert_eq!(parsed.quality.as_deref(), Some("1080p"));
        assert_eq!(
            analysis.derived_labels().resolution.as_deref(),
            Some("720p")
        );
        let (rescored, changes) = rescore_parsed_from_analysis(&parsed, Some(&analysis));
        assert_eq!(rescored.quality.as_deref(), Some("720p"));
        assert!(changes.contains(&"resolution: 1080p → 720p".into()));
    }

    fn automatic(expected_runtime_seconds: Option<i32>) -> RuntimeSampleValidation {
        RuntimeSampleValidation::automatic(expected_runtime_seconds)
    }

    fn manual(expected_runtime_seconds: Option<i32>) -> RuntimeSampleValidation {
        RuntimeSampleValidation::manual_override(expected_runtime_seconds)
    }

    fn criteria(tiers: &[&str]) -> crate::QualityProfileCriteria {
        let tiers = tiers
            .iter()
            .map(|tier| format!("\"{tier}\""))
            .collect::<Vec<_>>()
            .join(",");
        crate::QualityProfile::parse(&format!(
            r#"{{"id":"t","name":"T","criteria":{{"quality_tiers":[{tiers}],"allow_upgrades":true}}}}"#
        ))
        .expect("profile fixture should parse")
        .criteria
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn recoverable_scores_post_download_sums_all_rules_once() {
        let profile = crate::QualityProfile::default();
        let parsed = crate::parse_release_metadata("Movie.2024.1080p.WEB-DL.H.264-GROUP");
        let baseline = build_import_profile_decision(
            &profile,
            &parsed,
            "movie",
            crate::quality_profile::CoverageSizeBasis::default(),
            None,
            false,
        );
        for rescued in [false, true] {
            let mut decision = baseline.clone();
            let mut entries = vec![scryer_rules::UserRuleEntry {
                code: "penalty".into(),
                delta: -10_000,
                rule_set_id: "pack".into(),
                rule_set_name: "Pack".into(),
                origin: scryer_rules::PolicyOrigin::System,
            }];
            if rescued {
                entries.push(scryer_rules::UserRuleEntry {
                    code: "boost".into(),
                    delta: 20_000,
                    rule_set_id: "custom".into(),
                    rule_set_name: "Custom".into(),
                    origin: scryer_rules::PolicyOrigin::User,
                });
            }
            let codes = finalize_post_download_rule_scores(&profile, &mut decision, entries);
            assert_eq!(codes.is_empty(), rescued);
            assert_eq!(codes.iter().any(|code| code == "penalty"), !rescued);
            assert_eq!(
                decision.release_score,
                baseline.release_score - 10_000 + if rescued { 20_000 } else { 0 }
            );
            assert_eq!(
                decision
                    .scoring_log
                    .iter()
                    .filter(|entry| entry.code == "penalty")
                    .count(),
                1
            );
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn recoverable_scores_post_download_preserves_existing_grab_refusals() {
        let profile = crate::QualityProfile::parse(
            r#"{"id":"p","name":"P","criteria":{"quality_tiers":["1080P"],"min_score_to_grab":100000}}"#,
        )
        .unwrap();
        let parsed = crate::parse_release_metadata("Movie.2024.1080p.WEB-DL.H.264-GROUP");
        let baseline = build_import_profile_decision(
            &profile,
            &parsed,
            "movie",
            crate::quality_profile::CoverageSizeBasis::default(),
            None,
            false,
        );
        let entries = |deltas: &[i32]| {
            deltas
                .iter()
                .enumerate()
                .map(|(index, &delta)| scryer_rules::UserRuleEntry {
                    code: format!("contribution_{index}"),
                    delta,
                    rule_set_id: "custom".into(),
                    rule_set_name: "Custom".into(),
                    origin: scryer_rules::PolicyOrigin::User,
                })
                .collect()
        };

        // Enabling an irrelevant rule or recovering its penalty must not turn
        // a preexisting grab-floor refusal into a new import refusal.
        for deltas in [&[][..], &[0], &[20_000], &[-10_000, 20_000]] {
            let mut decision = baseline.clone();
            let rejected =
                finalize_post_download_rule_scores(&profile, &mut decision, entries(deltas));
            assert!(rejected.is_empty(), "{deltas:?}: {rejected:?}");
            assert!(
                decision
                    .block_codes
                    .iter()
                    .any(|code| code == "score_below_minimum")
            );
        }

        // A net-negative rule still refuses a completed total below the gate,
        // including when the built-in subtotal already failed both gates.
        for builtin_penalty in [0, -20_000] {
            let mut decision = baseline.clone();
            decision.log_with_source(
                "ordinary_builtin_penalty",
                builtin_penalty,
                crate::quality_profile::ScoringSource::Builtin,
            );
            let rejected =
                finalize_post_download_rule_scores(&profile, &mut decision, entries(&[-10_000]));
            assert!(
                rejected
                    .iter()
                    .any(|code| code == "score_at_or_below_block_threshold")
            );
            assert!(rejected.iter().any(|code| code == "score_below_minimum"));
        }

        // Wide accumulation determines the sign independently of rule order.
        for deltas in [[i32::MAX, 20_000, i32::MIN], [i32::MIN, 20_000, i32::MAX]] {
            let mut decision = baseline.clone();
            assert!(
                finalize_post_download_rule_scores(&profile, &mut decision, entries(&deltas),)
                    .is_empty()
            );
        }
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn resolved_import_profile_exposes_concrete_audio_to_post_download_rules() {
        let profile = crate::QualityProfile::parse(
            r#"{"id":"p","name":"P","criteria":{"quality_tiers":["1080P"]}}"#,
        )
        .expect("profile fixture should parse");
        let resolved = resolved_import_profile(
            &profile,
            &["jpn".to_string()],
            &crate::ScoringPersona::default(),
        );
        let parsed = crate::parse_release_metadata("Example Title 1080p");
        let decision = build_import_profile_decision(
            &resolved,
            &parsed,
            "movie",
            crate::quality_profile::CoverageSizeBasis::default(),
            None,
            false,
        );
        let input = crate::user_rule_input::build_rule_input(
            &parsed,
            &resolved,
            &decision,
            crate::user_rule_input::ReleaseRuntimeInfo {
                protocol: None,
                size_bytes: None,
                age_days: None,
                thumbs_up: None,
                thumbs_down: None,
                is_password_protected: None,
                extra: None,
                indexer_languages: None,
                info_hash: None,
                tracker_torrent: None,
            },
            crate::user_rule_input::RuleContextInfo {
                title_id: None,
                library_name: None,
                category: Some("movie"),
                original_language: Some("jpn"),
                original_country: None,
                title_tags: &[],
                has_existing_file: false,
                existing_score: None,
                search_mode: "post_download",
                runtime_minutes: None,
                coverage_total_runtime_minutes: None,
                coverage_member_runtime_minutes: None,
                coverage_member_count: None,
                is_filler: false,
                profile_main: true,
            },
            None,
        );

        assert_eq!(input.profile.required_audio_languages, vec!["jpn"]);
        assert_eq!(input.release.languages_audio, vec!["jpn"]);
    }

    #[test]
    fn a_stream_pointer_is_current_and_a_stand_in_for_a_real_file_is_not() {
        let parsed = crate::parse_release_metadata("Pointer.Gate.2024.1080p.WEB-DL.H.264-GRP");
        let imported = build_stream_pointer_media_file_analysis_from_parsed(&parsed);
        assert_eq!(
            imported.details.revision,
            scryer_media_types::ANALYSIS_REVISION
        );
        assert_eq!(imported.video_height, Some(1080));
        assert_eq!(imported.container_format.as_deref(), Some("strm"));
        assert_eq!(
            build_stream_pointer_media_file_analysis().details,
            imported.details
        );
        let stand_in = build_synthetic_media_file_analysis(&parsed, Some("mkv".to_string()));
        assert_eq!(stand_in.details.revision, 0);
    }

    /// The gate's blocking-rule pass for one file, from the persisted listing
    /// JSON the gate is handed: grabbed listing facts, `from_listing`, rule
    /// input, user-rule evaluation, and the post-download score finalization.
    #[cfg(feature = "runtime-media-analysis")]
    fn post_download_listing_rule_pass(
        engine: &scryer_rules::UserRulesEngine,
        release_listing_json: Option<&str>,
    ) -> Vec<String> {
        let profile = crate::QualityProfile::default();
        let parsed = crate::parse_release_metadata("Listing.Gate.2024.1080p.WEB-DL.H.264-GRP");
        let analysis = build_synthetic_media_file_analysis(&parsed, Some("mkv".to_string()));
        let listing =
            crate::canonical_scoring::ListingFacts::grabbed_from_json(release_listing_json);
        let mut decision = build_import_profile_decision(
            &profile,
            &parsed,
            "movie",
            crate::quality_profile::CoverageSizeBasis::default(),
            Some(4_000_000_000),
            false,
        );
        let input = crate::user_rule_input::build_rule_input(
            &parsed,
            &profile,
            &decision,
            crate::user_rule_input::ReleaseRuntimeInfo::from_listing(
                Some(4_000_000_000),
                listing.as_ref(),
            ),
            crate::user_rule_input::RuleContextInfo {
                title_id: Some("title-listing-gate"),
                library_name: None,
                category: Some("movie"),
                original_language: None,
                original_country: None,
                title_tags: &[],
                has_existing_file: false,
                existing_score: None,
                search_mode: "post_download",
                runtime_minutes: None,
                coverage_total_runtime_minutes: None,
                coverage_member_runtime_minutes: None,
                coverage_member_count: Some(1),
                is_filler: false,
                profile_main: true,
            },
            Some(crate::user_rule_input::file_doc_from_analysis(&analysis)),
        );
        let result = engine
            .evaluator()
            .evaluate(&input, "movie")
            .expect("rule evaluation succeeds");
        assert!(result.errors.is_empty(), "{:?}", result.errors);
        finalize_post_download_rule_scores(&profile, &mut decision, result.entries)
    }

    #[cfg(feature = "runtime-media-analysis")]
    #[test]
    fn a_listing_based_blocking_rule_blocks_the_import_only_with_a_snapshot() {
        use chrono::TimeZone;

        let engine = scryer_rules::UserRulesEngine::build(&[scryer_rules::UserPolicy {
            id: "listing_password".to_string(),
            name: "Listing password".to_string(),
            rego_source: r#"
                package scryer.rules.user.listing_password
                import rego.v1

                score_entry["listing_password"] := scryer.block_score() if {
                    input.release.is_password_protected == true
                }
            "#
            .to_string(),
            origin: scryer_rules::PolicyOrigin::User,
            applied_facets: vec![],
        }])
        .expect("rule builds");
        let snapshot = crate::quality::release_listing::ReleaseListingSnapshot {
            protocol: None,
            grab_scoring: None,
            published_at: Some("2024-01-02T03:04:05Z".to_string()),
            thumbs_up: None,
            thumbs_down: None,
            is_password_protected: Some(true),
            indexer_languages: Vec::new(),
            extra: Default::default(),
            captured_at: chrono::Utc.with_ymd_and_hms(2024, 2, 1, 12, 0, 0).unwrap(),
            info_hash: None,
            tracker_torrent: None,
        }
        .to_json_string();

        let blocked = post_download_listing_rule_pass(&engine, Some(&snapshot));
        assert!(
            blocked.iter().any(|code| code == "listing_password"),
            "a protected listing blocks the import: {blocked:?}"
        );

        let unblocked = post_download_listing_rule_pass(&engine, None);
        assert!(
            unblocked.is_empty(),
            "without a snapshot the listing is unknown and the rule does not fire: {unblocked:?}"
        );
    }

    /// The tier comparison behind a `quality_contradicted:` blocklist. It reads
    /// the *profile's* ordering, not a global one, so its edge cases are the
    /// profile's: an unlisted quality, a single-tier profile, and the casing the
    /// verdict code happens to carry.
    #[test]
    fn landed_tier_is_worse_only_when_the_profile_ranks_it_lower() {
        let c = criteria(&["2160P", "1080P", "720P"]);
        assert!(landed_tier_is_worse(&c, "1080p", "720p"));
        assert!(!landed_tier_is_worse(&c, "720p", "1080p"));
        assert!(!landed_tier_is_worse(&c, "1080p", "1080p"));
    }

    /// The code the scorer emits is already normalized (`1080P`), but nothing
    /// stops a stored or hand-written one carrying the lowercase form. Both must
    /// read as the same tier — treating `1080p` and `1080P` as different would
    /// make an identical-quality import look like a downgrade and blocklist a
    /// release that told the truth.
    #[test]
    fn landed_tier_is_worse_is_case_insensitive_about_the_resolution_suffix() {
        let c = criteria(&["2160P", "1080P"]);
        assert!(!landed_tier_is_worse(&c, "1080P", "1080p"));
        assert!(!landed_tier_is_worse(&c, "1080p", "1080P"));
    }

    /// A single-tier profile ranks exactly one quality. Anything else the file
    /// turns out to be is outside the profile, which is a downgrade — and the
    /// reverse (announced unranked, landed ranked) is not, because there was
    /// never a claim to fall short of.
    #[test]
    fn landed_tier_is_worse_handles_a_single_tier_profile() {
        let c = criteria(&["1080P"]);
        assert!(
            landed_tier_is_worse(&c, "1080p", "720p"),
            "landing outside the only tier the profile ranks is a downgrade"
        );
        assert!(
            !landed_tier_is_worse(&c, "720p", "1080p"),
            "an unranked announcement cannot be fallen short of"
        );
        assert!(!landed_tier_is_worse(&c, "1080p", "1080p"));
    }

    /// An empty tier list ranks nothing, so nothing can be a tier downgrade —
    /// and `quality_not_in_profile_tiers` cannot fire either. The verdict falls
    /// through to the honest size/score comparison instead of burning releases
    /// against an ordering the operator never set.
    #[test]
    fn landed_tier_is_worse_is_never_true_without_a_tier_list() {
        let c = criteria(&[]);
        assert!(!landed_tier_is_worse(&c, "1080p", "480p"));
    }

    fn post_download_rule(id: &str, name: &str, body: &str) -> scryer_rules::UserPolicy {
        scryer_rules::UserPolicy {
            id: id.to_string(),
            name: name.to_string(),
            rego_source: scryer_rules::rewrite_package_declaration(body, id),
            origin: scryer_rules::PolicyOrigin::User,
            applied_facets: Vec::new(),
        }
    }

    /// Evaluate `policies` the way the import gate does and return what the
    /// gate would do with the outcome.
    fn evaluate_post_download_rules(
        policies: &[scryer_rules::UserPolicy],
    ) -> Result<Vec<scryer_rules::UserRuleEntry>, ImportedFileRejection> {
        post_download_rule_entries(evaluate_post_download_rules_raw(policies))
    }

    fn evaluate_post_download_rules_raw(
        policies: &[scryer_rules::UserPolicy],
    ) -> Result<scryer_rules::EvalResult, scryer_rules::RulesError> {
        let profile = crate::QualityProfile::default();
        let parsed = crate::parse_release_metadata("Example.Film.2024.1080p.WEB-DL.H.264-GROUP");
        let decision = crate::quality_profile::evaluate_profile_requirements(
            &profile,
            &parsed,
            false,
            Some("movie"),
        );
        let input = crate::user_rule_input::build_rule_input(
            &parsed,
            &profile,
            &decision,
            crate::user_rule_input::ReleaseRuntimeInfo {
                protocol: None,
                size_bytes: None,
                age_days: None,
                thumbs_up: None,
                thumbs_down: None,
                is_password_protected: None,
                extra: None,
                indexer_languages: None,
                info_hash: None,
                tracker_torrent: None,
            },
            crate::user_rule_input::RuleContextInfo {
                title_id: Some("title-rule-gate"),
                library_name: None,
                category: Some("movie"),
                original_language: None,
                original_country: None,
                title_tags: &[],
                has_existing_file: true,
                existing_score: Some(1_580),
                search_mode: "post_download",
                runtime_minutes: None,
                coverage_total_runtime_minutes: None,
                coverage_member_runtime_minutes: None,
                coverage_member_count: Some(1),
                is_filler: false,
                profile_main: true,
            },
            None,
        );
        let mut evaluator = scryer_rules::UserRulesEngine::build(policies)
            .expect("rule fixture should compile")
            .evaluator();
        evaluator.evaluate(&input, "movie")
    }

    #[test]
    fn post_download_rule_runtime_error_holds_the_import_for_review() {
        let rejection = evaluate_post_download_rules(&[post_download_rule(
            "erroring_rule",
            "Erroring Rule",
            r#"score_entry["erroring"] := lower(input.release.year)"#,
        )])
        .expect_err("a rule that fails to evaluate must not let the import through");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::PostDownloadRuleError.code()
        );
        assert!(rejection.requires_review());
        assert_eq!(
            rejection.skip_reason,
            Some(ImportSkipReason::PostDownloadRuleBlocked)
        );
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![ImportGateReason::PostDownloadRuleError.to_string()]
        );
        assert!(
            rejection.message.contains("Erroring Rule (erroring_rule)"),
            "{}",
            rejection.message
        );
        assert!(
            rejection.message.contains("held for review"),
            "{}",
            rejection.message
        );
        // The engine's own text follows the rule name.
        let detail = rejection
            .message
            .split("Erroring Rule (erroring_rule): ")
            .nth(1)
            .expect("rule name precedes the engine error");
        assert!(
            detail.contains("expects string argument"),
            "{}",
            rejection.message
        );
        assert!(!rejection.message.contains('\n'), "{}", rejection.message);
    }

    #[test]
    fn post_download_rule_error_message_keeps_the_final_engine_error_line() {
        let error_text = format!(
            "cannot lower a number: {}end of error text",
            "the value came from input.file.video_width ".repeat(3)
        );
        assert!(error_text.chars().count() < RULE_ERROR_DETAIL_MAX_CHARS);
        let padding = " ".repeat(400);
        let engine_message = format!(
            "--> user_rules.rego:3:32\n  |\n3 |{padding}score_entry[\"sample\"] := lower(input.file.video_width) if {{\n  |{padding}^\nerror: {error_text}\n"
        );
        let rejection = post_download_rule_entries(Ok(scryer_rules::EvalResult {
            entries: Vec::new(),
            errors: vec![scryer_rules::RuleEvalError {
                rule_set_id: "sample_rule".to_string(),
                rule_set_name: "Sample\nRule".to_string(),
                origin: scryer_rules::PolicyOrigin::User,
                message: engine_message,
            }],
        }))
        .expect_err("rule errors must hold the import");

        assert!(!rejection.message.contains('\n'), "{}", rejection.message);
        assert!(
            rejection
                .message
                .ends_with(&format!("Sample Rule (sample_rule): {}", error_text)),
            "{}",
            rejection.message
        );
        assert!(!rejection.message.contains("-->"), "{}", rejection.message);
        assert!(
            !rejection.message.contains("error:"),
            "{}",
            rejection.message
        );
    }

    #[test]
    fn post_download_rules_without_errors_are_scored_as_before() {
        let entries = evaluate_post_download_rules(&[post_download_rule(
            "working_rule",
            "Working Rule",
            r#"score_entry["working"] := 25"#,
        )])
        .expect("rules that evaluate cleanly must reach scoring");

        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(entries[0].code, "working");
        assert_eq!(entries[0].delta, 25);
    }

    #[test]
    fn post_download_rule_error_outranks_a_blocking_rule() {
        let rejection = evaluate_post_download_rules(&[
            post_download_rule(
                "blocking_rule",
                "Blocking Rule",
                r#"score_entry["blocked_downgrade"] := -100000"#,
            ),
            post_download_rule(
                "erroring_rule",
                "Erroring Rule",
                r#"score_entry["erroring"] := lower(input.release.year)"#,
            ),
        ])
        .expect_err("an erroring rule must hold the import even when another rule blocks");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::PostDownloadRuleError.code()
        );
        assert!(rejection.requires_review());
        // Nothing was scored, so the blocking rule's code never reaches the
        // rejection that would otherwise burn the release.
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![ImportGateReason::PostDownloadRuleError.to_string()]
        );
        assert!(!rejection.message.contains("blocked_downgrade"));
        assert!(rejection.message.contains("Erroring Rule"));
    }

    /// Managed rules are test-evaluated when the engine is built, so the
    /// runtime error only fires on this gate fixture's title.
    const MANAGED_RULE_ERRORING_ON_GATE_INPUT: &str = r#"score_entry["managed_erroring"] := lower(input.release.year) if input.context.title_id == "title-rule-gate""#;

    fn managed_post_download_rule(id: &str, name: &str, body: &str) -> scryer_rules::UserPolicy {
        scryer_rules::UserPolicy {
            origin: scryer_rules::PolicyOrigin::System,
            ..post_download_rule(id, name, body)
        }
    }

    #[test]
    fn managed_post_download_rule_error_is_skipped_and_the_rest_are_scored() {
        let outcome = evaluate_post_download_rules_raw(&[
            managed_post_download_rule(
                "managed_erroring_rule",
                "Managed Erroring Rule",
                MANAGED_RULE_ERRORING_ON_GATE_INPUT,
            ),
            post_download_rule(
                "working_rule",
                "Working Rule",
                r#"score_entry["working"] := 25"#,
            ),
        ]);
        let errors = &outcome.as_ref().expect("engine evaluates").errors;
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].rule_set_id, "managed_erroring_rule");
        assert_eq!(errors[0].origin, scryer_rules::PolicyOrigin::System);

        let entries = post_download_rule_entries(outcome)
            .expect("a managed rule error must not hold the import");

        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(entries[0].code, "working");
        assert_eq!(
            crate::quality_profile::sum_score_deltas(entries.iter().map(|entry| entry.delta)),
            25
        );
        assert!(
            entries
                .iter()
                .all(|entry| entry.rule_set_id != "managed_erroring_rule"),
            "{entries:?}"
        );
    }

    #[test]
    fn user_and_managed_rule_errors_together_still_hold_on_the_user_rule() {
        let rejection = evaluate_post_download_rules(&[
            managed_post_download_rule(
                "managed_erroring_rule",
                "Managed Erroring Rule",
                MANAGED_RULE_ERRORING_ON_GATE_INPUT,
            ),
            post_download_rule(
                "erroring_rule",
                "Erroring Rule",
                r#"score_entry["erroring"] := lower(input.release.year)"#,
            ),
        ])
        .expect_err("a user rule error must hold the import even beside a managed one");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::PostDownloadRuleError.code()
        );
        assert!(rejection.requires_review());
        assert!(
            rejection.message.contains("Erroring Rule (erroring_rule)"),
            "{}",
            rejection.message
        );
        assert!(
            !rejection.message.contains("Managed Erroring Rule"),
            "{}",
            rejection.message
        );
    }

    #[test]
    fn post_download_rule_engine_failure_holds_the_import_for_review() {
        let rejection = post_download_rule_entries(Err(scryer_rules::RulesError::Evaluation(
            "engine unavailable".into(),
        )))
        .expect_err("an engine failure must not let the import through");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::PostDownloadRuleError.code()
        );
        assert!(rejection.requires_review());
        assert!(
            rejection.message.contains("engine unavailable"),
            "{}",
            rejection.message
        );
    }

    #[test]
    fn post_download_rule_error_message_stays_bounded() {
        let errors = Vec::from_fn(6, |index| scryer_rules::RuleEvalError {
            rule_set_id: format!("rule_{index}"),
            rule_set_name: format!("Rule {index}"),
            origin: scryer_rules::PolicyOrigin::User,
            message: "x".repeat(10_000),
        });
        let rejection = post_download_rule_entries(Ok(scryer_rules::EvalResult {
            entries: Vec::new(),
            errors,
        }))
        .expect_err("rule errors must hold the import");

        assert!(
            rejection.message.chars().count() < 1_200,
            "message length {}",
            rejection.message.chars().count()
        );
        assert!(rejection.message.contains("Rule 0 (rule_0)"));
        assert!(rejection.message.contains("Rule 2 (rule_2)"));
        assert!(!rejection.message.contains("Rule 3 (rule_3)"));
        assert!(rejection.message.contains("3 more rule(s) failed"));
    }

    #[test]
    fn small_episode_sample_gate_accepts_expected_runtime_regardless_of_size() {
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let parsed = crate::release_parser::parse_release_metadata(
                "Short.Show.S01E01.1080p.WEB-DL.H264-GRP",
            );
            for (size, expected) in [
                (15_000_000, 360),
                (38_690_608, 360),
                (43_320_725, 360),
                (1_000_000, 30),
            ] {
                assert!(
                    sample_rejection(
                        automatic(Some(expected)),
                        &facet,
                        &parsed,
                        size,
                        Some(expected)
                    )
                    .is_none()
                );
            }
            // Both endpoints of the established runtime band remain eligible.
            for actual in [180, 720] {
                assert!(
                    sample_rejection(
                        automatic(Some(360)),
                        &facet,
                        &parsed,
                        15_000_000,
                        Some(actual)
                    )
                    .is_none()
                );
            }
            for actual in [20, 179, 721] {
                let rejection = sample_rejection(
                    automatic(Some(360)),
                    &facet,
                    &parsed,
                    15_000_000,
                    Some(actual),
                )
                .expect("outside runtime expectations");
                assert!(rejection.message.contains("runtime"));
            }
            // The same six-minute file cannot fill a normal 24-minute episode.
            assert!(
                sample_rejection(
                    automatic(Some(1440)),
                    &facet,
                    &parsed,
                    15_000_000,
                    Some(360)
                )
                .is_some()
            );
            assert!(
                sample_rejection(automatic(Some(180)), &facet, &parsed, 15_000_000, Some(60))
                    .is_some()
            );
        }
    }

    #[test]
    fn episode_sample_gate_without_catalog_runtime_uses_codec_and_probed_duration() {
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            for codec in ["H264", "H265", "AV1"] {
                let parsed = crate::release_parser::parse_release_metadata(&format!(
                    "Short.Show.S01E01.1080p.WEB-DL.{codec}-GRP"
                ));
                assert!(
                    sample_rejection(automatic(None), &facet, &parsed, 15_000_000, Some(360))
                        .is_none()
                );
                let rejection =
                    sample_rejection(automatic(None), &facet, &parsed, 10_000, Some(360))
                        .expect("implausible bitrate");
                assert_eq!(
                    rejection.recycle_reason.code(),
                    "sample_size_implausible_for_runtime"
                );
                assert!(rejection.message.contains("catalog runtime is unavailable"));
                for duration in [None, Some(0), Some(20)] {
                    assert!(
                        sample_rejection(automatic(None), &facet, &parsed, 15_000_000, duration)
                            .is_some()
                    );
                }
            }
            let av1 = crate::release_parser::parse_release_metadata("Show.S01E01.1080p.AV1-GRP");
            let h264 = crate::release_parser::parse_release_metadata("Show.S01E01.1080p.H264-GRP");
            assert!(
                sample_rejection(automatic(None), &facet, &av1, 5_000_000, Some(360)).is_none()
            );
            assert!(
                sample_rejection(automatic(None), &facet, &h264, 5_000_000, Some(360)).is_some()
            );
        }
    }

    #[test]
    fn episode_sample_gate_preserves_manual_override_and_movie_size_policy() {
        let parsed = crate::release_parser::parse_release_metadata("Show.S01E01.1080p.H264-GRP");
        assert!(sample_rejection(manual(None), &MediaFacet::Series, &parsed, 10, None).is_none());
        assert!(
            sample_rejection(automatic(None), &MediaFacet::Movie, &parsed, 10, Some(360)).is_none()
        );
        let unknown = crate::release_parser::parse_release_metadata("Show.S01E01-GRP");
        assert!(
            sample_rejection(
                automatic(None),
                &MediaFacet::Series,
                &unknown,
                10,
                Some(360)
            )
            .is_none()
        );
        assert!(
            sample_rejection(
                automatic(Some(0)),
                &MediaFacet::Series,
                &parsed,
                15_000_000,
                Some(20)
            )
            .is_some()
        );
    }

    #[test]
    fn automatic_movie_import_rejects_twenty_second_runtime_for_normal_movie() {
        let rejection = runtime_sample_rejection(automatic(Some(90 * 60)), Some(20))
            .expect("short normal-runtime movie should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeTooShort.code()
        );
        assert_eq!(
            rejection.skip_reason,
            Some(ImportSkipReason::PolicyMismatch)
        );
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![ImportGateReason::SampleRuntimeTooShort.to_string()]
        );
    }

    #[test]
    fn automatic_episode_import_rejects_twenty_second_runtime_for_normal_episode() {
        let rejection = runtime_sample_rejection(automatic(Some(42 * 60)), Some(20))
            .expect("short normal-runtime episode should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeTooShort.code()
        );
    }

    #[test]
    fn automatic_import_accepts_short_form_movie_above_fixture_runtime_floor() {
        let rejection = runtime_sample_rejection(automatic(Some(3 * 60)), Some(180));

        assert!(rejection.is_none());
    }

    #[test]
    fn automatic_import_rejects_unknown_positive_runtime_under_one_minute() {
        let rejection = runtime_sample_rejection(automatic(None), Some(59))
            .expect("unknown-runtime short clip should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeTooShort.code()
        );
    }

    #[test]
    fn automatic_import_rejects_zero_runtime() {
        let rejection = runtime_sample_rejection(automatic(Some(42 * 60)), Some(0))
            .expect("zero runtime should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeZero.code()
        );
    }

    #[test]
    fn automatic_import_rejects_indeterminate_runtime() {
        let rejection = runtime_sample_rejection(automatic(Some(42 * 60)), None)
            .expect("indeterminate runtime should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::SampleRuntimeIndeterminate.code()
        );
        assert_eq!(
            rejection.message,
            "video file could not be read to verify its duration; it may be incomplete or corrupted. Download it again and retry the import"
        );
    }

    fn runtime_episode(id: &str, season: &str, duration_seconds: Option<i64>) -> Episode {
        Episode {
            id: id.into(),
            title_id: "title-short-form".into(),
            collection_id: None,
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(id.trim_start_matches("episode-").into()),
            season_number: Some(season.into()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds,
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
            layout: None,
        }
    }

    async fn short_form_series(runtime_minutes: Option<i32>) -> Title {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &user,
                crate::NewTitle {
                    name: "Pocket Lantern Tales".into(),
                    facet: MediaFacet::Series,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        Title {
            runtime_minutes,
            ..title
        }
    }

    /// The runtime check for a file mapped to `episodes`, the way an automatic
    /// episode import runs it.
    fn mapped_file_rejection(
        title: &Title,
        episodes: &[Episode],
        probed_seconds: i32,
    ) -> Option<ImportedFileRejection> {
        let expected =
            crate::import_workflow::expected_runtime_seconds_for_episode_import(title, episodes);
        let parsed = crate::release_parser::parse_release_metadata(
            "Pocket.Lantern.Tales.S01E01E02.1080p.WEB-DL.H264-GRP",
        );
        sample_rejection(
            automatic(expected),
            &MediaFacet::Series,
            &parsed,
            // Well above any bitrate floor, so only the runtime decides.
            2_000_000_000,
            Some(probed_seconds),
        )
    }

    #[tokio::test]
    async fn a_file_mapped_to_several_episodes_is_held_to_their_summed_runtime() {
        let title = short_form_series(Some(5)).await;
        let two = [
            runtime_episode("episode-1", "1", Some(300)),
            runtime_episode("episode-2", "1", Some(310)),
        ];
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(&title, &two),
            Some(610)
        );
        // Two five-minute episodes in one 10:09 file pass; against one of them
        // alone the same file is too long.
        assert!(mapped_file_rejection(&title, &two, 609).is_none());
        let one = mapped_file_rejection(&title, &two[..1], 609)
            .expect("a 10:09 file is too long for one five-minute episode");
        assert_eq!(
            one.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );

        // Outside the band around the sum still rejects, both ways.
        let long = mapped_file_rejection(&title, &two, 1221).expect("past twice the sum");
        assert_eq!(
            long.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        let short = mapped_file_rejection(&title, &two, 304).expect("under half the sum");
        assert_eq!(
            short.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        // Band endpoints pass.
        assert!(mapped_file_rejection(&title, &two, 1220).is_none());
        assert!(mapped_file_rejection(&title, &two, 305).is_none());

        let three = [
            runtime_episode("episode-1", "1", Some(300)),
            runtime_episode("episode-2", "1", Some(300)),
            runtime_episode("episode-3", "1", Some(300)),
        ];
        assert!(mapped_file_rejection(&title, &three, 15 * 60 + 2).is_none());
    }

    #[tokio::test]
    async fn a_mapped_file_without_every_episode_runtime_uses_the_series_runtime_per_episode() {
        let title = short_form_series(Some(5)).await;
        let partly_known = [
            runtime_episode("episode-1", "1", Some(900)),
            runtime_episode("episode-2", "1", None),
        ];
        // One missing duration falls back to the series runtime times the
        // number of mapped episodes, never to the one known duration.
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(
                &title,
                &partly_known
            ),
            Some(600)
        );
        assert!(mapped_file_rejection(&title, &partly_known, 609).is_none());
        let long = mapped_file_rejection(&title, &partly_known, 1201)
            .expect("past twice two series runtimes");
        assert_eq!(
            long.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );

        let zero = [
            runtime_episode("episode-1", "1", Some(0)),
            runtime_episode("episode-2", "1", Some(0)),
        ];
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(&title, &zero),
            Some(600)
        );

        // Without a series runtime either, nothing is expected and the file
        // only has to clear the unknown-runtime sample floor.
        let unknown = short_form_series(None).await;
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(
                &unknown,
                &partly_known
            ),
            None
        );
        assert!(mapped_file_rejection(&unknown, &partly_known, 609).is_none());
    }

    #[tokio::test]
    async fn specials_use_their_own_runtimes_and_never_the_series_runtime() {
        let title = short_form_series(Some(5)).await;
        let specials = [
            runtime_episode("episode-1", "0", Some(1500)),
            runtime_episode("episode-2", "0", Some(1500)),
        ];
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(&title, &specials),
            Some(3000)
        );
        assert!(mapped_file_rejection(&title, &specials, 3000).is_none());
        let long = mapped_file_rejection(&title, &specials, 6001).expect("past twice the sum");
        assert_eq!(
            long.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );

        // A special without its own runtime is not held to the series runtime,
        // alone or mapped together with a regular episode.
        let unknown_special = [runtime_episode("episode-1", "0", None)];
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(
                &title,
                &unknown_special
            ),
            None
        );
        assert!(mapped_file_rejection(&title, &unknown_special, 45 * 60).is_none());
        let mixed = [
            runtime_episode("episode-1", "0", None),
            runtime_episode("episode-2", "1", Some(300)),
        ];
        assert_eq!(
            crate::import_workflow::expected_runtime_seconds_for_episode_import(&title, &mixed),
            None
        );
        assert!(mapped_file_rejection(&title, &mixed, 45 * 60).is_none());
    }

    #[test]
    fn a_transcode_is_judged_as_a_file_and_not_as_a_release() {
        let transcode = RuntimeSampleValidation::transcode_output;
        assert!(user_rules_judge(automatic(None)));
        assert!(!user_rules_judge(manual(None)));
        assert!(!user_rules_judge(transcode(None)));
        // The file's own length still decides, as for an automatic import.
        assert_eq!(
            runtime_sample_rejection(transcode(Some(3300)), Some(1495))
                .expect("out of band")
                .recycle_reason
                .code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        assert!(runtime_sample_rejection(transcode(Some(3300)), None).is_some());
        // The bitrate a release of its codec should have does not.
        let parsed =
            crate::release_parser::parse_release_metadata("Short.Show.S01E01.1080p.AV1-GRP");
        assert!(
            sample_rejection(
                automatic(None),
                &MediaFacet::Series,
                &parsed,
                10_000,
                Some(360)
            )
            .is_some()
        );
        assert!(
            sample_rejection(
                transcode(None),
                &MediaFacet::Series,
                &parsed,
                10_000,
                Some(360)
            )
            .is_none()
        );
        assert!(
            sample_rejection(
                transcode(None),
                &MediaFacet::Series,
                &parsed,
                10_000,
                Some(20)
            )
            .is_some(),
            "a sample is still a sample"
        );
    }

    #[test]
    fn manual_queued_import_bypasses_runtime_sample_rejection() {
        let rejection = runtime_sample_rejection(manual(Some(42 * 60)), Some(20));

        assert!(rejection.is_none());
    }

    #[test]
    fn automatic_import_rejects_anime_length_file_for_live_action_episode() {
        // Tide Chart incident: a 24:55 anime episode imported against the ~55-minute
        // live-action episode. Well clear of the sample threshold, far below the band.
        let rejection = runtime_sample_rejection(automatic(Some(3300)), Some(1495))
            .expect("45%-of-expected runtime should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        assert_eq!(
            rejection.skip_reason,
            Some(ImportSkipReason::PolicyMismatch)
        );
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![ImportGateReason::RuntimeOutOfBand.to_string()]
        );
        assert_eq!(
            rejection.message,
            "imported file runtime is too short for the expected runtime: expected about 55 minutes, probed file is 24:55"
        );
    }

    #[test]
    fn automatic_import_rejects_hour_long_file_for_anime_episode() {
        // Inverse of the incident: a 60-minute file against a 24-minute episode.
        let rejection = runtime_sample_rejection(automatic(Some(1440)), Some(3600))
            .expect("250%-of-expected runtime should reject");

        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        assert_eq!(
            rejection.message,
            "imported file runtime is too long for the expected runtime: expected about 24 minutes, probed file is 1:00:00"
        );
    }

    #[test]
    fn automatic_import_accepts_double_episode_file_within_band() {
        // S09E23E24: the expectation is already summed across both episodes, so a
        // ~190% file stays inside the band.
        let rejection = runtime_sample_rejection(automatic(Some(2640)), Some(5040));

        assert!(rejection.is_none());
    }

    #[test]
    fn automatic_import_accepts_exact_runtime_band_endpoints() {
        // Band endpoints are inclusive: exactly 50% and exactly 200% pass.
        assert!(runtime_sample_rejection(automatic(Some(3300)), Some(1650)).is_none());
        assert!(runtime_sample_rejection(automatic(Some(3300)), Some(6600)).is_none());
    }

    fn short_pack_member(expected_runtime_seconds: Option<i32>) -> RuntimeSampleValidation {
        automatic(expected_runtime_seconds).with_short_pack_single_episode(true)
    }

    #[test]
    fn short_pack_single_episode_member_holds_past_one_and_a_half_episodes() {
        // An 11-minute episode: exactly 150% passes, anything longer holds.
        assert!(runtime_sample_rejection(short_pack_member(Some(660)), Some(990)).is_none());
        let rejection = runtime_sample_rejection(short_pack_member(Some(660)), Some(997))
            .expect("151% of an episode should hold a short pack's single-named member");
        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        assert!(rejection.requires_review());

        // Two 11-minute episodes in a file named as one (21:59).
        let rejection = runtime_sample_rejection(short_pack_member(Some(660)), Some(1319))
            .expect("199.8% of an episode should hold a short pack's single-named member");
        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
        assert_eq!(
            rejection.blocking_rule_codes,
            vec![ImportGateReason::RuntimeOutOfBand.to_string()]
        );
        assert_eq!(
            rejection.message,
            "imported file runtime is too long for the expected runtime: expected about 11 minutes, probed file is 21:59"
        );

        // 22 minutes against a listed 12.
        let rejection = runtime_sample_rejection(short_pack_member(Some(720)), Some(1320))
            .expect("183% of an episode should hold a short pack's single-named member");
        assert_eq!(
            rejection.recycle_reason.code(),
            ImportGateReason::RuntimeOutOfBand.code()
        );
    }

    #[test]
    fn the_wide_band_applies_outside_a_short_pack_single_episode_member() {
        // Not a short pack's single-named member (a single download, a full
        // pack, a file named as two episodes, or counts unknown): the same
        // durations stay inside the 200% band.
        assert!(runtime_sample_rejection(automatic(Some(660)), Some(1319)).is_none());
        assert!(runtime_sample_rejection(automatic(Some(720)), Some(1320)).is_none());
        assert!(runtime_sample_rejection(automatic(Some(660)), Some(1320)).is_none());
        // Manual import keeps its bypass.
        let manual_member = manual(Some(660)).with_short_pack_single_episode(true);
        assert!(runtime_sample_rejection(manual_member, Some(1319)).is_none());
        // The short-pack limit does not move the lower end of the band.
        assert!(runtime_sample_rejection(short_pack_member(Some(660)), Some(330)).is_none());
    }

    #[test]
    fn automatic_import_skips_runtime_band_when_expected_runtime_is_unknown() {
        assert!(runtime_sample_rejection(automatic(None), Some(3600)).is_none());
        assert!(runtime_sample_rejection(automatic(None), Some(120)).is_none());
    }

    #[test]
    fn automatic_import_skips_runtime_band_below_expected_runtime_floor() {
        // Expected runtimes under the 5-minute floor stay permissive.
        assert!(runtime_sample_rejection(automatic(Some(240)), Some(30)).is_none());
    }

    #[test]
    fn manual_queued_import_bypasses_runtime_band() {
        assert!(runtime_sample_rejection(manual(Some(3300)), Some(1495)).is_none());
        assert!(runtime_sample_rejection(manual(Some(1440)), Some(3600)).is_none());
    }

    fn probed(duration_seconds: Option<i32>) -> ImportedFileAcceptance {
        let mut analysis = build_stream_pointer_media_file_analysis();
        analysis.duration_seconds = duration_seconds;
        ImportedFileAcceptance {
            analysis: Some(analysis),
            scan_error: None,
            rule_file_doc: None,
            audio_language_warning: None,
            container_truncation: None,
        }
    }

    fn unprobed() -> ImportedFileAcceptance {
        ImportedFileAcceptance {
            analysis: None,
            scan_error: Some("native media analysis is not compiled into this target".to_string()),
            rule_file_doc: None,
            audio_language_warning: None,
            container_truncation: None,
        }
    }

    #[test]
    fn replace_guard_blocks_anime_length_file_over_live_action_incumbent() {
        // Tide Chart incident with no catalog runtime: the band cannot run against
        // metadata, so the 24:55 file is measured against the ~55-minute file it
        // would overwrite.
        let message = replace_runtime_band_block(
            automatic(None),
            &probed(Some(1495)),
            incumbent_replace_runtime_seconds([Some(3300)]),
        )
        .expect("45%-of-incumbent runtime should be held");

        assert_eq!(
            message,
            "imported file runtime is too short to replace the existing file: existing file is about 55 minutes, probed file is 24:55; held for manual resolution"
        );
    }

    #[test]
    fn replace_guard_blocks_hour_long_file_over_anime_incumbent() {
        let message = replace_runtime_band_block(
            automatic(None),
            &probed(Some(3600)),
            incumbent_replace_runtime_seconds([Some(1440)]),
        )
        .expect("250%-of-incumbent runtime should be held");

        assert_eq!(
            message,
            "imported file runtime is too long to replace the existing file: existing file is about 24 minutes, probed file is 1:00:00; held for manual resolution"
        );
    }

    #[test]
    fn replace_guard_is_permissive_when_incumbent_duration_is_unknown() {
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(1495)),
                incumbent_replace_runtime_seconds([None]),
            )
            .is_none()
        );
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(1495)),
                incumbent_replace_runtime_seconds([Some(0)]),
            )
            .is_none()
        );
    }

    #[test]
    fn replace_guard_is_permissive_without_a_probed_duration() {
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(None),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &unprobed(),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
    }

    #[test]
    fn replace_guard_leaves_gap_fill_imports_alone() {
        // No incumbent files at all: nothing is being overwritten.
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(1495)),
                incumbent_replace_runtime_seconds(std::iter::empty()),
            )
            .is_none()
        );
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(30)),
                incumbent_replace_runtime_seconds(std::iter::empty()),
            )
            .is_none()
        );
    }

    #[test]
    fn replace_guard_defers_to_the_expected_runtime_band() {
        // With an expected runtime the gate already applied the band; the replace
        // guard must not double-judge the same file against the incumbent.
        assert!(
            replace_runtime_band_block(
                automatic(Some(1440)),
                &probed(Some(1495)),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
    }

    #[test]
    fn manual_replacement_bypasses_the_replace_guard() {
        assert!(
            replace_runtime_band_block(
                manual(None),
                &probed(Some(1495)),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
    }

    #[test]
    fn replace_guard_band_endpoints_are_inclusive() {
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(1650)),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(6600)),
                incumbent_replace_runtime_seconds([Some(3300)]),
            )
            .is_none()
        );
    }

    #[test]
    fn incumbent_replace_runtime_sums_multi_file_targets_only_when_all_are_known() {
        assert_eq!(
            incumbent_replace_runtime_seconds([Some(1320), Some(1320)]),
            Some(2640)
        );
        assert_eq!(
            incumbent_replace_runtime_seconds([Some(1320), None]),
            None,
            "a partially scanned target must leave the guard inert"
        );
        assert_eq!(incumbent_replace_runtime_seconds(std::iter::empty()), None);
    }

    #[test]
    fn replace_guard_compares_double_episode_file_against_summed_incumbents() {
        // Two single-episode incumbents replaced by one double-episode file.
        assert!(
            replace_runtime_band_block(
                automatic(None),
                &probed(Some(2600)),
                incumbent_replace_runtime_seconds([Some(1320), Some(1320)]),
            )
            .is_none()
        );
    }

    // ── Truth verdicts become import actions (D2) ─────────────────────────────

    use crate::canonical_scoring::TruthVerdict;

    fn tiered_criteria() -> crate::QualityProfileCriteria {
        crate::QualityProfileCriteria {
            quality_tiers: vec!["2160P".to_string(), "1080P".to_string(), "720P".to_string()],
            ..Default::default()
        }
    }

    fn codes(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_string()).collect()
    }

    #[test]
    fn quality_mismatch_outside_profile_is_held_without_burning() {
        for occupied in [false, true] {
            for origin in [
                crate::import_decide::ImportOrigin::Automatic,
                crate::import_decide::ImportOrigin::OperatorQueued,
            ] {
                let action = resolve_truth_verdict_action_for_origin(
                    &TruthVerdict::Blocked {
                        codes: codes(&[
                            "quality_not_in_profile_tiers",
                            "quality_contradicted:2160P->1440P",
                        ]),
                    },
                    &tiered_criteria(),
                    occupied,
                    origin,
                );
                let TruthVerdictAction::Hold(rejection) = action else {
                    panic!("quality-only rejection must preserve the source");
                };
                assert_eq!(rejection.recycle_reason.code(), "quality_mismatch");
                assert!(rejection.message.contains("2160P"));
                assert!(rejection.message.contains("1440P"));
                assert!(rejection.message.contains("2160P > 1080P > 720P"));
            }
        }
    }

    #[test]
    fn quality_mismatch_does_not_hide_an_independent_block() {
        let action = resolve_truth_verdict_action_for_origin(
            &TruthVerdict::Blocked {
                codes: codes(&[
                    "quality_not_in_profile_tiers",
                    "quality_contradicted:2160P->1440P",
                    "video_codec_blocked",
                ]),
            },
            &tiered_criteria(),
            false,
            crate::import_decide::ImportOrigin::Automatic,
        );
        assert_matches!(action, TruthVerdictAction::Reject(_));
    }

    #[test]
    fn a_consistent_verdict_just_imports() {
        assert_matches!(
            resolve_truth_verdict_action_for_origin(
                &TruthVerdict::Consistent,
                &tiered_criteria(),
                true,
                crate::import_decide::ImportOrigin::Automatic,
            ),
            TruthVerdictAction::Import
        );
    }

    /// The analyzed pass vetoed the file. No scope takes it, occupied or not,
    /// and the release is blocklisted so the reopened search seeks another one.
    #[test]
    fn a_blocked_verdict_rejects_whether_or_not_the_scope_is_occupied() {
        for occupied in [true, false] {
            let action = resolve_truth_verdict_action_for_origin(
                &TruthVerdict::Blocked {
                    codes: codes(&["required_audio_missing"]),
                },
                &tiered_criteria(),
                occupied,
                crate::import_decide::ImportOrigin::Automatic,
            );
            let TruthVerdictAction::Reject(rejection) = action else {
                panic!("a hard block must refuse the import (occupied = {occupied})");
            };
            assert_eq!(
                rejection.recycle_reason.code(),
                ImportGateReason::TruthBlocked.code()
            );
            assert_eq!(
                rejection.skip_reason,
                Some(ImportSkipReason::PolicyMismatch)
            );
            assert!(rejection.message.contains("required_audio_missing"));
        }
    }

    #[test]
    fn an_operator_queued_guard_failure_is_rejected_for_manual_import() {
        let action = resolve_truth_verdict_action_for_origin(
            &TruthVerdict::Blocked {
                codes: codes(&["required_audio_missing"]),
            },
            &tiered_criteria(),
            false,
            crate::import_decide::ImportOrigin::OperatorQueued,
        );
        assert_matches!(action, TruthVerdictAction::Reject(_));

        let quality_lie = resolve_truth_verdict_action_for_origin(
            &TruthVerdict::Contradicted {
                codes: codes(&["quality_contradicted:1080P->720P"]),
            },
            &tiered_criteria(),
            false,
            crate::import_decide::ImportOrigin::OperatorQueued,
        );
        assert_matches!(quality_lie, TruthVerdictAction::Hold(_));
    }

    /// Advertised 1080p, landed 720p, and something already occupies the scope:
    /// preserve the file for review rather than burning it for a quality mismatch.
    #[test]
    fn a_quality_lie_into_an_occupied_scope_is_held() {
        let action = resolve_truth_verdict_action_for_origin(
            &TruthVerdict::Contradicted {
                codes: codes(&["size_expected", "quality_contradicted:1080P->720P"]),
            },
            &tiered_criteria(),
            true,
            crate::import_decide::ImportOrigin::Automatic,
        );
        let TruthVerdictAction::Hold(rejection) = action else {
            panic!("a landed tier below the announced one must not overwrite a file");
        };
        assert_eq!(rejection.recycle_reason.code(), "quality_mismatch");
    }

    /// Same lie into an empty scope: an honest 720p beats no file at all, so it
    /// lands — but the release is blocklisted so a later upgrade search cannot
    /// re-grab it and "upgrade" the scope to the tier it already has.
    #[test]
    fn a_quality_lie_into_an_empty_scope_imports_and_blocklists() {
        let action = resolve_truth_verdict_action_for_origin(
            &TruthVerdict::Contradicted {
                codes: codes(&["quality_contradicted:1080P->720P"]),
            },
            &tiered_criteria(),
            false,
            crate::import_decide::ImportOrigin::Automatic,
        );
        let TruthVerdictAction::ImportAndBlocklist { code, reason } = action else {
            panic!("an empty scope keeps an honest file at its real tier");
        };
        assert_eq!(code, ImportGateReason::TruthQualityDowngrade);
        assert!(reason.contains("1080P"));
        assert!(reason.contains("720P"));
    }

    /// One size bucket of drift is the ordinary usenet case (par2/RAR overhead,
    /// a short episode). Treating it as a lie would burn good releases.
    #[test]
    fn a_size_only_contradiction_imports_normally() {
        for occupied in [true, false] {
            assert_matches!(
                resolve_truth_verdict_action_for_origin(
                    &TruthVerdict::Contradicted {
                        codes: codes(&["size_slightly_small", "bitrate_low"]),
                    },
                    &tiered_criteria(),
                    occupied,
                    crate::import_decide::ImportOrigin::Automatic,
                ),
                TruthVerdictAction::Import,
                "a score-only contradiction must never blocklist (occupied = {occupied})"
            );
        }
    }

    /// The other direction is not a lie worth punishing: the file turned out
    /// *better* than advertised.
    #[test]
    fn a_quality_contradiction_that_landed_better_imports_normally() {
        assert_matches!(
            resolve_truth_verdict_action_for_origin(
                &TruthVerdict::Contradicted {
                    codes: codes(&["quality_contradicted:720P->1080P"]),
                },
                &tiered_criteria(),
                true,
                crate::import_decide::ImportOrigin::Automatic,
            ),
            TruthVerdictAction::Import
        );
    }

    /// A landed quality the profile does not rank at all is below every quality
    /// it does, matching the admission gate's tier comparison.
    #[test]
    fn landing_outside_the_profiles_tiers_counts_as_a_downgrade() {
        assert!(landed_tier_is_worse(&tiered_criteria(), "1080P", "480P"));
        assert!(landed_tier_is_worse(&tiered_criteria(), "1080P", "unknown"));
        // An unranked announcement cannot be downgraded from.
        assert!(!landed_tier_is_worse(&tiered_criteria(), "unknown", "480P"));
    }

    #[test]
    fn only_the_quality_contradiction_code_is_parsed_as_a_tier_change() {
        assert_eq!(
            quality_contradiction(&codes(&["quality_contradicted:1080P->720P"])),
            Some(("1080P", "720P"))
        );
        assert_eq!(quality_contradiction(&codes(&["size_very_small"])), None);
        // A malformed code is data, not a panic.
        assert_eq!(
            quality_contradiction(&codes(&["quality_contradicted:garbage"])),
            None
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod source_review_reason_tests {
    use super::*;

    #[test]
    fn media_review_codes_preserve_sources_for_every_import_origin() {
        use crate::import_decide::{
            ImportOrigin, RejectionDisposition, prepare_rejection_disposition_for_origin,
        };
        for code in [
            crate::MediaReason::UnverifiedReplacement,
            crate::MediaReason::ReferencesRequireReview,
            crate::MediaReason::ProbeIoFailed,
            crate::MediaReason::ProbeMalformed,
            crate::MediaReason::ProbeEncrypted,
            crate::MediaReason::ProbeContainerTruncated,
        ] {
            let ImportedFileGateDecision::Rejected(mut rejection) =
                media_review_hold(code, "rewritten explanation")
            else {
                panic!("a media review hold cannot accept a file");
            };
            assert!(rejection.requires_review(), "{code}");
            assert_eq!(
                rejection.skip_reason,
                Some(ImportSkipReason::PolicyMismatch)
            );
            assert_eq!(
                rejection.review_hold_skip_reason(),
                ImportSkipReason::PolicyMismatch
            );
            assert_eq!(
                review_hold_skip_reason_for(code),
                ImportSkipReason::PolicyMismatch
            );
            assert_eq!(rejection.blocking_rule_codes, vec![code.code().to_owned()]);
            // Safety follows the stable reason even if persisted rule details are absent.
            rejection.blocking_rule_codes.clear();
            assert!(rejection.requires_review(), "{code}");
            for origin in [ImportOrigin::Automatic, ImportOrigin::OperatorQueued] {
                assert_eq!(
                    prepare_rejection_disposition_for_origin(&rejection, origin),
                    RejectionDisposition::Hold,
                    "{code}: {origin:?}",
                );
            }
        }
    }

    #[test]
    fn source_change_review_retains_both_existing_codes_without_reading_the_sentence() {
        for code in [
            ImportGateReason::SourceChangedAfterProbe,
            ImportGateReason::ImportSourceChangedAfterProbe,
        ] {
            let rejection = ImportedFileRejection {
                message: "rewritten explanation".into(),
                recycle_reason: code.into(),
                skip_reason: Some(ImportSkipReason::SourceChanged),
                blocking_rule_codes: Vec::new(),
                declared_extent: None,
                source_fault: None,
            };
            assert_eq!(
                rejection.review_hold_skip_reason(),
                ImportSkipReason::SourceChanged
            );
        }
        assert_eq!(
            review_hold_skip_reason_for(ImportGateReason::SourceSnapshotUnavailable),
            ImportSkipReason::SourceUnavailable
        );
        assert_eq!(
            review_hold_skip_reason_for(ImportGateReason::DiscReviewRequired),
            ImportSkipReason::PolicyMismatch
        );
    }

    #[test]
    fn primary_audio_rescore_does_not_borrow_unknown_fields_from_filename() {
        let parsed = crate::release_parser::parse_release_metadata("Movie.2024.FLAC2.0");
        let mut analysis = crate::MediaFileAnalysis {
            audio_streams: vec![crate::AudioStreamDetail {
                codec: Some("aac".into()),
                channels: None,
                profile: None,
                language: None,
                name: None,
                bitrate_kbps: None,
            }],
            ..Default::default()
        };
        let (rescored, _) = rescore_parsed_from_analysis(&parsed, Some(&analysis));
        assert_eq!(
            rescored.audio.map(|codec| codec.to_string()).as_deref(),
            Some("AAC")
        );
        assert_eq!(rescored.audio_channels, None);

        analysis.audio_streams[0].codec = None;
        analysis.audio_streams[0].channels = Some(1);
        let (rescored, _) = rescore_parsed_from_analysis(&parsed, Some(&analysis));
        assert_eq!(rescored.audio, None);
        assert_eq!(rescored.audio_channels.as_deref(), Some("1.0"));

        analysis.audio_streams.clear();
        let (rescored, _) = rescore_parsed_from_analysis(&parsed, Some(&analysis));
        assert_eq!(rescored.audio, parsed.audio);
        assert_eq!(rescored.audio_channels, parsed.audio_channels);
    }
}
