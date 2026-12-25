//! Optical imports as the API gives them: one import, a page of them, and
//! the titles of an import's disc.

use crate::optical_read_cause::OpticalReadCausePayload;
use crate::optical_read_evidence::OpticalTitleEvidencePayload;
use async_graphql::{
    ComplexObject, Context, Enum, ID, InputObject, Json, Result as GqlResult, SimpleObject,
};
use chrono::{DateTime, Utc};
use scryer_application::optical::{
    OpticalCopyChoices, OpticalDiscTitlePage, OpticalEpisodeSuggestionPage,
    OpticalEpisodeSuggestionSource, OpticalEpisodeSuggestionStatus, OpticalImportOverall,
    OpticalImportPage, OpticalImportProgress, OpticalImportTitleView, OpticalImportViewer,
    OpticalMenuTextStatus, OpticalStartCheck, OpticalStartWarning, OpticalTitleNotOffered,
    OpticalTitleNotOfferedReason, OpticalTitlePieces, OpticalTitleProgress, OpticalTitleStage,
    OpticalTitlesNotOfferedPage, optical_attention_facts, optical_readers_tried,
};
use scryer_application::{RefusalFact, RefusalFactValue};
use scryer_domain::{
    DiscImportTitleState, MOST_OPTICAL_READ_ATTEMPTS, MediaFacet, OpticalCopyMode,
    OpticalDiscPlace, OpticalDiscRelease, OpticalDiscType, OpticalEjectCode, OpticalExistingFiles,
    OpticalImport, OpticalImportState, OpticalReadAttempts, OpticalReadFailure, OpticalReadPhase,
    OpticalReaderKind, OpticalReaderPhase, OpticalSelectionPhase, OpticalTitleReason,
    OpticalTitleScan, OpticalUploadReason,
};
use scryer_interface_core::app_from_ctx;
use scryer_interface_media::mappers::from_job_run_progress;
use scryer_interface_media::types::{
    JobRunProgressPayload, Long, ManualImportDiscFolderTitlePayload,
    MediaDvdNavigationWarningValue, MediaFacetValue,
};
use std::collections::HashMap;

/// Whether an optical import is still live.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalImportState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalImportStateValue {
    /// The import is inspected, read or waits for its titles to be picked.
    Open,
    /// Every picked title was imported.
    Completed,
    /// Someone cancelled it.
    Cancelled,
    /// Its copy was idle for too long and was removed.
    Expired,
    /// It ended on a failure.
    Failed,
}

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

/// Whether the worker's reader still reads the disc of a running read.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReaderPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReaderPhaseValue {
    /// The reader is opening the disc and has read none of it yet.
    Preparing,
    /// The reader is reading the disc.
    Reading,
    /// The reader has ended, and the worker checks what it read before
    /// sending it.
    Checking,
    /// The reader has ended, however far it read; what it read may still be
    /// on its way to Scryer.
    Finished,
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

/// Whether an import still needs its disc in the drive.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscRelease", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscReleaseValue {
    /// The import may still read the disc: leave it in the drive.
    Needed,
    /// The read ended with every file: the disc can be removed.
    Removable,
    /// The read ended and Scryer ejected the disc.
    Ejected,
    /// The read ended; ejecting the disc after it failed, for the reason
    /// in `discEjectCode`. The disc can still be removed by hand.
    EjectFailed,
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

/// Why the disc of an import was not ejected. Each value is the refusal
/// reason of the same name.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalEjectCode")]
pub enum OpticalEjectCodeValue {
    /// Disc reading is off on the worker.
    #[graphql(name = "OPTICAL_DISABLED")]
    Disabled,
    /// The worker no longer has the drive, or its system gave no reason.
    #[graphql(name = "OPTICAL_DRIVE_NOT_FOUND")]
    DriveNotFound,
    /// Something else holds the drive.
    #[graphql(name = "OPTICAL_DRIVE_BUSY")]
    DriveBusy,
    /// The worker may not open the drive.
    #[graphql(name = "OPTICAL_DRIVE_PERMISSION_DENIED")]
    DrivePermissionDenied,
    /// The drive holds another disc by now.
    #[graphql(name = "OPTICAL_DISC_CHANGED")]
    DiscChanged,
    /// The drive is empty.
    #[graphql(name = "OPTICAL_DISC_REMOVED")]
    DiscRemoved,
    /// The drive is not ready.
    #[graphql(name = "OPTICAL_DISC_UNREADABLE")]
    DiscUnreadable,
    /// The worker disconnected or did not answer in time.
    #[graphql(name = "OPTICAL_WORKER_DISCONNECTED")]
    WorkerDisconnected,
    /// The eject failed for a reason Scryer does not know, or Scryer
    /// stopped before it was done.
    #[graphql(name = "OPTICAL_EJECT_FAILED")]
    Failed,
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

/// Where the disc's read stands.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReadPhaseValue {
    /// Inspected; no read was started.
    None,
    /// The disc's navigation files are being read.
    Navigating,
    /// Reading the navigation files failed.
    NavigationFailed,
    /// The read waits for its turn.
    Queued,
    /// The disc is being read.
    Reading,
    /// The read waits for the disc to be put back.
    HeldForDisc,
    /// The read waits for its worker to connect.
    WaitingForWorker,
    /// The disc is read into Scryer's scratch.
    Ready,
    /// The read failed.
    Failed,
    /// Every attempt of the read failed on its reader, and the read waits
    /// for someone: `startOpticalImport` gives it a new set of attempts and
    /// `cancelOpticalImport` ends it. The files it finished are kept.
    Paused,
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

/// How an attempt at reading a disc failed, where another may do better.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReadFailure")]
pub enum OpticalReadFailureValue {
    /// Files of the disc could not be read whole.
    #[graphql(name = "OPTICAL_DISC_UNREADABLE")]
    DiscUnreadable,
    /// The drive reported an error reading the disc.
    #[graphql(name = "OPTICAL_DRIVE_READ_ERROR")]
    ReadError,
    /// What was read does not match the disc's own hashes.
    #[graphql(name = "OPTICAL_READ_HASH_MISMATCH")]
    HashMismatch,
    /// The reader stopped making progress.
    #[graphql(name = "OPTICAL_READER_STALLED")]
    Stalled,
    /// The reader failed or crashed.
    #[graphql(name = "OPTICAL_READER_FAILED")]
    ReaderFailed,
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

/// How far a read has come over its attempts. A failed attempt leaves the
/// files it finished to the next one, which sends only the others.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReadAttempts")]
pub struct OpticalReadAttemptsPayload {
    /// The attempt under way, waiting or last ended, counted from 1.
    attempt: i32,
    /// The most attempts a read gets before it pauses.
    most_attempts: i32,
    /// Files, or chosen titles, Scryer holds whole of the read.
    finished_files: i32,
    /// Of how many the read is for; 0 while that is unknown.
    total_files: i32,
    /// How the last attempt that failed ended; null when none did.
    last_failure: Option<OpticalReadFailureValue>,
    /// When the next attempt starts at the earliest; null unless the read
    /// waits to be tried again.
    retry_at: Option<DateTime<Utc>>,
}

impl OpticalReadAttemptsPayload {
    /// `None` for an import no read was started for.
    fn of(attempts: OpticalReadAttempts) -> Option<Self> {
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

/// Whether the titles to import are confirmed.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalSelectionPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalSelectionPhaseValue {
    /// No titles are confirmed yet.
    Awaiting,
    /// The titles to import are confirmed.
    Confirmed,
}

impl From<OpticalSelectionPhase> for OpticalSelectionPhaseValue {
    fn from(value: OpticalSelectionPhase) -> Self {
        match value {
            OpticalSelectionPhase::Awaiting => Self::Awaiting,
            OpticalSelectionPhase::Confirmed => Self::Confirmed,
        }
    }
}

/// A program that reads a disc's streams.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReaderKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReaderKindValue {
    /// FreeMKV.
    FreeMkv,
    /// MakeMKV.
    MakeMkv,
}

impl From<OpticalReaderKindValue> for OpticalReaderKind {
    fn from(value: OpticalReaderKindValue) -> Self {
        match value {
            OpticalReaderKindValue::FreeMkv => Self::FreeMkv,
            OpticalReaderKindValue::MakeMkv => Self::MakeMkv,
        }
    }
}

impl From<OpticalReaderKind> for OpticalReaderKindValue {
    fn from(value: OpticalReaderKind) -> Self {
        match value {
            OpticalReaderKind::FreeMkv => Self::FreeMkv,
            OpticalReaderKind::MakeMkv => Self::MakeMkv,
        }
    }
}

/// The kind of disc an import holds.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscType", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscTypeValue {
    /// Blu-ray.
    BluRay,
    /// UHD Blu-ray.
    Uhd,
    /// DVD.
    Dvd,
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

/// What a disc's read copies.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalCopyMode", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalCopyModeValue {
    /// The whole disc, decrypted; titles are copied from it after the read.
    WholeDisc,
    /// Only the titles chosen before the read, each remuxed by MakeMKV.
    SelectedTitles,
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

/// Where a read leaves the disc its titles are made from.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscPlace", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscPlaceValue {
    /// In Scryer's scratch: the worker sends every file it read.
    Scryer,
    /// On the worker that read it, which makes the titles from its own copy
    /// and sends only those.
    Worker,
}

impl From<OpticalDiscPlace> for OpticalDiscPlaceValue {
    fn from(value: OpticalDiscPlace) -> Self {
        match value {
            OpticalDiscPlace::Scryer => Self::Scryer,
            OpticalDiscPlace::Worker => Self::Worker,
        }
    }
}

/// Why a whole disc is sent to Scryer and does not stay on the worker that
/// reads it. Each value is the `OPTICAL_*` code Scryer stores.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalUploadReason")]
pub enum OpticalUploadReasonValue {
    /// The quality profile encodes the titles, and the worker that reads the
    /// disc cannot encode them from its own copy.
    #[graphql(name = "OPTICAL_UPLOAD_PROFILE_ENCODES")]
    ProfileEncodes,
    /// A DVD's titles are copied from the disc folder Scryer has.
    #[graphql(name = "OPTICAL_UPLOAD_DISC_FORMAT")]
    DiscFormat,
    /// No title was chosen before the read, and they are chosen with
    /// previews of the disc Scryer has.
    #[graphql(name = "OPTICAL_UPLOAD_TITLES_NOT_CHOSEN")]
    TitlesNotChosen,
    /// The worker's version cannot make titles from its own copy.
    #[graphql(name = "OPTICAL_UPLOAD_WORKER_TOO_OLD")]
    WorkerTooOld,
    /// The worker reads discs, but cannot copy a title's streams.
    #[graphql(name = "OPTICAL_UPLOAD_WORKER_CANNOT_COPY")]
    WorkerCannotCopy,
    /// Scryer has some of the disc from an earlier read already.
    #[graphql(name = "OPTICAL_UPLOAD_ALREADY_STARTED")]
    AlreadyStarted,
}

impl From<OpticalUploadReason> for OpticalUploadReasonValue {
    fn from(value: OpticalUploadReason) -> Self {
        match value {
            OpticalUploadReason::ProfileEncodes => Self::ProfileEncodes,
            OpticalUploadReason::DiscFormat => Self::DiscFormat,
            OpticalUploadReason::TitlesNotChosen => Self::TitlesNotChosen,
            OpticalUploadReason::WorkerTooOld => Self::WorkerTooOld,
            OpticalUploadReason::WorkerCannotCopy => Self::WorkerCannotCopy,
            OpticalUploadReason::AlreadyStarted => Self::AlreadyStarted,
        }
    }
}

/// How an import's disc can be read.
#[derive(SimpleObject)]
#[graphql(name = "OpticalCopyChoices")]
pub struct OpticalCopyChoicesPayload {
    /// What a read copies when its start names no mode.
    default: OpticalCopyModeValue,
    /// The modes a start may name now. `SELECTED_TITLES` is missing
    /// without a connected worker whose MakeMKV is registered and reads
    /// titles.
    available: Vec<OpticalCopyModeValue>,
}

impl From<OpticalCopyChoices> for OpticalCopyChoicesPayload {
    fn from(value: OpticalCopyChoices) -> Self {
        let mut available = vec![OpticalCopyModeValue::WholeDisc];
        if value.titles {
            available.push(OpticalCopyModeValue::SelectedTitles);
        }
        Self {
            default: value.default.into(),
            available,
        }
    }
}

/// Where MakeMKV's scan of a disc for its titles stands.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalTitleScan", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalTitleScanValue {
    /// The disc was not scanned.
    None,
    /// MakeMKV scans the disc now.
    Scanning,
    /// The scan ended: `opticalTitlesNotOffered` includes what it found.
    Ready,
    /// The scan failed, for the reason in `titleScanCode`.
    Failed,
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

/// Why a title of a disc is not offered, or cannot be read alone.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalTitleReason")]
pub enum OpticalTitleReasonValue {
    /// MakeMKV has no title that matches it.
    #[graphql(name = "OPTICAL_TITLE_NOT_MAPPED")]
    NotMapped,
    /// MakeMKV does not list its playlist.
    #[graphql(name = "OPTICAL_TITLE_NOT_LISTED")]
    NotListed,
    /// MakeMKV offers it only as part of a longer title.
    #[graphql(name = "OPTICAL_TITLE_CLIP_NOT_OFFERED")]
    ClipNotOffered,
    /// MakeMKV lists its playlist as more than one title.
    #[graphql(name = "OPTICAL_TITLE_LISTED_MORE_THAN_ONCE")]
    ListedMoreThanOnce,
    /// MakeMKV's title plays other clips.
    #[graphql(name = "OPTICAL_TITLE_CLIPS_DIFFER")]
    ClipsDiffer,
    /// MakeMKV does not say which clips its title plays.
    #[graphql(name = "OPTICAL_TITLE_CLIPS_UNKNOWN")]
    ClipsUnknown,
    /// MakeMKV does not name the file it would write.
    #[graphql(name = "OPTICAL_TITLE_OUTPUT_UNNAMED")]
    OutputUnnamed,
    /// It plays only a part of its clip.
    #[graphql(name = "OPTICAL_TITLE_PART_OF_CLIP")]
    PartOfClip,
    /// Its file grew larger than it may.
    #[graphql(name = "OPTICAL_TITLE_TOO_LARGE")]
    TooLarge,
    /// The disc could not be read where it is.
    #[graphql(name = "OPTICAL_TITLE_READ_ERROR")]
    ReadError,
    /// The disc's hashes do not match where it is.
    #[graphql(name = "OPTICAL_TITLE_HASH_MISMATCH")]
    HashMismatch,
    /// MakeMKV did not make its file.
    #[graphql(name = "OPTICAL_TITLE_READ_FAILED")]
    Failed,
    /// The read ended before its turn.
    #[graphql(name = "OPTICAL_TITLE_READ_SKIPPED")]
    Skipped,
    /// No read delivered it yet.
    #[graphql(name = "OPTICAL_TITLE_NOT_READ")]
    NotRead,
    /// Scryer could not follow its navigation, for what `navigation` names,
    /// so it cannot tell what the title plays.
    #[graphql(name = "OPTICAL_TITLE_NAVIGATION_UNSUPPORTED")]
    NavigationUnsupported,
    /// Scryer cannot read what it plays.
    #[graphql(name = "OPTICAL_TITLE_UNSUPPORTED")]
    Unsupported,
    /// It is a still picture.
    #[graphql(name = "OPTICAL_TITLE_STILL")]
    Still,
    /// It plays one of its clips more than once, as a loop behind a menu
    /// does.
    #[graphql(name = "OPTICAL_TITLE_REPEATS_CLIP")]
    RepeatsClip,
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
        }
    }
}

/// A title of a disc that is not offered.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleNotOffered")]
pub struct OpticalTitleNotOfferedPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    disc_title_id: ID,
    /// Why it is not.
    reason: OpticalTitleReasonValue,
    /// What of its navigation Scryer could not follow; empty for any reason
    /// but `OPTICAL_TITLE_NAVIGATION_UNSUPPORTED`.
    navigation: Vec<MediaDvdNavigationWarningValue>,
    /// Its length in seconds; null for a title MakeMKV cannot deliver alone.
    duration_seconds: Option<f64>,
}

impl From<OpticalTitleNotOffered> for OpticalTitleNotOfferedPayload {
    fn from(title: OpticalTitleNotOffered) -> Self {
        Self {
            disc_title_id: ID(title.disc_title_id),
            reason: title.reason.into(),
            navigation: title.navigation.into_iter().map(Into::into).collect(),
            duration_seconds: title.duration_seconds,
        }
    }
}

/// A page of the titles of an import's disc that are not offered.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleNotOfferedConnection")]
pub struct OpticalTitleNotOfferedConnectionPayload {
    /// Whether MakeMKV scanned the disc, so the titles it cannot deliver
    /// alone are among them. Until then nothing is known of those.
    scanned: bool,
    /// The titles of this page.
    titles: Vec<OpticalTitleNotOfferedPayload>,
    /// The cursor to pass as `after` for the next page.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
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

/// What becomes of a chosen episode or film that has a file already.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalExistingFiles", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalExistingFilesValue {
    /// The disc's copy replaces the file, as any upgrade does.
    Replace,
    /// The file stays, and the disc title is held with
    /// `OPTICAL_EXISTING_FILE_KEPT`.
    Keep,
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

/// What the operator answered ahead for an import.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportAnswers", complex)]
pub struct OpticalImportAnswersPayload {
    /// Titles nothing is known to be wrong with and nothing vouches for are
    /// used. Never covers damage, a title still scrambled or cut short, or a
    /// file two attempts got different bytes of.
    accept_unvouched: bool,
    /// Who accepted those; null when nobody did or the user is gone.
    accepted_by: Option<String>,
    /// When they were accepted; null when they were not.
    accepted_at: Option<DateTime<Utc>>,
    /// What becomes of a chosen episode or film with a file; null when it
    /// was not asked.
    existing_files: Option<OpticalExistingFilesValue>,
    /// The import's worker while an unvouched read is still to be answered.
    #[graphql(skip)]
    unanswered_of_worker: Option<String>,
}

#[ComplexObject]
impl OpticalImportAnswersPayload {
    /// What to offer as `acceptUnvouched` while nobody answered it: true when
    /// the import's worker has MakeMKV with a registration, its own or the key
    /// kept in Scryer. Null once it was answered, or the import ended.
    /// Nothing is accepted until the answer is sent.
    async fn accept_unvouched_default(&self, ctx: &Context<'_>) -> GqlResult<Option<bool>> {
        let Some(worker_id) = &self.unanswered_of_worker else {
            return Ok(None);
        };
        Ok(Some(
            app_from_ctx(ctx)?.optical_unvouched_default(worker_id),
        ))
    }
}

/// What does not stop a start, and makes its encodes wait.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalStartWarningKind",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalStartWarningKindValue {
    /// Transcoding is paused.
    TranscodingPaused,
    /// The schedule of the worker that has the disc, its own or the
    /// instance's, allows nothing now.
    OutsideSchedule,
}

/// Something to know before starting an import.
#[derive(SimpleObject)]
#[graphql(name = "OpticalStartWarning")]
pub struct OpticalStartWarningPayload {
    /// What it is.
    kind: OpticalStartWarningKindValue,
    /// When that worker's schedule next allows encodes; null when it never
    /// does, and for another kind.
    opens_at: Option<DateTime<Utc>>,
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

/// What starting an import as mapped and answered would meet.
#[derive(SimpleObject)]
#[graphql(name = "OpticalStartCheck")]
pub struct OpticalStartCheckPayload {
    /// Why the start would be refused, as the reason it would carry; null
    /// when the read would start.
    refusal_code: Option<String>,
    /// The facts beside `refusalCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none.
    refusal_facts: Option<Json<serde_json::Value>>,
    /// What does not stop the start and makes its encodes wait.
    warnings: Vec<OpticalStartWarningPayload>,
    /// The chosen disc titles whose episode or film has a file already, so
    /// that `existingFiles` needs an answer.
    title_ids_with_files: Vec<ID>,
    /// The chosen disc titles whose Dolby Vision the quality profile would
    /// lose.
    title_ids_losing_dolby_vision: Vec<ID>,
}

impl From<OpticalStartCheck> for OpticalStartCheckPayload {
    fn from(check: OpticalStartCheck) -> Self {
        let (refusal_code, refusal_facts) = check.refusal.map_or((None, None), |refusal| {
            (Some(refusal.code.to_owned()), facts_json(refusal.facts))
        });
        let ids = |ids: Vec<String>| ids.into_iter().map(ID).collect();
        Self {
            refusal_code,
            refusal_facts,
            warnings: check.warnings.into_iter().map(Into::into).collect(),
            title_ids_with_files: ids(check.titles_with_files),
            title_ids_losing_dolby_vision: ids(check.titles_losing_dolby_vision),
        }
    }
}

/// Where one chosen title stands on its way from the disc to the library.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalTitleStage", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalTitleStageValue {
    /// What it plays is not read from the disc yet.
    WaitingForDisc,
    /// Its disc is read and it waits for its turn.
    Queued,
    /// Its copy is paused and goes on when it is resumed.
    Paused,
    /// Its streams are copied out of the disc into one file.
    Copying,
    /// Its file is encoded as the quality profile says.
    Encoding,
    /// Its finished parts are joined and checked.
    Joining,
    /// Its file is verified and moved into the library.
    Placing,
    /// It is in the library.
    Placed,
    /// It waits for the operator; the title's `reasonCode` says why.
    Held,
    /// It ended without its file; the title's `reasonCode` says why.
    Failed,
    /// Its copy was cancelled.
    Cancelled,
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

/// Where an optical import stands as a whole.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalImportProgressState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalImportProgressStateValue {
    /// It goes on by itself.
    Running,
    /// Some of it goes no further until the operator does something, though
    /// other titles may still go on.
    NeedsYou,
    /// Every chosen title is in the library, but for those the operator
    /// cancelled.
    Done,
    /// It was cancelled, expired or failed, or every chosen title was
    /// cancelled.
    Ended,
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

/// How many of an import's chosen titles stand at one stage.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalImportStageCount")]
pub struct OpticalImportStageCountPayload {
    /// The stage.
    stage: OpticalTitleStageValue,
    /// How many titles are at it, never 0.
    count: i32,
}

/// How far an optical import has come, from its disc to the library.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalImportProgress")]
pub struct OpticalImportProgressPayload {
    /// Where the import stands as a whole.
    state: OpticalImportProgressStateValue,
    /// How many chosen titles stand at each stage, in the order a title goes
    /// through them, one entry for each stage a title is at; empty before
    /// titles are confirmed.
    stage_counts: Vec<OpticalImportStageCountPayload>,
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

fn progress_not_loaded() -> async_graphql::Error {
    scryer_interface_core::to_gql_error(scryer_application::AppError::Repository(
        "the progress was not loaded".into(),
    ))
}

/// One reader a read tried, and how it ended.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReaderTried")]
pub struct OpticalReaderTriedPayload {
    /// The reader.
    reader: OpticalReaderKindValue,
    /// The code it ended with; null while it runs or when its files were
    /// used.
    end_code: Option<String>,
    /// What made it end so and the facts of it, when the worker told.
    cause: Option<OpticalReadCausePayload>,
    /// Bytes it said it had read, never more than `totalBytes`; null when
    /// it did not start to read or that is not known.
    read_bytes: Option<Long>,
    /// Bytes there were for it to read, null with `readBytes`. Of a read of
    /// chosen titles the most they may take, so a reader that ends well can
    /// stay below it.
    total_bytes: Option<Long>,
}

/// An optical import: a disc inspected in a drive, its read, and where it
/// stands. Carries no selection.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImport", complex)]
pub struct OpticalImportPayload {
    /// Identifies the import to the queries and mutations; not for display.
    id: ID,
    /// The drive the disc is in, as `opticalDrives` names it; not for
    /// display.
    drive_id: ID,
    /// The worker the drive is attached to; not for display.
    worker_id: ID,
    /// The disc's label, when it has one.
    disc_label: Option<String>,
    /// The kind of disc; null until it is inspected.
    disc_type: Option<OpticalDiscTypeValue>,
    /// Whether the import is still live.
    state: OpticalImportStateValue,
    /// Where the read stands.
    read_phase: OpticalReadPhaseValue,
    /// Whether the titles to import are confirmed.
    selection_phase: OpticalSelectionPhaseValue,
    /// How many times the read was started.
    attempt: i32,
    /// How far the read came over its attempts; null before one is started.
    read_attempts: Option<OpticalReadAttemptsPayload>,
    /// Why the import needs attention, as an `OPTICAL_*` code; null when it
    /// needs none.
    attention_code: Option<String>,
    /// The facts beside `attentionCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none.
    attention_facts: Option<Json<serde_json::Value>>,
    /// The reader of the current or last read; null before one ran, and
    /// while a read runs until its worker says which reader started.
    reader_kind: Option<OpticalReaderKindValue>,
    /// The readers the read tried, in order.
    readers_tried: Vec<OpticalReaderTriedPayload>,
    /// What the worker said of a read that did not end well, in its own
    /// words and untranslated: a line for each reader it has a cause for,
    /// at most 4096 bytes. For people; `attentionCode` and `readersTried`
    /// say what happened. Null when it said nothing.
    read_detail: Option<String>,
    /// What ended the last read before any reader took part, and the facts
    /// of it; null when a reader ended it (see `readersTried`) or the worker
    /// told nothing.
    read_cause: Option<OpticalReadCausePayload>,
    /// The reader named for the next read, which then runs alone without
    /// fallback; null reads with the default order.
    reader_choice: Option<OpticalReaderKindValue>,
    /// The last read's reader could not check the disc's hashes, so its
    /// files were read without that check. Not a failure.
    hashes_unverified: bool,
    /// Reading the disc again failed before it delivered its files, and the
    /// import went back to the read before it: `readPhase` is `READY` with
    /// that read's files, which can still be accepted. `attentionCode`,
    /// `readersTried`, `readDetail` and `readCause` tell of the read that
    /// failed.
    earlier_read_kept: bool,
    /// Whether the import still needs its disc in the drive.
    disc_release: OpticalDiscReleaseValue,
    /// Why ejecting the disc after its read failed; null unless
    /// `discRelease` is `EJECT_FAILED`.
    disc_eject_code: Option<OpticalEjectCodeValue>,
    /// What the last started read copies; the whole disc before one started.
    copy_mode: OpticalCopyModeValue,
    /// Where the last started read leaves the disc; `SCRYER` before one
    /// started.
    disc_place: OpticalDiscPlaceValue,
    /// Why the whole disc is sent to Scryer; null when it stays on its
    /// worker, when only chosen titles are read, and before a read started.
    disc_upload_reason: Option<OpticalUploadReasonValue>,
    /// Where MakeMKV's scan of the disc for its titles stands, which a read
    /// of chosen titles needs first.
    title_scan: OpticalTitleScanValue,
    /// Why that scan failed, as an `OPTICAL_*` code; null unless
    /// `titleScan` is `FAILED`.
    title_scan_code: Option<String>,
    /// The disc's size in bytes; 0 while it is unknown.
    total_bytes: Long,
    /// Bytes of the disc Scryer has so far; 0 until the read sent any. With
    /// a whole disc's read the files that came with its inspection count
    /// too, so it ends at `totalBytes`. A worker that checks what its reader
    /// wrote before sending it, as with a DVD, sends nothing until the reader
    /// ended: `readerReadBytes` moves until then.
    received_bytes: Long,
    /// Bytes the worker's reader has read of the disc, when it says; null
    /// when unknown. A reader that copies the disc on the worker first, as
    /// MakeMKV, reads it all before Scryer receives a byte. While
    /// `readerPhase` is `CHECKING`, the bytes the check has looked at.
    reader_read_bytes: Option<Long>,
    /// Bytes the worker's reader will read; null when unknown. While
    /// `readerPhase` is `CHECKING`, the bytes the check will look at.
    reader_total_bytes: Option<Long>,
    /// Whether that reader still reads the disc; null when unknown. It can
    /// finish with `readerReadBytes` short of `readerTotalBytes`.
    reader_phase: Option<OpticalReaderPhaseValue>,
    /// The library title the read was started for; null until it starts.
    title_id: Option<ID>,
    /// That library title's name; null until the read starts.
    title_name: Option<String>,
    /// That library title's facet; null until the read starts.
    title_facet: Option<MediaFacetValue>,
    /// The quality profile the read was started with, which decides how
    /// each title is copied; null until the read starts.
    quality_profile_id: Option<ID>,
    /// That quality profile's name; null until the read starts.
    quality_profile_name: Option<String>,
    /// What the operator answered ahead. Cleared when the titles go back to
    /// be chosen again.
    answers: OpticalImportAnswersPayload,
    /// When the disc's copy is removed if nothing changes.
    expires_at: DateTime<Utc>,
    /// When the disc was first inspected.
    created_at: DateTime<Utc>,
    /// When the import last changed.
    updated_at: DateTime<Utc>,
    /// Whether the caller may cancel the import: its owner or an
    /// administrator. `cancelOpticalImport` refuses anyone else with
    /// `ACTION_PERMISSION_DENIED`.
    viewer_can_cancel: bool,
    #[graphql(skip)]
    progress: Option<OpticalImportProgressPayload>,
}

#[ComplexObject]
impl OpticalImportPayload {
    /// How far the import has come, from its disc to the library.
    /// `opticalImportChanged` tells when to read it again.
    async fn progress(&self) -> GqlResult<OpticalImportProgressPayload> {
        self.progress.clone().ok_or_else(progress_not_loaded)
    }
}

fn facts_json(facts: Vec<RefusalFact>) -> Option<Json<serde_json::Value>> {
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
fn reader_of(row: &OpticalImport) -> Option<OpticalReaderKind> {
    match row.read_phase {
        OpticalReadPhase::Reading => row.reader_progress.and_then(|progress| progress.reader),
        _ => row.reader_kind,
    }
}

fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

impl OpticalImportPayload {
    /// The import as `viewer` sees it; `viewer` is `None` only when the
    /// query does not select `viewerCanCancel`, and `progress` is empty
    /// only when it does not select `progress`.
    pub fn new(
        row: OpticalImport,
        viewer: Option<&OpticalImportViewer>,
        progress: &mut HashMap<String, OpticalImportProgress>,
    ) -> Self {
        let progress = progress.remove(&row.id).map(Into::into);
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
        }
    }
}

/// A page of optical imports, newest first.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportConnection")]
pub struct OpticalImportConnectionPayload {
    /// The imports of this page.
    items: Vec<OpticalImportPayload>,
    /// The cursor to pass as `after` for the next page; null when the page
    /// is empty.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
}

impl OpticalImportConnectionPayload {
    /// The page as `viewer` sees it, as [`OpticalImportPayload::new`].
    pub fn new(
        page: OpticalImportPage,
        viewer: Option<&OpticalImportViewer>,
        progress: &mut HashMap<String, OpticalImportProgress>,
    ) -> Self {
        Self {
            items: page
                .items
                .into_iter()
                .map(|row| OpticalImportPayload::new(row, viewer, progress))
                .collect(),
            end_cursor: page.end_cursor,
            has_next_page: page.has_next_page,
        }
    }
}

/// A page of the titles an operator picks from on an inspected disc.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDiscTitleConnection")]
pub struct OpticalDiscTitleConnectionPayload {
    /// Why automatic selection holds the disc, as an import reason code;
    /// null when the disc names its film on its own.
    hold_reason_code: Option<String>,
    /// The title automatic selection chooses; null when it holds.
    automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not.
    title_count: i32,
    /// The listed titles of this page: a film's longest first, a series'
    /// in disc order.
    titles: Vec<ManualImportDiscFolderTitlePayload>,
    /// The cursor to pass as `after` for the next page.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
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

/// How to list one title of a disc: split into runs of chapters, or whole.
#[derive(InputObject)]
pub struct OpticalTitlePiecesInput {
    /// The title, as `opticalDiscTitles` names it; not a part of another.
    title_id: String,
    /// The chapter each run starts at, from 1; each ends where the next
    /// starts. None keeps the title whole.
    first_chapters: Vec<i32>,
    /// The last chapter of the last run; the title's own last when null.
    last_chapter: Option<i32>,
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

/// Where TheDiscDB's episode suggestions for an import stand.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalEpisodeSuggestionStatus",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalEpisodeSuggestionStatusValue {
    /// The TheDiscDB lookup is off; nothing was sent.
    Off,
    /// The import is not for a series.
    NotSeries,
    /// TheDiscDB has no record of this disc, or the disc is not one it
    /// keys (a DVD).
    NoRecord,
    /// Scryer holds neither a TMDB nor an IMDb id for this series, which a
    /// record is matched on; nothing was sent.
    NoComparableId,
    /// TheDiscDB's record of this disc is for another title.
    OtherTitle,
    /// TheDiscDB could not be reached; asking again may succeed.
    Unavailable,
    /// The record is for this series; its suggestions are listed.
    Available,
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

/// Where the text of an import's menu buttons stands, which the worker that
/// draws the menu reads for matching with the series' episode titles.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuTextStatus", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalMenuTextStatusValue {
    /// The import is not for a series.
    NotSeries,
    /// The disc has no menu Scryer reads.
    NoMenu,
    /// The menu is known and its text was read, but which title any of its
    /// buttons plays is not, so it suggests nothing.
    NoTitles,
    /// The menu's pages have not come yet.
    NotReady,
    /// The worker that drew the menu read no text.
    Unavailable,
    /// It was read; what it suggests is listed.
    Read,
    /// The worker could not read it.
    Failed,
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

/// What an episode suggestion rests on.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalEpisodeSuggestionSource",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalEpisodeSuggestionSourceValue {
    /// TheDiscDB's record of the disc.
    #[graphql(name = "THE_DISC_DB")]
    TheDiscDb,
    /// The text of the disc's menu buttons that lead to the title.
    MenuText,
    /// The text of the disc's menu buttons that lead to a page whose buttons
    /// play the title and no other. Such a button plays nothing itself.
    MenuPageLink,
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

/// The series episode suggested for a disc title. A suggestion only:
/// nothing is linked until the operator links it.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEpisodeSuggestion")]
pub struct OpticalEpisodeSuggestionPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    title_id: String,
    /// The series episode suggested for it.
    episode_id: ID,
    /// Every source that says so; at least one.
    sources: Vec<OpticalEpisodeSuggestionSourceValue>,
}

/// A page of an import's episode suggestions, in disc title order.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEpisodeSuggestionConnection")]
pub struct OpticalEpisodeSuggestionConnectionPayload {
    /// Where TheDiscDB's suggestions stand. Those from the menu's text are
    /// listed whatever this says.
    status: OpticalEpisodeSuggestionStatusValue,
    /// Where the text of the disc's menu buttons stands.
    menu_text: OpticalMenuTextStatusValue,
    /// The suggestions of this page.
    suggestions: Vec<OpticalEpisodeSuggestionPayload>,
    /// The cursor to pass as `after` for the next page.
    end_cursor: Option<String>,
    /// Whether another page follows.
    has_next_page: bool,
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

/// How far one chosen title of a read disc has come.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalImportTitleState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalImportTitleStateValue {
    /// Waiting for its copy to be queued.
    Pending,
    /// Its copy is queued or running.
    Running,
    /// It is in the library.
    Placed,
    /// It cannot be copied as things stand; `reasonCode` says why.
    Held,
    /// Its copy or placement failed; `reasonCode` says why.
    Failed,
    /// Its copy was cancelled.
    Cancelled,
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

/// One title chosen from a read disc. Each is copied and placed on its own.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportTitle", complex)]
pub struct OpticalImportTitlePayload {
    /// The disc title, as `opticalDiscTitles` names it.
    disc_title_id: ID,
    /// The episodes it holds; empty for a film.
    episode_ids: Vec<ID>,
    /// How far it has come.
    state: OpticalImportTitleStateValue,
    /// Why it is held or failed, as a reason code; null otherwise.
    reason_code: Option<String>,
    /// The facts beside `reasonCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none. With
    /// `OPTICAL_DISC_UNREADABLE`, `files` names the disc's stream files the
    /// title plays that its read reported damage in, and those two attempts
    /// got different bytes of; with `OPTICAL_READS_DISAGREE`, only such; and
    /// with `OPTICAL_READ_UNVOUCHED`, those its reader cannot vouch for. Where
    /// `evidence` found it bad, as with `OPTICAL_READ_NOT_DESCRAMBLED` and
    /// `OPTICAL_READ_INCOMPLETE_TITLE`, `badSectors` and `bytes` say how much
    /// of it, and `firstBadFile` and `firstBadSector` where first. With
    /// `IMPORT_DISC_NAVIGATION_INCOMPLETE`, it names the file or folder
    /// missing from what was read, where one is known.
    reason_facts: Option<Json<serde_json::Value>>,
    /// The operator accepted the disc's read for this title though it
    /// plays a file the read could not read whole.
    unreadable_accepted: bool,
    /// What the worker's look at the bytes of the disc's read found of it;
    /// null when it did not look, as at a read of chosen titles or of a
    /// Blu-ray: the reader's own word then decides. A run of a title's
    /// chapters has its whole title's.
    evidence: Option<OpticalTitleEvidencePayload>,
    /// When it last changed.
    updated_at: DateTime<Utc>,
    #[graphql(skip)]
    progress: Option<OpticalTitleProgress>,
}

/// Where one chosen title stands, and how far that stage has come.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportTitleProgress")]
pub struct OpticalImportTitleProgressPayload {
    /// The stage it is at.
    stage: OpticalTitleStageValue,
    /// What its copy last reported, kept in memory; null while no copy of
    /// it runs.
    copy: Option<JobRunProgressPayload>,
}

#[ComplexObject]
impl OpticalImportTitlePayload {
    /// Where it stands now. `opticalImportChanged` tells when to read it
    /// again.
    async fn progress(&self) -> GqlResult<OpticalImportTitleProgressPayload> {
        let progress = self.progress.clone().ok_or_else(progress_not_loaded)?;
        Ok(OpticalImportTitleProgressPayload {
            stage: progress.stage.into(),
            copy: progress.copy.map(from_job_run_progress),
        })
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

#[cfg(test)]
mod tests {
    use super::{
        OpticalImport, OpticalReadPhase, OpticalReaderKind, OpticalTitlePieces,
        OpticalTitlePiecesInput, reader_of,
    };

    #[test]
    fn a_running_read_names_the_reader_that_runs() {
        use scryer_domain::{OpticalReaderPhase, OpticalReaderProgress};
        let mut row = OpticalImport::navigating(
            "optical-1".into(),
            "user-1".into(),
            "worker-1".into(),
            "drive-1".into(),
            chrono::Utc::now(),
        );
        row.reader_kind = Some(OpticalReaderKind::FreeMkv);
        row.read_phase = OpticalReadPhase::Reading;
        assert_eq!(reader_of(&row), None, "not the earlier read's");
        row.reader_progress = Some(
            OpticalReaderProgress::new(1, 2, Some(OpticalReaderPhase::Reading))
                .by(Some(OpticalReaderKind::MakeMkv)),
        );
        assert_eq!(reader_of(&row), Some(OpticalReaderKind::MakeMkv));
        row.read_phase = OpticalReadPhase::Ready;
        assert_eq!(reader_of(&row), Some(OpticalReaderKind::FreeMkv));
    }

    #[test]
    fn a_chapter_below_one_is_never_a_chapter_of_the_title() {
        let asked = |first_chapters: Vec<i32>, last_chapter| {
            OpticalTitlePieces::from(OpticalTitlePiecesInput {
                title_id: "1".into(),
                first_chapters,
                last_chapter,
            })
        };
        assert_eq!(
            asked(vec![1, -5, i32::MIN], Some(-1)),
            OpticalTitlePieces {
                title_id: "1".into(),
                first_chapters: vec![1, 0, 0],
                last_chapter: Some(0),
            }
        );
        assert_eq!(asked(vec![], None).last_chapter, None);
    }
}
