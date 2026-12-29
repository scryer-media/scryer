//! Optical imports as the API gives them: one import, a page of them, and
//! the titles of an import's disc.
use crate::optical_read_cause::OpticalReadCausePayload;
use crate::optical_read_evidence::OpticalTitleEvidencePayload;
use crate::resolve::*;
use chrono::{DateTime, Utc};
use graphql_turbo::{
    ComplexObject, Context, Enum, ID, InputObject, Json, Result as GqlResult, SimpleObject,
};
use scryer_interface_media::types::{
    JobRunProgressPayload, Long, ManualImportDiscFolderTitlePayload,
    MediaDvdNavigationWarningValue, MediaFacetValue, MediaUnsupportedTitleCauseValue,
};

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

/// How far a read has come over its attempts. A failed attempt leaves the
/// files it finished to the next one, which sends only the others.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReadAttempts")]
pub struct OpticalReadAttemptsPayload {
    /// The attempt under way, waiting or last ended, counted from 1.
    pub(crate) attempt: i32,
    /// The most attempts a read gets before it pauses.
    pub(crate) most_attempts: i32,
    /// Files, or chosen titles, Scryer holds whole of the read.
    pub(crate) finished_files: i32,
    /// Of how many the read is for; 0 while that is unknown.
    pub(crate) total_files: i32,
    /// How the last attempt that failed ended; null when none did.
    pub(crate) last_failure: Option<OpticalReadFailureValue>,
    /// When the next attempt starts at the earliest; null unless the read
    /// waits to be tried again.
    pub(crate) retry_at: Option<DateTime<Utc>>,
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

/// A program that reads a disc's streams.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalReaderKind", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalReaderKindValue {
    /// libdvdcss, built into the worker: DVDs only.
    DvdCss,
    /// FreeMKV.
    FreeMkv,
    /// MakeMKV.
    MakeMkv,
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

/// What a disc's read copies.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalCopyMode", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalCopyModeValue {
    /// The whole disc, decrypted; titles are copied from it after the read.
    WholeDisc,
    /// Only the titles chosen before the read, each remuxed by MakeMKV.
    SelectedTitles,
}

/// Where a read leaves what the titles are made from: the whole disc, or the
/// parts of it the chosen titles play.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDiscPlace", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDiscPlaceValue {
    /// In Scryer's scratch: the worker sends every file it read.
    Scryer,
    /// On the worker that read it, which makes the titles from its own copy
    /// and sends only those. A title it cannot encode with the quality
    /// profile is encoded by another worker once Scryer has it.
    Worker,
}

/// Why what a read reads, the whole disc or the parts of it the chosen titles
/// play, is sent to Scryer and does not stay on the worker that reads it.
/// Each value is the `OPTICAL_*` code Scryer stores.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalUploadReason")]
pub enum OpticalUploadReasonValue {
    /// The quality profile encodes the titles, and the worker that reads the
    /// disc can neither encode them from its own copy nor copy them from it
    /// for another worker to encode.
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
    /// The worker reads discs, but is given no transcode jobs now, so nothing
    /// would make the titles from what it kept.
    #[graphql(name = "OPTICAL_UPLOAD_WORKER_GETS_NO_JOBS")]
    WorkerGetsNoJobs,
    /// The worker's scratch folder has no room to make a title beside what it
    /// reads.
    #[graphql(name = "OPTICAL_UPLOAD_WORKER_LACKS_ROOM")]
    WorkerLacksRoom,
    /// Scryer has some of what is read from an earlier read already.
    #[graphql(name = "OPTICAL_UPLOAD_ALREADY_STARTED")]
    AlreadyStarted,
}

/// How an import's disc can be read.
#[derive(SimpleObject)]
#[graphql(name = "OpticalCopyChoices")]
pub struct OpticalCopyChoicesPayload {
    /// The modes a start may name now. `SELECTED_TITLES` is missing
    /// without a connected worker whose MakeMKV is registered and reads
    /// titles.
    pub(crate) available: Vec<OpticalCopyModeValue>,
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
    /// MakeMKV's library left a part of the title's clips encrypted.
    #[graphql(name = "OPTICAL_TITLE_NOT_DECRYPTED")]
    NotDecrypted,
    /// What the library gave of the title's clips is no transport stream.
    #[graphql(name = "OPTICAL_TITLE_SYNC_LOST")]
    SyncLost,
    /// The library ended while it read the title's clips.
    #[graphql(name = "OPTICAL_TITLE_LIBRARY_ENDED")]
    LibraryEnded,
    /// The worker has no MakeMKV library to read clips with.
    #[graphql(name = "OPTICAL_TITLE_LIBRARY_MISSING")]
    LibraryMissing,
    /// MakeMKV's library is on the worker and its system would not load it:
    /// it is for another processor, damaged, or not signed as the system asks.
    #[graphql(name = "OPTICAL_TITLE_LIBRARY_NOT_LOADED")]
    LibraryNotLoaded,
    /// The library could not open the disc.
    #[graphql(name = "OPTICAL_TITLE_DISC_NOT_OPENED")]
    DiscNotOpened,
    /// Another disc was in the drive.
    #[graphql(name = "OPTICAL_TITLE_DISC_CHANGED")]
    DiscChanged,
    /// The library has no registration for this disc.
    #[graphql(name = "OPTICAL_TITLE_NO_REGISTRATION")]
    NoRegistration,
    /// The disc has no such stretch of one of the title's clips.
    #[graphql(name = "OPTICAL_TITLE_NOT_ON_DISC")]
    NotOnDisc,
    /// The read was stopped before the title was whole.
    #[graphql(name = "OPTICAL_TITLE_READ_STOPPED")]
    Stopped,
    /// The drive or the library gave nothing for too long.
    #[graphql(name = "OPTICAL_TITLE_READ_TIMED_OUT")]
    TimedOut,
    /// The worker had no room left for the title's clips.
    #[graphql(name = "OPTICAL_TITLE_NO_ROOM")]
    NoRoom,
    /// The worker could not write the title's clips to its scratch.
    #[graphql(name = "OPTICAL_TITLE_NOT_WRITTEN")]
    NotWritten,
    /// The worker's helper that asks the library failed.
    #[graphql(name = "OPTICAL_TITLE_HELPER_FAILED")]
    HelperFailed,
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

/// A title of a disc that is not offered.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleNotOffered")]
pub struct OpticalTitleNotOfferedPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// Why it is not.
    pub(crate) reason: OpticalTitleReasonValue,
    /// What of its navigation Scryer could not follow; empty for any reason
    /// but `OPTICAL_TITLE_NAVIGATION_UNSUPPORTED`.
    pub(crate) navigation: Vec<MediaDvdNavigationWarningValue>,
    /// Why Scryer cannot read what it plays; empty for any reason but
    /// `OPTICAL_TITLE_UNSUPPORTED`.
    pub(crate) unsupported_causes: Vec<MediaUnsupportedTitleCauseValue>,
    /// Its length in seconds; null for a title MakeMKV cannot deliver alone.
    pub(crate) duration_seconds: Option<f64>,
}

/// A page of the titles of an import's disc that are not offered.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleNotOfferedConnection")]
pub struct OpticalTitleNotOfferedConnectionPayload {
    /// Whether MakeMKV scanned the disc, so the titles it cannot deliver
    /// alone are among them. Until then nothing is known of those.
    pub(crate) scanned: bool,
    /// The titles of this page.
    pub(crate) titles: Vec<OpticalTitleNotOfferedPayload>,
    /// The cursor to pass as `after` for the next page.
    pub(crate) end_cursor: Option<String>,
    /// Whether another page follows.
    pub(crate) has_next_page: bool,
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

/// What the operator answered ahead for an import.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportAnswers", complex)]
pub struct OpticalImportAnswersPayload {
    /// Titles nothing is known to be wrong with and nothing vouches for are
    /// used. Never covers damage, a title still scrambled or cut short, or a
    /// file two attempts got different bytes of. Nothing of a read of
    /// `SELECTED_TITLES` needs it.
    pub(crate) accept_unvouched: bool,
    /// Who accepted those; null when nobody did or the user is gone.
    pub(crate) accepted_by: Option<String>,
    /// When they were accepted; null when they were not.
    pub(crate) accepted_at: Option<DateTime<Utc>>,
    /// What becomes of a chosen episode or film with a file; null when it
    /// was not asked.
    pub(crate) existing_files: Option<OpticalExistingFilesValue>,
    /// The import's worker while an unvouched read is still to be answered.
    #[graphql(skip)]
    pub(crate) unanswered_of_worker: Option<String>,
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
    pub(crate) kind: OpticalStartWarningKindValue,
    /// When that worker's schedule next allows encodes; null when it never
    /// does, and for another kind.
    pub(crate) opens_at: Option<DateTime<Utc>>,
}

/// What becomes of the chosen titles between the disc and the library.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalPlannedWork", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalPlannedWorkValue {
    /// Their streams are copied into the file that is imported; nothing is
    /// encoded.
    Remux,
    /// They are transcoded as the quality profile's transcode profile says,
    /// and the result is imported.
    Transcode,
}

/// What starting an import as mapped and answered would meet.
#[derive(SimpleObject)]
#[graphql(name = "OpticalStartCheck")]
pub struct OpticalStartCheckPayload {
    /// What is done with the chosen titles under the quality profile the
    /// start would use: `REMUX` when it names no transcode profile, or names
    /// one that only copies. Null when that quality profile does not exist.
    pub(crate) planned_work: Option<OpticalPlannedWorkValue>,
    /// The transcode profile the titles are transcoded with; null unless
    /// `plannedWork` is `TRANSCODE`.
    pub(crate) transcode_profile_id: Option<ID>,
    /// That transcode profile's name.
    pub(crate) transcode_profile_name: Option<String>,
    /// The bytes the chosen titles take on the disc, by its navigation; null
    /// when none is chosen or the navigation does not give the size of each.
    /// The files of a `REMUX` come to about this; those of a `TRANSCODE` are
    /// of another size, not known before the encode.
    pub(crate) chosen_titles_bytes: Option<Long>,
    /// What the read would copy: the `copyMode` given, or without one what
    /// Scryer decides from the titles. `SELECTED_TITLES` before the disc was
    /// scanned is what the start aims for: it scans the disc first, and reads
    /// the whole disc when that fails. Null when the `copyMode` given is not possible.
    pub(crate) copy_mode: Option<OpticalCopyModeValue>,
    /// The bytes that read takes from the disc: every stream file for
    /// `WHOLE_DISC`, the chosen titles for `SELECTED_TITLES`. What an earlier
    /// read left is counted too. Null when the navigation does not say.
    pub(crate) read_bytes: Option<Long>,
    /// Why the start would be refused, as the reason it would carry; null
    /// when the read would start.
    pub(crate) refusal_code: Option<String>,
    /// The facts beside `refusalCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none.
    pub(crate) refusal_facts: Option<Json<serde_json::Value>>,
    /// What does not stop the start and makes its encodes wait.
    pub(crate) warnings: Vec<OpticalStartWarningPayload>,
    /// The chosen disc titles whose episode or film has a file already, so
    /// that `existingFiles` needs an answer.
    pub(crate) title_ids_with_files: Vec<ID>,
    /// The chosen disc titles whose Dolby Vision the quality profile would
    /// lose.
    pub(crate) title_ids_losing_dolby_vision: Vec<ID>,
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

/// How many of an import's chosen titles stand at one stage.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalImportStageCount")]
pub struct OpticalImportStageCountPayload {
    /// The stage.
    pub(crate) stage: OpticalTitleStageValue,
    /// How many titles are at it, never 0.
    pub(crate) count: i32,
}

/// How far an optical import has come, from its disc to the library.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalImportProgress")]
pub struct OpticalImportProgressPayload {
    /// Where the import stands as a whole.
    pub(crate) state: OpticalImportProgressStateValue,
    /// How many chosen titles stand at each stage, in the order a title goes
    /// through them, one entry for each stage a title is at; empty before
    /// titles are confirmed.
    pub(crate) stage_counts: Vec<OpticalImportStageCountPayload>,
}

/// One reader a read tried, and how it ended.
#[derive(SimpleObject)]
#[graphql(name = "OpticalReaderTried")]
pub struct OpticalReaderTriedPayload {
    /// The reader.
    pub(crate) reader: OpticalReaderKindValue,
    /// The code it ended with; null while it runs or when its files were
    /// used.
    pub(crate) end_code: Option<String>,
    /// What made it end so and the facts of it, when the worker told.
    pub(crate) cause: Option<OpticalReadCausePayload>,
    /// Bytes it said it had read, never more than `totalBytes`; null when
    /// it did not start to read or that is not known.
    pub(crate) read_bytes: Option<Long>,
    /// Bytes there were for it to read, null with `readBytes`. Of a read of
    /// chosen titles the most they may take, so a reader that ends well can
    /// stay below it.
    pub(crate) total_bytes: Option<Long>,
}

/// An optical import: a disc inspected in a drive, its read, and where it
/// stands. Carries no selection.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImport", complex)]
pub struct OpticalImportPayload {
    /// Identifies the import to the queries and mutations; not for display.
    pub(crate) id: ID,
    /// The drive the disc is in, as `opticalDrives` names it; not for
    /// display.
    pub(crate) drive_id: ID,
    /// The worker the drive is attached to; not for display.
    pub(crate) worker_id: ID,
    /// The disc's label, when it has one.
    pub(crate) disc_label: Option<String>,
    /// The kind of disc; null until it is inspected.
    pub(crate) disc_type: Option<OpticalDiscTypeValue>,
    /// Whether the import is still live.
    pub(crate) state: OpticalImportStateValue,
    /// Where the read stands.
    pub(crate) read_phase: OpticalReadPhaseValue,
    /// Whether the titles to import are confirmed.
    pub(crate) selection_phase: OpticalSelectionPhaseValue,
    /// How many times the read was started.
    pub(crate) attempt: i32,
    /// How far the read came over its attempts; null before one is started.
    pub(crate) read_attempts: Option<OpticalReadAttemptsPayload>,
    /// Why the import needs attention, as an `OPTICAL_*` code; null when it
    /// needs none.
    pub(crate) attention_code: Option<String>,
    /// The facts beside `attentionCode`, as an object of fact name to a
    /// string or a list of strings; null when there are none.
    pub(crate) attention_facts: Option<Json<serde_json::Value>>,
    /// The reader of the current or last read; null before one ran, and
    /// while a read runs until its worker says which reader started.
    pub(crate) reader_kind: Option<OpticalReaderKindValue>,
    /// The readers the read tried, in order.
    pub(crate) readers_tried: Vec<OpticalReaderTriedPayload>,
    /// What the worker said of a read that did not end well, in its own
    /// words and untranslated: a line for each reader it has a cause for,
    /// at most 4096 bytes. For people; `attentionCode` and `readersTried`
    /// say what happened. Null when it said nothing.
    pub(crate) read_detail: Option<String>,
    /// What ended the last read before any reader took part, and the facts
    /// of it; null when a reader ended it (see `readersTried`) or the worker
    /// told nothing.
    pub(crate) read_cause: Option<OpticalReadCausePayload>,
    /// The reader named for the next read, which then runs alone without
    /// fallback; null reads with the default order.
    pub(crate) reader_choice: Option<OpticalReaderKindValue>,
    /// The last read's reader could not check the disc's hashes, so its
    /// files were read without that check. Not a failure.
    pub(crate) hashes_unverified: bool,
    /// Reading the disc again failed before it delivered its files, and the
    /// import went back to the read before it: `readPhase` is `READY` with
    /// that read's files, which can still be accepted. `attentionCode`,
    /// `readersTried`, `readDetail` and `readCause` tell of the read that
    /// failed.
    pub(crate) earlier_read_kept: bool,
    /// Whether the import still needs its disc in the drive.
    pub(crate) disc_release: OpticalDiscReleaseValue,
    /// Why ejecting the disc after its read failed; null unless
    /// `discRelease` is `EJECT_FAILED`.
    pub(crate) disc_eject_code: Option<OpticalEjectCodeValue>,
    /// What the last started read copies; the whole disc before one started.
    pub(crate) copy_mode: OpticalCopyModeValue,
    /// Where the last started read leaves what it reads; `SCRYER` before one
    /// started.
    pub(crate) disc_place: OpticalDiscPlaceValue,
    /// Why what is read is sent to Scryer; null when it stays on its worker,
    /// when MakeMKV writes the chosen titles as files of their own, and before
    /// a read started.
    pub(crate) disc_upload_reason: Option<OpticalUploadReasonValue>,
    /// Where MakeMKV's scan of the disc for its titles stands, which a read
    /// of chosen titles needs first.
    pub(crate) title_scan: OpticalTitleScanValue,
    /// Why that scan failed, as an `OPTICAL_*` code; null unless
    /// `titleScan` is `FAILED`.
    pub(crate) title_scan_code: Option<String>,
    /// Whether the import was started and waits for its disc to be scanned:
    /// its read is queued by itself once the scan ends.
    pub(crate) start_waiting: bool,
    /// The open import of the same disc that goes on instead of this one;
    /// null unless this inspection ended `CANCELLED` for it, and where the
    /// caller may not see that import.
    pub(crate) same_disc_import_id: Option<ID>,
    /// The bytes `receivedBytes` counts towards; 0 while they are unknown.
    /// Once a read with `copyMode` `SELECTED_TITLES` is queued, what the
    /// chosen titles take of the disc, or the most they may take where
    /// MakeMKV writes them as files. Otherwise the disc's size.
    pub(crate) total_bytes: Long,
    /// Bytes of the disc Scryer has so far; 0 until the read sent any. With
    /// a whole disc's read the files that came with its inspection count
    /// too, so it ends at `totalBytes`. A worker that checks what its reader
    /// wrote before sending it, as with a DVD, sends nothing until the reader
    /// ended: `readerReadBytes` moves until then.
    pub(crate) received_bytes: Long,
    /// Bytes the worker's reader has read of the disc, when it says; null
    /// when unknown. A reader that copies the disc on the worker first, as
    /// MakeMKV, reads it all before Scryer receives a byte. While
    /// `readerPhase` is `CHECKING`, the bytes the check has looked at.
    pub(crate) reader_read_bytes: Option<Long>,
    /// Bytes the worker's reader will read; null when unknown. While
    /// `readerPhase` is `CHECKING`, the bytes the check will look at.
    pub(crate) reader_total_bytes: Option<Long>,
    /// Whether that reader still reads the disc; null when unknown. It can
    /// finish with `readerReadBytes` short of `readerTotalBytes`.
    pub(crate) reader_phase: Option<OpticalReaderPhaseValue>,
    /// The library title the read was started for; null until it starts.
    pub(crate) title_id: Option<ID>,
    /// That library title's name; null until the read starts.
    pub(crate) title_name: Option<String>,
    /// That library title's facet; null until the read starts.
    pub(crate) title_facet: Option<MediaFacetValue>,
    /// The quality profile the read was started with, which decides how
    /// each title is copied; null until the read starts.
    pub(crate) quality_profile_id: Option<ID>,
    /// That quality profile's name; null until the read starts.
    pub(crate) quality_profile_name: Option<String>,
    /// What the operator answered ahead. Cleared when the titles go back to
    /// be chosen again.
    pub(crate) answers: OpticalImportAnswersPayload,
    /// When the disc's copy is removed if nothing changes.
    pub(crate) expires_at: DateTime<Utc>,
    /// When the disc was first inspected.
    pub(crate) created_at: DateTime<Utc>,
    /// When the import last changed.
    pub(crate) updated_at: DateTime<Utc>,
    /// Whether the caller may cancel the import: its owner or an
    /// administrator. `cancelOpticalImport` refuses anyone else with
    /// `ACTION_PERMISSION_DENIED`.
    pub(crate) viewer_can_cancel: bool,
    #[graphql(skip)]
    pub(crate) progress: Option<OpticalImportProgressPayload>,
    #[graphql(skip)]
    pub(crate) draft: Option<OpticalImportDraftPayload>,
}

/// What is decided of one title of a disc in an open import.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDraftTitleState", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDraftTitleStateValue {
    /// Nothing yet.
    Undecided,
    /// It is imported, as the episodes it holds or as the film.
    Chosen,
    /// The operator left it out on purpose; it is still offered.
    Cleared,
    /// The operator took it out of the import: no read, size or start counts
    /// it.
    Removed,
}

/// Who decided what is picked for a title.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalDraftOrigin", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalDraftOriginValue {
    /// The operator.
    Operator,
    /// A suggestion filled it in; another may replace it.
    Suggested,
}

/// What is picked in an open import, kept as it is picked, so its dialog can
/// be shown again as it was left.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalImportDraft")]
pub struct OpticalImportDraftPayload {
    /// The library title picked; null before one is, and where the caller
    /// may not see the title's library.
    pub(crate) title_id: Option<ID>,
    /// Its name; null wherever `titleId` is and when the title is gone.
    pub(crate) title_name: Option<String>,
    /// Its facet; null wherever `titleId` is and when the title is gone.
    pub(crate) title_facet: Option<MediaFacetValue>,
    /// The quality profile picked; null for the library title's own.
    pub(crate) quality_profile_id: Option<ID>,
    /// The disc's titles something was decided of, by title id; at most 512.
    /// Any other is `UNDECIDED`.
    pub(crate) titles: Vec<OpticalDraftTitlePayload>,
    /// The titles split by chapters or kept whole by the operator, by title
    /// id; the disc's menu decides for any other.
    pub(crate) pieces: Vec<OpticalDraftTitlePiecesPayload>,
}

/// What is picked for one title of an import's disc.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalDraftTitle")]
pub struct OpticalDraftTitlePayload {
    /// The title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// What is decided of it.
    pub(crate) state: OpticalDraftTitleStateValue,
    /// Who decided it.
    pub(crate) origin: OpticalDraftOriginValue,
    /// Whether the operator asked for it though the disc's list leaves it
    /// out.
    pub(crate) asked_for: bool,
    /// The episodes it holds, in order; empty for a film and unless it is
    /// `CHOSEN`.
    pub(crate) episode_ids: Vec<ID>,
}

/// How the operator split one title of an import's disc.
#[derive(SimpleObject, Clone)]
#[graphql(name = "OpticalDraftTitlePieces")]
pub struct OpticalDraftTitlePiecesPayload {
    /// The title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// The chapter each run starts at, from 1; empty when it is kept whole.
    pub(crate) first_chapters: Vec<i32>,
    /// The last chapter of the last run; the title's own last when null.
    pub(crate) last_chapter: Option<i32>,
}

/// What to make of one title of an import's disc.
#[derive(InputObject)]
pub struct OpticalDraftTitleInput {
    /// The title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// What is decided of it; a suggestion takes `CHOSEN` and `UNDECIDED`
    /// only.
    pub(crate) state: OpticalDraftTitleStateValue,
    /// The episodes it holds, in order; only for a `CHOSEN` title, and none
    /// for a film.
    #[graphql(default)]
    pub(crate) episode_ids: Vec<ID>,
    /// Whether the operator asked for it though the disc's list leaves it
    /// out; null keeps what is kept.
    pub(crate) asked_for: Option<bool>,
}

#[ComplexObject]
impl OpticalImportPayload {
    /// How far the import has come, from its disc to the library.
    /// `opticalImportChanged` tells when to read it again.
    async fn progress(&self) -> GqlResult<OpticalImportProgressPayload> {
        self.progress.clone().ok_or_else(progress_not_loaded)
    }

    /// What is picked in the import: the library title and quality profile,
    /// the disc's titles with their episodes, those removed, and the splits.
    /// Everything its dialog needs to be shown as it was left, with `answers`
    /// beside it. A start and a confirmation that name titles leave it saying
    /// the same. `opticalImportChanged` tells when to read it again.
    async fn draft(&self) -> GqlResult<OpticalImportDraftPayload> {
        self.draft.clone().ok_or_else(draft_not_loaded)
    }
}

pub(crate) fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

/// A page of optical imports, newest first.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportConnection")]
pub struct OpticalImportConnectionPayload {
    /// The imports of this page.
    pub(crate) items: Vec<OpticalImportPayload>,
    /// The cursor to pass as `after` for the next page; null when the page
    /// is empty.
    pub(crate) end_cursor: Option<String>,
    /// Whether another page follows.
    pub(crate) has_next_page: bool,
}

/// A page of the titles an operator picks from on an inspected disc.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDiscTitleConnection")]
pub struct OpticalDiscTitleConnectionPayload {
    /// Why automatic selection holds the disc, as an import reason code;
    /// null when the disc names its film on its own.
    pub(crate) hold_reason_code: Option<String>,
    /// The title automatic selection chooses; null when it holds.
    pub(crate) automatic_title_id: Option<String>,
    /// How many titles the disc has, listed or not.
    pub(crate) title_count: i32,
    /// The listed titles of this page: a film's longest first, a series'
    /// in disc order.
    pub(crate) titles: Vec<ManualImportDiscFolderTitlePayload>,
    /// The cursor to pass as `after` for the next page.
    pub(crate) end_cursor: Option<String>,
    /// Whether another page follows.
    pub(crate) has_next_page: bool,
}

/// How to list one title of a disc: split into runs of chapters, or whole.
#[derive(InputObject)]
pub struct OpticalTitlePiecesInput {
    /// The title, as `opticalDiscTitles` names it; not a part of another.
    pub(crate) title_id: String,
    /// The chapter each run starts at, from 1; each ends where the next
    /// starts. None keeps the title whole.
    pub(crate) first_chapters: Vec<i32>,
    /// The last chapter of the last run; the title's own last when null.
    pub(crate) last_chapter: Option<i32>,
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

/// The series episode suggested for a disc title. A suggestion only: a title
/// is picked as it says once `editOpticalImportTitles` is asked to.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEpisodeSuggestion")]
pub struct OpticalEpisodeSuggestionPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) title_id: String,
    /// The series episode suggested for it.
    pub(crate) episode_id: ID,
    /// Every source that says so; at least one.
    pub(crate) sources: Vec<OpticalEpisodeSuggestionSourceValue>,
}

/// A page of an import's episode suggestions, in disc title order.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEpisodeSuggestionConnection")]
pub struct OpticalEpisodeSuggestionConnectionPayload {
    /// Where TheDiscDB's suggestions stand. Those from the menu's text are
    /// listed whatever this says.
    pub(crate) status: OpticalEpisodeSuggestionStatusValue,
    /// Where the text of the disc's menu buttons stands.
    pub(crate) menu_text: OpticalMenuTextStatusValue,
    /// The suggestions of this page.
    pub(crate) suggestions: Vec<OpticalEpisodeSuggestionPayload>,
    /// The cursor to pass as `after` for the next page.
    pub(crate) end_cursor: Option<String>,
    /// Whether another page follows.
    pub(crate) has_next_page: bool,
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

/// One title chosen from a read disc. Each is copied and placed on its own.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportTitle", complex)]
pub struct OpticalImportTitlePayload {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: ID,
    /// The episodes it holds; empty for a film.
    pub(crate) episode_ids: Vec<ID>,
    /// How far it has come.
    pub(crate) state: OpticalImportTitleStateValue,
    /// Why it is held or failed, as a reason code; null otherwise.
    pub(crate) reason_code: Option<String>,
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
    pub(crate) reason_facts: Option<Json<serde_json::Value>>,
    /// The operator accepted the disc's read for this title though it
    /// plays a file the read could not read whole.
    pub(crate) unreadable_accepted: bool,
    /// What the worker's look at the bytes of the disc's read found of it;
    /// null when it did not look, as at a read of chosen titles or of a
    /// Blu-ray: the reader's own word then decides. A run of a title's
    /// chapters has its whole title's.
    pub(crate) evidence: Option<OpticalTitleEvidencePayload>,
    /// When it last changed.
    pub(crate) updated_at: DateTime<Utc>,
    #[cfg(feature = "resolvers")]
    #[graphql(skip)]
    pub(crate) progress: Option<OpticalTitleProgress>,
}

/// Where one chosen title stands, and how far that stage has come.
#[derive(SimpleObject)]
#[graphql(name = "OpticalImportTitleProgress")]
pub struct OpticalImportTitleProgressPayload {
    /// The stage it is at.
    pub(crate) stage: OpticalTitleStageValue,
    /// What its copy last reported, kept in memory; null while no copy of
    /// it runs.
    pub(crate) copy: Option<JobRunProgressPayload>,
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

#[cfg(test)]
mod tests {
    use super::{OpticalTitlePiecesInput, reader_of};
    use scryer_application::optical::OpticalTitlePieces;
    use scryer_domain::{OpticalImport, OpticalReadPhase, OpticalReaderKind};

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

    #[test]
    fn a_reader_is_named_the_same_in_and_out() {
        use super::OpticalReaderKindValue;
        use crate::optical::OpticalWorkerReaderPayload;
        use graphql_turbo::resolver_utils::EnumType;
        use scryer_transcode_link::checkin::{Reader, ReaderKind, ReaderMissing};
        for (kind, reader, name) in [
            (ReaderKind::DvdCss, OpticalReaderKind::DvdCss, "DVD_CSS"),
            (ReaderKind::FreeMkv, OpticalReaderKind::FreeMkv, "FREE_MKV"),
            (ReaderKind::MakeMkv, OpticalReaderKind::MakeMkv, "MAKE_MKV"),
        ] {
            let value = OpticalReaderKindValue::from(reader);
            assert_eq!(EnumType::name(value), name);
            assert_eq!(OpticalReaderKind::from(value), reader);
            assert!(reported(kind).is_some_and(|payload| payload.kind == value));
        }
        assert!(reported(ReaderKind::Unknown).is_none());

        fn reported(kind: ReaderKind) -> Option<OpticalWorkerReaderPayload> {
            OpticalWorkerReaderPayload::from_reader(Reader {
                kind,
                version: None,
                ready: true,
                missing: ReaderMissing::None,
                registration: None,
                title_read: false,
                key_unused: false,
            })
        }
    }

    #[test]
    fn every_read_cause_reaches_the_api_under_its_code() {
        use crate::optical_read_cause::OpticalReadCausePayload;
        use graphql_turbo::resolver_utils::EnumType;
        use scryer_domain::{OpticalReadCause, OpticalReadCauseKind};
        for kind in OpticalReadCauseKind::ALL {
            let payload = OpticalReadCausePayload::from(OpticalReadCause::new(kind));
            assert_eq!(EnumType::name(payload.kind), kind.code());
        }
    }
}
