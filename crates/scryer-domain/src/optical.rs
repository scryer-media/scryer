//! A disc inspection precedes the import and can end without one.
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

pub const MAX_OPTICAL_SELECTION_BYTES: usize = 1 << 20;

macro_rules! optical_codes {
    ($(#[$about:meta])* $name:ident {
        $($(#[$meaning:meta])* $variant:ident => $code:literal),+ $(,)?
    }) => {
        $(#[$about])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $name {
            $($(#[$meaning])* #[serde(rename = $code)] $variant),+
        }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $code),+ }
            }

            pub fn parse(value: &str) -> Option<Self> {
                match value {
                    $($code => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}

pub(crate) use optical_codes;

optical_codes!(
    /// What is on the disc in a drive, as its worker finds it.
    OpticalDiscKind {
        DvdVideo => "dvd_video",
        BlurayVideo => "bluray_video",
        UhdBlurayVideo => "uhd_bluray_video",
        AudioCd => "audio_cd",
        /// Files of data, say: it holds no video disc.
        Other => "other",
        /// A kind this version does not know.
        Unknown => "unknown",
    }
);

optical_codes!(OpticalDiscType {
    BluRay => "blu_ray",
    Uhd => "uhd",
    Dvd => "dvd",
});

optical_codes!(OpticalImportState {
    Open => "open",
    Completed => "completed",
    Cancelled => "cancelled",
    Expired => "expired",
    Failed => "failed",
});

optical_codes!(OpticalReadPhase {
    None => "none",
    Navigating => "navigating",
    NavigationFailed => "navigation_failed",
    Queued => "queued",
    Reading => "reading",
    HeldForDisc => "held_for_disc",
    WaitingForWorker => "waiting_for_worker",
    Ready => "ready",
    Failed => "failed",
    Paused => "paused",
});

impl OpticalReadPhase {
    /// Whether an open import in this phase holds its drive: its disc is
    /// being inspected or read, or its read is queued. In any other phase
    /// the drive is free for another disc.
    pub fn holds_drive(self) -> bool {
        match self {
            Self::Navigating | Self::Queued | Self::Reading => true,
            Self::None
            | Self::NavigationFailed
            | Self::HeldForDisc
            | Self::WaitingForWorker
            | Self::Ready
            | Self::Failed
            | Self::Paused => false,
        }
    }
}

optical_codes!(OpticalReadFailure {
    DiscUnreadable => "OPTICAL_DISC_UNREADABLE",
    ReadError => "OPTICAL_DRIVE_READ_ERROR",
    HashMismatch => "OPTICAL_READ_HASH_MISMATCH",
    Stalled => "OPTICAL_READER_STALLED",
    ReaderFailed => "OPTICAL_READER_FAILED",
});

impl OpticalReadFailure {
    /// Every failure of a reader that reading the disc again may mend.
    pub const ALL: [Self; 5] = [
        Self::DiscUnreadable,
        Self::ReadError,
        Self::HashMismatch,
        Self::Stalled,
        Self::ReaderFailed,
    ];
}

/// The most attempts one read of a disc gets before it waits for the
/// operator.
pub const MOST_OPTICAL_READ_ATTEMPTS: u32 = 3;

/// How far a read has come over its attempts. Only a reader's own failure
/// ends an attempt: a run the worker lost goes on with the same one.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OpticalReadAttempts {
    /// The attempt under way, waiting or last ended, counted from 1; 0 for
    /// an import no read was started for.
    pub attempt: u32,
    /// Files, or chosen titles, Scryer holds whole of the read. An attempt
    /// starts with those of the one before.
    pub finished_files: u32,
    /// Of how many the read is for.
    pub total_files: u32,
    /// What ended the last attempt that failed.
    pub last_failure: Option<OpticalReadFailure>,
    /// When the next attempt may start, while it waits to.
    pub retry_at: Option<DateTime<Utc>>,
}

optical_codes!(OpticalReaderPhase {
    Preparing => "preparing",
    Reading => "reading",
    Checking => "checking",
    Finished => "finished",
});

optical_codes!(OpticalCopyMode {
    WholeDisc => "whole_disc",
    SelectedTitles => "selected_titles",
});

// Where a read leaves what it reads: the whole disc, or what the chosen
// titles play of it.
optical_codes!(OpticalDiscPlace {
    Scryer => "scryer",
    Worker => "worker",
});

// Why a read sends what it reads to Scryer instead of leaving it on the worker
// that reads it.
optical_codes!(OpticalUploadReason {
    ProfileEncodes => "OPTICAL_UPLOAD_PROFILE_ENCODES",
    DiscFormat => "OPTICAL_UPLOAD_DISC_FORMAT",
    TitlesNotChosen => "OPTICAL_UPLOAD_TITLES_NOT_CHOSEN",
    WorkerTooOld => "OPTICAL_UPLOAD_WORKER_TOO_OLD",
    WorkerCannotCopy => "OPTICAL_UPLOAD_WORKER_CANNOT_COPY",
    WorkerGetsNoJobs => "OPTICAL_UPLOAD_WORKER_GETS_NO_JOBS",
    WorkerLacksRoom => "OPTICAL_UPLOAD_WORKER_LACKS_ROOM",
    AlreadyStarted => "OPTICAL_UPLOAD_ALREADY_STARTED",
});

impl OpticalUploadReason {
    /// Every reason what a read reads is sent to Scryer.
    pub const ALL: [Self; 8] = [
        Self::ProfileEncodes,
        Self::DiscFormat,
        Self::TitlesNotChosen,
        Self::WorkerTooOld,
        Self::WorkerCannotCopy,
        Self::WorkerGetsNoJobs,
        Self::WorkerLacksRoom,
        Self::AlreadyStarted,
    ];
}

/// Where a read leaves what it reads, and why when that is Scryer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OpticalPlace {
    pub place: OpticalDiscPlace,
    /// Why it is sent to Scryer; `None` when it stays on its worker, for
    /// chosen titles MakeMKV writes as files of their own, and for a read from
    /// before the choice.
    pub upload_reason: Option<OpticalUploadReason>,
}

impl OpticalPlace {
    /// What is read stays on the worker that reads it.
    pub const WORKER: Self = Self {
        place: OpticalDiscPlace::Worker,
        upload_reason: None,
    };

    /// The disc is sent to Scryer, because of `reason`.
    pub const fn uploaded(reason: OpticalUploadReason) -> Self {
        Self {
            place: OpticalDiscPlace::Scryer,
            upload_reason: Some(reason),
        }
    }
}

impl Default for OpticalDiscPlace {
    /// Where every disc went before one could stay on its worker.
    fn default() -> Self {
        Self::Scryer
    }
}

optical_codes!(OpticalTitleScan {
    None => "none",
    Scanning => "scanning",
    Ready => "ready",
    Failed => "failed",
});

optical_codes!(OpticalDiscEject {
    Ejected => "ejected",
    Failed => "failed",
});

optical_codes!(OpticalEjectCode {
    Disabled => "OPTICAL_DISABLED",
    DriveNotFound => "OPTICAL_DRIVE_NOT_FOUND",
    DriveBusy => "OPTICAL_DRIVE_BUSY",
    DrivePermissionDenied => "OPTICAL_DRIVE_PERMISSION_DENIED",
    DiscChanged => "OPTICAL_DISC_CHANGED",
    DiscRemoved => "OPTICAL_DISC_REMOVED",
    DiscUnreadable => "OPTICAL_DISC_UNREADABLE",
    WorkerDisconnected => "OPTICAL_WORKER_DISCONNECTED",
    Failed => "OPTICAL_EJECT_FAILED",
});

impl OpticalEjectCode {
    /// The code a stored value names. One this build does not know, kept by
    /// a later one, reads as an eject that failed for no named reason.
    pub fn of_stored(value: &str) -> Self {
        Self::parse(value).unwrap_or(Self::Failed)
    }
}

// How fetching a disc's menu ahead of its read ended. Everything but
// `Fetched` says why the menu waits for the read.
optical_codes!(OpticalMenuFetch {
    Fetched => "fetched",
    NoRegistration => "no_registration",
    NotSupported => "not_supported",
    WorkerFfmpegUnsupported => "worker_ffmpeg_unsupported",
    LibraryMissing => "library_missing",
    // It is there and the system would not load it.
    LibraryNotLoaded => "library_not_loaded",
    OpenFailed => "open_failed",
    TimedOut => "timed_out",
    Stalled => "stalled",
    ClipNotFound => "clip_not_found",
    DecryptFailed => "decrypt_failed",
    Scrambled => "scrambled",
    DiscUnreadable => "disc_unreadable",
    TooLarge => "too_large",
    NoRoom => "no_room",
    NoMenu => "no_menu",
    DriveBusy => "drive_busy",
    HelperFailed => "helper_failed",
    DriveNeeded => "drive_needed",
    Undrawable => "undrawable",
    Failed => "failed",
});

impl OpticalMenuFetch {
    /// The outcome a stored value names. One this build does not know, kept
    /// by a later one, reads as a fetch that failed for no named reason.
    pub fn of_stored(value: &str) -> Self {
        Self::parse(value).unwrap_or(Self::Failed)
    }
}

/// Whether an import still needs its disc in the drive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalDiscRelease {
    /// The import may still read the disc: its read has not ended, or left
    /// files unreadable that no one has accepted yet.
    Needed,
    /// The read ended and nothing more of the disc is needed: it can be
    /// removed.
    Removable,
    /// The read ended and the disc was ejected.
    Ejected,
    /// The read ended; ejecting the disc after it failed. The disc can
    /// still be removed by hand.
    EjectFailed,
}

optical_codes!(OpticalSelectionPhase {
    Awaiting => "awaiting",
    Confirmed => "confirmed",
});

optical_codes!(DiscImportTitleState {
    Pending => "pending",
    Running => "running",
    Placed => "placed",
    Held => "held",
    Failed => "failed",
    Cancelled => "cancelled",
});

impl DiscImportTitleState {
    /// Whether the title has ended: placed, held, failed or cancelled.
    pub fn is_ended(self) -> bool {
        !matches!(self, Self::Pending | Self::Running)
    }
}

// The programs that read a disc's streams. `DvdCss` is libdvdcss, built into
// the worker: it reads DVDs only, with no key file, registration or version,
// and copies whole discs only.
optical_codes!(OpticalReaderKind {
    DvdCss => "dvd_css",
    FreeMkv => "free_mkv",
    MakeMkv => "make_mkv",
});

// Why a file a read delivered is not taken as whole: its reader reported
// damage in it, reported nothing and cannot vouch for it, or got different
// bytes at two attempts, of which the first are kept.
optical_codes!(OpticalFileDoubt {
    Reported => "reported",
    Unvouched => "unvouched",
    ReadsDisagree => "reads_disagree",
});

// What becomes of a chosen episode or film that already has a file: the
// import replaces it as any import the operator mapped does, or it is kept
// and the disc's title is held.
optical_codes!(OpticalExistingFiles {
    Replace => "replace",
    Keep => "keep",
});

/// The operator's answers to what an import may meet after its read starts,
/// as they are kept on it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalAnswers {
    /// Who accepted, before the read ended, files its reader reports nothing
    /// wrong with but cannot vouch for, and when. Damage a reader reports, and
    /// a file two attempts differ on, are never covered by it.
    pub unvouched_accepted: Option<OpticalAnswerGiven>,
    /// Whether the last answer was not to accept them. With nobody having
    /// accepted either, it was not answered.
    pub unvouched_declined: bool,
    /// What becomes of a chosen episode or film that already has a file;
    /// `None` when it was not asked.
    pub existing_files: Option<OpticalExistingFiles>,
}

/// Who gave an answer, and when.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalAnswerGiven {
    pub by: String,
    /// That user's name, where the read joins it.
    pub by_name: Option<String>,
    pub at: DateTime<Utc>,
}

/// Answers being given, which replace those an import has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalAnswersGiven {
    pub accept_unvouched: bool,
    pub existing_files: Option<OpticalExistingFiles>,
    pub by: String,
}

/// What decides who may see an import.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalImportAccess {
    pub id: String,
    /// `None` until the import was started or confirmed for a title.
    pub library_id: Option<String>,
    pub created_by: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalImport {
    pub id: String,
    pub import_id: Option<String>,
    pub created_by: String,
    pub worker_id: String,
    pub drive_id: String,
    pub disc_fingerprint: Option<String>,
    pub disc_label: Option<String>,
    pub disc_type: Option<OpticalDiscType>,
    pub state: OpticalImportState,
    pub read_phase: OpticalReadPhase,
    pub attempt: u32,
    pub read_job_id: Option<String>,
    pub selection_phase: OpticalSelectionPhase,
    pub attention_code: Option<String>,
    pub reader_kind: Option<OpticalReaderKind>,
    /// The reader the operator named for the next read, which then runs
    /// alone; `None` reads with the default order.
    pub reader_choice: Option<OpticalReaderKind>,
    pub readers_tried_json: String,
    /// What the worker said of a read that did not end well, in its own
    /// words, for people only; `attention_code` and `readers_tried_json`
    /// say what happened.
    pub read_detail: Option<String>,
    /// What ended the last read before any reader took part; a reader's own
    /// cause is with it in `readers_tried_json`.
    pub read_cause: Option<crate::OpticalReadCause>,
    /// The last read's reader could not check the disc's hashes; its files
    /// were read without that check. Not a failure.
    pub hashes_unverified: bool,
    /// What `received_bytes` counts towards: what the last read of chosen
    /// titles takes of the disc, or may at most take where MakeMKV writes
    /// them as files, and otherwise the disc's size. 0 while unknown.
    pub total_bytes: u64,
    pub reserved_bytes: u64,
    /// Bytes of the disc Scryer has: what the read sent, and with a whole
    /// disc's the files that came with its inspection.
    pub received_bytes: u64,
    /// How far the worker's reader has read the disc, when it says; a
    /// reader that copies the disc on the worker before sending it, as
    /// MakeMKV, reads it all before Scryer receives a byte.
    pub reader_progress: Option<OpticalReaderProgress>,
    /// How far the last read came over its attempts.
    pub attempts: OpticalReadAttempts,
    pub expires_at: DateTime<Utc>,
    pub selection_json: Option<String>,
    /// The library title the read was started for; `None` until started.
    pub title_id: Option<String>,
    /// That title's library, which decides who may see the import once
    /// started.
    pub library_id: Option<String>,
    /// The quality profile the read was started with.
    pub quality_profile_id: Option<String>,
    /// What the last read copied, or the read being started copies.
    pub copy_mode: OpticalCopyMode,
    /// Where the last read left the disc, or the read being started leaves
    /// it.
    pub disc_place: OpticalPlace,
    /// The last read failed before it delivered its files, and the import
    /// went back to the read before it, whose files are still here.
    /// `attention_code`, `readers_tried_json`, `read_detail` and
    /// `read_cause` tell of the read that failed.
    pub earlier_read_kept: bool,
    /// Whether MakeMKV's own titles of the disc are known, which a read of
    /// chosen titles needs. While `Scanning` the import is `Navigating`.
    pub title_scan: OpticalTitleScan,
    /// Why the title scan failed; `None` unless it did.
    pub title_scan_code: Option<String>,
    /// How fetching the menu ahead of the read ended; `None` until it did,
    /// or when nothing was to be fetched.
    pub menu_fetch: Option<OpticalMenuFetch>,
    /// The facts beside `attention_code`, as a JSON object of fact name to
    /// a string or a list of strings.
    pub attention_facts_json: Option<String>,
    /// What became of the disc once its read ended, when Scryer ejected it
    /// or tried to; cleared by the next change to the read.
    pub disc_eject: Option<OpticalDiscEject>,
    /// Why ejecting failed; `None` unless it did.
    pub disc_eject_code: Option<OpticalEjectCode>,
    /// What the operator answered ahead of the read's end.
    pub answers: OpticalAnswers,
    /// The read left files it could not read whole, and a title that may
    /// play one waits for the operator: to be chosen, or to accept the read
    /// for it. Read with the import; not stored on it.
    pub unreadable_pending: bool,
    /// Which disc put in the drive was inspected, as the worker counts them;
    /// `None` when it did not say.
    pub drive_generation: Option<u64>,
    /// A start that goes on once the disc was scanned.
    pub start_waiting: Option<crate::OpticalStartWaiting>,
    /// The open import of the same disc this inspection ended in favour of.
    pub same_disc_import_id: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The library title's name and facet, read with the import when it
    /// has a title; not stored on the import.
    pub title_name: Option<String>,
    pub title_facet: Option<String>,
    /// The quality profile's name, read the same way.
    pub quality_profile_name: Option<String>,
}

/// One reader a read tried, and how it ended: `None` while it runs or when
/// its files were used.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalReaderTried {
    pub reader: OpticalReaderKind,
    #[serde(default)]
    pub end: Option<String>,
    /// What made it end so, when the worker knows more than the end says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<crate::OpticalReadCause>,
    /// How far it said it had read, of [`Self::total_bytes`] and never more.
    /// `None` when it did not start to read, or the worker did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_bytes: Option<u64>,
    /// What there was for it to read, set with [`Self::read_bytes`]: of a
    /// read of chosen titles the most they may take, which a reader that
    /// ends well does not reach.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
}

impl OpticalReaderTried {
    /// Whether the reader ran at all: one the worker could not use for the
    /// disc was only looked at.
    pub fn started(&self) -> bool {
        self.cause
            .as_ref()
            .is_none_or(|cause| cause.kind != crate::OpticalReadCauseKind::ReaderNotStarted)
    }
}

impl OpticalImport {
    /// Whether the operator has yet to say if an unvouched read is used,
    /// and still can.
    pub fn unvouched_unanswered(&self) -> bool {
        self.state == OpticalImportState::Open
            && self.answers.unvouched_accepted.is_none()
            && !self.answers.unvouched_declined
    }

    /// Whether the whole disc was read into the import's folder: its menu
    /// and its titles' pictures can be shown from it. A read of chosen
    /// titles leaves only their files, and one that stayed on its worker
    /// none.
    pub fn disc_is_here(&self) -> bool {
        self.read_phase == OpticalReadPhase::Ready
            && self.copy_mode == OpticalCopyMode::WholeDisc
            && self.disc_place.place == OpticalDiscPlace::Scryer
    }

    /// Whether the import still needs its disc: a read that ended with
    /// every file lets it go, once no title waits for the operator to accept
    /// what could not be read or to read the disc again.
    pub fn disc_release(&self) -> OpticalDiscRelease {
        match self.read_phase {
            OpticalReadPhase::Ready if self.unreadable_pending => OpticalDiscRelease::Needed,
            OpticalReadPhase::Ready => match self.disc_eject {
                None => OpticalDiscRelease::Removable,
                Some(OpticalDiscEject::Ejected) => OpticalDiscRelease::Ejected,
                Some(OpticalDiscEject::Failed) => OpticalDiscRelease::EjectFailed,
            },
            OpticalReadPhase::None
            | OpticalReadPhase::Navigating
            | OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::Queued
            | OpticalReadPhase::Reading
            | OpticalReadPhase::HeldForDisc
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Failed
            | OpticalReadPhase::Paused => OpticalDiscRelease::Needed,
        }
    }

    pub fn navigating(
        id: String,
        created_by: String,
        worker_id: String,
        drive_id: String,
        now: DateTime<Utc>,
    ) -> Self {
        Self {
            id,
            import_id: None,
            created_by,
            worker_id,
            drive_id,
            disc_fingerprint: None,
            disc_label: None,
            disc_type: None,
            state: OpticalImportState::Open,
            read_phase: OpticalReadPhase::Navigating,
            attempt: 0,
            read_job_id: None,
            selection_phase: OpticalSelectionPhase::Awaiting,
            attention_code: None,
            reader_kind: None,
            reader_choice: None,
            readers_tried_json: "[]".into(),
            read_detail: None,
            read_cause: None,
            hashes_unverified: false,
            total_bytes: 0,
            reserved_bytes: 0,
            received_bytes: 0,
            reader_progress: None,
            attempts: OpticalReadAttempts::default(),
            expires_at: now + chrono::Duration::days(7),
            selection_json: None,
            title_id: None,
            library_id: None,
            quality_profile_id: None,
            copy_mode: OpticalCopyMode::WholeDisc,
            disc_place: OpticalPlace::default(),
            earlier_read_kept: false,
            title_scan: OpticalTitleScan::None,
            title_scan_code: None,
            menu_fetch: None,
            attention_facts_json: None,
            disc_eject: None,
            disc_eject_code: None,
            answers: OpticalAnswers::default(),
            unreadable_pending: false,
            drive_generation: None,
            start_waiting: None,
            same_disc_import_id: None,
            created_at: now,
            updated_at: now,
            title_name: None,
            title_facet: None,
            quality_profile_name: None,
        }
    }
}

/// One of the operator's own disc key files. Its bytes are kept in Scryer's
/// key folder under a name built from `id`; `name` is what the operator
/// called it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalKeyFile {
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
    /// BLAKE3 of the whole file, 64 lowercase hex digits.
    pub blake3: String,
    pub created_by: String,
    pub created_at: DateTime<Utc>,
}

/// The most key files Scryer keeps.
pub const MAX_OPTICAL_KEY_FILES: usize = 16;

/// The most optical imports one page lists, and the default.
pub const MAX_OPTICAL_IMPORTS_PAGE: usize = 200;
pub const DEFAULT_OPTICAL_IMPORTS_PAGE: usize = 50;

/// A page of optical imports, newest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalImportListing {
    /// Only imports in this state; every state when `None`.
    pub state: Option<OpticalImportState>,
    /// Started imports only in these libraries; an import not started yet
    /// is listed whatever this says. `None` lists every library.
    pub library_ids: Option<Vec<String>>,
    /// An import with no library yet is listed only when this user started
    /// it; every one when `None`, as for an administrator.
    pub unplaced_owner: Option<String>,
    /// The import the page starts after: its creation time and id.
    pub after: Option<(DateTime<Utc>, String)>,
    pub limit: usize,
}

/// How long an idle copy of a disc is kept after the last change to its
/// import or the last operator action on it.
pub const OPTICAL_COPY_LIFETIME_DAYS: i64 = 7;

/// When an import changed or acted on at `at` lapses.
pub fn optical_copy_expires_at(at: DateTime<Utc>) -> DateTime<Utc> {
    at + chrono::Duration::days(OPTICAL_COPY_LIFETIME_DAYS)
}

/// The read of an inspected disc, to be queued with its space reserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalReadReservation {
    pub id: String,
    pub job_id: String,
    /// The library title the read is started for, and its library.
    pub title_id: String,
    pub library_id: String,
    /// The quality profile the read is started with.
    pub quality_profile_id: String,
    /// Whether the read copies the whole disc or chosen titles.
    pub copy_mode: OpticalCopyMode,
    /// Where the read leaves the disc.
    pub disc_place: OpticalPlace,
    /// The answers given with the start; `None` keeps the import's.
    pub answers: Option<OpticalAnswersGiven>,
    /// Bytes a read of chosen titles takes, or may at most take; `None` for
    /// the whole disc, whose size the import has.
    pub chosen_bytes: Option<u64>,
    /// Bytes the read needs on Scryer's scratch volume.
    pub required_bytes: u64,
    /// Bytes of those already there from an earlier read of the disc.
    pub held_bytes: u64,
    /// Bytes free on that volume now.
    pub free_bytes: u64,
    pub at: DateTime<Utc>,
}

/// How starting a scan of MakeMKV's titles ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalTitleScanStart {
    Started,
    /// The import is not open, or a read of it is queued, running or done.
    NotReady,
    /// Another inspection or read holds the drive.
    DriveBusy,
}

/// A navigation no task runs any more, as it was ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndedOpticalNavigation {
    pub id: String,
    /// Only a scan of MakeMKV's titles ended: the import stays open, with
    /// its disc inspected and its folder needed.
    pub still_open: bool,
}

/// How queueing a read ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalReadQueued {
    Queued,
    /// The inspection is not open, or not waiting for a read.
    NotReady,
    /// Another inspection or read holds the drive.
    DriveBusy,
    /// The volume is short: `available` is free space less what every
    /// other open read still reserves.
    Short {
        required: u64,
        available: u64,
    },
}

optical_codes!(OpticalTitleReason {
    NotMapped => "OPTICAL_TITLE_NOT_MAPPED",
    NotListed => "OPTICAL_TITLE_NOT_LISTED",
    ClipNotOffered => "OPTICAL_TITLE_CLIP_NOT_OFFERED",
    ListedMoreThanOnce => "OPTICAL_TITLE_LISTED_MORE_THAN_ONCE",
    ClipsDiffer => "OPTICAL_TITLE_CLIPS_DIFFER",
    ClipsUnknown => "OPTICAL_TITLE_CLIPS_UNKNOWN",
    OutputUnnamed => "OPTICAL_TITLE_OUTPUT_UNNAMED",
    PartOfClip => "OPTICAL_TITLE_PART_OF_CLIP",
    TooLarge => "OPTICAL_TITLE_TOO_LARGE",
    ReadError => "OPTICAL_TITLE_READ_ERROR",
    HashMismatch => "OPTICAL_TITLE_HASH_MISMATCH",
    Failed => "OPTICAL_TITLE_READ_FAILED",
    Skipped => "OPTICAL_TITLE_READ_SKIPPED",
    NotRead => "OPTICAL_TITLE_NOT_READ",
    /// MakeMKV's library left a part of the title's clips encrypted.
    NotDecrypted => "OPTICAL_TITLE_NOT_DECRYPTED",
    /// What the library gave of the title's clips is no transport stream.
    SyncLost => "OPTICAL_TITLE_SYNC_LOST",
    /// The library ended while it read the title's clips.
    LibraryEnded => "OPTICAL_TITLE_LIBRARY_ENDED",
    /// The worker has no MakeMKV library to read clips with.
    LibraryMissing => "OPTICAL_TITLE_LIBRARY_MISSING",
    /// The library is there and the system would not load it.
    LibraryNotLoaded => "OPTICAL_TITLE_LIBRARY_NOT_LOADED",
    /// The library could not open the disc.
    DiscNotOpened => "OPTICAL_TITLE_DISC_NOT_OPENED",
    /// Another disc was in the drive.
    DiscChanged => "OPTICAL_TITLE_DISC_CHANGED",
    /// The library has no registration for this disc.
    NoRegistration => "OPTICAL_TITLE_NO_REGISTRATION",
    /// The disc has no such stretch of one of the title's clips.
    NotOnDisc => "OPTICAL_TITLE_NOT_ON_DISC",
    /// The read was stopped before the title was whole.
    Stopped => "OPTICAL_TITLE_READ_STOPPED",
    /// The drive or the library gave nothing for too long.
    TimedOut => "OPTICAL_TITLE_READ_TIMED_OUT",
    /// The worker had no room left for the title's clips.
    NoRoom => "OPTICAL_TITLE_NO_ROOM",
    /// The worker could not write the title's clips to its scratch.
    NotWritten => "OPTICAL_TITLE_NOT_WRITTEN",
    /// The worker's helper that asks the library failed.
    HelperFailed => "OPTICAL_TITLE_HELPER_FAILED",
});

impl OpticalTitleReason {
    /// Every reason a disc's title cannot be, or was not, read alone.
    pub const ALL: [Self; 28] = [
        Self::NotMapped,
        Self::NotListed,
        Self::ClipNotOffered,
        Self::ListedMoreThanOnce,
        Self::ClipsDiffer,
        Self::ClipsUnknown,
        Self::OutputUnnamed,
        Self::PartOfClip,
        Self::TooLarge,
        Self::ReadError,
        Self::HashMismatch,
        Self::Failed,
        Self::Skipped,
        Self::NotRead,
        Self::NotDecrypted,
        Self::SyncLost,
        Self::LibraryEnded,
        Self::LibraryMissing,
        Self::LibraryNotLoaded,
        Self::DiscNotOpened,
        Self::DiscChanged,
        Self::NoRegistration,
        Self::NotOnDisc,
        Self::Stopped,
        Self::TimedOut,
        Self::NoRoom,
        Self::NotWritten,
        Self::HelperFailed,
    ];
}

optical_codes!(
    /// Why a range of a title's chapters is refused as a title of its own.
    OpticalPieceReason {
        /// The title or a chapter does not exist, or the range is reversed.
        RangeInvalid => "OPTICAL_PIECE_RANGE_INVALID",
        /// Two chosen ranges of one title share a chapter.
        Overlap => "OPTICAL_PIECES_OVERLAP",
        /// The title has several camera angles.
        MultiAngle => "OPTICAL_PIECE_MULTI_ANGLE",
        /// A Blu-ray chapter starts inside a play item, where nothing says
        /// which bytes the cut falls on.
        CutInsideClip => "OPTICAL_PIECE_CUT_INSIDE_CLIP",
        /// A chapter starts at no cell of the title, or at more than one.
        StartUnclear => "OPTICAL_PIECE_START_UNCLEAR",
    }
);

impl OpticalPieceReason {
    pub const ALL: [Self; 5] = [
        Self::RangeInvalid,
        Self::Overlap,
        Self::MultiAngle,
        Self::CutInsideClip,
        Self::StartUnclear,
    ];
}

optical_codes!(
    /// What the disc's menu says about splitting a title into episodes.
    OpticalSplitStatus {
        /// It names where two or more episodes start.
        Split => "split",
        /// The disc has no menu that can be read.
        NoMenu => "no_menu",
        /// The menu has not been read yet.
        MenuNotRead => "menu_not_read",
        /// No menu button starts at a chapter of the title.
        NoChapterButtons => "no_chapter_buttons",
        /// Buttons start at chapters, but fewer than two are clearly where
        /// an episode starts.
        StartsUnclear => "starts_unclear",
        /// The disc lists the same episodes as titles of their own.
        SeparateTitles => "separate_titles",
        /// The title cannot be split: one chapter, several camera angles,
        /// or a play order the disc reader does not follow.
        NotSplittable => "not_splittable",
    }
);

optical_codes!(
    /// Who said where a part of a title starts and ends.
    OpticalPieceOrigin {
        /// The disc's menu.
        Menu => "menu",
        /// The caller.
        Operator => "operator",
    }
);

optical_codes!(
    /// How cleanly a title can be cut where a chapter starts.
    OpticalChapterCut {
        /// The chapter starts a new video object or play item.
        Clean => "clean",
        /// The chapter starts inside a DVD video object: the cut falls on a
        /// cell, and the sound of the last moments before it is read from
        /// past it.
        InsideVideoObject => "inside_video_object",
        /// The title cannot be cut there.
        NotPossible => "not_possible",
    }
);

/// Chapters of a disc title, from 1, both ends included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OpticalChapterRange {
    pub first: u32,
    pub last: u32,
}

/// What a disc title's id names: a title the disc lists, or a part of one.
/// The one place such an id is read and written.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum DiscTitleId {
    /// A title the disc lists, as the disc reader names it.
    Whole(String),
    /// One play item of a Blu-ray playlist, counted from 1: `00001.2`.
    PlayItem { parent: String, place: u32 },
    /// A run of whole chapters of a title, counted from 1 and inclusive:
    /// `1.6-10`.
    Chapters {
        parent: String,
        first: u32,
        last: u32,
    },
}

impl DiscTitleId {
    /// What `id` names. A range is read as it is written, so a reversed one
    /// is still a range and can be refused as one; anything that is neither
    /// form of a part is a title of its own.
    pub fn parse(id: &str) -> Self {
        // Only the form `Display` writes: no sign, no leading zero.
        let number = |text: &str| {
            text.parse::<u32>()
                .ok()
                .filter(|number| *number > 0 && number.to_string() == text)
        };
        let part = id
            .rsplit_once('.')
            .filter(|(parent, _)| !parent.is_empty())
            .and_then(|(parent, part)| {
                let parent = parent.to_owned();
                Some(match part.split_once('-') {
                    Some((first, last)) => Self::Chapters {
                        parent,
                        first: number(first)?,
                        last: number(last)?,
                    },
                    None => Self::PlayItem {
                        parent,
                        place: number(part)?,
                    },
                })
            });
        part.unwrap_or_else(|| Self::Whole(id.to_owned()))
    }
}

impl std::fmt::Display for DiscTitleId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Whole(id) => f.write_str(id),
            Self::PlayItem { parent, place } => write!(f, "{parent}.{place}"),
            Self::Chapters {
                parent,
                first,
                last,
            } => write!(f, "{parent}.{first}-{last}"),
        }
    }
}

/// How one title of a read of chosen titles ended.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalTitleRead {
    pub disc_title_id: String,
    /// Why its file did not arrive; `None` when it did.
    pub reason: Option<OpticalTitleReason>,
}

/// What a worker said of a disc read's pass: the reader whose files it
/// produced, each reader tried with its end, the stream files it delivered
/// with bytes it could not read, and whether the hashes went unchecked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OpticalReadReport {
    pub reader: Option<OpticalReaderKind>,
    pub tried: Vec<OpticalReaderTried>,
    /// Each stream file of the read the reader could not read whole, once,
    /// by its path in the navigation listing.
    pub unreadable: Vec<OpticalUnreadableFile>,
    pub hashes_unverified: bool,
    /// The worker's own words on a pass that did not end well, bounded; a
    /// line for each reader it has a cause for.
    pub detail: Option<String>,
    /// What ended a pass no reader took part in; a reader's own cause is
    /// with it in `tried`.
    pub cause: Option<crate::OpticalReadCause>,
    /// Each title of a read of chosen titles with its end; empty for a read
    /// of the whole disc.
    pub titles: Vec<OpticalTitleRead>,
    /// The files a read that leaves the disc on its worker holds there, as
    /// the worker says; `None` for a read that sends its files.
    pub held: Option<OpticalHeldCopy>,
    /// What the worker's look at the bytes found, title by title; `None` when
    /// it did not look: an older worker, a Blu-ray, a read of chosen titles.
    pub evidence: Option<crate::OpticalReadEvidence>,
}

/// The copy of a disc its worker holds for an import. Scryer has none of its
/// bytes: every length is the navigation's, and every hash is the worker's
/// word, which each later pass over the copy is held to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalHeldCopy {
    pub worker_id: String,
    /// The worker's name for the kept read, hex.
    pub read: String,
    pub files: Vec<OpticalHeldFile>,
}

/// One file of an [`OpticalHeldCopy`] the worker holds whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalHeldFile {
    /// The file's place among the files the read was asked for.
    pub index: u32,
    /// Its path in the navigation listing.
    pub path: String,
    pub size: u64,
    /// The worker's BLAKE3 of it, hex.
    pub blake3: String,
}

impl OpticalReadReport {
    /// Whether the pass had a reader read the disc. One that found every
    /// file held already, or ended before its first reader, tells nothing of
    /// the disc.
    pub fn read_the_disc(&self) -> bool {
        self.reader.is_some() || !self.tried.is_empty() || !self.titles.is_empty()
    }
}

/// A stream file a disc read delivered full length that is not known whole:
/// its reader could not read some of its bytes, cannot vouch for it, or got
/// different bytes of it at another attempt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalUnreadableFile {
    /// The file's path in the navigation listing.
    pub path: String,
    /// How many bytes could not be read; `None` when the reader cannot
    /// tell, as MakeMKV, which marks every file it reads so.
    pub bytes: Option<u64>,
    pub doubt: OpticalFileDoubt,
}

/// How far a worker's reader has read a disc: bytes read of the bytes it
/// will read, and whether it still runs. A reader can end short of the bytes
/// it said it would read. While its worker checks what it read, the bytes are
/// the check's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OpticalReaderProgress {
    pub read_bytes: u64,
    pub total_bytes: u64,
    pub phase: OpticalReaderPhase,
    /// Which reader it is; `None` while that is not known.
    pub reader: Option<OpticalReaderKind>,
}

impl OpticalReaderProgress {
    /// The progress of a reader whose worker said `phase` of it. A worker
    /// from before the phase says none: its reader has finished once it read
    /// all it said it would. One that runs and has read nothing yet is still
    /// opening the disc, which can take a minute. A check stays one, whatever
    /// it has looked at.
    pub fn new(read_bytes: u64, total_bytes: u64, phase: Option<OpticalReaderPhase>) -> Self {
        let running = if read_bytes == 0 {
            OpticalReaderPhase::Preparing
        } else {
            OpticalReaderPhase::Reading
        };
        let phase = match phase {
            Some(OpticalReaderPhase::Finished) => OpticalReaderPhase::Finished,
            Some(OpticalReaderPhase::Checking) => OpticalReaderPhase::Checking,
            Some(OpticalReaderPhase::Preparing | OpticalReaderPhase::Reading) => running,
            None if read_bytes >= total_bytes => OpticalReaderPhase::Finished,
            None => running,
        };
        Self {
            read_bytes,
            total_bytes,
            phase,
            reader: None,
        }
    }

    /// The same progress, told of `reader`.
    pub fn by(self, reader: Option<OpticalReaderKind>) -> Self {
        Self { reader, ..self }
    }

    /// Whether the reader reads no more of the disc.
    pub fn finished(&self) -> bool {
        self.phase == OpticalReaderPhase::Finished
    }
}

/// A change to a read, kept on its inspection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpticalReadChange {
    pub id: String,
    /// The read job the change is for; a change for another job writes
    /// nothing.
    pub job_id: String,
    pub state: OpticalImportState,
    pub read_phase: OpticalReadPhase,
    pub attention_code: Option<String>,
    pub attempt: u32,
    pub received_bytes: u64,
    /// How far the worker's reader has read; `None` clears it.
    pub reader_progress: Option<OpticalReaderProgress>,
    pub attempts: OpticalReadAttempts,
    /// Whether the read's space reservation ends.
    pub release_reservation: bool,
    pub at: DateTime<Utc>,
}

/// The most disc titles one optical import places.
pub const MAX_OPTICAL_SELECTED_TITLES: usize = 64;

/// The most episodes one disc title is placed for.
pub const MAX_OPTICAL_TITLE_EPISODES: usize = 64;

/// One disc title an operator chose to place, and the episodes it holds;
/// none for a film.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalSelectedTitle {
    pub disc_title_id: String,
    #[serde(default)]
    pub episode_ids: Vec<String>,
}

/// One chosen title of a disc import, and how far it has come. Each title
/// is copied by its own job and placed or ends on its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscImportTitle {
    pub import_id: String,
    pub disc_title_id: String,
    pub episode_ids: Vec<String>,
    /// The job that copies it, once one was queued.
    pub job_id: Option<String>,
    pub state: DiscImportTitleState,
    /// Why it is held or failed.
    pub reason_code: Option<String>,
    /// The facts beside `reason_code`, as a JSON object of fact name to a
    /// string or a list of strings.
    pub reason_facts_json: Option<String>,
    /// The operator accepted the read for this title though it plays a
    /// file the reader could not read whole; it is not held for that again.
    pub unreadable_accepted: bool,
    /// The import's result for this title, as the import wrote it.
    pub result_json: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// How many chosen titles of a disc import are in one state. Titles that run
/// are counted for each job that copies them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscImportTitleCount {
    pub import_id: String,
    pub state: DiscImportTitleState,
    /// The job that copies them; `None` in every state but running.
    pub running_job_id: Option<String>,
    pub titles: u64,
}

impl DiscImportTitle {
    pub fn pending(import_id: String, selected: OpticalSelectedTitle, at: DateTime<Utc>) -> Self {
        Self {
            import_id,
            disc_title_id: selected.disc_title_id,
            episode_ids: selected.episode_ids,
            job_id: None,
            state: DiscImportTitleState::Pending,
            reason_code: None,
            reason_facts_json: None,
            unreadable_accepted: false,
            result_json: None,
            created_at: at,
            updated_at: at,
        }
    }
}

/// A change to one title of a disc import. It is written only while the
/// title is in one of `from`, and, when `job_id` is given with a title
/// already bound to a job, only for that job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiscImportTitleChange {
    pub import_id: String,
    pub disc_title_id: String,
    pub from: Vec<DiscImportTitleState>,
    pub state: DiscImportTitleState,
    pub job_id: Option<String>,
    pub reason_code: Option<String>,
    /// The facts beside `reason_code`; written with it, so a change without
    /// facts clears earlier ones.
    pub reason_facts_json: Option<String>,
    pub result_json: Option<String>,
    pub at: DateTime<Utc>,
}

/// Where the registration of a worker's MakeMKV reader comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpticalReaderRegistration {
    /// A key of the worker's own, which wins over the one Scryer keeps.
    Worker,
    /// The key the operator gave Scryer, handed to the worker.
    Scryer,
    /// It has none, and takes one from Scryer.
    Unregistered,
    /// The worker takes no key from Scryer; it needs one of its own.
    Unsupported,
    /// Something this build does not name.
    Unknown,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_disc_title_id_reads_back_as_it_was_written() {
        for (id, expected) in [
            ("1", DiscTitleId::Whole("1".into())),
            ("00800", DiscTitleId::Whole("00800".into())),
            (
                "00001.2",
                DiscTitleId::PlayItem {
                    parent: "00001".into(),
                    place: 2,
                },
            ),
            (
                "1.6-10",
                DiscTitleId::Chapters {
                    parent: "1".into(),
                    first: 6,
                    last: 10,
                },
            ),
            // Reversed: still a range, which building it refuses.
            (
                "1.10-6",
                DiscTitleId::Chapters {
                    parent: "1".into(),
                    first: 10,
                    last: 6,
                },
            ),
        ] {
            assert_eq!(DiscTitleId::parse(id), expected, "{id}");
            assert_eq!(expected.to_string(), id);
        }
    }

    #[test]
    fn an_id_in_no_part_form_names_a_whole_title() {
        for id in [
            "",
            ".",
            ".2",
            "1.",
            "1.0",
            "1.0-3",
            "1.3-0",
            "1.-3",
            "1.3-",
            "1.+2",
            "1.02",
            "1.1-2-3",
            "1.a",
            "1.1-99999999999",
        ] {
            assert_eq!(
                DiscTitleId::parse(id),
                DiscTitleId::Whole(id.into()),
                "{id}"
            );
        }
    }

    #[test]
    fn piece_reasons_have_distinct_codes_that_read_back() {
        let codes: std::collections::HashSet<&str> = OpticalPieceReason::ALL
            .into_iter()
            .map(OpticalPieceReason::as_str)
            .collect();
        assert_eq!(codes.len(), OpticalPieceReason::ALL.len());
        for reason in OpticalPieceReason::ALL {
            assert!(reason.as_str().starts_with("OPTICAL_"));
            assert_eq!(OpticalPieceReason::parse(reason.as_str()), Some(reason));
        }
        assert_eq!(OpticalPieceReason::parse("OPTICAL_PIECE_UNKNOWN"), None);
    }

    #[test]
    fn a_readers_stored_name_reads_back_and_an_unknown_one_is_none() {
        for (reader, stored) in [
            (OpticalReaderKind::DvdCss, "dvd_css"),
            (OpticalReaderKind::FreeMkv, "free_mkv"),
            (OpticalReaderKind::MakeMkv, "make_mkv"),
        ] {
            assert_eq!(reader.as_str(), stored);
            assert_eq!(OpticalReaderKind::parse(stored), Some(reader));
        }
        assert_eq!(OpticalReaderKind::parse("synthetic_reader"), None);
    }
}
