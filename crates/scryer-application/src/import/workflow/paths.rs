async fn remap_completed_download_for_client(app: &AppUseCase, completed: &mut CompletedDownload) {
    crate::download_client_path_mappings::settle_completed_download_path(app, completed).await;
}

#[derive(Clone, Debug)]
struct CompletedDownloadSubmissionMatch {
    submission: DownloadSubmission,
    identity: Option<DownloadSubmissionIdentity>,
}

#[derive(Clone, Debug)]
enum CompletedDownloadSubmissionResolution {
    Matched(Box<CompletedDownloadSubmissionMatch>),
    DownloaderObservation,
    MissingDownloadId {
        identity: DownloadSubmissionIdentity,
    },
    AmbiguousDownloadId {
        download_id: String,
        matches: usize,
    },
}

/// The only release-name evidence that may enter import matching or scoring.
/// Downloader display labels, categories, parameters, and destination folders
/// intentionally have no representation here.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub(crate) enum ReleaseEvidence {
    ScryerSubmission {
        title_id: String,
        facet: String,
        /// The indexer release title persisted at grab time
        /// (`download_submissions.source_title`). `None` when the grab was
        /// recorded without one (an `addTitle{sourceHint}` API grab, or a
        /// legacy row); the Scryer identity still stands and only the name
        /// degrades to `observed_release_name`, then the source video's stem.
        #[serde(default)]
        source_title: Option<String>,
        /// The client-reported release name observed at completion. Only the
        /// fallback name when `source_title` is missing; never the identity.
        #[serde(default)]
        observed_release_name: Option<String>,
        /// The size the indexer announced for this grab
        /// (`download_submissions.release_size_bytes`); the import scores the
        /// size term on it when the landed file is within the overhead band.
        #[serde(default)]
        release_size_bytes: Option<i64>,
        /// The frozen indexer listing snapshot the grab read
        /// (`download_submissions.release_listing_json`), copied unchanged
        /// onto the media row the import creates.
        #[serde(default)]
        release_listing_json: Option<String>,
        purpose: crate::DownloadSubmissionPurpose,
        scope: SubmissionScope,
        /// The quality profile of the title the grab was made for. Main is
        /// left out of the stored form, so evidence persisted before added
        /// quality profiles existed reads back as main.
        #[serde(default, skip_serializing_if = "scryer_domain::ProfileSlot::is_main")]
        profile_slot: scryer_domain::ProfileSlot,
    },
    DownloaderObservation {
        #[serde(default)]
        release_name: Option<String>,
        /// The quality profile an operator chose for a manual import of a
        /// download Scryer did not grab; main otherwise.
        #[serde(default, skip_serializing_if = "scryer_domain::ProfileSlot::is_main")]
        profile_slot: scryer_domain::ProfileSlot,
    },
    /// A title of a disc an operator read from a worker's drive for this
    /// library title: the release name is built from the disc's own facts.
    OpticalDisc {
        release_name: String,
        title_id: String,
        facet: String,
        #[serde(default, skip_serializing_if = "scryer_domain::ProfileSlot::is_main")]
        profile_slot: scryer_domain::ProfileSlot,
    },
}

/// The persisted indexer release title of a Scryer grab, or `None` when the
/// submission row carries no usable one (NULL/blank).
fn submission_source_title(submission: &DownloadSubmission) -> Option<String> {
    submission
        .source_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn completed_observed_release_name(completed: &CompletedDownload) -> Option<String> {
    completed
        .release_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn source_video_stem(source_video: Option<&Path>) -> Option<String> {
    source_video.and_then(|path| {
        path.file_stem()
            .and_then(|name| name.to_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    })
}

impl ReleaseEvidence {
    /// Durable Scryer-grab evidence. A submission without a persisted release
    /// title keeps its identity (title/facet/scope/purpose) and degrades only
    /// the name to what the client reported at completion; it never fails, so
    /// the download stays importable (automatic, manual, and retry).
    fn from_submission(submission: &DownloadSubmission, completed: &CompletedDownload) -> Self {
        let source_title = submission_source_title(submission);
        let observed_release_name = completed_observed_release_name(completed);
        if source_title.is_none() {
            tracing::warn!(
                client_id = ?submission.download_client_id,
                client_type = %submission.download_client_type,
                download_client_item_id = %submission.download_client_item_id,
                title_id = %submission.title_id,
                observed_release_name = ?observed_release_name,
                "import: Scryer submission has no persisted release title; using the client-reported release name for parsing"
            );
        }
        Self::ScryerSubmission {
            title_id: submission.title_id.clone(),
            facet: submission.facet.clone(),
            source_title,
            observed_release_name,
            release_size_bytes: submission.release_size_bytes,
            release_listing_json: submission.release_listing_json.clone(),
            purpose: submission.purpose,
            scope: submission.scope.clone(),
            profile_slot: submission.profile_slot.clone(),
        }
    }

    fn from_completed_observation(completed: &CompletedDownload) -> Self {
        Self::DownloaderObservation {
            release_name: completed_observed_release_name(completed),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// The quality profile of the title this import fills: the grab's own,
    /// or the operator's pick for a manual import; main otherwise.
    pub(crate) fn profile_slot(&self) -> &scryer_domain::ProfileSlot {
        match self {
            Self::ScryerSubmission { profile_slot, .. }
            | Self::DownloaderObservation { profile_slot, .. }
            | Self::OpticalDisc { profile_slot, .. } => profile_slot,
        }
    }

    /// The same evidence for another quality profile of the title, as an
    /// operator picks it for one file of a manual import.
    pub(crate) fn for_profile_slot(&self, slot: &scryer_domain::ProfileSlot) -> Self {
        let mut evidence = self.clone();
        match &mut evidence {
            Self::ScryerSubmission { profile_slot, .. }
            | Self::DownloaderObservation { profile_slot, .. }
            | Self::OpticalDisc { profile_slot, .. } => *profile_slot = slot.clone(),
        }
        evidence
    }

    pub(crate) fn title_id(&self) -> Option<&str> {
        match self {
            Self::ScryerSubmission { title_id, .. } | Self::OpticalDisc { title_id, .. } => {
                Some(title_id)
            }
            Self::DownloaderObservation { .. } => None,
        }
    }

    pub(crate) fn facet(&self) -> Option<&str> {
        match self {
            Self::ScryerSubmission { facet, .. } | Self::OpticalDisc { facet, .. } => Some(facet),
            Self::DownloaderObservation { .. } => None,
        }
    }

    pub(crate) fn scope(&self) -> Option<&SubmissionScope> {
        match self {
            Self::ScryerSubmission { scope, .. } => Some(scope),
            Self::DownloaderObservation { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    /// The size the indexer announced for a Scryer grab; `None` for adopted
    /// downloads and grabs recorded without one.
    pub(crate) fn announced_size_bytes(&self) -> Option<i64> {
        match self {
            Self::ScryerSubmission {
                release_size_bytes, ..
            } => *release_size_bytes,
            Self::DownloaderObservation { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    /// The listing snapshot a Scryer grab froze; `None` for adopted
    /// downloads and grabs recorded without one.
    pub(crate) fn release_listing_json(&self) -> Option<&str> {
        match self {
            Self::ScryerSubmission {
                release_listing_json,
                ..
            } => release_listing_json.as_deref(),
            Self::DownloaderObservation { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    /// The indexer release title a Scryer grab persisted, exactly as stored;
    /// `None` for adopted downloads and grabs recorded without one.
    pub(crate) fn submission_source_title(&self) -> Option<&str> {
        match self {
            Self::ScryerSubmission { source_title, .. } => source_title.as_deref(),
            Self::DownloaderObservation { .. } | Self::OpticalDisc { .. } => None,
        }
    }

    pub(crate) fn purpose(&self) -> crate::DownloadSubmissionPurpose {
        match self {
            Self::ScryerSubmission { purpose, .. } => *purpose,
            Self::DownloaderObservation { .. } | Self::OpticalDisc { .. } => {
                crate::DownloadSubmissionPurpose::Standard
            }
        }
    }

    /// Who put this download in the client: an automatic Scryer grab, an
    /// operator's Scryer grab, or nobody Scryer knows of.
    pub(crate) fn import_origin(&self) -> crate::import_decide::ImportOrigin {
        match self {
            Self::ScryerSubmission { purpose, scope, .. } => {
                crate::import_decide::ImportOrigin::from_submission(*purpose, scope)
            }
            Self::DownloaderObservation { .. } => {
                crate::import_decide::ImportOrigin::DownloaderObservation
            }
            // The operator chose this disc for the title.
            Self::OpticalDisc { .. } => crate::import_decide::ImportOrigin::OperatorChosen,
        }
    }

    /// The release name to parse and score: the persisted indexer title for a
    /// Scryer grab, else the client-reported release name observed at
    /// completion, else the source video's file stem.
    pub(crate) fn release_title<'a>(&'a self, source_video: Option<&'a Path>) -> Option<String> {
        match self {
            Self::ScryerSubmission {
                source_title,
                observed_release_name,
                ..
            } => source_title
                .clone()
                .or_else(|| observed_release_name.clone())
                .or_else(|| source_video_stem(source_video)),
            Self::DownloaderObservation { release_name, .. } => release_name
                .clone()
                .or_else(|| source_video_stem(source_video)),
            Self::OpticalDisc { release_name, .. } => Some(release_name.clone()),
        }
    }
}

fn release_evidence_for_resolution(
    completed: &CompletedDownload,
    resolution: &CompletedDownloadSubmissionResolution,
) -> ReleaseEvidence {
    match resolution {
        CompletedDownloadSubmissionResolution::Matched(matched)
            if submission_has_scryer_origin(&matched.submission) =>
        {
            ReleaseEvidence::from_submission(&matched.submission, completed)
        }
        CompletedDownloadSubmissionResolution::Matched(_)
        | CompletedDownloadSubmissionResolution::DownloaderObservation
        | CompletedDownloadSubmissionResolution::MissingDownloadId { .. }
        | CompletedDownloadSubmissionResolution::AmbiguousDownloadId { .. } => {
            ReleaseEvidence::from_completed_observation(completed)
        }
    }
}

pub(crate) async fn resolve_release_evidence_for_completed_download(
    app: &AppUseCase,
    completed: &CompletedDownload,
    item: Option<&DownloadQueueItem>,
) -> AppResult<ReleaseEvidence> {
    let canonical_download_id =
        active_canonical_download_id(app, &completed_download_identity(completed)).await?;
    let resolution = resolve_completed_download_submission(
        app,
        completed,
        item,
        canonical_download_id.as_ref(),
    )
    .await?;
    Ok(release_evidence_for_resolution(completed, &resolution))
}

const DOWNLOAD_SUBMISSION_VISIBILITY_GRACE_SECONDS: i64 = 15;

fn download_submission_persistence_may_be_in_flight(
    completed: &CompletedDownload,
    resolution: &CompletedDownloadSubmissionResolution,
    now: DateTime<Utc>,
) -> bool {
    if !matches!(
        resolution,
        CompletedDownloadSubmissionResolution::MissingDownloadId { .. }
    ) {
        return false;
    }

    let Some(completed_at) = completed.completed_at else {
        return false;
    };
    let age = now.signed_duration_since(completed_at);
    age >= chrono::Duration::zero()
        && age < chrono::Duration::seconds(DOWNLOAD_SUBMISSION_VISIBILITY_GRACE_SECONDS)
}

fn completed_download_observed_identity(
    completed: &CompletedDownload,
) -> DownloadSubmissionIdentity {
    crate::observed_download_identity(crate::ObservedDownloadIdentityInput {
        download_id: completed.download_id.as_deref(),
        parameters: &completed.parameters,
        info_hash_hint: None,
    })
}

fn download_submission_identity_is_empty(identity: &DownloadSubmissionIdentity) -> bool {
    identity
        .download_id
        .as_deref()
        .map(str::trim)
        .is_none_or(str::is_empty)
}

fn submission_source_identity(submission: &DownloadSubmission) -> ClientJobLocator {
    ClientJobLocator::from_submission(submission)
}

/// The download that owns a client job now, or `None` for a job bound to none.
async fn active_canonical_download_id(
    app: &AppUseCase,
    locator: &ClientJobLocator,
) -> AppResult<Option<scryer_domain::download_identity::DownloadId>> {
    Ok(app
        .services
        .workflow
        .download_registry
        .find_active_binding_by_locator(locator)
        .await?
        .map(|binding| binding.download_id))
}

/// The grab recorded under a download's own id, when it names a title.
async fn titled_submission_of_download(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<Option<DownloadSubmission>> {
    let Some(canonical_download_id) = canonical_download_id else {
        return Ok(None);
    };
    Ok(app
        .services
        .workflow
        .download_submissions
        .find_by_canonical_download_id(canonical_download_id)
        .await?
        .filter(|submission| !submission.title_id.trim().is_empty()))
}

/// Finds the grab a completed download came from.
///
/// The grab recorded under the download's own id (`canonical_download_id`)
/// is the answer when there is one. What the client reports is only a
/// fallback: a torrent grabbed for two titles has the same hash and the same
/// client job id both times, so those lookups return both grabs. Without the
/// download's own id such a pair stays ambiguous; neither grab is preferred.
/// Grabs that all name one title are not ambiguous.
async fn resolve_completed_download_submission(
    app: &AppUseCase,
    completed: &CompletedDownload,
    item: Option<&DownloadQueueItem>,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<CompletedDownloadSubmissionResolution> {
    let observed_identity = completed_download_observed_identity(completed);
    if let Some(submission) = titled_submission_of_download(app, canonical_download_id).await? {
        return matched_completed_download_submission(app, submission, &observed_identity).await;
    }
    if let Some(download_id) = observed_identity.download_id.as_deref().and_then(|value| {
        let trimmed = value.trim();
        (!trimmed.is_empty()).then_some(trimmed)
    }) {
        return match crate::download_identity::ClientJobGrab::by_reported_download_id(
            app,
            &completed.client_id,
            &completed.client_type,
            download_id,
        )
        .await?
        {
            crate::download_identity::ClientJobGrab::Grab(submission) => {
                matched_completed_download_submission(app, *submission, &observed_identity).await
            }
            crate::download_identity::ClientJobGrab::Ambiguous(grabs) => {
                Ok(CompletedDownloadSubmissionResolution::AmbiguousDownloadId {
                    download_id: download_id.to_string(),
                    matches: grabs.len(),
                })
            }
            crate::download_identity::ClientJobGrab::Unrecorded => {
                match hash_keyed_round_trip_submission(app, completed, item).await? {
                    Some(submission) => {
                        matched_completed_download_submission(app, submission, &observed_identity)
                            .await
                    }
                    None => Ok(CompletedDownloadSubmissionResolution::MissingDownloadId {
                        identity: observed_identity,
                    }),
                }
            }
        };
    }

    if !download_submission_identity_is_empty(&observed_identity) {
        return Ok(CompletedDownloadSubmissionResolution::MissingDownloadId {
            identity: observed_identity,
        });
    }

    let mut source_identities = vec![completed_download_identity(completed)];
    if let Some(item) = item {
        source_identities.push(ClientJobLocator::new(
            Some(item.client_id.as_str()),
            &item.client_type,
            &item.download_client_item_id,
        ));
    }
    for source_identity in source_identities {
        return match crate::download_identity::ClientJobGrab::by_client_job(app, &source_identity).await? {
            crate::download_identity::ClientJobGrab::Unrecorded => continue,
            crate::download_identity::ClientJobGrab::Grab(submission) => {
                matched_completed_download_submission(app, *submission, &observed_identity).await
            }
            crate::download_identity::ClientJobGrab::Ambiguous(grabs) => {
                Ok(CompletedDownloadSubmissionResolution::AmbiguousDownloadId {
                    download_id: source_identity.item_id,
                    matches: grabs.len(),
                })
            }
        };
    }

    Ok(CompletedDownloadSubmissionResolution::DownloaderObservation)
}

pub(crate) async fn recent_download_submission_persistence_is_pending(
    app: &AppUseCase,
    completed: &CompletedDownload,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<bool> {
    let resolution =
        resolve_completed_download_submission(app, completed, None, canonical_download_id).await?;
    Ok(download_submission_persistence_may_be_in_flight(
        completed,
        &resolution,
        Utc::now(),
    ))
}

async fn submission_identity_for_submission(
    app: &AppUseCase,
    submission: &DownloadSubmission,
) -> AppResult<DownloadSubmissionIdentity> {
    Ok(app
        .services
        .workflow
        .download_submissions
        .get_submission_identity(&submission_source_identity(submission))
        .await?
        .unwrap_or_default())
}

// A Weaver or TorBox torrent grabbed before the download id the client
// reports back became its identity was recorded under the torrent's hash,
// so a lookup by the reported id misses it. Such a grab is found by the
// client job it was handed to, and taken only when it is that kind of grab:
// one whose recorded identity is the torrent hash it recorded.
async fn hash_keyed_round_trip_submission(
    app: &AppUseCase,
    completed: &CompletedDownload,
    item: Option<&DownloadQueueItem>,
) -> AppResult<Option<DownloadSubmission>> {
    if !crate::download_identity::client_round_trips_download_id(Some(&completed.client_type)) {
        return Ok(None);
    }
    let mut source_identities = vec![completed_download_identity(completed)];
    if let Some(item) = item {
        source_identities.push(ClientJobLocator::new(
            Some(item.client_id.as_str()),
            &item.client_type,
            &item.download_client_item_id,
        ));
    }
    for source_identity in source_identities {
        let crate::download_identity::ClientJobGrab::Grab(submission) =
            crate::download_identity::ClientJobGrab::by_client_job(app, &source_identity).await?
        else {
            continue;
        };
        let Some(recorded_hash) =
            crate::normalize_torrent_info_hash(submission.info_hash.as_deref())
        else {
            continue;
        };
        let stored_identity = submission_identity_for_submission(app, &submission).await?;
        if crate::normalize_torrent_info_hash(stored_identity.download_id.as_deref())
            == Some(recorded_hash)
        {
            return Ok(Some(*submission));
        }
    }
    Ok(None)
}

async fn matched_completed_download_submission(
    app: &AppUseCase,
    submission: DownloadSubmission,
    observed_identity: &DownloadSubmissionIdentity,
) -> AppResult<CompletedDownloadSubmissionResolution> {
    let stored_identity = submission_identity_for_submission(app, &submission).await?;
    let identity = if download_submission_identity_is_empty(&stored_identity) {
        (!download_submission_identity_is_empty(observed_identity))
            .then_some(observed_identity.clone())
    } else {
        Some(stored_identity)
    };
    Ok(CompletedDownloadSubmissionResolution::Matched(Box::new(
        CompletedDownloadSubmissionMatch {
            submission,
            identity,
        },
    )))
}

#[allow(clippy::large_enum_variant)]
pub(crate) enum ResolvedCompletedDownloadOriginForImport {
    Ready {
        completed: Box<CompletedDownload>,
        release_evidence: ReleaseEvidence,
    },
    NoScryerOrigin,
}

pub(crate) async fn resolve_completed_download_origin_for_import(
    app: &AppUseCase,
    completed: &CompletedDownload,
    item: Option<&DownloadQueueItem>,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
) -> AppResult<ResolvedCompletedDownloadOriginForImport> {
    let provenance = resolve_import_provenance(
        app,
        completed.clone(),
        ImportProvenanceRequest {
            identity_policy: CompletedImportIdentityPolicy::RequireSubmission,
            queue_item: item,
            canonical_download_id,
            requested_target_title_id: None,
            release_evidence_override: None,
            // The tracked path decides its import target from the LIVE row
            // only; a lost row is replayed by the import request itself.
            persisted: None,
            tolerate_lookup_failure: false,
        },
    )
    .await?;
    Ok(if provenance.release_evidence.title_id().is_some() {
        ResolvedCompletedDownloadOriginForImport::Ready {
            completed: Box::new(provenance.completed),
            release_evidence: provenance.release_evidence,
        }
    } else {
        ResolvedCompletedDownloadOriginForImport::NoScryerOrigin
    })
}

fn completed_download_import_identity_for_resolution(
    completed: &CompletedDownload,
    resolution: &CompletedDownloadSubmissionResolution,
) -> Option<DownloadSubmissionIdentity> {
    let observed_identity = completed_download_observed_identity(completed);
    if !download_submission_identity_is_empty(&observed_identity) {
        return Some(observed_identity);
    }

    match resolution {
        CompletedDownloadSubmissionResolution::Matched(matched) => matched.identity.clone(),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// Shared helpers
// ---------------------------------------------------------------------------

#[derive(Clone)]
pub(crate) struct ImportPathSettings {
    pub(crate) media_root: String,
    pub(crate) rename_enabled: bool,
    pub(crate) rename_template: String,
    pub(crate) folder_template: String,
    pub(crate) season_folder_template: String,
    pub(crate) specials_folder_template: String,
}
async fn ensure_import_title_folder_available(
    app: &AppUseCase,
    title: &Title,
    folder_path: &Path,
) -> AppResult<()> {
    crate::folder_ownership::ensure_title_folder_is_not_a_library_root(app, title).await?;
    crate::folder_ownership::ensure_folder_move_available_to_title(app, title, folder_path).await?;
    crate::folder_ownership::ensure_folder_available_to_title(app, title, folder_path).await
}

async fn persist_title_folder_path_if_missing(
    app: &AppUseCase,
    title: &Title,
    folder_path: &Path,
) -> AppResult<()> {
    crate::folder_ownership::ensure_title_folder_is_not_a_library_root(app, title).await?;
    let mut title = title.clone();
    // An earlier step of this import may have claimed the folder already;
    // claim against the recorded folder, not the copy the import started with.
    if let Some(stored) = app.services.catalog.titles.get_by_id(&title.id).await? {
        title.folder_path = stored.folder_path;
    }
    crate::folder_ownership::claim_title_folder_if_missing(app, &mut title, folder_path).await
}
pub(crate) fn preserved_import_filename(source_path: &Path) -> String {
    let raw = source_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("untitled");
    let sanitized = sanitize_filesystem_component(raw);
    if sanitized.is_empty() {
        "untitled".to_string()
    } else {
        sanitized
    }
}
#[cfg(test)]
fn sanitized_title_folder_component(raw: &str) -> String {
    let sanitized = sanitize_filesystem_component(raw);
    if sanitized.is_empty() {
        "untitled".to_string()
    } else {
        sanitized
    }
}
/// Recursively find all video files under `dir`, optionally filtering out samples.
///
/// A file is video when its extension says so, or when it has no extension and
/// a content probe of its header identifies a video container; that file
/// carries the probe's [`ContentQualifiedVideo`] proof.
///
/// `dir` is usually a directory, but download clients may report a completed
/// file path directly. Classify the source before walking it so a regular file
/// never reaches `read_dir` (Windows reports that mistake as OS error 267).
///
/// Only files of the download are read: when its folder holds other downloads'
/// files too, those are neither probed nor returned.
pub(crate) fn discover_video_files(
    source: impl Into<ImportSource>,
    filter_samples: bool,
) -> AppResult<Vec<ImportVideoFile>> {
    let source = source.into();
    source.read_each(|dir| discover_video_files_under(&source, dir, filter_samples))
}

fn discover_video_files_under(
    source: &ImportSource,
    dir: &Path,
    filter_samples: bool,
) -> AppResult<Vec<ImportVideoFile>> {
    fn discovered(path: PathBuf, filter_samples: bool) -> Option<ImportVideoFile> {
        let content_qualified = if is_video_file(&path) {
            None
        } else {
            Some(content_qualify_opaque_video(&path)?)
        };
        if filter_samples && is_sample_file(&path) {
            return None;
        }
        Some(ImportVideoFile::physical(path).with_content_qualified(content_qualified))
    }
    fn single_file(path: &Path, filter_samples: bool) -> Vec<ImportVideoFile> {
        discovered(path.to_path_buf(), filter_samples)
            .into_iter()
            .collect()
    }

    match import_source_kind(dir).map_err(|fault| source_not_inspected(dir, &fault))? {
        EntryKind::File => {
            tracing::info!(
                path = %dir.display(),
                "download path is a video file, not a directory"
            );
            return Ok(single_file(dir, filter_samples));
        }
        EntryKind::Directory => {}
        _ => {
            return Err(AppError::UnsupportedImportSource {
                path: dir.display().to_string(),
            });
        }
    }

    let walked = match crate::filesystem_walk::FilesystemWalker::new()
        .skip_unreadable_subdirectories()
        .walk_keeping_cause(dir)
    {
        Ok(walked) => walked,
        Err(walk_error) => match import_source_kind(dir) {
            Ok(EntryKind::File) => return Ok(single_file(dir, filter_samples)),
            Ok(EntryKind::Directory) => {
                return Err(source_not_listed(dir, walk_error));
            }
            Ok(_) => {
                return Err(AppError::ImportSourceChanged {
                    path: dir.display().to_string(),
                    message: "source changed to an unsupported filesystem object".to_string(),
                    fault: None,
                });
            }
            Err(fault) => {
                return Err(AppError::ImportSourceChanged {
                    path: dir.display().to_string(),
                    message: fault.to_string(),
                    fault: Some(crate::import_source_fault_of(fault.cause())),
                });
            }
        },
    };

    Ok(walked
        .into_iter()
        .flat_map(|entry| entry.files.into_iter())
        .filter(|path| source.owns(path))
        .filter_map(|path| discovered(path, filter_samples))
        .collect())
}

/// What an import source resolves to through any links, or why that is not
/// known.
fn import_source_kind(path: &Path) -> Result<EntryKind, crate::disk::PathFault> {
    Disk::process()
        .read_target_blocking(path)
        .map(|read| read.kind)
}

/// The refusal of a source whose own read failed.
fn source_not_inspected(path: &Path, fault: &crate::disk::PathFault) -> AppError {
    AppError::ImportSourceInspection {
        path: path.display().to_string(),
        message: fault.to_string(),
        fault: Some(crate::import_source_fault_of(fault.cause())),
    }
}

/// The refusal of a source folder that is there and could not be listed.
fn source_not_listed(path: &Path, failure: crate::filesystem_walk::WalkFailure) -> AppError {
    AppError::ImportSourceInspection {
        path: path.display().to_string(),
        message: failure.to_string(),
        fault: failure.cause().map(crate::import_source_fault_of),
    }
}

/// The size `path` resolves to, or zero when it cannot be read.
fn followed_len_or_zero(path: &Path) -> u64 {
    match Disk::process().follow_blocking(path) {
        PathReading::Known { len, .. } => len.unwrap_or(0),
        _ => 0,
    }
}

/// [`discover_video_files`] for callers that read only the paths.
pub(crate) fn find_video_files(
    source: impl Into<ImportSource>,
    filter_samples: bool,
) -> AppResult<Vec<PathBuf>> {
    Ok(discover_video_files(source, filter_samples)?
        .into_iter()
        .map(|file| file.physical)
        .collect())
}

/// Every regular file of a completed download source, which may be a single
/// file. Read only to classify a download that produced no video.
pub(crate) fn find_download_files(source: impl Into<ImportSource>) -> AppResult<Vec<PathBuf>> {
    let source = source.into();
    source.read_each(|dir| find_download_files_under(&source, dir))
}

fn find_download_files_under(source: &ImportSource, dir: &Path) -> AppResult<Vec<PathBuf>> {
    match import_source_kind(dir).map_err(|fault| source_not_inspected(dir, &fault))? {
        EntryKind::File => return Ok(vec![dir.to_path_buf()]),
        EntryKind::Directory => {}
        _ => {
            return Err(AppError::UnsupportedImportSource {
                path: dir.display().to_string(),
            });
        }
    }
    crate::filesystem_walk::FilesystemWalker::new()
        .skip_unreadable_subdirectories()
        .walk_keeping_cause(dir)
        .map(|walked| {
            walked
                .into_iter()
                .flat_map(|entry| entry.files.into_iter())
                .filter(|path| source.owns(path))
                .collect()
        })
        .map_err(|failure| source_not_listed(dir, failure))
}

/// The executable that a completed download with no video delivered instead,
/// when executables (plus plain helpers) are all it holds. `None` for an
/// empty source, an ambiguous one, or one that could not be read: those keep
/// the no-video review path. The largest executable is named.
///
/// When archives were extracted, the archive volumes they replaced are not
/// counted: what they held is in `extracted_dir`.
pub(crate) fn unwanted_executable_in_download(
    source: impl Into<ImportSource>,
    extracted_dir: Option<&Path>,
) -> Option<PathBuf> {
    let source = source.into();
    let files = (|| {
        let Some(extracted_dir) = extracted_dir else {
            return find_download_files(&source);
        };
        // The workspace root holds only host bookkeeping dotfiles; what the
        // archives held lives in its output directories.
        let mut files: Vec<PathBuf> = find_download_files(extracted_dir)?
            .into_iter()
            .filter(|path| {
                path.parent() != Some(extracted_dir)
                    || !path
                        .file_name()
                        .and_then(|name| name.to_str())
                        .is_some_and(|name| name.starts_with('.'))
            })
            .collect();
        let replaced = crate::archive_extractor::replaced_archive_sources(extracted_dir)?;
        files.extend(find_download_files(&source)?.into_iter().filter(|path| {
            !path.starts_with(extracted_dir)
                && Disk::process()
                    .canonicalize_blocking(path)
                    .is_ok_and(|path| !replaced.contains(&path))
        }));
        Ok::<_, AppError>(files)
    })()
    .ok()?;
    match scryer_domain::classify_no_video_download(files.iter().map(PathBuf::as_path)) {
        scryer_domain::NoVideoDownloadContents::UnwantedExecutables(executables) => {
            let executables: Vec<PathBuf> =
                executables.into_iter().map(Path::to_path_buf).collect();
            pick_largest_file(&executables).ok()
        }
        scryer_domain::NoVideoDownloadContents::Empty
        | scryer_domain::NoVideoDownloadContents::Other => None,
    }
}

/// The import and download status text for a download that delivered an
/// executable instead of video.
pub(crate) fn unwanted_executable_message(executable: &Path) -> String {
    let name = executable
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| executable.display().to_string());
    format!("unwanted executable '{name}' — no video files")
}

/// The release-name claims a completed download makes about its own identity,
/// most authoritative first: the client-reported release name when the client
/// exposes one, else the stems of its video files — non-sample files largest
/// first (sample-only downloads fall back to every video, largest first). Never
/// the downloader display label or the destination folder. Shared by the
/// completion-time re-resolution and the identity proof so they cannot drift.
pub(crate) fn completed_download_release_claims(completed: &CompletedDownload) -> Vec<String> {
    if let Some(release_name) = completed
        .release_name
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        return vec![release_name.to_string()];
    }
    let source = ImportSource::of(completed);
    let mut video_files = find_video_files(&source, true).unwrap_or_default();
    if video_files.is_empty() {
        video_files = find_video_files(&source, false).unwrap_or_default();
    }
    video_files.sort_by_cached_key(|file| std::cmp::Reverse(followed_len_or_zero(file)));
    let mut claims = Vec::new();
    for stem in video_files.iter().filter_map(|file| {
        file.file_stem()
            .and_then(|name| name.to_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
    }) {
        if !claims.contains(&stem) {
            claims.push(stem);
        }
    }
    claims
}

pub(crate) fn pick_largest_file(files: &[PathBuf]) -> AppResult<PathBuf> {
    files
        .iter()
        .max_by_key(|f| followed_len_or_zero(f))
        .cloned()
        .ok_or_else(|| AppError::Repository("no files to pick from".to_string()))
}
fn parsed_release_from_file_stem(path: &Path) -> ParsedReleaseMetadata {
    let fallback = path
        .file_name()
        .map_or_default(|value| value.to_string_lossy().into_owned());
    let stem = path
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or(fallback);
    normalize_release_title_signal(parse_release_metadata(stem.as_str()))
}
fn parsed_release_from_folder_name(path: &Path) -> Option<ParsedReleaseMetadata> {
    path.file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .map(|value| parse_release_metadata(value.as_str()))
        .map(normalize_release_title_signal)
}
fn parsed_release_from_parent_folder(path: &Path) -> Option<ParsedReleaseMetadata> {
    path.parent().and_then(parsed_release_from_folder_name)
}

fn parsed_usable_release_from_parent_folder(path: &Path) -> Option<ParsedReleaseMetadata> {
    parsed_release_from_parent_folder(path).filter(has_usable_release_title_signal)
}

fn parsed_usable_release_from_file_stem(path: &Path) -> Option<ParsedReleaseMetadata> {
    let fallback = path
        .file_name()
        .map_or_default(|value| value.to_string_lossy().into_owned());
    let stem = path
        .file_stem()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or(fallback);
    parse_usable_release_title(stem.as_str())
}

// An extensionless file has no name to say it is video, so its header is
// probed instead. Keep small samples and sidecars out of that probe while
// leaving known video files (including legitimate short specials) untouched.
const OPAQUE_VIDEO_PROBE_MIN_BYTES: u64 = 16 * 1024 * 1024;

/// Whether `path` is an opaque file worth a content probe: no extension, and
/// at least [`OPAQUE_VIDEO_PROBE_MIN_BYTES`] long. A file with any extension is
/// never probed.
fn opaque_video_probe_applies(path: &Path, len: u64) -> bool {
    path.extension().is_none() && len >= OPAQUE_VIDEO_PROBE_MIN_BYTES
}

/// Bounded content probe of `path`: the video facts when it is a valid video
/// (or, with `disc_image`, any analyzable disc image), `Ok(None)` when its
/// content is not video, and a coded refusal when it could not be read or
/// lies where it cannot be probed. `named` is what the refusal calls the
/// file. Blocking; it never renices the calling thread.
fn probe_video_content(
    path: &Path,
    disc_image: bool,
    named: &Path,
) -> AppResult<Option<ManualImportVideoFacts>> {
    #[cfg(feature = "runtime-media-analysis")]
    {
        let started = std::time::Instant::now();
        let options = mediaprobe::ProbeOptions::new();
        let (disc, options) = if disc_image {
            (Some(Default::default()), options)
        } else {
            (None, options.with_depth(mediaprobe::ProbeDepth::Identify))
        };
        let result = crate::media::probe::probe_blocking(
            path,
            disc,
            &options,
            crate::media::probe::ChangeCheck::Here,
        )?;
        crate::media::metrics::record_probe(
            crate::media::metrics::ProbeOperation::Discovery,
            started.elapsed(),
            result.as_ref().ok().map(|details| &details.report),
        );
        match result {
            Ok(details)
                if disc_image || details.is_playable_video() =>
            {
                use crate::media::analysis_summary as summary;
                let video = details.selected_video();
                let (video_width, video_height) = video
                    .map_or_default(scryer_media_types::StreamDetail::picture_size);
                Ok(Some(ManualImportVideoFacts {
                    video_codec: video
                        .and_then(|video| video.codec.as_ref())
                        .map(|codec| codec.as_str().to_owned()),
                    audio_codec: details
                        .primary_audio()
                        .and_then(|audio| audio.codec.as_ref())
                        .map(|codec| codec.as_str().to_owned()),
                    video_width,
                    video_height,
                    duration_seconds: summary::duration_seconds(&details),
                    container_format: details.container_format,
                    disc: details.disc,
                    report: details.report,
                }))
            }
            Ok(_)
            | Err(mediaprobe::ProbeError::Malformed(_))
            | Err(mediaprobe::ProbeError::Unsupported(_)) => Ok(None),
            Err(error) => Err(AppError::validation_refused(
                crate::ImportReason::ManualImportFileUnavailable,
                format!(
                    "manual import file is not accessible: {} ({})",
                    named.display(),
                    error.message()
                ),
            )),
        }
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (path, disc_image, named);
        Ok(None)
    }
}

/// The content-probe proof for an opaque regular file whose header identifies
/// a video container; `None` for a file with an extension, one too small to
/// probe, or content that is not video.
fn content_qualify_opaque_video(path: &Path) -> Option<ContentQualifiedVideo> {
    let PathReading::Known {
        kind: EntryKind::File,
        len: Some(len),
        ..
    } = Disk::process().follow_blocking(path)
    else {
        return None;
    };
    if !opaque_video_probe_applies(path, len) {
        return None;
    }
    match probe_video_content(path, false, path) {
        Ok(facts) => facts.as_ref().map(ContentQualifiedVideo::from_video_facts),
        Err(error) => {
            tracing::debug!(
                path = %path.display(),
                %error,
                "extensionless file could not be content-probed; not treated as video"
            );
            None
        }
    }
}

/// Proof that a content probe qualified an extensionless source as video.
/// Discovery ([`discover_video_files`]) and the manual import executor's
/// re-qualification build one from the probe's video facts; it carries the
/// source through the import checks and names the destination by container.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct ContentQualifiedVideo {
    /// Destination extension for the probed container, when it maps to one.
    container_extension: Option<&'static str>,
}

impl ContentQualifiedVideo {
    pub(crate) fn from_video_facts(facts: &ManualImportVideoFacts) -> Self {
        let container_extension = facts
            .container_format
            .as_deref()
            .and_then(scryer_media_types::formats::preferred_video_extension_for_container);
        Self {
            container_extension,
        }
    }
}

/// Destination extension for an imported video: the source's own known video
/// extension, else the content-qualified container's, else `mkv`.
pub(crate) fn import_video_destination_extension(
    source_video: &Path,
    content_qualified: Option<ContentQualifiedVideo>,
) -> &'static str {
    scryer_domain::canonical_video_extension(source_video)
        .or_else(|| content_qualified.and_then(|video| video.container_extension))
        .unwrap_or("mkv")
}

#[cfg(all(test, unit_test_group = "2"))]
mod media_registry_discovery_tests {
    use super::*;

    #[test]
    fn every_standalone_extension_survives_discovery_and_destination_naming() {
        let dir = tempfile::tempdir().unwrap();
        for entry in scryer_media_types::formats::MEDIA_FORMATS {
            let name = format!("Fixture.Payload.{}_", entry.extension.to_ascii_uppercase());
            std::fs::write(dir.path().join(name), b"fixture").unwrap();
        }
        std::fs::write(dir.path().join("Fixture.Payload.wtv.exe"), b"MZfixture").unwrap();
        let files = discover_video_files(dir.path(), false).unwrap();
        assert_eq!(
            files.len(),
            scryer_media_types::formats::standalone_video_extensions().count()
        );
        for entry in scryer_media_types::formats::MEDIA_FORMATS {
            let path = dir.path().join(format!(
                "Fixture.Payload.{}_",
                entry.extension.to_ascii_uppercase()
            ));
            // Probe-only suffixes and disc companions are never import candidates.
            assert_eq!(
                files.iter().any(|file| file.path() == path),
                scryer_media_types::formats::is_standalone_video_format(entry),
                "{}",
                entry.extension
            );
            if scryer_media_types::formats::is_standalone_video_format(entry) {
                assert_eq!(
                    import_video_destination_extension(&path, None),
                    entry.extension
                );
            }
        }
    }
}

/// A video file an import is about to process, plus the name parsing should
/// read for it.
///
/// `physical` is the only path that ever reaches the filesystem: every fs,
/// artifact, move and cleanup call takes [`ImportVideoFile::path`]. A
/// `logical_name` is set only when the download client reported the name the
/// file was posted with, or srrdb recovered the original scene filename for an
/// obfuscated member. It exists purely so title matching, episode identity,
/// pack planning and the movie fallback have something to parse. The file on
/// disk is never renamed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImportVideoFile {
    pub(crate) physical: PathBuf,
    pub(crate) logical_name: Option<String>,
    pub(crate) disc_selection: Option<scryer_media_types::DiscSelection>,
    pub(crate) content_qualified: Option<ContentQualifiedVideo>,
    /// The file is one Scryer made in its own scratch, not the download's: it
    /// is always moved into the library, whatever the import mode.
    pub(crate) working_file: bool,
}

impl ImportVideoFile {
    /// A file with no recovered name: parsing reads the physical name, which is
    /// what every import did before filename recovery existed.
    pub(crate) fn physical(physical: PathBuf) -> Self {
        Self {
            physical,
            logical_name: None,
            disc_selection: None,
            content_qualified: None,
            working_file: false,
        }
    }

    /// A file Scryer made in its own scratch, parsed as `logical_name`.
    pub(crate) fn working_file(physical: PathBuf, logical_name: Option<String>) -> Self {
        Self {
            logical_name,
            working_file: true,
            ..Self::physical(physical)
        }
    }

    pub(crate) fn with_disc_selection(
        mut self,
        selection: Option<scryer_media_types::DiscSelection>,
    ) -> Self {
        self.disc_selection = selection;
        self
    }

    pub(crate) fn with_content_qualified(
        mut self,
        content_qualified: Option<ContentQualifiedVideo>,
    ) -> Self {
        self.content_qualified = content_qualified;
        self
    }

    /// The path on disk. Every filesystem, artifact, move and cleanup call uses
    /// this and nothing else.
    pub(crate) fn path(&self) -> &Path {
        &self.physical
    }

    /// The file name parsing should read: the recovered original name when
    /// there is one, else the physical file name.
    pub(crate) fn parse_name(&self) -> Cow<'_, str> {
        match self.logical_name.as_deref() {
            Some(logical_name) => Cow::Borrowed(logical_name),
            None => self.physical.file_name().map_or_else(
                || Cow::Borrowed(""),
                |name| match name.to_str() {
                    Some(name) => Cow::Borrowed(name),
                    None => Cow::Owned(name.to_string_lossy().into_owned()),
                },
            ),
        }
    }

    /// A parse-only path: the physical parent carrying [`Self::parse_name`].
    ///
    /// This exists so the existing `&Path` stem and parent-folder helpers keep
    /// working unchanged. It must never be handed to the filesystem; use
    /// [`Self::path`] for that.
    pub(crate) fn parse_path(&self) -> Cow<'_, Path> {
        if self.logical_name.is_none() {
            return Cow::Borrowed(self.physical.as_path());
        }
        let parse_name = self.parse_name();
        let parse_name: &str = &parse_name;
        Cow::Owned(match self.physical.parent() {
            Some(parent) => parent.join(parse_name),
            None => PathBuf::from(parse_name),
        })
    }
}

/// Give each file the client wrote under a different name than it was posted
/// with (Weaver shortens a name past 240 bytes, for one) its posted name to
/// parse. Only a file directly named by the report and inside the download's
/// folder takes one; a path separator in the posted name is never followed.
fn apply_posted_file_names(
    completed: &CompletedDownload,
    posted_file_names: &[PostedFileName],
    files: &mut [ImportVideoFile],
) {
    if posted_file_names.is_empty() {
        return;
    }
    let dest_dir = Path::new(&completed.dest_dir);
    for file in files.iter_mut() {
        if !file.physical.starts_with(dest_dir) {
            continue;
        }
        let Some(name) = file.physical.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        let Some(posted) = posted_file_names.iter().find(|posted| posted.name == name) else {
            continue;
        };
        let posted_name = posted.posted_name.trim().replace(['/', '\\'], "_");
        if posted_name.is_empty() || posted_name == name {
            continue;
        }
        tracing::debug!(
            physical_name = %file.physical.display(),
            logical_name = %posted_name,
            "parsing the name the download client reported this file was posted with"
        );
        file.logical_name = Some(posted_name);
    }
}

use crate::grabbed_file_names::{file_name_looks_cut, match_cut_file_names};

/// The grab's own long file names, matched back to the files whose names
/// look cut. Only a name the file's own name is the start of is taken, so a
/// file the client renamed keeps the name it was given.
async fn posted_names_from_grab(
    app: &AppUseCase,
    completed: &CompletedDownload,
    cut_files: &[(&Path, String)],
) -> Vec<PostedFileName> {
    let locator = crate::ClientJobLocator::new(
        Some(&completed.client_id),
        &completed.client_type,
        &completed.download_client_item_id,
    );
    let grabbed = app
        .services
        .workflow
        .download_submissions
        .grabbed_file_names(&locator)
        .await
        .unwrap_or_else(|error| {
            tracing::debug!(
                error = %error,
                download_client_item_id = %completed.download_client_item_id,
                "could not read the grab's file names; parsing the names on disk"
            );
            Vec::new()
        });
    if grabbed.is_empty() {
        return Vec::new();
    }
    let mut on_disk = Vec::with_capacity(cut_files.len());
    for (path, name) in cut_files {
        if let Some(len) = Disk::process().follow(*path).await.size() {
            on_disk.push((name.clone(), len));
        }
    }
    match_cut_file_names(&grabbed, &on_disk)
}

/// srrdb filename recovery for one `run_import` call.
///
/// Everything about it is per-import and in memory: the admin setting is read
/// at most once, results are memoized by physical path so the titleless probe
/// and the final file list never look the same file up twice, and the first
/// outage-class failure trips the breaker for the rest of this import. A retry
/// starts from scratch.
#[derive(Default)]
struct SrrdbFilenameRecovery {
    /// `None` until the admin setting has been read.
    enabled: Option<bool>,
    /// Physical path to the recovered name, or `None` for a file that was
    /// looked up and produced nothing. Absent means never looked up.
    resolved: HashMap<PathBuf, Option<String>>,
    /// Set by the first timeout, transport failure, 429 or 5xx.
    tripped: bool,
    /// The client's posted names for this download, once asked for.
    posted_file_names: Option<Vec<PostedFileName>>,
}

impl SrrdbFilenameRecovery {
    /// Whether this file has to be hashed and looked up.
    ///
    /// Two things must both hold. The file must carry no usable title signal
    /// in its own stem: a member that already names itself needs no help, and
    /// asking would be a third-party request for nothing. And the caller must
    /// say this file needs a name *of its own* — `needs_own_name` — because a
    /// well-named parent folder or release name identifies the title and
    /// season but never says which member is which episode. The caller owns
    /// that judgement; see the two `enrich` call sites in
    /// `resolve_completed_import_target`.
    fn is_candidate(path: &Path, needs_own_name: bool) -> bool {
        if !needs_own_name {
            return false;
        }
        if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("strm"))
        {
            return false;
        }
        parsed_usable_release_from_file_stem(path).is_none()
    }

    /// The names this download's files were posted with: the ones the
    /// completed download already carries, else, when a file name looks cut,
    /// the client's answer, else the grab's own long names matched back to the
    /// cut files. Asked for at most once per import. A failure reads as no
    /// names, which is what the import did before either source existed.
    ///
    /// TODO(2026-11-17): once Weaver's history reads carry `postedFileNames`,
    /// read Weaver's names from `completed` alone and drop its second request.
    async fn posted_file_names<'a>(
        &'a mut self,
        app: &AppUseCase,
        completed: &'a CompletedDownload,
        files: &[ImportVideoFile],
    ) -> &'a [PostedFileName] {
        if !completed.posted_file_names.is_empty() {
            return &completed.posted_file_names;
        }
        if self.posted_file_names.is_none() {
            let dest_dir = Path::new(&completed.dest_dir);
            let cut_files: Vec<(&Path, String)> = files
                .iter()
                .filter(|file| file.physical.starts_with(dest_dir))
                .filter_map(|file| {
                    let name = file.physical.file_name()?.to_str()?;
                    file_name_looks_cut(name).then(|| (file.physical.as_path(), name.to_string()))
                })
                .collect();
            if cut_files.is_empty() {
                return &[];
            }
            let mut names = app
                .services
                .integrations
                .download_client
                .posted_file_names_for_source(
                    &completed.client_id,
                    &completed.client_type,
                    &completed.download_client_item_id,
                )
                .await
                .unwrap_or_else(|error| {
                    tracing::debug!(
                        error = %error,
                        download_client_item_id = %completed.download_client_item_id,
                        "could not read the posted file names; parsing the names on disk"
                    );
                    Vec::new()
                });
            if names.is_empty() {
                names = posted_names_from_grab(app, completed, &cut_files).await;
            }
            self.posted_file_names = Some(names);
        }
        self.posted_file_names.as_deref().unwrap_or_default()
    }

    /// Pair each physical video file with the name parsing should read.
    ///
    /// `needs_own_name` is the caller's judgement that these files have to
    /// identify themselves individually; see [`Self::is_candidate`]. Names
    /// already memoized by an earlier pass are reapplied either way, so a file
    /// recovered by the titleless probe keeps its name here for free.
    ///
    /// Every failure of any kind yields a file with no recovered name, which is
    /// byte for byte what this import would have done with the feature off.
    async fn enrich(
        &mut self,
        app: &AppUseCase,
        completed: &CompletedDownload,
        mut files: Vec<ImportVideoFile>,
        needs_own_name: bool,
    ) -> Vec<ImportVideoFile> {
        let posted_file_names = self.posted_file_names(app, completed, &files).await;
        apply_posted_file_names(completed, posted_file_names, &mut files);

        // The port is absent in every assembly that does not wire the
        // production adapter, which is indistinguishable from the switch being
        // off: no setting read, no hashing, no request.
        let Some(lookup) = app
            .services
            .integrations
            .srrdb_filename_lookup
            .available()
            .cloned()
        else {
            return files;
        };

        let enabled = match self.enabled {
            Some(enabled) => enabled,
            None => {
                let enabled = app.srrdb_filename_recovery_enabled().await.unwrap_or(false);
                self.enabled = Some(enabled);
                enabled
            }
        };
        if !srrdb_lookup_applies(enabled, &completed.client_type) {
            return files;
        }

        for file in &mut files {
            if file.logical_name.is_some() {
                continue;
            }
            if let Some(cached) = self.resolved.get(&file.physical) {
                file.logical_name = cached.clone();
                continue;
            }
            if !Self::is_candidate(&file.physical, needs_own_name) {
                continue;
            }
            if self.tripped {
                tracing::debug!(
                    file = %file.physical.display(),
                    "srrdb filename recovery skipped: the lookup is unavailable for this import"
                );
                continue;
            }

            let hash_path = file.physical.clone();
            let hashed = tokio::task::spawn_blocking(move || crc32_iso_hdlc_of_file(&hash_path))
                .await
                .map_err(|error| error.to_string())
                .and_then(|result| result.map_err(|error| error.to_string()));
            let (crc, size_bytes) = match hashed {
                Ok(hashed) => hashed,
                Err(error) => {
                    tracing::debug!(
                        file = %file.physical.display(),
                        error = %error,
                        "srrdb filename recovery skipped: could not checksum the file"
                    );
                    self.resolved.insert(file.physical.clone(), None);
                    continue;
                }
            };
            let crc32_hex = format!("{crc:08X}");

            match lookup.recover_filename(&crc32_hex, size_bytes).await {
                Err(_) => {
                    self.tripped = true;
                    tracing::debug!(
                        file = %file.physical.display(),
                        crc32_hex,
                        "srrdb filename recovery unavailable; skipping the rest of this import"
                    );
                }
                Ok(None) => {
                    tracing::debug!(
                        file = %file.physical.display(),
                        crc32_hex,
                        size_bytes,
                        "srrdb had no unambiguous original filename for this file"
                    );
                    self.resolved.insert(file.physical.clone(), None);
                }
                Ok(Some(recovered)) => {
                    tracing::info!(
                        physical_name = %file.physical.display(),
                        logical_name = %recovered,
                        crc32_hex,
                        size_bytes,
                        "recovered the original filename for an obfuscated import file"
                    );
                    self.resolved
                        .insert(file.physical.clone(), Some(recovered.clone()));
                    file.logical_name = Some(recovered);
                }
            }
        }

        files
    }
}

/// The largest file by on-disk size, which is the release claim when nothing
/// else names the download.
fn pick_largest_import_video_file(files: &[ImportVideoFile]) -> AppResult<ImportVideoFile> {
    files
        .iter()
        .max_by_key(|file| Disk::process().follow_blocking(file.path()).size().unwrap_or(0))
        .cloned()
        .ok_or_else(|| AppError::Repository("no files to pick from".to_string()))
}

fn title_evidence_candidates_from_video_files(
    video_files: &[ImportVideoFile],
) -> Vec<ParsedReleaseMetadata> {
    let mut candidates = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for video_file in video_files {
        let video_file = video_file.parse_path();
        let video_file = video_file.as_ref();
        let candidate = parsed_usable_release_from_file_stem(video_file)
            .or_else(|| parsed_usable_release_from_parent_folder(video_file));

        if let Some(candidate) = candidate {
            let key = candidate.raw_title.to_ascii_uppercase();
            if seen.insert(key) {
                candidates.push(candidate);
            }
        }
    }

    candidates
}
