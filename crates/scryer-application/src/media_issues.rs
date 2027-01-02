//! Bad-file reports: a reporter says a library file is bad, request rules or
//! an operator decide, and a confirmed report marks the file bad on the
//! title's blocklist. Reports are kept as audit records.

use scryer_domain::{
    BlocklistContentIdentity, Library, LibraryPermission, MediaIssue, MediaIssueEventData,
    MediaIssueExecutionStatus, MediaIssueReason, MediaIssueRemediation, MediaIssueStatus,
    MediaIssueUnmarkRoute, MediaRequest, MediaRequestStatus, Title, User,
};
use scryer_rules::request::Observation;

use crate::disk::Disk;
use crate::location::resolution::MediaFileSnapshot;
use crate::recycle_bin::MediaIssueRemovalReceipt;
use crate::{AppError, AppResult, AppUseCase, NewMediaIssue, TitleMediaFile, UnmarkedMediaIssue};

#[derive(Clone, Debug)]
pub struct SubmitMediaIssueInput {
    pub media_file_id: String,
    pub reason: MediaIssueReason,
    pub details: Option<String>,
    pub remediation: MediaIssueRemediation,
}

/// The recycle preview a title manager confirmed for a file they mark bad
/// and delete themselves.
#[derive(Clone, Debug)]
pub struct MediaFileRecycleConfirmation {
    pub preview_fingerprint: String,
    pub recycle_both_names: bool,
}

pub const MAX_MEDIA_ISSUE_DETAILS_LENGTH: usize = 4096;

/// The refusal fact naming the title blocklist entry a restored file matches.
pub const BAD_FILE_ENTRY_ID_FACT: &str = "blocklistEntryId";

/// The recycle-bin reason of a download copy recycled with a reported file.
pub(crate) const MEDIA_ISSUE_DOWNLOAD_COPY_RECYCLE_REASON: &str = "media_issue_download_copy";

/// Joins the reported file's preview fingerprint and the version of the
/// download copy the same confirmation also recycles.
const DOWNLOAD_COPY_FINGERPRINT_SEPARATOR: &str = "|download:";

/// Joins the reported file's preview fingerprint and the version of the
/// download copy that is the reported file's other hard-linked name.
const LINKED_COPY_FINGERPRINT_SEPARATOR: &str = "|linked:";

/// Ends a fingerprint confirmed while the recycle bin was turned off, so the
/// removal it confirms is permanent.
const PERMANENT_FINGERPRINT_SUFFIX: &str = "|permanent";

/// A copy of a reported file's content left in the download folder it was
/// imported from.
#[derive(Clone, Debug)]
pub(crate) struct MediaIssueDownloadCopy {
    pub(crate) path: std::path::PathBuf,
    /// The download folder the import recorded; the copy lies inside it.
    pub(crate) download_dir: std::path::PathBuf,
    pub(crate) version: String,
    /// Whether the copy is the other name of the file it was checked
    /// against, rather than a separate file.
    pub(crate) linked: bool,
}

/// The download copy a confirmed recycle fingerprint also names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ConfirmedDownloadCopy<'a> {
    pub(crate) version: &'a str,
    /// The copy is the reported file's other hard-linked name.
    pub(crate) linked: bool,
}

impl ConfirmedDownloadCopy<'_> {
    /// Whether `copy`, found now, is still the copy this confirmation named,
    /// as the disk service holds a stored version. A linked copy's change
    /// time moves when its other name is recycled, so it is held by length
    /// and modification time alone; an unlinked copy is held whole where its
    /// numbers say one file. File numbers that moved never refuse.
    pub(crate) fn still_names(&self, copy: &MediaIssueDownloadCopy) -> bool {
        if self.linked {
            copy.linked && Disk::process().version_fits(&copy.version, self.version)
        } else {
            !copy.linked && Disk::process().version_holds(&copy.version, self.version)
        }
    }

    /// [`Self::still_names`] once the reported file was deleted outright. A
    /// linked copy has one name left by then, found as a separate file.
    pub(crate) fn is_last_name(&self, copy: &MediaIssueDownloadCopy) -> bool {
        if self.linked {
            !copy.linked && Disk::process().version_fits(&copy.version, self.version)
        } else {
            self.still_names(copy)
        }
    }
}

/// Whether a confirmed removal fingerprint confirms a permanent delete.
pub(crate) fn media_issue_fingerprint_is_permanent(fingerprint: &str) -> bool {
    fingerprint.ends_with(PERMANENT_FINGERPRINT_SUFFIX)
}

/// The reported file's part of a confirmed recycle fingerprint, and the
/// download copy it also confirmed, if any.
pub(crate) fn split_media_issue_recycle_fingerprint(
    fingerprint: &str,
) -> (&str, Option<ConfirmedDownloadCopy<'_>>) {
    let fingerprint = fingerprint
        .strip_suffix(PERMANENT_FINGERPRINT_SUFFIX)
        .unwrap_or(fingerprint);
    if let Some((file, version)) = fingerprint.split_once(LINKED_COPY_FINGERPRINT_SEPARATOR) {
        return (
            file,
            Some(ConfirmedDownloadCopy {
                version,
                linked: true,
            }),
        );
    }
    match fingerprint.split_once(DOWNLOAD_COPY_FINGERPRINT_SEPARATOR) {
        Some((file, version)) => (
            file,
            Some(ConfirmedDownloadCopy {
                version,
                linked: false,
            }),
        ),
        None => (fingerprint, None),
    }
}

/// Refuse a confirmation whose choice about a hard-linked download copy does
/// not match its preview: a linked pair is recycled only when the operator
/// chose to recycle both names, and that choice without a linked pair in the
/// preview is stale.
pub(crate) fn require_linked_copy_choice(
    confirmed: Option<ConfirmedDownloadCopy<'_>>,
    recycle_both_names: bool,
) -> AppResult<()> {
    match (
        confirmed.is_some_and(|copy| copy.linked),
        recycle_both_names,
    ) {
        (true, false) => Err(AppError::validation_refused(
            crate::MediaReason::RecycleHardlinkedDownloadCopy,
            "the reported file is hard-linked to its download copy; delete both names or cancel",
        )),
        (false, true) => Err(AppError::validation_refused(
            crate::delete_refusal::DeleteRefusal::PreviewStale,
            "the recycle preview no longer shows a hard-linked download copy",
        )),
        _ => Ok(()),
    }
}

/// What an operator confirms before a reported file is deleted.
#[derive(Clone, Debug)]
pub struct MediaIssueRecyclePreview {
    pub preview: crate::DeletePreview,
    /// [`crate::MediaReason::RecycleHardlinkedDownloadCopy`] when
    /// the reported file's only other name is its download copy, so
    /// both names go or neither does.
    pub hard_link_reason: Option<crate::MediaReason>,
    /// The recycle bin is turned off, so the files are deleted for good.
    pub permanent: bool,
}

/// The recorded source path inside its download folder. A relative path that
/// is absolute or climbs out of the folder names nothing.
fn download_copy_path(
    download_dir: &std::path::Path,
    relative_path: &str,
) -> Option<std::path::PathBuf> {
    let relative = crate::stored_paths::stored_path_to_path_buf(relative_path);
    let normal = relative
        .components()
        .all(|part| matches!(part, std::path::Component::Normal(_)));
    (normal && relative.components().next().is_some() && download_dir.is_absolute())
        .then(|| download_dir.join(relative))
}

/// The most of the reporter's requests for one title the relationship fact
/// reads. A title is created by a handful of requests at most.
const REPORTER_REQUEST_LIMIT: usize = 100;

/// Refuse a report whose details are too long, or an `Other` report without
/// details.
pub fn validate_media_issue_details(
    reason: MediaIssueReason,
    details: Option<&str>,
) -> AppResult<()> {
    let details = details.map(str::trim).filter(|details| !details.is_empty());
    if details.is_some_and(|details| details.chars().count() > MAX_MEDIA_ISSUE_DETAILS_LENGTH) {
        return Err(AppError::validation_refused(
            crate::MediaReason::DetailsTooLong,
            "media issue details exceed the 4096-character limit",
        ));
    }
    if reason == MediaIssueReason::Other && details.is_none() {
        return Err(AppError::validation_refused(
            crate::MediaReason::ReasonRequiresDetails,
            "describe the problem when the reason is other",
        ));
    }
    Ok(())
}

/// Parse a report reason sent as text, such as a rule test sample.
pub fn parse_media_issue_reason(value: &str) -> AppResult<MediaIssueReason> {
    MediaIssueReason::parse(value.trim()).ok_or_else(|| {
        AppError::validation_refused(
            crate::MediaReason::ReasonUnknown,
            format!("unknown media issue reason {value:?}"),
        )
    })
}

pub(crate) fn media_issue_event_data(issue: &MediaIssue) -> MediaIssueEventData {
    MediaIssueEventData {
        issue_id: issue.id.clone(),
        library_id: issue.library_id.clone(),
        title_id: issue.title_id.clone(),
        media_file_id: issue.media_file_id.clone(),
        remediation: issue.remediation.as_str().to_string(),
        status: issue.status.as_str().to_string(),
        execution_status: issue.execution_status.as_str().to_string(),
        reason: Some(issue.reason.as_str().to_string()),
    }
}

/// Where the reported file came from, as the report rule section shows it.
pub(crate) fn media_issue_provenance(file: &TitleMediaFile) -> &'static str {
    if release_block_for_file(file, "").is_some() {
        "grabbed"
    } else {
        // Old imports, adopted downloads and scanned rows do not all record
        // their origin reliably.
        "unknown"
    }
}

/// The grab the file came from, as a blocklist entry, when it is known.
fn release_block_for_file(file: &TitleMediaFile, reason: &str) -> Option<crate::NewBlocklistEntry> {
    file.release_listing_json
        .as_deref()
        .and_then(crate::release_listing_view)
        .and(file.grabbed_release_title.as_ref())
        .filter(|name| !name.trim().is_empty())
        .map(|name| crate::NewBlocklistEntry {
            title_id: file.title_id.clone(),
            release_name: name.clone(),
            indexer_id: file.indexer_source.clone().unwrap_or_default(),
            info_hash: file.release_hash.clone(),
            reason: Some(reason.to_owned()),
        })
}

pub(crate) fn content_identity(
    proof: &scryer_domain::ImportContentProof,
) -> BlocklistContentIdentity {
    BlocklistContentIdentity {
        scheme: crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME.to_string(),
        size_bytes: proof.size_bytes,
        sample_bytes: proof.sample_bytes,
        sample_blake3: proof.sample_blake3.clone(),
    }
}

pub(crate) fn content_matches_proof(
    content: &BlocklistContentIdentity,
    proof: &scryer_domain::ImportContentProof,
) -> bool {
    content.scheme == crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME
        && content.size_bytes == proof.size_bytes
        && content.sample_bytes == proof.sample_bytes
        && content.sample_blake3 == proof.sample_blake3
}

/// What the disk service said of a file held to a report's stored content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReportedContent {
    /// The file holds the reported content.
    Held,
    /// The file holds other content, the report's content is of a form the
    /// disk service does not take, or the file moved while it was read.
    NotHeld,
}

/// Holds the file at `path` to the content a report stored, through the
/// disk service: a live sample of the file, taken through one open handle
/// that is read again after the windows so a file that moved in between is
/// not taken for the content, against the stored sample. Only the stored
/// form [`crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME`] can be held to;
/// any other is never the content. A file that cannot be read is an error.
/// Probes: one open, two stats of the handle and the two sampled windows; at
/// either verification depth, since the report stores a sample and no
/// whole-file hash.
pub(crate) async fn reported_content_at(
    path: &std::path::Path,
    content: &BlocklistContentIdentity,
) -> AppResult<ReportedContent> {
    if content.scheme != crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME {
        return Ok(ReportedContent::NotHeld);
    }
    let sample = crate::disk::ContentSample {
        size_bytes: content.size_bytes,
        sample_bytes: content.sample_bytes,
        sample_blake3: content.sample_blake3.clone(),
    };
    let path = path.to_path_buf();
    let check = tokio::task::spawn_blocking(move || {
        Disk::process()
            .check_sample_or_error_blocking(&path, &sample)
            .map_err(|error| crate::fs_integrity::import_io_failure(&error, error.to_string()))
    })
    .await
    .map_err(|error| AppError::Repository(format!("content check failed to join: {error}")))??;
    Ok(match check {
        crate::disk::Check::Same => ReportedContent::Held,
        _ => ReportedContent::NotHeld,
    })
}

/// The first of `contents`, stored bad-file content, that the file at `path`
/// holds, through the disk service: one live sample of the file, taken as
/// [`reported_content_at`] takes it, held to each stored sample. Stored
/// forms other than [`crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME`] are
/// never held, and a file that moved while it was read holds none. A file
/// that cannot be read is an error. Probes: one open, two stats of the
/// handle and the two sampled windows, for all of them together.
pub(crate) async fn reported_content_among(
    path: &std::path::Path,
    contents: &[&BlocklistContentIdentity],
) -> AppResult<Option<usize>> {
    let (indexes, samples): (Vec<usize>, Vec<crate::disk::ContentSample>) = contents
        .iter()
        .enumerate()
        .filter(|(_, content)| content.scheme == crate::fs_integrity::IMPORT_CONTENT_PROOF_SCHEME)
        .map(|(index, content)| {
            (
                index,
                crate::disk::ContentSample {
                    size_bytes: content.size_bytes,
                    sample_bytes: content.sample_bytes,
                    sample_blake3: content.sample_blake3.clone(),
                },
            )
        })
        .unzip();
    if samples.is_empty() {
        return Ok(None);
    }
    let path = path.to_path_buf();
    let held = tokio::task::spawn_blocking(move || {
        Disk::process()
            .held_sample_or_error_blocking(&path, &samples)
            .map_err(|error| crate::fs_integrity::import_io_failure(&error, error.to_string()))
    })
    .await
    .map_err(|error| AppError::Repository(format!("content check failed to join: {error}")))??;
    Ok(match held {
        crate::disk::HeldSample::At(at) => Some(indexes[at]),
        crate::disk::HeldSample::None | crate::disk::HeldSample::Changed => None,
    })
}

/// Whether the reporter asked for the media the reported file holds: an
/// approved request of theirs created the title and, for a series, covered
/// the affected episodes' seasons or the affected special movie.
pub(crate) async fn reporter_requested_affected_media(
    app: &AppUseCase,
    actor: &User,
    title: &Title,
    affected_episode_ids: &[String],
    series_movie_link_ids: &[String],
) -> Observation<bool> {
    let requests = app
        .services
        .catalog
        .media_requests
        .list(crate::MediaRequestQuery {
            library_ids: Some(vec![title.library_id.clone()]),
            status: Some(MediaRequestStatus::Approved),
            requester_user_id: Some(actor.id.clone()),
            created_title_id: Some(title.id.clone()),
            limit: Some(REPORTER_REQUEST_LIMIT + 1),
            ..Default::default()
        })
        .await;
    let requests = match requests {
        Ok(requests) => requests,
        Err(_) => return Observation::unknown("media_request_scope_lookup_failed"),
    };

    let truncated = requests.len() > REPORTER_REQUEST_LIMIT;
    let eligible = requests
        .iter()
        .filter(|request| approved_reporter_request(request, actor, title))
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return if truncated {
            Observation::unknown("media_request_scope_lookup_incomplete")
        } else {
            Observation::known(false)
        };
    }
    if !crate::facet_definition(&title.facet).has_episodes {
        return Observation::known(true);
    }
    if affected_episode_ids.is_empty() && series_movie_link_ids.is_empty() {
        return Observation::unknown("affected_media_scope_missing");
    }
    if affected_episode_ids.len() > 500 || series_movie_link_ids.len() > 1 {
        return Observation::unknown("affected_media_scope_too_large");
    }
    let affected_seasons = if affected_episode_ids.is_empty() {
        Vec::new()
    } else {
        let episodes = match app
            .services
            .catalog
            .shows
            .get_episodes_by_ids(affected_episode_ids)
            .await
        {
            Ok(episodes) => episodes,
            Err(_) => return Observation::unknown("affected_episode_lookup_failed"),
        };
        if episodes.len() != affected_episode_ids.len()
            || episodes.iter().any(|episode| episode.title_id != title.id)
        {
            return Observation::unknown("affected_episode_lookup_incomplete");
        }
        let Some(seasons) = episodes
            .iter()
            .map(|episode| episode.season_number.as_deref()?.parse().ok())
            .collect::<Option<Vec<i32>>>()
        else {
            return Observation::unknown("affected_episode_season_unknown");
        };
        seasons
    };
    let series_movie_ids = match series_movie_link_ids.first() {
        None => None,
        Some(id) => {
            let Ok(Some(link)) = app
                .services
                .catalog
                .shows
                .get_series_movie_link_by_id(id)
                .await
            else {
                return Observation::unknown("affected_series_movie_scope_unknown");
            };
            if link.series_title_id != title.id {
                return Observation::unknown("affected_series_movie_scope_unknown");
            }
            let movie = link.movie;
            let ids = [
                ("tvdb", movie.tvdb_id),
                ("tmdb", movie.tmdb_id),
                ("imdb", movie.imdb_id),
                ("anidb", movie.anidb_id),
                ("mal", movie.mal_id),
            ]
            .into_iter()
            .filter_map(|(source, value)| {
                value.map(|value| scryer_domain::ExternalId {
                    source: source.to_string(),
                    kind: None,
                    value,
                })
            })
            .collect::<Vec<_>>();
            if ids.is_empty() {
                return Observation::unknown("affected_series_movie_scope_unknown");
            }
            Some(ids)
        }
    };

    let mut uncertain = truncated;
    for request in eligible {
        match request_covers_series_scopes(request, &affected_seasons, series_movie_ids.as_deref())
        {
            Some(true) => return Observation::known(true),
            Some(false) => {}
            None => uncertain = true,
        };
    }
    if uncertain {
        Observation::unknown("persisted_request_scope_incomplete")
    } else {
        Observation::known(false)
    }
}

fn approved_reporter_request(request: &MediaRequest, actor: &User, title: &Title) -> bool {
    // Fulfillment does not change the request's persisted Approved status.
    request.status == MediaRequestStatus::Approved
        && request.library_id == title.library_id
        && request.facet == title.facet
        && request.created_title_id.as_deref() == Some(title.id.as_str())
        && (request.created_by_user_id == actor.id
            || request
                .requesters
                .iter()
                .any(|requester| requester.user_id == actor.id))
}

fn request_covers_series_scopes(
    request: &MediaRequest,
    affected_seasons: &[i32],
    series_movie_ids: Option<&[scryer_domain::ExternalId]>,
) -> Option<bool> {
    match request.requested_monitor_type.as_deref() {
        Some("advanced") => {
            let selection = request.requested_monitor_selection.as_ref()?;
            Some(
                media_issue_request_covers_episode_scopes(affected_seasons, Some(selection))
                    && series_movie_ids.is_none_or(|ids| selection.monitors_series_movie(ids)),
            )
        }
        Some("allepisodes" | "monitored")
            if series_movie_ids.is_none() && affected_seasons.iter().all(|season| *season > 0) =>
        {
            Some(true)
        }
        Some("none" | "unmonitored") => Some(false),
        // Defaults and time-dependent monitoring do not retain a frozen set
        // of episodes. Today's monitoring state cannot stand in for it.
        _ => None,
    }
}

/// Reporting a file takes the access requesting does. Manage Titles holds
/// that access, though the strict Request check leaves it out because a title
/// manager adds titles instead of requesting them.
fn can_report_in_library(
    authorization: &scryer_domain::UserAuthorization,
    library_id: &str,
) -> bool {
    [LibraryPermission::Request, LibraryPermission::ManageTitles]
        .into_iter()
        .any(|permission| {
            crate::authorization::effective_library_permission(
                authorization,
                library_id,
                permission,
            )
        })
}

/// Whether the actor can report a file in any library: one it is granted by
/// name, or any other through its default library access.
fn can_report_in_some_library(authorization: &scryer_domain::UserAuthorization) -> bool {
    crate::authorization::effective_library_access_anywhere(authorization, can_report_in_library)
}

impl AppUseCase {
    /// The file the actor may report, its title, library and episodes.
    ///
    /// A caller who can report in no library is refused access whether or
    /// not the file exists. A caller who can report somewhere is told a file
    /// in a library they cannot report in is not found, the same answer a
    /// missing file gets. Either way the answer never tells an existing file
    /// from a missing one, and the check reads nothing per item.
    async fn resolve_media_issue_target(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<(TitleMediaFile, Title, Library, Vec<String>)> {
        let authorization = self.authorization_for_actor(actor).await?;
        if !can_report_in_some_library(&authorization) {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to this library".to_string(),
            ));
        }
        let not_found =
            || AppError::not_found_reason(crate::MediaReason::FileNotFound, "media file not found");
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(media_file_id.trim())
            .await?
            .ok_or_else(not_found)?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&file.title_id)
            .await?
            // A file whose title is gone answers as a missing file does.
            .ok_or_else(not_found)?;
        if !can_report_in_library(&authorization, &title.library_id) {
            return Err(not_found());
        }
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::RequestRuleReason::SampleLibraryNotFound,
                    "media library not found",
                )
            })?;
        let mut episode_ids = self
            .services
            .library
            .media_files
            .score_evaluation_episode_ids(&file)
            .await?;
        episode_ids.sort_unstable();
        episode_ids.dedup();
        Ok((file, title, library, episode_ids))
    }

    pub async fn submit_media_issue(
        &self,
        actor: &User,
        input: SubmitMediaIssueInput,
    ) -> AppResult<MediaIssue> {
        self.submit_media_issue_confirmed(actor, input, None).await
    }

    /// Report a file bad. A title manager's own mark is their decision, not
    /// a request: no rule runs and nothing waits for review. Marking it bad
    /// applies at once; deleting it needs `confirmation`, the recycle
    /// preview from [`Self::preview_media_file_bad_recycle`], and runs at
    /// once. A pending report someone else made of the same file is decided
    /// with it.
    pub async fn submit_media_issue_confirmed(
        &self,
        actor: &User,
        input: SubmitMediaIssueInput,
        confirmation: Option<MediaFileRecycleConfirmation>,
    ) -> AppResult<MediaIssue> {
        validate_media_issue_details(input.reason, input.details.as_deref())?;
        let details = input
            .details
            .map(|details| details.trim().to_string())
            .filter(|details| !details.is_empty());
        let (file, title, library, episode_ids) = self
            .resolve_media_issue_target(actor, &input.media_file_id)
            .await?;
        let manages = self
            .has_library_permission(actor, &title.library_id, LibraryPermission::ManageTitles)
            .await?;
        if confirmation.is_some() && !manages {
            self.require_library_permission(
                actor,
                &title.library_id,
                LibraryPermission::ManageTitles,
            )
            .await?;
        }
        let own_delete = match (manages, input.remediation, confirmation.as_ref()) {
            (true, MediaIssueRemediation::RecycleAndSearch, None) => {
                return Err(AppError::validation_refused(
                    crate::MediaReason::RecycleConfirmationRequired,
                    "confirm the recycle preview to delete the file",
                ));
            }
            (true, MediaIssueRemediation::RecycleAndSearch, Some(confirmation)) => {
                require_linked_copy_choice(
                    split_media_issue_recycle_fingerprint(&confirmation.preview_fingerprint).1,
                    confirmation.recycle_both_names,
                )?;
                Self::require_media_issue_recyclable()?;
                Some(confirmation)
            }
            _ => None,
        };
        let (file_version, proof) = self.inspect_media_issue_file(&file).await?;
        let provenance = media_issue_provenance(&file);
        let (issue, inserted) = self
            .services
            .workflow
            .blocklist_repo
            .submit_media_issue(&NewMediaIssue {
                library_id: title.library_id.clone(),
                title_id: title.id.clone(),
                media_file_id: file.id.clone(),
                file_path_snapshot: file.file_path.clone(),
                file_version,
                content: content_identity(&proof),
                reporter_user_id: actor.id.clone(),
                reason: input.reason,
                details,
                remediation: input.remediation,
                affected_episode_ids: episode_ids,
                affected_series_movie_link_ids: file.series_movie_link_ids.clone(),
            })
            .await?;
        if manages {
            let decided = match own_delete {
                Some(confirmation) => {
                    self.approve_media_issue_recycle_search(
                        actor,
                        &issue.id,
                        &confirmation.preview_fingerprint,
                        confirmation.recycle_both_names,
                    )
                    .await
                }
                None => self.approve_media_issue(actor, &issue.id).await,
            };
            if decided.is_err() && inserted {
                // The mark did not go through, so the record written for it
                // is withdrawn rather than left as a request.
                let _ = self
                    .services
                    .workflow
                    .blocklist_repo
                    .reject_media_issue(&issue.id, Some(actor.id.as_str()))
                    .await;
            }
            return decided;
        }
        if !inserted {
            // A duplicate report returns the one already recorded; its rules
            // ran and its event was recorded when it was first submitted.
            return Ok(issue);
        }
        let event = crate::domain_events::new_global_domain_event(
            actor,
            scryer_domain::DomainEventPayload::MediaIssueSubmitted(media_issue_event_data(&issue)),
        );
        let _ = self.append_domain_event(event).await;

        let evaluation = self
            .evaluate_media_issue_report(
                actor,
                &library,
                &crate::request_rules::MediaIssueReportSubject {
                    issue: &issue,
                    title: &title,
                    provenance,
                },
            )
            .await;
        if let Some(decision_id) = evaluation.decision_id.as_deref() {
            self.services
                .workflow
                .blocklist_repo
                .set_media_issue_rule_decision(&issue.id, decision_id)
                .await?;
        }
        match evaluation.outcome {
            crate::request_rules::ReportRuleOutcome::Review => {
                self.load_media_issue(&issue.id).await
            }
            crate::request_rules::ReportRuleOutcome::Reject => {
                let rejected = self
                    .services
                    .workflow
                    .blocklist_repo
                    .reject_media_issue(&issue.id, None)
                    .await?
                    .ok_or_else(|| {
                        AppError::Repository("rejected media issue could not be reloaded".into())
                    })?;
                if rejected.status == MediaIssueStatus::Rejected {
                    let event = crate::domain_events::new_global_domain_event(
                        crate::domain_events::DomainEventActor::system(),
                        scryer_domain::DomainEventPayload::MediaIssueRejected(
                            media_issue_event_data(&rejected),
                        ),
                    );
                    let _ = self.append_domain_event(event).await;
                }
                Ok(rejected)
            }
            crate::request_rules::ReportRuleOutcome::MarkBad => {
                // A rule only marks the file bad. A requested recycle and
                // search still waits for an operator.
                let _location_guard = self
                    .acquire_location_title_mutation(
                        &crate::location::ownership_guard::MEDIA_FILE_PRIMARY_ENTRY,
                        &issue.title_id,
                    )
                    .await?;
                let file = match self.revalidate_media_issue(&issue).await {
                    Ok(file) => file,
                    // The file changed under the rule; an operator decides.
                    Err(_) => return self.load_media_issue(&issue.id).await,
                };
                let confirmed = self
                    .confirm_media_issue(None, &issue, &file, MediaIssueRemediation::MarkBad, None)
                    .await?;
                let approved = self.load_media_issue(&issue.id).await?;
                if confirmed {
                    let event = self
                        .media_issue_approved_event(
                            crate::domain_events::DomainEventActor::system(),
                            &approved,
                        )
                        .await;
                    let _ = self.append_domain_event(event).await;
                }
                Ok(approved)
            }
        }
    }

    pub async fn list_media_issues(
        &self,
        actor: &User,
        library_id: &str,
        status: Option<MediaIssueStatus>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<MediaIssue>> {
        self.require_privileged_library_access(actor, library_id)
            .await?;
        self.services
            .workflow
            .blocklist_repo
            .list_media_issues(library_id, status, limit, offset)
            .await
    }

    pub async fn list_media_issue_queue(
        &self,
        actor: &User,
        library_ids: &[String],
        status: Option<MediaIssueStatus>,
        reporter_user_id: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<MediaIssue>> {
        let context = self.library_permission_context(actor, None).await?;
        if !context.has_any_library_with_any(&[LibraryPermission::ManageTitles]) {
            return Err(AppError::unauthorized_reason(
                crate::AuthorizationReason::LibraryAccessDenied,
                "You do not have access to review bad-media reports",
            ));
        }
        let requested: std::collections::HashSet<_> =
            library_ids.iter().map(String::as_str).collect();
        let authorized = context
            .library_ids(LibraryPermission::ManageTitles)
            .into_iter()
            .filter(|id| requested.contains(id.as_str()))
            .collect::<Vec<_>>();
        if authorized.is_empty() {
            return Ok(Vec::new());
        }
        self.services
            .workflow
            .blocklist_repo
            .list_media_issue_queue(&authorized, status, reporter_user_id, limit, offset)
            .await
    }

    /// Mark the reported file bad without moving it.
    pub async fn approve_media_issue(&self, actor: &User, issue_id: &str) -> AppResult<MediaIssue> {
        let issue = self.load_media_issue(issue_id).await?;
        self.require_library_permission(actor, &issue.library_id, LibraryPermission::ManageTitles)
            .await?;
        if issue.status != MediaIssueStatus::Pending {
            return Ok(issue);
        }
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::MEDIA_FILE_PRIMARY_ENTRY,
                &issue.title_id,
            )
            .await?;
        let file = self.revalidate_media_issue(&issue).await?;
        let confirmed = self
            .confirm_media_issue(
                Some(actor),
                &issue,
                &file,
                MediaIssueRemediation::MarkBad,
                None,
            )
            .await?;
        let approved = self.load_media_issue(issue_id).await?;
        if confirmed {
            let event = self.media_issue_approved_event(actor, &approved).await;
            let _ = self.append_domain_event(event).await;
        }
        Ok(approved)
    }

    pub async fn reject_media_issue(&self, actor: &User, issue_id: &str) -> AppResult<MediaIssue> {
        let issue = self.load_media_issue(issue_id).await?;
        self.require_library_permission(actor, &issue.library_id, LibraryPermission::ManageTitles)
            .await?;
        if issue.status != MediaIssueStatus::Pending {
            return Ok(issue);
        }
        let rejected = self
            .services
            .workflow
            .blocklist_repo
            .reject_media_issue(&issue.id, Some(actor.id.as_str()))
            .await?
            .ok_or_else(|| {
                AppError::Repository("rejected media issue could not be reloaded".into())
            })?;
        let event = crate::domain_events::new_global_domain_event(
            actor,
            scryer_domain::DomainEventPayload::MediaIssueRejected(media_issue_event_data(
                &rejected,
            )),
        );
        let _ = self.append_domain_event(event).await;
        Ok(rejected)
    }

    /// The event recording a report that marked its file bad. It carries the
    /// title, so the mark shows in the title's history.
    async fn media_issue_approved_event(
        &self,
        actor: impl Into<crate::domain_events::DomainEventActor>,
        issue: &MediaIssue,
    ) -> scryer_domain::NewDomainEvent {
        let mut event = crate::domain_events::new_global_domain_event(
            actor,
            scryer_domain::DomainEventPayload::MediaIssueApproved(media_issue_event_data(issue)),
        );
        event.title_id = Some(issue.title_id.clone());
        if let Ok(Some(title)) = self
            .services
            .catalog
            .titles
            .get_by_id(&issue.title_id)
            .await
        {
            event.facet = Some(title.facet);
        }
        event
    }

    async fn load_media_issue(&self, issue_id: &str) -> AppResult<MediaIssue> {
        self.services
            .workflow
            .blocklist_repo
            .get_media_issue(issue_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaRequestReason::ResourceNotFound,
                    "media issue not found",
                )
            })
    }

    /// Read the reported file's version and sampled content proof, refusing
    /// when the file changes while it is read. A library link is read as the
    /// link it is, and both it and the file it names must hold.
    pub(crate) async fn inspect_media_issue_file(
        &self,
        file: &TitleMediaFile,
    ) -> AppResult<(String, scryer_domain::ImportContentProof)> {
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let changed = || {
            AppError::validation_refused(
                crate::MediaReason::SourceChangedDuringInspection,
                "could not verify the selected media file identity",
            )
        };
        let before = MediaFileSnapshot::read(&path)
            .await
            .map_err(|_| changed())?;
        if !u64::try_from(file.size_bytes).is_ok_and(|size| before.is_len(size)) {
            return Err(changed());
        }
        let proof = crate::fs_integrity::recorded_content_proof_async(&path)
            .await
            .map_err(|_| changed())?;
        let after = MediaFileSnapshot::read(&path)
            .await
            .map_err(|_| changed())?;
        if !before.held_until(&after) || !before.is_len(proof.size_bytes) {
            return Err(changed());
        }
        Ok((before.version, proof))
    }

    /// The reported file's version, read before and after the disk service
    /// holds the file to the report's stored content; refused as changed
    /// when the content is not the reported content or the file changes
    /// while it is read. Probes: the file's read before and after, and those
    /// of [`reported_content_at`].
    async fn inspect_media_issue_file_held_to(
        &self,
        file: &TitleMediaFile,
        issue: &MediaIssue,
    ) -> AppResult<String> {
        let path = crate::stored_paths::stored_path_to_path_buf(&file.file_path);
        let changed = || {
            AppError::validation_refused(
                crate::MediaReason::SourceChangedDuringInspection,
                "the reported media file identity changed before approval",
            )
        };
        let before = MediaFileSnapshot::read(&path)
            .await
            .map_err(|_| changed())?;
        if !u64::try_from(file.size_bytes).is_ok_and(|size| before.is_len(size))
            || !before.is_len(issue.content.size_bytes)
        {
            return Err(changed());
        }
        if reported_content_at(&path, &issue.content)
            .await
            .map_err(|_| changed())?
            != ReportedContent::Held
        {
            return Err(changed());
        }
        let after = MediaFileSnapshot::read(&path)
            .await
            .map_err(|_| changed())?;
        if !before.held_until(&after) {
            return Err(changed());
        }
        Ok(before.version)
    }

    /// Prove the reported file is still the one reported, in the same place
    /// and for the same media.
    async fn revalidate_media_issue(&self, issue: &MediaIssue) -> AppResult<TitleMediaFile> {
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&issue.media_file_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::MediaReason::FileNotFound,
                    "reported media file no longer exists",
                )
            })?;
        let library_id = self
            .services
            .catalog
            .libraries
            .title_library_id(&file.title_id)
            .await?;
        let mut affected = self
            .services
            .library
            .media_files
            .score_evaluation_episode_ids(&file)
            .await?;
        affected.sort_unstable();
        affected.dedup();
        if file.title_id != issue.title_id
            || library_id.as_deref() != Some(issue.library_id.as_str())
            || affected != issue.affected_episode_ids
            || file.series_movie_link_ids != issue.affected_series_movie_link_ids
            || file.file_path != issue.file_path_snapshot
            || u64::try_from(file.size_bytes).ok() != Some(issue.content.size_bytes)
        {
            return Err(AppError::validation_refused(
                crate::MediaReason::RegisteredMediaPathChangedBeforeInspection,
                "the reported media file changed before approval",
            ));
        }
        let version = self.inspect_media_issue_file_held_to(&file, issue).await?;
        if !Disk::process().version_holds(&version, &issue.file_version) {
            return Err(AppError::validation_refused(
                crate::MediaReason::SourceChangedDuringInspection,
                "the reported media file identity changed before approval",
            ));
        }
        Ok(file)
    }

    /// Write the title's bad-file entry, stamp the title's files with the
    /// same content and approve the report. `reviewer` is `None` when a rule
    /// confirmed it.
    async fn confirm_media_issue(
        &self,
        reviewer: Option<&User>,
        issue: &MediaIssue,
        file: &TitleMediaFile,
        remediation: MediaIssueRemediation,
        recycle_fingerprint: Option<&str>,
    ) -> AppResult<bool> {
        let reason = issue.reason.as_str();
        let release = release_block_for_file(file, reason);
        let matching = self.matching_media_issue_file_ids(issue, file).await?;
        let confirmed = self
            .services
            .workflow
            .blocklist_repo
            .confirm_media_issue(crate::ConfirmMediaIssue {
                issue_id: &issue.id,
                reviewer_user_id: reviewer.map(|actor| actor.id.as_str()),
                reviewer_limit: reviewer.and_then(User::permission_limit),
                remediation,
                title_id: &issue.title_id,
                content: &issue.content,
                release: release.as_ref(),
                reason,
                blocks_imports: issue.reason.applies_title_wide(),
                recycle_fingerprint,
                matching_media_file_ids: &matching,
            })
            .await?;
        if confirmed {
            self.runtime
                .acquisition
                .target_cache
                .mark_title(&issue.title_id);
        }
        Ok(confirmed)
    }

    /// The title's files holding the reported content: the reported file,
    /// already proven, and any other file of the same size whose sampled
    /// proof matches. Only same-size files are read. A wrong-content report
    /// marks the reported file alone: the same content may be right for
    /// another episode.
    async fn matching_media_issue_file_ids(
        &self,
        issue: &MediaIssue,
        reported: &TitleMediaFile,
    ) -> AppResult<Vec<String>> {
        if !issue.reason.applies_title_wide() {
            return Ok(vec![reported.id.clone()]);
        }
        let mut matched = vec![reported.id.clone()];
        let Ok(size_bytes) = i64::try_from(issue.content.size_bytes) else {
            return Ok(matched);
        };
        let files = self
            .services
            .library
            .media_files
            .list_title_media_file_paths_of_size(&issue.title_id, size_bytes)
            .await?;
        for (file_id, file_path) in files {
            if file_id == reported.id {
                continue;
            }
            let path = crate::stored_paths::stored_path_to_path_buf(&file_path);
            if let Ok(ReportedContent::Held) = reported_content_at(&path, &issue.content).await {
                matched.push(file_id);
            }
        }
        Ok(matched)
    }

    /// Append an unmark event for each report whose bad-file mark was taken
    /// off. The reports stay approved.
    pub(crate) async fn record_media_issue_unmarks(
        &self,
        actor: &User,
        blocklist_id: &str,
        unmarked: &[UnmarkedMediaIssue],
        route: MediaIssueUnmarkRoute,
    ) {
        for issue in unmarked {
            let event = crate::domain_events::new_global_domain_event(
                actor,
                scryer_domain::DomainEventPayload::MediaIssueUnmarked(
                    scryer_domain::MediaIssueUnmarkedEventData {
                        issue_id: issue.issue_id.clone(),
                        library_id: issue.library_id.clone(),
                        title_id: issue.title_id.clone(),
                        blocklist_id: blocklist_id.to_string(),
                        route,
                    },
                ),
            );
            let _ = self.append_domain_event(event).await;
        }
    }

    /// Delete a blocklist entry. A bad-file entry also clears the stamp from
    /// the files it marked and records the unmark on its reports, in one
    /// transaction.
    pub(crate) async fn remove_blocklist_entry_and_unmark(
        &self,
        actor: &User,
        entry: &scryer_domain::BlocklistEntry,
        route: MediaIssueUnmarkRoute,
    ) -> AppResult<()> {
        let repo = &self.services.workflow.blocklist_repo;
        if entry.content.is_none() {
            return repo.remove(&entry.id).await;
        }
        let unmarked = repo.remove_and_unmark(&entry.id).await?;
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&entry.title_id);
        self.record_media_issue_unmarks(actor, &entry.id, &unmarked, route)
            .await;
        Ok(())
    }

    /// The preview an operator confirms before a reported file is deleted: to
    /// the recycle bin, or for good when the bin is turned off. It names
    /// exactly what is removed: the reported file, and a copy of the same
    /// content still in the download folder it was imported from. A reported
    /// file whose only other name is that copy is reported as a linked pair,
    /// which loses both names or neither. It refuses any other file that
    /// cannot be removed safely.
    pub async fn preview_media_issue_recycle(
        &self,
        actor: &User,
        issue_id: &str,
    ) -> AppResult<MediaIssueRecyclePreview> {
        let issue = self.load_media_issue(issue_id).await?;
        self.require_library_permission(actor, &issue.library_id, LibraryPermission::ManageTitles)
            .await?;
        self.media_issue_recycle_preview_for(actor, &issue).await
    }

    /// The recycle preview a title manager confirms before marking a file bad
    /// and deleting it themselves. Nothing is recorded: the confirmation
    /// sends this fingerprint with the mark.
    pub async fn preview_media_file_bad_recycle(
        &self,
        actor: &User,
        media_file_id: &str,
    ) -> AppResult<MediaIssueRecyclePreview> {
        let (file, title, _, episode_ids) = self
            .resolve_media_issue_target(actor, media_file_id)
            .await?;
        self.require_library_permission(actor, &title.library_id, LibraryPermission::ManageTitles)
            .await?;
        Self::require_media_issue_recyclable()?;
        let (file_version, proof) = self.inspect_media_issue_file(&file).await?;
        // The report the confirmation will write, unsaved. The preview reads
        // its file, title, library and content, never its id.
        let draft = MediaIssue {
            id: String::new(),
            library_id: title.library_id.clone(),
            title_id: title.id.clone(),
            media_file_id: file.id.clone(),
            file_path_snapshot: file.file_path.clone(),
            file_version,
            content: content_identity(&proof),
            reporter_user_id: actor.id.clone(),
            reason: MediaIssueReason::Other,
            details: None,
            remediation: MediaIssueRemediation::RecycleAndSearch,
            authorized_remediation: None,
            status: MediaIssueStatus::Pending,
            affected_episode_ids: episode_ids,
            affected_series_movie_link_ids: file.series_movie_link_ids.clone(),
            rule_decision_id: None,
            blocklist_id: None,
            reviewed_by_user_id: None,
            reviewed_at: None,
            execution_status: MediaIssueExecutionStatus::None,
            execution_error_code: None,
            created_at: String::new(),
            updated_at: String::new(),
        };
        self.media_issue_recycle_preview_for(actor, &draft).await
    }

    async fn media_issue_recycle_preview_for(
        &self,
        actor: &User,
        issue: &MediaIssue,
    ) -> AppResult<MediaIssueRecyclePreview> {
        Self::require_media_issue_recyclable()?;
        let path = crate::stored_paths::stored_path_to_path_buf(&issue.file_path_snapshot);
        crate::fs_safety::refuse_uncounted_links(&path).await?;
        let library_mark = crate::location::resolution::media_entry_mark(&path).await?;
        let copy = self
            .media_issue_download_copy(issue, Some(&library_mark))
            .await?;
        let linked = copy.as_ref().is_some_and(|copy| copy.linked);
        if !library_mark.has_one_name() && !linked {
            return Err(Self::hardlinked_file_refusal());
        }
        let preview = self
            .preview_delete_reported_media_file(actor, &issue.media_file_id)
            .await?;
        let mut sample_paths = vec![path.display().to_string()];
        let mut fingerprint = preview.fingerprint;
        if let Some(copy) = &copy {
            sample_paths.push(copy.path.display().to_string());
            let separator = if copy.linked {
                LINKED_COPY_FINGERPRINT_SEPARATOR
            } else {
                DOWNLOAD_COPY_FINGERPRINT_SEPARATOR
            };
            fingerprint = format!("{fingerprint}{separator}{}", copy.version);
        }
        // A bin that is on but cannot be used refuses; only a bin the
        // operator turned off makes the removal permanent.
        let (config, _) = self.media_issue_bin_config(issue).await?;
        if config.enabled && !config.cleanup_enabled {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RecycleBinPathUnsafe,
                "the recycle bin is turned on but cannot be used",
            ));
        }
        let permanent = !config.enabled;
        if permanent {
            fingerprint.push_str(PERMANENT_FINGERPRINT_SUFFIX);
        }
        let file_count = if copy.is_some() { 2 } else { 1 };
        Ok(MediaIssueRecyclePreview {
            preview: crate::DeletePreview {
                fingerprint,
                total_file_count: file_count,
                media_count: file_count,
                subtitle_count: 0,
                image_count: 0,
                other_count: 0,
                directory_count: 0,
                // One reported file never needs a typed confirmation; that is
                // for deletes of many files.
                requires_typed_confirmation: false,
                typed_confirmation_prompt: None,
                target_label: preview.target_label,
                sample_paths,
                // A film file shared with a paired title has a second name
                // in the library and is refused above; the recycle never
                // reaches the other title.
                linked_film: None,
                recycle_bin_enabled: None,
                media_files: None,
            },
            hard_link_reason: linked.then_some(crate::MediaReason::RecycleHardlinkedDownloadCopy),
            permanent,
        })
    }

    /// A copy of the reported file's content still in the download folder it
    /// was imported from, at the path Scryer's own import recorded inside
    /// that folder. A regular file with one name counts when its sampled
    /// content is the reported content. A file with two names counts only as
    /// the other name of `other_name`, the reported file or its recycled
    /// payload, proven by one volume and one file number; its content is
    /// then that file's content. Anything else is left alone, and a reported
    /// link has no download copy. Two indexed
    /// reads, one probe and at most one sampled read, and only when an
    /// operator previews or runs a confirmed recycle.
    pub(crate) async fn media_issue_download_copy(
        &self,
        issue: &MediaIssue,
        other_name: Option<&crate::disk::Mark>,
    ) -> AppResult<Option<MediaIssueDownloadCopy>> {
        // A reported link may name the file in the download folder itself;
        // only the link is ever removed.
        if crate::disk::StoredVersion::new(&issue.file_version).is_symlink() {
            return Ok(None);
        }
        let workflow = &self.services.workflow;
        let Some(source) = workflow
            .import_artifacts
            .imported_source_for_media_file(&issue.media_file_id)
            .await?
        else {
            return Ok(None);
        };
        let Some(record) = workflow.imports.get_import_by_id(&source.import_id).await? else {
            return Ok(None);
        };
        let Some(download_dir) =
            crate::import::workflow::completed_import_download_dir(self, &record).await
        else {
            return Ok(None);
        };
        let Some(path) = download_copy_path(&download_dir, &source.relative_path) else {
            return Ok(None);
        };
        let library_path = crate::stored_paths::stored_path_to_path_buf(&issue.file_path_snapshot);
        if path == library_path {
            return Ok(None);
        }
        let mark = match crate::disk::Disk::process().fingerprint(&path).await {
            Ok(mark) => mark,
            Err(reading) if reading.exists() == Some(false) => {
                return match crate::fs_safety::share_not_connected(&path).await {
                    Some(unread) => Err(unread.into()),
                    None => Ok(None),
                };
            }
            Err(reading) => return Err(AppError::Repository(reading.absence().to_string())),
        };
        if mark.kind() != Some(crate::disk::EntryKind::File) {
            return Ok(None);
        }
        let linked = if mark.has_one_name() {
            false
        } else if other_name.is_some_and(|other| mark.proves_two_names_with(other)) {
            true
        } else {
            return Ok(None);
        };
        #[cfg(unix)]
        let version = mark.legacy_unix_version();
        #[cfg(not(unix))]
        let version: Option<String> = None;
        let Some(version) = version else {
            return Ok(None);
        };
        if !linked && reported_content_at(&path, &issue.content).await? != ReportedContent::Held {
            return Ok(None);
        }
        Ok(Some(MediaIssueDownloadCopy {
            path,
            download_dir,
            version,
            linked,
        }))
    }

    fn require_media_issue_recyclable() -> AppResult<()> {
        if !cfg!(unix) {
            // The stored file version does not identify a file after a move
            // on this platform, so the move could not be verified.
            return Err(AppError::validation_refused(
                crate::MediaReason::RecycleUnsupportedPlatform,
                "deleting a reported file is not available on this platform",
            ));
        }
        Ok(())
    }

    /// The refusal of a file with another name that is not its download
    /// copy: recycling one name would leave the content in place under
    /// another.
    pub(crate) fn hardlinked_file_refusal() -> AppError {
        AppError::validation_refused(
            crate::MediaReason::RecycleHardlinkedFile,
            "the reported file has other hard links; deleting it would leave the content in place",
        )
    }

    /// Mark the reported file bad, delete it and search for a replacement,
    /// after the operator confirmed the preview. Also retries a failed
    /// delete, and deletes a file already marked bad and kept. The operator
    /// decides: a report that asked only to mark the file bad can be deleted
    /// too. A file hard-linked to its download copy is deleted only with
    /// `recycle_both_names`, which then removes both names. The file goes to
    /// the recycle bin, or is deleted for good when the bin is turned off, as
    /// the confirmed preview said.
    pub async fn approve_media_issue_recycle_search(
        &self,
        actor: &User,
        issue_id: &str,
        preview_fingerprint: &str,
        recycle_both_names: bool,
    ) -> AppResult<MediaIssue> {
        let issue = self.load_media_issue(issue_id).await?;
        self.require_library_permission(actor, &issue.library_id, LibraryPermission::ManageTitles)
            .await?;
        Self::require_media_issue_recyclable()?;
        let retry = issue.status == MediaIssueStatus::Approved
            && issue.authorized_remediation == Some(MediaIssueRemediation::RecycleAndSearch)
            && issue.execution_status == MediaIssueExecutionStatus::RecycleFailed;
        let upgrade = issue.status == MediaIssueStatus::Approved
            && issue.authorized_remediation == Some(MediaIssueRemediation::MarkBad)
            && issue.execution_status == MediaIssueExecutionStatus::Blocked;
        if !retry && !upgrade && issue.status != MediaIssueStatus::Pending {
            return Ok(issue);
        }
        require_linked_copy_choice(
            split_media_issue_recycle_fingerprint(preview_fingerprint).1,
            recycle_both_names,
        )?;
        // A retry of the same confirmation with a receipt finishes from it:
        // the removal may already have run, and the reported path is empty
        // by then, so there is nothing to preview.
        let repo = &self.services.workflow.blocklist_repo;
        let finish = retry
            && repo
                .get_media_issue_recycle_receipt(issue_id)
                .await?
                .is_some()
            && repo
                .get_media_issue_recycle_fingerprint(issue_id)
                .await?
                .as_deref()
                == Some(preview_fingerprint);
        if !finish {
            let preview = self.preview_media_issue_recycle(actor, issue_id).await?;
            if preview_fingerprint != preview.preview.fingerprint {
                return Err(AppError::validation_refused(
                    crate::delete_refusal::DeleteRefusal::PreviewStale,
                    "the recycle preview changed before confirmation",
                ));
            }
            self.validate_delete_reported_media_file(
                &issue.media_file_id,
                split_media_issue_recycle_fingerprint(preview_fingerprint).0,
            )
            .await?;
        }
        if retry {
            let restarted = if finish {
                repo.set_media_issue_execution_status(
                    &issue.id,
                    MediaIssueExecutionStatus::Recycling,
                    None,
                )
                .await?
            } else {
                // A new confirmation replaces the failed one, for example
                // after the recycle bin was turned on or off. Only while the
                // reported file itself is proven to be in place: its receipt
                // is what a removal that ran is finished from.
                self.revalidate_media_issue(&issue).await?;
                repo.restart_media_issue_recycle(&issue.id, preview_fingerprint)
                    .await?
            };
            if !restarted {
                return self.load_media_issue(issue_id).await;
            }
        } else {
            let file = self.revalidate_media_issue(&issue).await?;
            if !self
                .confirm_media_issue(
                    Some(actor),
                    &issue,
                    &file,
                    MediaIssueRemediation::RecycleAndSearch,
                    Some(preview_fingerprint),
                )
                .await?
            {
                return self.load_media_issue(issue_id).await;
            }
            let approved = self.load_media_issue(issue_id).await?;
            let event = self.media_issue_approved_event(actor, &approved).await;
            let _ = self.append_domain_event(event).await;
        }
        let confirmation = crate::DeleteExecutionConfirmation {
            preview_fingerprint: preview_fingerprint.to_string(),
            typed_confirmation: None,
        };
        self.start_media_issue_recycle_job(actor, &issue, confirmation)
            .await?;
        self.load_media_issue(issue_id).await
    }

    /// Start the recycle job. A recycle already running for the file is left
    /// to finish and records nothing; any other failure to start is recorded
    /// on the report.
    async fn start_media_issue_recycle_job(
        &self,
        actor: &User,
        issue: &MediaIssue,
        confirmation: crate::DeleteExecutionConfirmation,
    ) -> AppResult<()> {
        match self
            .start_media_file_removal_job(
                actor,
                &issue.media_file_id,
                true,
                Some(confirmation),
                Some(issue.clone()),
            )
            .await
        {
            Ok(_) => Ok(()),
            Err(error)
                if error
                    .validation_reason()
                    .and_then(crate::CatalogReason::parse)
                    == Some(crate::CatalogReason::MediaFileDeletionAlreadyRunning) =>
            {
                Ok(())
            }
            Err(error) => {
                self.record_media_issue_recycle_failure(&issue.id, &error)
                    .await
            }
        }
    }

    /// Resume operator-confirmed recycles a restart interrupted. Rule marks
    /// and failed recycles are never resumed. With nothing to resume this
    /// reads once and writes nothing.
    pub async fn resume_interrupted_media_issue_recycles(&self) -> AppResult<()> {
        const RESUME_LIMIT: usize = 1_000;
        let intents = self
            .services
            .workflow
            .blocklist_repo
            .interrupted_media_issue_recycles(RESUME_LIMIT)
            .await?;
        for intent in intents {
            let issue = self.load_media_issue(&intent.issue_id).await?;
            let owner = crate::WorkOwner::from_stored_user_id(Some(&intent.actor_id))
                .with_limit(intent.actor_limit.clone());
            let actor = self
                .caller_for_work(&owner)
                .await?
                .filter(|actor| actor.login_status().is_enabled());
            let Some(actor) = actor else {
                let error = AppError::validation_refused(
                    crate::MediaReason::RemediationNotAvailable,
                    "the original media issue reviewer is no longer authorized",
                );
                self.record_media_issue_recycle_failure(&intent.issue_id, &error)
                    .await?;
                continue;
            };
            let confirmation = crate::DeleteExecutionConfirmation {
                preview_fingerprint: intent.preview_fingerprint,
                typed_confirmation: None,
            };
            self.start_media_issue_recycle_job(&actor, &issue, confirmation)
                .await?;
        }
        Ok(())
    }

    pub(crate) async fn run_media_issue_recycle(
        &self,
        actor: &User,
        issue: &MediaIssue,
        confirmation: Option<&crate::DeleteExecutionConfirmation>,
    ) -> AppResult<()> {
        let result = self
            .execute_media_issue_recycle(actor, &issue.id, confirmation)
            .await;
        if let Err(error) = &result {
            self.record_media_issue_recycle_failure(&issue.id, error)
                .await?;
        }
        result
    }

    async fn record_media_issue_recycle_failure(
        &self,
        issue_id: &str,
        error: &AppError,
    ) -> AppResult<()> {
        let changed = self
            .services
            .workflow
            .blocklist_repo
            .set_media_issue_execution_status(
                issue_id,
                MediaIssueExecutionStatus::RecycleFailed,
                Some(
                    error
                        .validation_reason()
                        .unwrap_or(crate::MediaReason::RecycleFailed.code()),
                ),
            )
            .await?;
        if !changed {
            return Ok(());
        }
        let issue = self.load_media_issue(issue_id).await?;
        let event = crate::domain_events::new_global_domain_event(
            crate::domain_events::DomainEventActor::system(),
            scryer_domain::DomainEventPayload::MediaIssueRecycleExecution(media_issue_event_data(
                &issue,
            )),
        );
        let _ = self.append_domain_event(event).await;
        Ok(())
    }

    async fn execute_media_issue_recycle(
        &self,
        actor: &User,
        issue_id: &str,
        confirmation: Option<&crate::DeleteExecutionConfirmation>,
    ) -> AppResult<()> {
        let issue = self.load_media_issue(issue_id).await?;
        let unavailable = || {
            AppError::validation_refused(
                crate::MediaReason::RemediationNotAvailable,
                "recycle authorization is unavailable",
            )
        };
        if issue.status != MediaIssueStatus::Approved
            || issue.authorized_remediation != Some(MediaIssueRemediation::RecycleAndSearch)
            || issue.execution_status != MediaIssueExecutionStatus::Recycling
        {
            return Err(unavailable());
        }
        let confirmation = confirmation.ok_or_else(unavailable)?;
        let actor = self
            .refreshed_caller(actor)
            .await?
            .filter(|actor| actor.login_status().is_enabled())
            .ok_or_else(unavailable)?;
        self.require_library_permission(&actor, &issue.library_id, LibraryPermission::ManageTitles)
            .await?;
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::MEDIA_FILE_DELETE_ENTRY,
                &issue.title_id,
            )
            .await?;
        // A receipt means a move may already have run. Recover from it before
        // revalidating: after the move the reported path is empty, and the
        // revalidation would refuse what only needs finishing.
        let receipt = self
            .services
            .workflow
            .blocklist_repo
            .get_media_issue_recycle_receipt(issue_id)
            .await?
            .map(|json| {
                scryer_codec::json::from_str::<MediaIssueRemovalReceipt>(&json).map_err(|error| {
                    AppError::Repository(format!("invalid recycle receipt: {error}"))
                })
            })
            .transpose()?;
        let confirmed_copy =
            split_media_issue_recycle_fingerprint(&confirmation.preview_fingerprint).1;
        let removed = match receipt.as_ref() {
            Some(MediaIssueRemovalReceipt::Recycle(receipt)) => {
                self.finish_recovered_media_issue_recycle(&issue, receipt, confirmed_copy)
                    .await?
            }
            Some(MediaIssueRemovalReceipt::Permanent(receipt)) => {
                self.finish_media_issue_permanent_delete(&issue, receipt)
                    .await?
            }
            None => false,
        };
        let receipt = match receipt {
            Some(receipt) if removed => receipt,
            receipt => {
                Self::require_media_issue_recyclable()?;
                let file = self.revalidate_media_issue(&issue).await?;
                self.remove_reviewed_media_file(&issue, &file, confirmation, receipt)
                    .await?
            }
        };
        // Before the row goes: the import record finds the copy through it.
        // A failure here leaves the reported file removed under its receipt
        // and the copy in place, and a retry finishes from both.
        if let Some(confirmed_copy) = confirmed_copy {
            match &receipt {
                MediaIssueRemovalReceipt::Recycle(receipt) => {
                    self.recycle_media_issue_download_copy(&issue, confirmed_copy, receipt)
                        .await?;
                }
                MediaIssueRemovalReceipt::Permanent(_) => {
                    self.delete_media_issue_download_copy(&issue, confirmed_copy)
                        .await?;
                }
            }
        }
        if let Some(file) = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&issue.media_file_id)
            .await?
        {
            if file.title_id != issue.title_id || file.file_path != issue.file_path_snapshot {
                return Err(AppError::validation_refused(
                    crate::delete_refusal::DeleteRefusal::PreviewStale,
                    "the catalog now points to a different file; cleanup was not run",
                ));
            }
            self.delete_media_file_record_with_dependents(&file.id)
                .await?;
        }
        let outcome = self.queue_media_issue_replacement(&issue).await?;
        self.services
            .workflow
            .blocklist_repo
            .set_media_issue_execution_status(issue_id, outcome, None)
            .await?;
        Ok(())
    }

    pub(crate) async fn queue_media_issue_replacement(
        &self,
        issue: &MediaIssue,
    ) -> AppResult<MediaIssueExecutionStatus> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&issue.title_id)
            .await?;
        let Some(title) =
            title.filter(|title| title.monitored && title.library_id == issue.library_id)
        else {
            return Ok(MediaIssueExecutionStatus::NoEligibleRelease);
        };
        // Existing convergence rows carry the scheduler's download-target
        // configuration. Never create a target or resume a paused scope here.
        // Every scope of the title is read: a long series holds more than
        // any page, and the affected episodes can sit anywhere in it.
        let scope_states = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(
                &issue.title_id,
            ))
            .await?;
        let has_episodes = crate::facet_definition(&title.facet).has_episodes;
        let wanted_episode_ids = if !has_episodes {
            std::collections::HashSet::new()
        } else {
            self.services
                .catalog
                .shows
                .get_episodes_by_ids(&issue.affected_episode_ids)
                .await?
                .into_iter()
                .filter(|episode| episode.monitored && episode.title_id == title.id)
                .map(|episode| episode.id)
                .collect::<std::collections::HashSet<_>>()
        };
        let mut saw_searching = false;
        let mut saw_queued = false;
        for scope in &scope_states {
            let affected = if !has_episodes {
                scope.title_id == issue.title_id
                    && scope.episode_id.is_none()
                    && scope.series_movie_link_id.is_none()
            } else {
                scope
                    .episode_id
                    .as_deref()
                    .is_some_and(|id| wanted_episode_ids.contains(id))
                    || scope.series_movie_link_id.as_deref().is_some_and(|id| {
                        issue.affected_series_movie_link_ids.iter().any(|l| l == id)
                    })
            };
            if !affected {
                continue;
            }
            if scope.status == crate::AcquisitionScopeStatus::Grabbed {
                saw_queued = true;
            } else if matches!(
                scope.status,
                crate::AcquisitionScopeStatus::Wanted | crate::AcquisitionScopeStatus::Completed
            ) {
                self.reopen_wanted_scope_for_acquisition(
                    scope,
                    crate::acquisition::convergence::CoverageReopen::All,
                )
                .await;
                saw_searching = true;
            }
        }
        Ok(if saw_queued {
            MediaIssueExecutionStatus::DownloadQueued
        } else if saw_searching {
            MediaIssueExecutionStatus::Searching
        } else {
            MediaIssueExecutionStatus::NoEligibleRelease
        })
    }
}

fn media_issue_request_covers_episode_scopes(
    affected_seasons: &[i32],
    selection: Option<&scryer_domain::MonitorSelection>,
) -> bool {
    let Some(selection) = selection else {
        return false;
    };
    affected_seasons
        .iter()
        .all(|season| selection.monitors_season(*season))
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;
    use scryer_domain::MonitorSelection;

    /// A file is held to a report's stored sample through the disk service:
    /// the reported content is held, other content of the same length is
    /// not, a stored form other than the sample is never held, and a file
    /// that cannot be read is an error. The sample stored by the
    /// application's sampler is the one the disk service takes.
    #[tokio::test]
    async fn a_file_is_held_to_the_reported_content_by_the_disk_service() {
        let dir = tempfile::tempdir().unwrap();
        let reported = dir.path().join("reported.mkv");
        let other = dir.path().join("other.mkv");
        let bytes: Vec<u8> = (0..3 * 1024 * 1024).map(|index| index as u8).collect();
        std::fs::write(&reported, &bytes).unwrap();
        let mut changed = bytes.clone();
        changed[10] ^= 0xff;
        std::fs::write(&other, &changed).unwrap();
        let content = content_identity(
            &crate::fs_integrity::recorded_content_proof_async(&reported)
                .await
                .unwrap(),
        );
        assert_eq!(
            reported_content_at(&reported, &content).await.unwrap(),
            ReportedContent::Held
        );
        assert_eq!(
            reported_content_at(&other, &content).await.unwrap(),
            ReportedContent::NotHeld
        );
        let unknown_form = BlocklistContentIdentity {
            scheme: "another_form".to_string(),
            ..content.clone()
        };
        assert_eq!(
            reported_content_at(&reported, &unknown_form).await.unwrap(),
            ReportedContent::NotHeld
        );
        assert!(
            reported_content_at(&dir.path().join("absent.mkv"), &content)
                .await
                .is_err()
        );
        assert_eq!(std::fs::read(&reported).unwrap(), bytes);
    }

    #[test]
    fn approved_request_must_cover_every_affected_episode_season() {
        let selection = MonitorSelection {
            seasons: vec![1, 2],
            series_movies: Vec::new(),
        };
        assert!(media_issue_request_covers_episode_scopes(
            &[1, 2],
            Some(&selection),
        ));
        assert!(!media_issue_request_covers_episode_scopes(
            &[1, 3],
            Some(&selection),
        ));
    }

    #[test]
    fn other_reason_needs_details_and_details_are_bounded() {
        let refusal = |reason, details| {
            validate_media_issue_details(reason, details)
                .unwrap_err()
                .validation_reason()
                .and_then(crate::MediaReason::parse)
        };
        assert_eq!(
            refusal(MediaIssueReason::Other, None),
            Some(crate::MediaReason::ReasonRequiresDetails)
        );
        assert_eq!(
            refusal(MediaIssueReason::Other, Some("   ")),
            Some(crate::MediaReason::ReasonRequiresDetails)
        );
        let long = "x".repeat(MAX_MEDIA_ISSUE_DETAILS_LENGTH + 1);
        assert_eq!(
            refusal(MediaIssueReason::Corrupted, Some(&long)),
            Some(crate::MediaReason::DetailsTooLong)
        );
        assert!(validate_media_issue_details(MediaIssueReason::Corrupted, None).is_ok());
        assert!(validate_media_issue_details(MediaIssueReason::Other, Some("hiss")).is_ok());
    }

    #[test]
    fn an_unknown_reason_is_refused_with_its_code() {
        assert_eq!(
            parse_media_issue_reason("audio_out_of_sync").unwrap(),
            MediaIssueReason::AudioOutOfSync
        );
        assert_eq!(
            parse_media_issue_reason("melted")
                .unwrap_err()
                .validation_reason()
                .and_then(crate::MediaReason::parse),
            Some(crate::MediaReason::ReasonUnknown)
        );
    }

    #[test]
    fn a_confirmed_fingerprint_names_its_copy_and_whether_it_is_linked() {
        assert_eq!(
            split_media_issue_recycle_fingerprint("file-fp"),
            ("file-fp", None)
        );
        assert_eq!(
            split_media_issue_recycle_fingerprint("file-fp|download:1:2:3:4:5:6:7"),
            (
                "file-fp",
                Some(ConfirmedDownloadCopy {
                    version: "1:2:3:4:5:6:7",
                    linked: false,
                })
            )
        );
        assert_eq!(
            split_media_issue_recycle_fingerprint("file-fp|linked:1:2:3:4:5:6:7"),
            (
                "file-fp",
                Some(ConfirmedDownloadCopy {
                    version: "1:2:3:4:5:6:7",
                    linked: true,
                })
            )
        );
        for fingerprint in [
            "file-fp",
            "file-fp|download:1:2:3:4:5:6:7",
            "file-fp|linked:1:2:3:4:5:6:7",
        ] {
            let permanent = format!("{fingerprint}{PERMANENT_FINGERPRINT_SUFFIX}");
            assert!(media_issue_fingerprint_is_permanent(&permanent));
            assert!(!media_issue_fingerprint_is_permanent(fingerprint));
            assert_eq!(
                split_media_issue_recycle_fingerprint(&permanent),
                split_media_issue_recycle_fingerprint(fingerprint)
            );
        }
    }

    /// A linked pair is recycled only when the operator chose both names, and
    /// that choice is refused when the preview shows no linked pair.
    #[test]
    fn recycling_a_linked_pair_needs_the_explicit_choice_and_nothing_else_takes_it() {
        let linked = Some(ConfirmedDownloadCopy {
            version: "1:2:3:4:5:6:7",
            linked: true,
        });
        let separate = Some(ConfirmedDownloadCopy {
            version: "1:2:3:4:5:6:7",
            linked: false,
        });
        assert_eq!(
            require_linked_copy_choice(linked, false)
                .unwrap_err()
                .validation_reason()
                .and_then(crate::MediaReason::parse),
            Some(crate::MediaReason::RecycleHardlinkedDownloadCopy)
        );
        require_linked_copy_choice(linked, true).unwrap();
        for confirmed in [None, separate] {
            require_linked_copy_choice(confirmed, false).unwrap();
            assert_eq!(
                require_linked_copy_choice(confirmed, true)
                    .unwrap_err()
                    .validation_reason(),
                Some(crate::delete_refusal::DeleteRefusal::PreviewStale.code())
            );
        }
    }

    /// A linked copy's change time moves when its other name is recycled, so
    /// it is compared without it; a separate copy is compared whole.
    #[test]
    fn a_linked_copy_is_still_named_across_a_change_time_move() {
        let copy = |version: &str, linked: bool| MediaIssueDownloadCopy {
            path: std::path::PathBuf::from("/synthetic/copy.mkv"),
            download_dir: std::path::PathBuf::from("/synthetic"),
            version: version.to_string(),
            linked,
        };
        let confirmed = ConfirmedDownloadCopy {
            version: "1:2:3:4:5:6:7",
            linked: true,
        };
        assert!(confirmed.still_names(&copy("1:2:3:4:5:8:9", true)));
        assert!(!confirmed.still_names(&copy("1:2:3:4:6:6:7", true)));
        assert!(!confirmed.still_names(&copy("1:2:3:4:5:6:7", false)));
        let separate = ConfirmedDownloadCopy {
            version: "1:2:3:4:5:6:7",
            linked: false,
        };
        assert!(separate.still_names(&copy("1:2:3:4:5:6:7", false)));
        assert!(!separate.still_names(&copy("1:2:3:4:5:8:9", false)));
    }
}
