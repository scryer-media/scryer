use crate::optical_imports::*;
use crate::optical_read_evidence::OpticalTitleEvidencePayload;
use crate::resolve::optical::ImportParts;
use graphql_turbo::{ID, Json};
use scryer_application::optical::{
    OpticalCopyChoices, OpticalDiscTitlePage, OpticalDraftTitleEdit, OpticalEpisodeSuggestionPage,
    OpticalEpisodeSuggestionSource, OpticalEpisodeSuggestionStatus, OpticalImportOverall,
    OpticalImportPage, OpticalImportProgress, OpticalImportTitleView, OpticalImportViewer,
    OpticalMenuTextStatus, OpticalPlannedWork, OpticalStartCheck, OpticalStartWarning,
    OpticalTitleNotOffered, OpticalTitleNotOfferedReason, OpticalTitlePieces, OpticalTitleStage,
    OpticalTitlesNotOfferedPage, optical_attention_facts, optical_readers_tried,
};
use scryer_application::{RefusalFact, RefusalFactValue};
use scryer_domain::{
    DiscImportTitleState, MOST_OPTICAL_READ_ATTEMPTS, MediaFacet, OpticalCopyMode,
    OpticalDiscPlace, OpticalDiscRelease, OpticalDiscType, OpticalDraft, OpticalDraftOrigin,
    OpticalDraftTitleState, OpticalEjectCode, OpticalExistingFiles, OpticalImport,
    OpticalImportState, OpticalReadAttempts, OpticalReadFailure, OpticalReadPhase,
    OpticalReaderKind, OpticalReaderPhase, OpticalSelectionPhase, OpticalTitleReason,
    OpticalTitleScan, OpticalUploadReason,
};
use scryer_interface_media::types::MediaFacetValue;

impl From<OpticalImportState> for OpticalImportStateValue {
    fn from(value: OpticalImportState) -> Self {
        match value {
            OpticalImportState::Open => Self::Open,
            OpticalImportState::Completed => Self::Completed,
            OpticalImportState::Cancelled => Self::Cancelled,
            OpticalImportState::Expired => Self::Expired,
            OpticalImportState::Failed => Self::Failed,
        }
    }
}

impl From<OpticalImportStateValue> for OpticalImportState {
    fn from(value: OpticalImportStateValue) -> Self {
        match value {
            OpticalImportStateValue::Open => Self::Open,
            OpticalImportStateValue::Completed => Self::Completed,
            OpticalImportStateValue::Cancelled => Self::Cancelled,
            OpticalImportStateValue::Expired => Self::Expired,
            OpticalImportStateValue::Failed => Self::Failed,
        }
    }
}

impl From<OpticalReaderPhase> for OpticalReaderPhaseValue {
    fn from(value: OpticalReaderPhase) -> Self {
        match value {
            OpticalReaderPhase::Preparing => Self::Preparing,
            OpticalReaderPhase::Reading => Self::Reading,
            OpticalReaderPhase::Checking => Self::Checking,
            OpticalReaderPhase::Finished => Self::Finished,
        }
    }
}

impl From<OpticalDiscRelease> for OpticalDiscReleaseValue {
    fn from(value: OpticalDiscRelease) -> Self {
        match value {
            OpticalDiscRelease::Needed => Self::Needed,
            OpticalDiscRelease::Removable => Self::Removable,
            OpticalDiscRelease::Ejected => Self::Ejected,
            OpticalDiscRelease::EjectFailed => Self::EjectFailed,
        }
    }
}

impl From<OpticalEjectCode> for OpticalEjectCodeValue {
    fn from(value: OpticalEjectCode) -> Self {
        match value {
            OpticalEjectCode::Disabled => Self::Disabled,
            OpticalEjectCode::DriveNotFound => Self::DriveNotFound,
            OpticalEjectCode::DriveBusy => Self::DriveBusy,
            OpticalEjectCode::DrivePermissionDenied => Self::DrivePermissionDenied,
            OpticalEjectCode::DiscChanged => Self::DiscChanged,
            OpticalEjectCode::DiscRemoved => Self::DiscRemoved,
            OpticalEjectCode::DiscUnreadable => Self::DiscUnreadable,
            OpticalEjectCode::WorkerDisconnected => Self::WorkerDisconnected,
            OpticalEjectCode::Failed => Self::Failed,
        }
    }
}

impl From<OpticalReadPhase> for OpticalReadPhaseValue {
    fn from(value: OpticalReadPhase) -> Self {
        match value {
            OpticalReadPhase::None => Self::None,
            OpticalReadPhase::Navigating => Self::Navigating,
            OpticalReadPhase::NavigationFailed => Self::NavigationFailed,
            OpticalReadPhase::Queued => Self::Queued,
            OpticalReadPhase::Reading => Self::Reading,
            OpticalReadPhase::HeldForDisc => Self::HeldForDisc,
            OpticalReadPhase::WaitingForWorker => Self::WaitingForWorker,
            OpticalReadPhase::Ready => Self::Ready,
            OpticalReadPhase::Failed => Self::Failed,
            OpticalReadPhase::Paused => Self::Paused,
        }
    }
}

impl From<OpticalReadFailure> for OpticalReadFailureValue {
    fn from(value: OpticalReadFailure) -> Self {
        match value {
            OpticalReadFailure::DiscUnreadable => Self::DiscUnreadable,
            OpticalReadFailure::ReadError => Self::ReadError,
            OpticalReadFailure::HashMismatch => Self::HashMismatch,
            OpticalReadFailure::Stalled => Self::Stalled,
            OpticalReadFailure::ReaderFailed => Self::ReaderFailed,
        }
    }
}

impl OpticalReadAttemptsPayload {
    /// `None` for an import no read was started for.
    pub(crate) fn of(attempts: OpticalReadAttempts) -> Option<Self> {
        let count = |value: u32| i32::try_from(value).unwrap_or(i32::MAX);
        (attempts.attempt > 0).then(|| Self {
            attempt: count(attempts.attempt),
            most_attempts: count(MOST_OPTICAL_READ_ATTEMPTS),
            finished_files: count(attempts.finished_files),
            total_files: count(attempts.total_files),
            last_failure: attempts.last_failure.map(Into::into),
            retry_at: attempts.retry_at,
        })
    }
}

impl From<OpticalSelectionPhase> for OpticalSelectionPhaseValue {
    fn from(value: OpticalSelectionPhase) -> Self {
        match value {
            OpticalSelectionPhase::Awaiting => Self::Awaiting,
            OpticalSelectionPhase::Confirmed => Self::Confirmed,
        }
    }
}

impl From<OpticalReaderKindValue> for OpticalReaderKind {
    fn from(value: OpticalReaderKindValue) -> Self {
        match value {
            OpticalReaderKindValue::DvdCss => Self::DvdCss,
            OpticalReaderKindValue::FreeMkv => Self::FreeMkv,
            OpticalReaderKindValue::MakeMkv => Self::MakeMkv,
        }
    }
}

impl From<OpticalReaderKind> for OpticalReaderKindValue {
    fn from(value: OpticalReaderKind) -> Self {
        match value {
            OpticalReaderKind::DvdCss => Self::DvdCss,
            OpticalReaderKind::FreeMkv => Self::FreeMkv,
            OpticalReaderKind::MakeMkv => Self::MakeMkv,
        }
    }
}

impl From<OpticalDiscType> for OpticalDiscTypeValue {
    fn from(value: OpticalDiscType) -> Self {
        match value {
            OpticalDiscType::BluRay => Self::BluRay,
            OpticalDiscType::Uhd => Self::Uhd,
            OpticalDiscType::Dvd => Self::Dvd,
        }
    }
}

impl From<OpticalCopyMode> for OpticalCopyModeValue {
    fn from(value: OpticalCopyMode) -> Self {
        match value {
            OpticalCopyMode::WholeDisc => Self::WholeDisc,
            OpticalCopyMode::SelectedTitles => Self::SelectedTitles,
        }
    }
}

impl From<OpticalCopyModeValue> for OpticalCopyMode {
    fn from(value: OpticalCopyModeValue) -> Self {
        match value {
            OpticalCopyModeValue::WholeDisc => Self::WholeDisc,
            OpticalCopyModeValue::SelectedTitles => Self::SelectedTitles,
        }
    }
}

impl From<OpticalDiscPlace> for OpticalDiscPlaceValue {
    fn from(value: OpticalDiscPlace) -> Self {
        match value {
            OpticalDiscPlace::Scryer => Self::Scryer,
            OpticalDiscPlace::Worker => Self::Worker,
        }
    }
}

impl From<OpticalUploadReason> for OpticalUploadReasonValue {
    fn from(value: OpticalUploadReason) -> Self {
        match value {
            OpticalUploadReason::ProfileEncodes => Self::ProfileEncodes,
            OpticalUploadReason::DiscFormat => Self::DiscFormat,
            OpticalUploadReason::TitlesNotChosen => Self::TitlesNotChosen,
            OpticalUploadReason::WorkerTooOld => Self::WorkerTooOld,
            OpticalUploadReason::WorkerCannotCopy => Self::WorkerCannotCopy,
            OpticalUploadReason::WorkerGetsNoJobs => Self::WorkerGetsNoJobs,
            OpticalUploadReason::WorkerLacksRoom => Self::WorkerLacksRoom,
            OpticalUploadReason::AlreadyStarted => Self::AlreadyStarted,
        }
    }
}

impl From<OpticalCopyChoices> for OpticalCopyChoicesPayload {
    fn from(value: OpticalCopyChoices) -> Self {
        let mut available = vec![OpticalCopyModeValue::WholeDisc];
        if value.titles {
            available.push(OpticalCopyModeValue::SelectedTitles);
        }
        Self { available }
    }
}

impl From<OpticalTitleScan> for OpticalTitleScanValue {
    fn from(value: OpticalTitleScan) -> Self {
        match value {
            OpticalTitleScan::None => Self::None,
            OpticalTitleScan::Scanning => Self::Scanning,
            OpticalTitleScan::Ready => Self::Ready,
            OpticalTitleScan::Failed => Self::Failed,
        }
    }
}

impl From<OpticalTitleReason> for OpticalTitleReasonValue {
    fn from(value: OpticalTitleReason) -> Self {
        match value {
            OpticalTitleReason::NotMapped => Self::NotMapped,
            OpticalTitleReason::NotListed => Self::NotListed,
            OpticalTitleReason::ClipNotOffered => Self::ClipNotOffered,
            OpticalTitleReason::ListedMoreThanOnce => Self::ListedMoreThanOnce,
            OpticalTitleReason::ClipsDiffer => Self::ClipsDiffer,
            OpticalTitleReason::ClipsUnknown => Self::ClipsUnknown,
            OpticalTitleReason::OutputUnnamed => Self::OutputUnnamed,
            OpticalTitleReason::PartOfClip => Self::PartOfClip,
            OpticalTitleReason::TooLarge => Self::TooLarge,
            OpticalTitleReason::ReadError => Self::ReadError,
            OpticalTitleReason::HashMismatch => Self::HashMismatch,
            OpticalTitleReason::Failed => Self::Failed,
            OpticalTitleReason::Skipped => Self::Skipped,
            OpticalTitleReason::NotRead => Self::NotRead,
            OpticalTitleReason::NotDecrypted => Self::NotDecrypted,
            OpticalTitleReason::SyncLost => Self::SyncLost,
            OpticalTitleReason::LibraryEnded => Self::LibraryEnded,
            OpticalTitleReason::LibraryMissing => Self::LibraryMissing,
            OpticalTitleReason::LibraryNotLoaded => Self::LibraryNotLoaded,
            OpticalTitleReason::DiscNotOpened => Self::DiscNotOpened,
            OpticalTitleReason::DiscChanged => Self::DiscChanged,
            OpticalTitleReason::NoRegistration => Self::NoRegistration,
            OpticalTitleReason::NotOnDisc => Self::NotOnDisc,
            OpticalTitleReason::Stopped => Self::Stopped,
            OpticalTitleReason::TimedOut => Self::TimedOut,
            OpticalTitleReason::NoRoom => Self::NoRoom,
            OpticalTitleReason::NotWritten => Self::NotWritten,
            OpticalTitleReason::HelperFailed => Self::HelperFailed,
        }
    }
}

impl From<OpticalTitleNotOfferedReason> for OpticalTitleReasonValue {
    fn from(value: OpticalTitleNotOfferedReason) -> Self {
        match value {
            OpticalTitleNotOfferedReason::NavigationUnsupported => Self::NavigationUnsupported,
            OpticalTitleNotOfferedReason::Unsupported => Self::Unsupported,
            OpticalTitleNotOfferedReason::Still => Self::Still,
            OpticalTitleNotOfferedReason::RepeatsClip => Self::RepeatsClip,
            OpticalTitleNotOfferedReason::Reader(reason) => reason.into(),
        }
    }
}

impl From<OpticalTitleNotOffered> for OpticalTitleNotOfferedPayload {
    fn from(title: OpticalTitleNotOffered) -> Self {
        Self {
            disc_title_id: ID(title.disc_title_id),
            reason: title.reason.into(),
            navigation: title.navigation.into_iter().map(Into::into).collect(),
            unsupported_causes: title
                .unsupported_causes
                .into_iter()
                .map(Into::into)
                .collect(),
            duration_seconds: title.duration_seconds,
        }
    }
}

impl From<OpticalTitlesNotOfferedPage> for OpticalTitleNotOfferedConnectionPayload {
    fn from(page: OpticalTitlesNotOfferedPage) -> Self {
        Self {
            scanned: page.scanned,
            titles: page.titles.into_iter().map(Into::into).collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

impl From<OpticalExistingFiles> for OpticalExistingFilesValue {
    fn from(value: OpticalExistingFiles) -> Self {
        match value {
            OpticalExistingFiles::Replace => Self::Replace,
            OpticalExistingFiles::Keep => Self::Keep,
        }
    }
}

impl From<OpticalExistingFilesValue> for OpticalExistingFiles {
    fn from(value: OpticalExistingFilesValue) -> Self {
        match value {
            OpticalExistingFilesValue::Replace => Self::Replace,
            OpticalExistingFilesValue::Keep => Self::Keep,
        }
    }
}

impl From<OpticalStartWarning> for OpticalStartWarningPayload {
    fn from(value: OpticalStartWarning) -> Self {
        match value {
            OpticalStartWarning::TranscodingPaused => Self {
                kind: OpticalStartWarningKindValue::TranscodingPaused,
                opens_at: None,
            },
            OpticalStartWarning::OutsideSchedule { opens_at } => Self {
                kind: OpticalStartWarningKindValue::OutsideSchedule,
                opens_at,
            },
        }
    }
}

impl From<OpticalPlannedWork> for OpticalPlannedWorkValue {
    fn from(value: OpticalPlannedWork) -> Self {
        match value {
            OpticalPlannedWork::Remux => Self::Remux,
            OpticalPlannedWork::Transcode => Self::Transcode,
        }
    }
}

impl From<OpticalStartCheck> for OpticalStartCheckPayload {
    fn from(check: OpticalStartCheck) -> Self {
        let (refusal_code, refusal_facts) = check.refusal.map_or((None, None), |refusal| {
            (Some(refusal.code.to_owned()), facts_json(refusal.facts))
        });
        let ids = |ids: Vec<String>| ids.into_iter().map(ID).collect();
        let (transcode_profile_id, transcode_profile_name) = check
            .transcode_profile
            .map(|profile| (ID(profile.id), profile.name))
            .unzip();
        Self {
            planned_work: check.planned_work.map(Into::into),
            transcode_profile_id,
            transcode_profile_name,
            chosen_titles_bytes: check.chosen_titles_bytes.map(long),
            copy_mode: check.copy_mode.map(Into::into),
            read_bytes: check.read_bytes.map(long),
            refusal_code,
            refusal_facts,
            warnings: check.warnings.into_iter().map(Into::into).collect(),
            title_ids_with_files: ids(check.titles_with_files),
            title_ids_losing_dolby_vision: ids(check.titles_losing_dolby_vision),
        }
    }
}

impl From<OpticalTitleStage> for OpticalTitleStageValue {
    fn from(value: OpticalTitleStage) -> Self {
        match value {
            OpticalTitleStage::WaitingForDisc => Self::WaitingForDisc,
            OpticalTitleStage::Queued => Self::Queued,
            OpticalTitleStage::Paused => Self::Paused,
            OpticalTitleStage::Copying => Self::Copying,
            OpticalTitleStage::Encoding => Self::Encoding,
            OpticalTitleStage::Joining => Self::Joining,
            OpticalTitleStage::Placing => Self::Placing,
            OpticalTitleStage::Placed => Self::Placed,
            OpticalTitleStage::Held => Self::Held,
            OpticalTitleStage::Failed => Self::Failed,
            OpticalTitleStage::Cancelled => Self::Cancelled,
        }
    }
}

impl From<OpticalImportOverall> for OpticalImportProgressStateValue {
    fn from(value: OpticalImportOverall) -> Self {
        match value {
            OpticalImportOverall::Running => Self::Running,
            OpticalImportOverall::NeedsYou => Self::NeedsYou,
            OpticalImportOverall::Done => Self::Done,
            OpticalImportOverall::Ended => Self::Ended,
        }
    }
}

impl From<OpticalImportProgress> for OpticalImportProgressPayload {
    fn from(value: OpticalImportProgress) -> Self {
        Self {
            state: value.overall.into(),
            stage_counts: value
                .stages
                .into_iter()
                .map(|(stage, count)| OpticalImportStageCountPayload {
                    stage: stage.into(),
                    count: i32::try_from(count).unwrap_or(i32::MAX),
                })
                .collect(),
        }
    }
}

pub(crate) fn progress_not_loaded() -> graphql_turbo::Error {
    scryer_interface_core::to_gql_error(scryer_application::AppError::Repository(
        "the progress was not loaded".into(),
    ))
}

pub(crate) fn draft_not_loaded() -> graphql_turbo::Error {
    scryer_interface_core::to_gql_error(scryer_application::AppError::Repository(
        "the draft was not loaded".into(),
    ))
}

impl From<OpticalDraftTitleState> for OpticalDraftTitleStateValue {
    fn from(value: OpticalDraftTitleState) -> Self {
        match value {
            OpticalDraftTitleState::Undecided => Self::Undecided,
            OpticalDraftTitleState::Chosen => Self::Chosen,
            OpticalDraftTitleState::Cleared => Self::Cleared,
            OpticalDraftTitleState::Removed => Self::Removed,
        }
    }
}

impl From<OpticalDraftTitleStateValue> for OpticalDraftTitleState {
    fn from(value: OpticalDraftTitleStateValue) -> Self {
        match value {
            OpticalDraftTitleStateValue::Undecided => Self::Undecided,
            OpticalDraftTitleStateValue::Chosen => Self::Chosen,
            OpticalDraftTitleStateValue::Cleared => Self::Cleared,
            OpticalDraftTitleStateValue::Removed => Self::Removed,
        }
    }
}

impl From<OpticalDraftOrigin> for OpticalDraftOriginValue {
    fn from(value: OpticalDraftOrigin) -> Self {
        match value {
            OpticalDraftOrigin::Operator => Self::Operator,
            OpticalDraftOrigin::Suggested => Self::Suggested,
        }
    }
}

impl From<OpticalDraftOriginValue> for OpticalDraftOrigin {
    fn from(value: OpticalDraftOriginValue) -> Self {
        match value {
            OpticalDraftOriginValue::Operator => Self::Operator,
            OpticalDraftOriginValue::Suggested => Self::Suggested,
        }
    }
}

impl From<OpticalDraftTitleInput> for OpticalDraftTitleEdit {
    fn from(value: OpticalDraftTitleInput) -> Self {
        Self {
            disc_title_id: value.disc_title_id.0,
            state: value.state.into(),
            episode_ids: value.episode_ids.into_iter().map(|id| id.0).collect(),
            asked_for: value.asked_for,
        }
    }
}

impl From<OpticalDraft> for OpticalImportDraftPayload {
    fn from(draft: OpticalDraft) -> Self {
        let chapter = |n: u32| i32::try_from(n).unwrap_or(i32::MAX);
        Self {
            title_id: draft.title_id.map(ID),
            title_name: draft.title_name,
            title_facet: draft.title_facet.map(MediaFacetValue::from_domain),
            quality_profile_id: draft.quality_profile_id.map(ID),
            titles: draft
                .titles
                .into_iter()
                .map(|title| OpticalDraftTitlePayload {
                    disc_title_id: ID(title.disc_title_id),
                    state: title.state.into(),
                    origin: title.origin.into(),
                    asked_for: title.asked_for,
                    episode_ids: title.episode_ids.into_iter().map(ID).collect(),
                })
                .collect(),
            pieces: draft
                .pieces
                .into_iter()
                .map(|pieces| OpticalDraftTitlePiecesPayload {
                    disc_title_id: ID(pieces.disc_title_id),
                    first_chapters: pieces.first_chapters.into_iter().map(chapter).collect(),
                    last_chapter: pieces.last_chapter.map(chapter),
                })
                .collect(),
        }
    }
}

pub(crate) fn facts_json(facts: Vec<RefusalFact>) -> Option<Json<serde_json::Value>> {
    (!facts.is_empty()).then(|| {
        Json(serde_json::Value::Object(
            facts
                .into_iter()
                .map(|fact| {
                    let value = match fact.value {
                        RefusalFactValue::Text(text) => serde_json::Value::String(text),
                        RefusalFactValue::List(items) => serde_json::Value::Array(
                            items.into_iter().map(serde_json::Value::String).collect(),
                        ),
                    };
                    (fact.key.to_owned(), value)
                })
                .collect(),
        ))
    })
}

/// The reader an import names: the running read's as its worker says it,
/// else the one of its last read.
pub(crate) fn reader_of(row: &OpticalImport) -> Option<OpticalReaderKind> {
    match row.read_phase {
        OpticalReadPhase::Reading => row.reader_progress.and_then(|progress| progress.reader),
        _ => row.reader_kind,
    }
}

impl OpticalImportPayload {
    /// The import as `viewer` sees it; `viewer` is `None` only when the
    /// query does not select `viewerCanCancel`, and each of `parts` is empty
    /// only when it does not select that.
    pub fn new(
        row: OpticalImport,
        viewer: Option<&OpticalImportViewer>,
        parts: &mut ImportParts,
    ) -> Self {
        let progress = parts.progress.remove(&row.id).map(Into::into);
        let draft = parts.drafts.remove(&row.id).map(Into::into);
        let start_waiting = row.state == OpticalImportState::Open && row.start_waiting.is_some();
        let viewer_can_cancel = viewer.is_some_and(|viewer| viewer.may_cancel(&row));
        let attention_facts = facts_json(optical_attention_facts(&row));
        let disc_release = row.disc_release().into();
        let reader_kind = reader_of(&row).map(Into::into);
        let readers_tried = optical_readers_tried(&row)
            .into_iter()
            .map(|tried| OpticalReaderTriedPayload {
                reader: tried.reader.into(),
                end_code: tried.end,
                cause: tried.cause.map(Into::into),
                read_bytes: tried.read_bytes.map(long),
                total_bytes: tried.total_bytes.map(long),
            })
            .collect();
        let unanswered_of_worker = row.unvouched_unanswered().then(|| row.worker_id.clone());
        let accepted = row.answers.unvouched_accepted;
        let answers = OpticalImportAnswersPayload {
            accept_unvouched: accepted.is_some(),
            accepted_at: accepted.as_ref().map(|given| given.at),
            accepted_by: accepted.and_then(|given| given.by_name),
            existing_files: row.answers.existing_files.map(Into::into),
            unanswered_of_worker,
        };
        Self {
            id: ID(row.id),
            drive_id: ID(format!("{}:{}", row.worker_id, row.drive_id)),
            worker_id: ID(row.worker_id),
            disc_label: row.disc_label,
            disc_type: row.disc_type.map(Into::into),
            state: row.state.into(),
            read_phase: row.read_phase.into(),
            selection_phase: row.selection_phase.into(),
            attempt: i32::try_from(row.attempt).unwrap_or(i32::MAX),
            read_attempts: OpticalReadAttemptsPayload::of(row.attempts),
            attention_code: row.attention_code,
            attention_facts,
            reader_kind,
            readers_tried,
            read_detail: row.read_detail,
            read_cause: row.read_cause.map(Into::into),
            reader_choice: row.reader_choice.map(Into::into),
            hashes_unverified: row.hashes_unverified,
            earlier_read_kept: row.earlier_read_kept,
            disc_release,
            disc_eject_code: row.disc_eject_code.map(Into::into),
            copy_mode: row.copy_mode.into(),
            disc_place: row.disc_place.place.into(),
            disc_upload_reason: row.disc_place.upload_reason.map(Into::into),
            title_scan: row.title_scan.into(),
            title_scan_code: row.title_scan_code,
            start_waiting,
            same_disc_import_id: row
                .same_disc_import_id
                .filter(|id| parts.openable.contains(id))
                .map(ID),
            total_bytes: long(row.total_bytes),
            received_bytes: long(row.received_bytes),
            reader_read_bytes: row
                .reader_progress
                .map(|progress| long(progress.read_bytes)),
            reader_total_bytes: row
                .reader_progress
                .map(|progress| long(progress.total_bytes)),
            reader_phase: row.reader_progress.map(|progress| progress.phase.into()),
            title_id: row.title_id.map(ID),
            title_name: row.title_name,
            title_facet: row
                .title_facet
                .as_deref()
                .and_then(MediaFacet::parse)
                .map(MediaFacetValue::from_domain),
            quality_profile_id: row.quality_profile_id.map(ID),
            quality_profile_name: row.quality_profile_name,
            answers,
            expires_at: row.expires_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
            viewer_can_cancel,
            progress,
            draft,
        }
    }
}

impl OpticalImportConnectionPayload {
    /// The page as `viewer` sees it, as [`OpticalImportPayload::new`].
    pub fn new(
        page: OpticalImportPage,
        viewer: Option<&OpticalImportViewer>,
        parts: &mut ImportParts,
    ) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|row| OpticalImportPayload::new(row, viewer, parts))
                .collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

impl From<OpticalDiscTitlePage> for OpticalDiscTitleConnectionPayload {
    fn from(page: OpticalDiscTitlePage) -> Self {
        Self {
            hold_reason_code: page.hold_reason.map(|reason| reason.code().to_owned()),
            automatic_title_id: page.automatic_title_id,
            title_count: i32::try_from(page.title_count).unwrap_or(i32::MAX),
            titles: page.titles.into_iter().map(Into::into).collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

impl From<OpticalTitlePiecesInput> for OpticalTitlePieces {
    fn from(value: OpticalTitlePiecesInput) -> Self {
        // No title has a chapter 0, so a negative one is refused as that is.
        let chapter = |n: i32| u32::try_from(n).unwrap_or(0);
        Self {
            title_id: value.title_id,
            first_chapters: value.first_chapters.into_iter().map(chapter).collect(),
            last_chapter: value.last_chapter.map(chapter),
        }
    }
}

impl From<OpticalEpisodeSuggestionStatus> for OpticalEpisodeSuggestionStatusValue {
    fn from(value: OpticalEpisodeSuggestionStatus) -> Self {
        match value {
            OpticalEpisodeSuggestionStatus::Off => Self::Off,
            OpticalEpisodeSuggestionStatus::NotSeries => Self::NotSeries,
            OpticalEpisodeSuggestionStatus::NoRecord => Self::NoRecord,
            OpticalEpisodeSuggestionStatus::NoComparableId => Self::NoComparableId,
            OpticalEpisodeSuggestionStatus::OtherTitle => Self::OtherTitle,
            OpticalEpisodeSuggestionStatus::Unavailable => Self::Unavailable,
            OpticalEpisodeSuggestionStatus::Available => Self::Available,
        }
    }
}

impl From<OpticalMenuTextStatus> for OpticalMenuTextStatusValue {
    fn from(value: OpticalMenuTextStatus) -> Self {
        match value {
            OpticalMenuTextStatus::NotSeries => Self::NotSeries,
            OpticalMenuTextStatus::NoMenu => Self::NoMenu,
            OpticalMenuTextStatus::NoTitles => Self::NoTitles,
            OpticalMenuTextStatus::NotReady => Self::NotReady,
            OpticalMenuTextStatus::Unavailable => Self::Unavailable,
            OpticalMenuTextStatus::Read => Self::Read,
            OpticalMenuTextStatus::Failed => Self::Failed,
        }
    }
}

impl From<OpticalEpisodeSuggestionSource> for OpticalEpisodeSuggestionSourceValue {
    fn from(value: OpticalEpisodeSuggestionSource) -> Self {
        match value {
            OpticalEpisodeSuggestionSource::TheDiscDb => Self::TheDiscDb,
            OpticalEpisodeSuggestionSource::MenuText => Self::MenuText,
            OpticalEpisodeSuggestionSource::MenuPageLink => Self::MenuPageLink,
        }
    }
}

impl From<OpticalEpisodeSuggestionPage> for OpticalEpisodeSuggestionConnectionPayload {
    fn from(page: OpticalEpisodeSuggestionPage) -> Self {
        Self {
            status: page.status.into(),
            menu_text: page.menu_text.into(),
            suggestions: page
                .suggestions
                .into_iter()
                .map(|each| OpticalEpisodeSuggestionPayload {
                    title_id: each.title_id,
                    episode_id: ID(each.episode_id),
                    sources: each.sources.into_iter().map(Into::into).collect(),
                })
                .collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

impl From<DiscImportTitleState> for OpticalImportTitleStateValue {
    fn from(value: DiscImportTitleState) -> Self {
        match value {
            DiscImportTitleState::Pending => Self::Pending,
            DiscImportTitleState::Running => Self::Running,
            DiscImportTitleState::Placed => Self::Placed,
            DiscImportTitleState::Held => Self::Held,
            DiscImportTitleState::Failed => Self::Failed,
            DiscImportTitleState::Cancelled => Self::Cancelled,
        }
    }
}

impl From<OpticalImportTitleView> for OpticalImportTitlePayload {
    fn from(view: OpticalImportTitleView) -> Self {
        let OpticalImportTitleView {
            title,
            progress,
            evidence,
            reread,
        } = view;
        let reason_facts = facts_json(scryer_application::optical::disc_title_reason_facts(&title));
        Self {
            disc_title_id: ID(title.disc_title_id),
            episode_ids: title.episode_ids.into_iter().map(ID).collect(),
            state: title.state.into(),
            reason_facts,
            unreadable_accepted: title.unreadable_accepted,
            evidence: evidence.map(|found| OpticalTitleEvidencePayload::new(found, reread)),
            reason_code: title.reason_code,
            updated_at: title.updated_at,
            progress,
        }
    }
}
