//! Previews of an optical import: a menu page's background, a title's
//! chapter frames and scrub strip, and short clips. Each is a `Stills` or
//! `PreviewClip` pass started directly on a worker that makes previews,
//! holding that worker's `preview` resource, over the import's own `tree/`
//! served as a copy pass's source is. Its uploads arrive through the link
//! as every upload does and move into the import's `previews/`, under names
//! Scryer builds from the preview's number and the file's index.
//!
//! A preview that waits, runs or failed is stored with its import, and
//! kept in memory while this process runs. Its pass does not survive a
//! reconnect or a restart: at start-up every one still open ends with
//! `OPTICAL_WORKER_DISCONNECTED`, and what its uploads left is removed by
//! name. One that is not done by its stored deadline ends the same way, in
//! the transcode dispatcher's pass, which wakes for the earliest deadline,
//! and in the daily expiry of optical imports. Finished previews are listed
//! in `previews/previews.json`; both go with the import's folder.
//!
//! A still is kept only if a browser can draw it. One kept before that was
//! checked is looked at once, when it is first reported or served, and what
//! was found is recorded in the index. One no browser can draw loses its
//! files and is made again by the request that made it, while the disc's
//! copy is here.
//!
//! The text of a menu's buttons (`menu_text.rs`) is read on the same worker
//! resource, so it is held, dispatched and ended among the previews here,
//! but it is neither stored nor listed as one.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use scryer_disk::{Access, Disk, Remove, Replace};
use scryer_transcode_command as command;
use scryer_transcode_link::api::Target;
use serde::{Deserialize, Serialize};
use tracing::{debug, info, warn};

use super::indexes::ImportIndexes;
use super::menu::PREVIEWS_FOLDER;
use super::menu_text::MenuTextJob;
use super::refusal::StoredPreviewReason;
use super::{avif, folder, refusal};
use crate::transcoding::jobs::refusal::PassEndCode;
use crate::transcoding::jobs::{
    TranscodeJobState, TranscodePassEnd, TranscodePassOutcome, TranscodeRunAnswer, TranscodeSource,
    inside_transcode_scratch,
};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// What every preview job's id starts with, followed by a UUID.
pub const PREVIEW_JOB_PREFIX: &str = "optical-preview-";
/// The run every preview is: it has no other.
pub const PREVIEW_RUN: u32 = 1;
/// The resource a preview holds on its worker.
pub const PREVIEW_RESOURCE: &str = "preview";
/// The most clips one import keeps; a new one drops the oldest.
pub const MAX_PREVIEW_CLIPS: usize = 64;
/// The most bytes one import's previews may hold, kept and expected
/// together. A new preview drops the oldest kept ones to fit; it is refused
/// with `OPTICAL_PREVIEW_LIMIT` only when the open ones alone leave it no
/// room.
pub const MAX_IMPORT_PREVIEW_BYTES: u64 = 2 << 30;
/// The most previews one import may have waiting or running.
pub const MAX_OPEN_PREVIEWS_PER_IMPORT: usize = 4;
/// The most previews Scryer has waiting or running at once.
pub const MAX_OPEN_PREVIEWS: usize = 32;
/// Most times one preview is refused by a worker busy with another job
/// before it ends. Each waits for the worker to report that job gone.
pub const MOST_PREVIEW_REFUSALS: u32 = 50;
/// How long a preview may wait and run before it is ended.
pub const PREVIEW_DEADLINE: Duration = Duration::from_secs(15 * 60);
/// The finished previews, in `previews/`.
pub const PREVIEW_INDEX_FILE: &str = "previews.json";
/// The most a still pass's files may hold.
pub const STILLS_BUDGET: u64 = 64 << 20;
/// The most a clip may hold.
pub const CLIP_BUDGET: u64 = 512 << 20;
/// Scrub strip and chapter frames are this wide.
pub const SHEET_FRAME_WIDTH: u32 = 320;
const SECOND_US: u64 = 1_000_000;
const STRIP_STEP_US: u64 = 2 * SECOND_US;
const STRIP_HEAD_US: u64 = 240 * SECOND_US;
const STRIP_TAIL_US: u64 = 120 * SECOND_US;
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
const STRIP_COLUMNS: u32 = 10;
const CHAPTER_FRAMES: u64 = 4;
const CHAPTER_FIRST_US: u64 = SECOND_US / 2;

/// Whether `job_id` names a preview: [`PREVIEW_JOB_PREFIX`] and a UUID.
pub fn is_preview_job(job_id: &str) -> bool {
    job_id
        .strip_prefix(PREVIEW_JOB_PREFIX)
        .is_some_and(|rest| uuid::Uuid::try_parse(rest).is_ok())
}

/// What a preview shows.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OpticalPreviewRequest {
    /// The frame a menu page is drawn over, at full size: page `page` of
    /// the import's menu, by its number.
    Background { page: u32 },
    /// Four frames after each chapter mark of a disc title, in sheets.
    ChapterFrames { title_id: String },
    /// A frame every 2 seconds over a disc title's first 4 minutes and last
    /// 2, in sheets of at most 60.
    ScrubStrip { title_id: String },
    /// Up to 60 seconds of a disc title from `start_ms`.
    Clip { title_id: String, start_ms: u64 },
}

impl OpticalPreviewRequest {
    fn is_clip(&self) -> bool {
        matches!(self, Self::Clip { .. })
    }

    /// The media type of the preview's files.
    pub fn media_type(&self) -> &'static str {
        if self.is_clip() {
            "video/mp4"
        } else {
            "image/avif"
        }
    }

    fn budget(&self) -> u64 {
        if self.is_clip() {
            CLIP_BUDGET
        } else {
            STILLS_BUDGET
        }
    }
}

/// Where a preview is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalPreviewState {
    /// Waiting for a worker's preview resource.
    Waiting,
    Running,
    /// Its files arrived.
    Ready,
    /// It ended without them; `reason` says why.
    Failed,
}

impl OpticalPreviewState {
    /// Its stored name. A ready preview is not stored.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Running => "running",
            Self::Ready => "ready",
            Self::Failed => "failed",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "waiting" => Some(Self::Waiting),
            "running" => Some(Self::Running),
            "ready" => Some(Self::Ready),
            "failed" => Some(Self::Failed),
            _ => None,
        }
    }
}

/// The most previews one listing of the recorded ones returns: more than
/// Scryer holds open and failed together.
pub const MAX_RECORDED_PREVIEWS: usize = 256;
/// The most failed previews kept to report, newest first.
pub const MAX_FAILED_PREVIEWS: usize = 64;

/// A preview that waits, runs or failed, as it is stored with its import.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalPreviewRecord {
    pub job_id: String,
    pub optical_import_id: String,
    pub number: u32,
    pub request: OpticalPreviewRequest,
    pub state: OpticalPreviewState,
    pub worker_id: Option<String>,
    pub reason: Option<StoredPreviewReason>,
    /// The files its pass writes.
    pub expected: u32,
    /// When it is ended if it has not finished.
    pub deadline_at: chrono::DateTime<chrono::Utc>,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

/// One preview of an import.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalPreview {
    /// The preview's number in its import, which names it to
    /// [`AppUseCase::optical_preview_file`].
    pub number: u32,
    pub request: OpticalPreviewRequest,
    pub state: OpticalPreviewState,
    /// The code a failed preview ended with.
    pub reason: Option<StoredPreviewReason>,
    /// The size of each file, by its index: each sheet or frame, or the
    /// clip.
    pub files: Vec<u64>,
}

/// One file of a finished preview, to be served.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalPreviewFile {
    pub path: PathBuf,
    pub size: u64,
    pub media_type: &'static str,
}

/// What a preview's worker is given: the preview as a job, its pass, and
/// its source.
#[derive(Clone, Debug, PartialEq)]
pub struct OpticalPreviewStart {
    pub job_id: String,
    pub source: TranscodeSource,
    pub spec: command::PassSpec,
    /// The most its uploads may hold together.
    pub output_budget: u64,
}

/// The finished previews of an import, as `previews.json` keeps them, in
/// the order they finished.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct KeptPreviews {
    next: u32,
    ready: Vec<KeptPreview>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct KeptPreview {
    number: u32,
    request: OpticalPreviewRequest,
    files: Vec<u64>,
    /// Absent from an index written before stills were checked.
    #[serde(default)]
    pictures: KeptPictures,
}

/// Whether browsers can draw a kept preview's files. Stored as its code.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(from = "String", into = "&'static str")]
enum KeptPictures {
    /// Not looked at yet.
    #[default]
    Unchecked,
    Drawable,
    /// A browser cannot draw one of them: its files are removed, and it is
    /// to be made again.
    Undrawable,
}

impl KeptPictures {
    const ALL: [Self; 3] = [Self::Unchecked, Self::Drawable, Self::Undrawable];

    const fn code(self) -> &'static str {
        match self {
            Self::Unchecked => "unchecked",
            Self::Drawable => "drawable",
            Self::Undrawable => "undrawable",
        }
    }
}

impl From<KeptPictures> for &'static str {
    fn from(pictures: KeptPictures) -> Self {
        pictures.code()
    }
}

impl From<String> for KeptPictures {
    /// A code this version does not know is looked at again.
    fn from(code: String) -> Self {
        Self::ALL
            .into_iter()
            .find(|pictures| pictures.code() == code)
            .unwrap_or_default()
    }
}

impl KeptPreview {
    /// Whether its files are still to be looked at. A clip's never are.
    fn is_unchecked(&self) -> bool {
        !self.request.is_clip() && self.pictures == KeptPictures::Unchecked
    }

    fn is_undrawable(&self) -> bool {
        self.pictures == KeptPictures::Undrawable
    }
}

impl KeptPreviews {
    fn bytes(&self) -> u64 {
        self.ready
            .iter()
            .filter(|kept| !kept.is_undrawable())
            .flat_map(|kept| &kept.files)
            .fold(0, |sum, size| sum.saturating_add(*size))
    }

    fn view(kept: &KeptPreview) -> OpticalPreview {
        OpticalPreview {
            number: kept.number,
            request: kept.request.clone(),
            state: OpticalPreviewState::Ready,
            reason: None,
            files: kept.files.clone(),
        }
    }
}

/// A change to an open preview, to store: to `state`, on `worker_id` or
/// failed with `reason`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalPreviewChange {
    pub job_id: String,
    pub state: OpticalPreviewState,
    pub worker_id: Option<String>,
    pub reason: Option<StoredPreviewReason>,
}

impl OpticalPreviewChange {
    fn failed(job_id: &str, reason: impl Into<StoredPreviewReason>) -> Self {
        Self {
            job_id: job_id.to_owned(),
            state: OpticalPreviewState::Failed,
            worker_id: None,
            reason: Some(reason.into()),
        }
    }
}

#[derive(Clone, Debug)]
enum Stage {
    Waiting,
    Running { worker_id: String },
    Failed { reason: StoredPreviewReason },
}

/// What an open job on a worker's `preview` resource makes.
#[derive(Clone, Debug)]
enum OpenRequest {
    /// A preview, stored with its import and listed among its previews.
    Preview(OpticalPreviewRequest),
    /// The text of the import's menu buttons: neither stored nor listed,
    /// and forgotten once it ends. It is asked for again when it is wanted
    /// and was not kept.
    MenuText(MenuTextJob),
}

impl OpenRequest {
    fn is_clip(&self) -> bool {
        match self {
            Self::Preview(request) => request.is_clip(),
            Self::MenuText(_) => false,
        }
    }

    /// The most its uploads may hold; menu text uploads nothing.
    fn budget(&self) -> u64 {
        match self {
            Self::Preview(request) => request.budget(),
            Self::MenuText(_) => 0,
        }
    }

    fn is_preview(&self) -> bool {
        matches!(self, Self::Preview(_))
    }

    fn is(&self, asked: &OpticalPreviewRequest) -> bool {
        matches!(self, Self::Preview(request) if request == asked)
    }
}

#[derive(Clone, Debug)]
struct OpenPreview {
    job_id: String,
    import_id: String,
    number: u32,
    request: OpenRequest,
    stage: Stage,
    /// What its worker is given; a failure read back at start-up has none.
    start: Option<OpticalPreviewStart>,
    /// The same source in the disc folder, for a preview made from files
    /// that arrived before the read ended: the read's end moves them there.
    once_read: Option<TranscodeSource>,
    /// Waiting for the read's end: no worker is given it before.
    held_for_read: bool,
    deadline: chrono::DateTime<chrono::Utc>,
    /// The files the pass writes.
    expected: u32,
    /// The size of each file that arrived, by index.
    arrived: BTreeMap<u32, u64>,
    /// How often a worker refused it as busy with another job.
    refused: u32,
}

impl OpenPreview {
    fn is_open(&self) -> bool {
        !matches!(self.stage, Stage::Failed { .. })
    }

    /// The change to store when it ends with `reason`: none for menu text,
    /// which has no row.
    fn failed_change(&self, reason: &StoredPreviewReason) -> Option<OpticalPreviewChange> {
        self.request
            .is_preview()
            .then(|| OpticalPreviewChange::failed(&self.job_id, reason.clone()))
    }

    /// The preview it is; `None` for menu text.
    fn view(&self) -> Option<OpticalPreview> {
        let OpenRequest::Preview(request) = &self.request else {
            return None;
        };
        let (state, reason) = match &self.stage {
            Stage::Waiting => (OpticalPreviewState::Waiting, None),
            Stage::Running { .. } => (OpticalPreviewState::Running, None),
            Stage::Failed { reason } => (OpticalPreviewState::Failed, Some(reason.clone())),
        };
        Some(OpticalPreview {
            number: self.number,
            request: request.clone(),
            state,
            reason,
            files: Vec::new(),
        })
    }
}

/// One lock per optical import over the work done in its folder: a menu
/// drawn, a preview asked for, a preview's file moved in, a finished
/// preview kept, and the folder's removal, which holds it from ending the
/// import's previews to forgetting them. Work that takes it reads under it
/// that the import is still open, or that its preview still runs, so none
/// of it writes into a folder that is going or gone. An entry lasts while
/// one holds or waits for it.
#[derive(Default)]
pub(crate) struct FolderLocks {
    locks: std::sync::Mutex<
        std::collections::HashMap<String, std::sync::Weak<tokio::sync::Mutex<()>>>,
    >,
}

impl FolderLocks {
    /// Wait for the lock of the import `id`'s folder.
    pub(crate) async fn lock(&self, id: &str) -> tokio::sync::OwnedMutexGuard<()> {
        let lock = {
            let mut locks = self.locks.lock().unwrap_or_else(|error| error.into_inner());
            match locks.get(id).and_then(std::sync::Weak::upgrade) {
                Some(lock) => lock,
                None => {
                    // Only imports someone holds or waits for keep an entry.
                    locks.retain(|_, lock| lock.strong_count() > 0);
                    let lock = std::sync::Arc::new(tokio::sync::Mutex::new(()));
                    locks.insert(id.to_owned(), std::sync::Arc::downgrade(&lock));
                    lock
                }
            }
        };
        lock.lock_owned().await
    }

    #[cfg(test)]
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) fn held(&self) -> usize {
        self.locks
            .lock()
            .unwrap()
            .values()
            .filter(|lock| lock.strong_count() > 0)
            .count()
    }
}

/// The previews this process has waiting, running or failed, the locks
/// over imports' folders, and the imports' indexes held in memory.
#[derive(Default)]
pub struct OpticalPreviews {
    /// Each import's folder lock.
    pub(crate) folders: FolderLocks,
    /// Held while a menu is drawn, under its import's folder lock, so the
    /// memory a page takes is held once in the process.
    pub(crate) drawing: std::sync::Arc<tokio::sync::Mutex<()>>,
    /// Held while a disc's Java menu is run, which takes minutes and up to a
    /// gigabyte: one runs at a time in the process, under no folder lock.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) walking: std::sync::Arc<tokio::sync::Mutex<()>>,
    /// Set once the previews an earlier process left are restored; no
    /// preview is asked for before.
    restored: std::sync::atomic::AtomicBool,
    /// Run once a preview's file has moved in, before it is read again
    /// whether the preview still runs.
    #[cfg(test)]
    pub(crate) after_file_moved: std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Run as a kept index is read from disk, before the file is opened.
    #[cfg(test)]
    pub(crate) during_kept_read: std::sync::Mutex<Option<Box<dyn FnOnce() + Send>>>,
    menus_drawn: AtomicUsize,
    /// In request order.
    open: std::sync::Mutex<Vec<OpenPreview>>,
    /// The workers that refused a preview as busy, with the job each named:
    /// none is given one until a status without that job. At most one entry
    /// per connected worker that makes previews.
    held_elsewhere: std::sync::Mutex<std::collections::HashMap<String, Option<String>>>,
    /// Each import's kept menu, as `menu.json` holds it.
    pub(crate) menus: ImportIndexes<std::sync::Arc<super::menu::OpticalDiscMenu>>,
    /// What each import's stored navigation files say of its menu.
    pub(crate) navigation: ImportIndexes<super::menu::OpticalMenuStatus>,
    /// Each import's kept previews, as `previews.json` holds them.
    kept: ImportIndexes<std::sync::Arc<KeptPreviews>>,
    /// The files each import's disc titles play.
    pub(crate) title_files: ImportIndexes<std::sync::Arc<super::preview_availability::TitleFiles>>,
    /// What each import's menu waits for while its disc arrives.
    #[cfg(feature = "runtime-media-analysis")]
    pub(crate) menu_waits: ImportIndexes<super::menu::MenuWait>,
    /// The episode names SMG gave in the languages of discs' menus.
    pub(super) episode_names: super::episode_names::EpisodeNames,
    /// Tickets a player fetches one preview file with.
    pub(crate) tickets: super::preview_tickets::PreviewTickets,
}

impl OpticalPreviews {
    /// Whether a background of a menu page of the import, or the words
    /// painted into one, is waiting or being made, which may read the clips
    /// fetched ahead of the read.
    pub(crate) fn reads_menu_clips(&self, id: &str) -> bool {
        self.lock().iter().any(|open| {
            open.import_id == id
                && open.is_open()
                && match &open.request {
                    OpenRequest::Preview(OpticalPreviewRequest::Background { .. }) => true,
                    OpenRequest::Preview(
                        OpticalPreviewRequest::ChapterFrames { .. }
                        | OpticalPreviewRequest::ScrubStrip { .. }
                        | OpticalPreviewRequest::Clip { .. },
                    ) => false,
                    OpenRequest::MenuText(job) => job.reads_frames(),
                }
        })
    }

    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) fn note_menu_drawn(&self) {
        self.menus_drawn.fetch_add(1, Ordering::Relaxed);
    }

    /// How many menus this process has drawn.
    pub fn menus_drawn(&self) -> usize {
        self.menus_drawn.load(Ordering::Relaxed)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<OpenPreview>> {
        self.open.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn held_elsewhere(
        &self,
    ) -> std::sync::MutexGuard<'_, std::collections::HashMap<String, Option<String>>> {
        self.held_elsewhere
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Put the running preview `job_id` that `worker_id` refused back among
    /// the waiting ones. Returns how often it was refused, `None` when it
    /// does not run there.
    fn refused(&self, worker_id: &str, job_id: &str) -> Option<u32> {
        let mut open = self.lock();
        let at = Self::running_at(&open, worker_id, job_id)?;
        let preview = &mut open[at];
        preview.stage = Stage::Waiting;
        preview.arrived.clear();
        preview.refused = preview.refused.saturating_add(1);
        Some(preview.refused)
    }

    /// Hold the running preview `job_id` of `worker_id`, made from files
    /// that arrived early, for the read's end: they may have moved into the
    /// disc folder under it. It goes on as the job `next`. Returns false
    /// when it does not run there or already reads the disc folder.
    fn hold_for_read(&self, worker_id: &str, job_id: &str, next: &str) -> bool {
        let mut open = self.lock();
        let Some(preview) = Self::running_at(&open, worker_id, job_id)
            .map(|at| &mut open[at])
            .filter(|preview| preview.once_read.is_some())
        else {
            return false;
        };
        preview.job_id = next.to_owned();
        if let Some(start) = &mut preview.start {
            start.job_id = next.to_owned();
        }
        preview.stage = Stage::Waiting;
        preview.held_for_read = true;
        preview.arrived.clear();
        true
    }

    /// The disc of the import `import_id` is in its folder: its waiting
    /// previews are made from there.
    fn read_ended(&self, import_id: &str) {
        for preview in self.lock().iter_mut().filter(|preview| {
            preview.import_id == import_id && matches!(preview.stage, Stage::Waiting)
        }) {
            if let (Some(source), Some(start)) = (preview.once_read.take(), &mut preview.start) {
                start.source = source;
            }
            preview.held_for_read = false;
        }
    }

    /// The previews of the import `import_id` held for its read's end.
    fn held_for_read(&self, import_id: &str) -> Vec<String> {
        self.lock()
            .iter()
            .filter(|preview| {
                preview.import_id == import_id && preview.is_open() && preview.held_for_read
            })
            .map(|preview| preview.job_id.clone())
            .collect()
    }

    /// End the open preview `job_id` with `reason`; returns it as it was.
    /// Menu text that ends is forgotten.
    fn fail(&self, job_id: &str, reason: &StoredPreviewReason) -> Option<OpenPreview> {
        let mut open = self.lock();
        let at = open
            .iter()
            .position(|preview| preview.job_id == job_id && preview.is_open())?;
        if !open[at].request.is_preview() {
            return Some(open.remove(at));
        }
        let preview = &mut open[at];
        let was = preview.clone();
        preview.stage = Stage::Failed {
            reason: reason.clone(),
        };
        preview.arrived.clear();
        let failed = open.iter().filter(|preview| !preview.is_open()).count();
        if failed > MAX_FAILED_PREVIEWS
            && let Some(oldest) = open.iter().position(|preview| !preview.is_open())
        {
            open.remove(oldest);
        }
        Some(was)
    }

    /// Where the preview `job_id` runs on `worker_id`.
    fn running_at(open: &[OpenPreview], worker_id: &str, job_id: &str) -> Option<usize> {
        open.iter().position(|preview| {
            preview.job_id == job_id
                && matches!(&preview.stage, Stage::Running { worker_id: on } if on == worker_id)
        })
    }

    /// The running preview `job_id` of `worker_id`, as it is.
    fn running(&self, worker_id: &str, job_id: &str) -> Option<OpenPreview> {
        let open = self.lock();
        Self::running_at(&open, worker_id, job_id).map(|at| open[at].clone())
    }

    /// Take the running preview `job_id` of `worker_id` out.
    fn take_running(&self, worker_id: &str, job_id: &str) -> Option<OpenPreview> {
        let mut open = self.lock();
        let at = Self::running_at(&open, worker_id, job_id)?;
        Some(open.remove(at))
    }

    /// Whether the text of the import `id`'s menu waits for a worker or is
    /// read by one.
    pub(super) fn menu_text_is_open(&self, id: &str) -> bool {
        self.lock()
            .iter()
            .any(|open| open.import_id == id && !open.request.is_preview())
    }

    /// Hold the menu text job `start` of the import `id` until a worker
    /// takes it; `once_read` is its source once the disc is in its folder,
    /// when it is made from files of a read that still runs. Returns false, holding nothing, when the import has one
    /// already, [`MAX_OPEN_PREVIEWS`] are open, or an earlier process's
    /// previews are not restored yet.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(super) fn hold_menu_text(
        &self,
        id: &str,
        job: MenuTextJob,
        start: OpticalPreviewStart,
        once_read: Option<TranscodeSource>,
    ) -> bool {
        let mut open = self.lock();
        let texts = open.iter().filter(|open| !open.request.is_preview());
        if !self.restored.load(Ordering::Acquire)
            || texts.clone().any(|open| open.import_id == id)
            || texts.count() >= MAX_OPEN_PREVIEWS
        {
            return false;
        }
        open.push(OpenPreview {
            job_id: start.job_id.clone(),
            import_id: id.to_owned(),
            number: 0,
            request: OpenRequest::MenuText(job),
            stage: Stage::Waiting,
            start: Some(start),
            once_read,
            held_for_read: false,
            deadline: chrono::Utc::now()
                + chrono::Duration::from_std(PREVIEW_DEADLINE).unwrap_or(chrono::Duration::MAX),
            expected: 0,
            arrived: BTreeMap::new(),
            refused: 0,
        });
        true
    }

    /// Mark the previews an earlier process left as restored.
    pub(crate) fn mark_restored(&self) {
        self.restored.store(true, Ordering::Release);
    }
}

/// `previews/` of the import `id`.
fn previews_folder(scratch: &Path, id: &str) -> Option<PathBuf> {
    Some(folder::import_folder(scratch, id)?.join(PREVIEWS_FOLDER))
}

/// The name of a preview's file in `previews/`, built from its numbers.
pub fn preview_file_name(number: u32, index: u32, clip: bool) -> String {
    if clip {
        format!("{number}.mp4")
    } else {
        format!("{number}-{index}.avif")
    }
}

/// The import's kept previews: held in memory, else read from
/// `previews.json`, none when it is not there.
fn read_kept_blocking(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
) -> Result<std::sync::Arc<KeptPreviews>, refusal::OpticalReason> {
    let index = previews_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ImportNotFound)?
        .join(PREVIEW_INDEX_FILE);
    // A missing index is no preview kept, and is not held: the import's
    // folder may have gone, and an entry held for it then would outlive it.
    // A read that raced a write or a removal is not held either.
    let kept = state.kept.read_through(id, || {
        #[cfg(test)]
        if let Some(hook) = state.during_kept_read.lock().unwrap().take() {
            hook();
        }
        match Disk::process().read_blocking(&index) {
            Ok(bytes) => scryer_codec::json::from_slice(&bytes)
                .map(|kept| Some(std::sync::Arc::new(kept)))
                .map_err(|_| refusal::OpticalReason::ReadIncomplete),
            Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => Ok(None),
            Err(_) => Err(refusal::OpticalReason::ReadIncomplete),
        }
    })?;
    Ok(kept.unwrap_or_default())
}

/// The import's kept previews, once those of them `asked` picks have been
/// looked at. Each is looked at once: what was found is written to the index
/// before the files of one no browser can draw are removed, by the names
/// Scryer built for them. One whose files could not be read is looked at
/// again next time. Called under the import's folder lock.
fn check_kept_blocking(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    asked: impl Fn(&KeptPreview) -> bool,
) -> Result<std::sync::Arc<KeptPreviews>, refusal::OpticalReason> {
    let held = read_kept_blocking(state, scratch, id)?;
    let Some(previews) = previews_folder(scratch, id) else {
        return Ok(held);
    };
    let mut kept = KeptPreviews::clone(&held);
    let mut undrawable = Vec::new();
    let mut changed = false;
    for preview in &mut kept.ready {
        if !preview.is_unchecked() || !asked(preview) {
            continue;
        }
        let Some(pictures) = look_at_kept_blocking(&previews, id, preview) else {
            continue;
        };
        preview.pictures = pictures;
        changed = true;
        if preview.is_undrawable() {
            undrawable.push(preview.clone());
        }
    }
    if !changed {
        return Ok(held);
    }
    if let Err(reason) = write_kept_blocking(state, scratch, id, kept.clone()) {
        // Answered as found; the files stay until it can be recorded.
        warn!(
            optical_import_id = id,
            reason = reason.code(),
            "could not record which previews can be drawn"
        );
        return Ok(std::sync::Arc::new(kept));
    }
    for preview in &undrawable {
        remove_kept_files_blocking(scratch, id, preview);
    }
    Ok(std::sync::Arc::new(kept))
}

/// Whether browsers can draw every file of a kept still in `previews`;
/// `None` when a file could not be read. A file that is gone cannot be
/// drawn.
fn look_at_kept_blocking(previews: &Path, id: &str, preview: &KeptPreview) -> Option<KeptPictures> {
    for (index, size) in (0_u32..).zip(&preview.files) {
        let name = preview_file_name(preview.number, index, false);
        match look_at_still_blocking(&previews.join(&name), *size) {
            Ok(Ok(())) => {}
            Ok(Err(fault)) => {
                info!(optical_import_id = id, file = %name, ?fault, "a kept preview cannot be drawn by a browser");
                return Some(KeptPictures::Undrawable);
            }
            Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {
                info!(optical_import_id = id, file = %name, "a kept preview's file is gone");
                return Some(KeptPictures::Undrawable);
            }
            Err(error) => {
                warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not check a kept preview");
                return None;
            }
        }
    }
    Some(KeptPictures::Drawable)
}

/// Whether a browser can draw the still at `path`, of `size` bytes.
fn look_at_still_blocking(
    path: &Path,
    size: u64,
) -> Result<Result<(), avif::AvifFault>, scryer_disk::DiskError> {
    let disk = Disk::process();
    let file = disk.open_blocking(path, scryer_disk::Open::read())?;
    avif::check(size, |at, buffer| {
        disk.read_exact_at_blocking(path, &file, buffer, at)
            .map(|read| read == scryer_disk::ReadAt::Filled)
    })
}

/// Whether the import's disc copy is still whole here, so its previews can
/// be made again.
fn copy_is_kept_blocking(scratch: &Path, id: &str) -> bool {
    folder::tree_holds_streams_blocking(scratch, id).unwrap_or(false)
}

/// Remove files of preview `number` from the import's `previews/` by the
/// names Scryer builds for them; one already gone is skipped.
fn remove_preview_files_blocking(
    scratch: &Path,
    id: &str,
    number: u32,
    indexes: impl IntoIterator<Item = u32>,
    clip: bool,
) {
    let Some(previews) = previews_folder(scratch, id) else {
        return;
    };
    let disk = Disk::process();
    for index in indexes {
        let name = preview_file_name(number, index, clip);
        match disk.remove_blocking(&previews.join(&name), Remove::File) {
            Ok(_) => {}
            Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
            Err(error) => {
                warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not remove a preview's file");
            }
        }
    }
}

/// Whether `name` is exactly a name [`preview_file_name`] builds.
fn is_preview_file_name(name: &str) -> bool {
    let number = |text: &str| text.parse::<u32>().ok();
    if let Some(stem) = name.strip_suffix(".mp4") {
        return number(stem).is_some_and(|n| preview_file_name(n, 0, true) == name);
    }
    let Some((n, i)) = name
        .strip_suffix(".avif")
        .and_then(|stem| stem.split_once('-'))
    else {
        return false;
    };
    matches!((number(n), number(i)), (Some(n), Some(i)) if preview_file_name(n, i, false) == name)
}

/// After a restart, remove from the import's `previews/` every file with a
/// name Scryer builds for a preview that no kept preview of `kept` has:
/// what previews that were running when the process ended had moved
/// there. One listing of the folder; other names are left alone.
fn sweep_previews_blocking(scratch: &Path, id: &str, kept: &KeptPreviews) {
    let Some(previews) = previews_folder(scratch, id) else {
        return;
    };
    let disk = Disk::process();
    let listed = match disk.list_blocking(&previews) {
        Ok(listed) => listed,
        Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => return,
        Err(error) => {
            warn!(
                optical_import_id = id,
                reason = error.reason(),
                "could not list an import's previews"
            );
            return;
        }
    };
    let held: std::collections::HashSet<String> = kept
        .ready
        .iter()
        .flat_map(|kept| {
            let clip = kept.request.is_clip();
            let count = if clip { 1 } else { kept.files.len() as u32 };
            (0..count).map(move |index| preview_file_name(kept.number, index, clip))
        })
        .collect();
    for entry in listed {
        let Some(name) = entry.path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if !is_preview_file_name(name) || held.contains(name) {
            continue;
        }
        match disk.remove_blocking(&previews.join(name), Remove::File) {
            Ok(_) => {}
            Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
            Err(error) => {
                warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not remove a preview's file");
            }
        }
    }
}

/// Remove a kept preview's files by name.
fn remove_kept_files_blocking(scratch: &Path, id: &str, kept: &KeptPreview) {
    let clip = kept.request.is_clip();
    let count = if clip { 1 } else { kept.files.len() as u32 };
    remove_preview_files_blocking(scratch, id, kept.number, 0..count, clip);
}

fn ensure_previews_folder_blocking(
    scratch: &Path,
    id: &str,
) -> Result<PathBuf, refusal::OpticalReason> {
    let previews = previews_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
    super::menu::ensure_folder_blocking(&previews)?;
    Ok(previews)
}

/// Write the import's `previews.json` and hold it in memory. A write that
/// fails leaves nothing held, so the next read goes to the disk.
fn write_kept_blocking(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    kept: KeptPreviews,
) -> Result<(), refusal::OpticalReason> {
    let written = (|| {
        let previews = ensure_previews_folder_blocking(scratch, id)?;
        let encoded = scryer_codec::json::to_vec(&kept)
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
        Disk::process()
            .write_durable_blocking(
                &previews.join(PREVIEW_INDEX_FILE),
                &encoded,
                Replace::Allowed,
                Access::OwnerOnly,
            )
            .map(|_| ())
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)
    })();
    match written {
        Ok(()) => state.kept.put(id, std::sync::Arc::new(kept)),
        Err(_) => state.kept.forget(id),
    }
    written
}

/// Keep the finished preview `number` of `request` with files of `files`
/// bytes, as a worker's last file leaves it.
#[cfg(test)]
pub(crate) fn keep_finished_for_tests(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    number: u32,
    request: OpticalPreviewRequest,
    files: Vec<u64>,
) {
    keep_finished_blocking(
        state,
        scratch,
        id,
        KeptPreview {
            number,
            request,
            files,
            pictures: KeptPictures::Unchecked,
        },
    )
    .unwrap();
}

/// Keep a finished preview, dropping an earlier one of the same request
/// and the oldest clips past [`MAX_PREVIEW_CLIPS`], and removing their
/// files by name.
fn keep_finished_blocking(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    preview: KeptPreview,
) -> Result<(), refusal::OpticalReason> {
    let mut kept = KeptPreviews::clone(&*read_kept_blocking(state, scratch, id)?);
    kept.next = kept.next.max(preview.number.saturating_add(1));
    let mut dropped: Vec<KeptPreview> = Vec::new();
    let (same, others): (Vec<_>, Vec<_>) = std::mem::take(&mut kept.ready)
        .into_iter()
        .partition(|earlier| earlier.request == preview.request);
    dropped.extend(same);
    kept.ready = others;
    kept.ready.push(preview);
    while kept
        .ready
        .iter()
        .filter(|kept| kept.request.is_clip())
        .count()
        > MAX_PREVIEW_CLIPS
    {
        let Some(oldest) = kept.ready.iter().position(|kept| kept.request.is_clip()) else {
            break;
        };
        dropped.push(kept.ready.remove(oldest));
    }
    write_kept_blocking(state, scratch, id, kept)?;
    for preview in &dropped {
        remove_kept_files_blocking(scratch, id, preview);
    }
    Ok(())
}

/// Drop the kept page backgrounds of the import, whose menu was replaced by
/// another, and their files by name. A failure leaves them all.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(crate) fn drop_backgrounds_blocking(state: &OpticalPreviews, scratch: &Path, id: &str) {
    let dropped = read_kept_blocking(state, scratch, id).and_then(|held| {
        let mut kept = KeptPreviews::clone(&held);
        let (backgrounds, others): (Vec<_>, Vec<_>) = std::mem::take(&mut kept.ready)
            .into_iter()
            .partition(|kept| matches!(kept.request, OpticalPreviewRequest::Background { .. }));
        kept.ready = others;
        if !backgrounds.is_empty() {
            write_kept_blocking(state, scratch, id, kept)?;
        }
        Ok(backgrounds)
    });
    match dropped {
        Ok(backgrounds) => {
            for preview in &backgrounds {
                remove_kept_files_blocking(scratch, id, preview);
            }
        }
        Err(reason) => {
            warn!(
                optical_import_id = id,
                reason = reason.code(),
                "could not drop the backgrounds of a menu that was replaced"
            );
        }
    }
}

/// Make room for `needed` more bytes of previews in the import: drop the
/// oldest kept previews, and their files by name, until the kept bytes and
/// `needed` together fit in [`MAX_IMPORT_PREVIEW_BYTES`]. `needed` counts
/// the previews still open, which are never dropped.
fn make_room_blocking(
    state: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    needed: u64,
) -> Result<(), refusal::OpticalReason> {
    let held = read_kept_blocking(state, scratch, id)?;
    if held.bytes().saturating_add(needed) <= MAX_IMPORT_PREVIEW_BYTES {
        return Ok(());
    }
    let mut kept = KeptPreviews::clone(&held);
    let mut dropped = Vec::new();
    while !kept.ready.is_empty() && kept.bytes().saturating_add(needed) > MAX_IMPORT_PREVIEW_BYTES {
        dropped.push(kept.ready.remove(0));
    }
    write_kept_blocking(state, scratch, id, kept)?;
    for preview in &dropped {
        remove_kept_files_blocking(scratch, id, preview);
    }
    Ok(())
}

/// Remove what a preview's uploads left in the job's own scratch folder,
/// by the names the link builds there, and the folder once empty.
fn remove_job_files_blocking(scratch: &Path, job_id: &str, expected: u32, clip: bool) {
    if !is_preview_job(job_id) {
        return;
    }
    let folder = scratch.join(job_id);
    if !inside_transcode_scratch(scratch, &folder) {
        return;
    }
    let targets: Vec<Target> = if clip {
        vec![Target::Clip { run: PREVIEW_RUN }]
    } else {
        (0..expected)
            .map(|index| Target::Still {
                run: PREVIEW_RUN,
                index,
            })
            .collect()
    };
    let disk = Disk::process();
    for target in targets {
        let name = target.name();
        let extension = if clip { "mp4" } else { "avif" };
        for name in [format!("{name}.part"), format!("{name}.{extension}")] {
            match disk.remove_blocking(&folder.join(&name), Remove::File) {
                Ok(_) => {}
                Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
                Err(error) => {
                    warn!(job_id, file = %name, reason = error.reason(), "could not remove a preview upload");
                }
            }
        }
    }
    let _ = disk.remove_blocking(&folder, Remove::EmptyDir);
}

/// Whether the file at `path`, of `size` bytes, is one a preview's pass
/// writes: a clip opens with an MP4's `ftyp` box, and a still is an AVIF a
/// browser can draw.
fn is_preview_file_blocking(path: &Path, size: u64, clip: bool) -> bool {
    if !clip {
        return match look_at_still_blocking(path, size) {
            Ok(Ok(())) => true,
            Ok(Err(fault)) => {
                warn!(?fault, "a worker's preview cannot be drawn by a browser");
                false
            }
            Err(_) => false,
        };
    }
    let disk = Disk::process();
    let mut head = [0_u8; 8];
    disk.open_blocking(path, scryer_disk::Open::read())
        .and_then(|file| disk.read_exact_at_blocking(path, &file, &mut head, 0))
        .is_ok_and(|read| read == scryer_disk::ReadAt::Filled)
        && head.get(4..) == Some(&b"ftyp"[..])
}

/// The frames of a scrub strip of a title `duration_us` long: one every 2
/// seconds over the first 4 minutes and the last 2.
pub fn scrub_strip_frames(duration_us: u64) -> Vec<u64> {
    let mut frames: Vec<u64> = (0..duration_us.min(STRIP_HEAD_US))
        .step_by(STRIP_STEP_US as usize)
        .collect();
    let tail = duration_us.saturating_sub(STRIP_TAIL_US);
    let mut at = frames
        .last()
        .map_or(tail, |last| tail.max(last + STRIP_STEP_US));
    while at < duration_us && frames.len() < command::MAX_STILL_FRAMES {
        frames.push(at);
        at += STRIP_STEP_US;
    }
    frames.truncate(command::MAX_STILL_FRAMES);
    frames
}

/// Four frames a second apart, from half a second after each chapter
/// mark, rising, within the title and [`command::MAX_STILL_FRAMES`].
pub fn chapter_frames(chapters_us: &[u64], duration_us: Option<u64>) -> Vec<u64> {
    let mut marks = chapters_us.to_vec();
    marks.sort_unstable();
    marks.dedup();
    if marks.is_empty() {
        marks.push(0);
    }
    let mut frames: Vec<u64> = Vec::new();
    for mark in marks {
        for step in 0..CHAPTER_FRAMES {
            let at = mark + CHAPTER_FIRST_US + step * SECOND_US;
            if duration_us.is_some_and(|end| at >= end)
                || frames.last().is_some_and(|last| at <= *last)
            {
                continue;
            }
            if frames.len() == command::MAX_STILL_FRAMES {
                return frames;
            }
            frames.push(at);
        }
    }
    frames
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn still_spec(source: command::Source, stills: command::Stills) -> command::PassSpec {
    command::PassSpec {
        kind: command::PassKind::Stills,
        stills: Some(stills),
        ..empty_spec(source)
    }
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn clip_spec(source: command::Source, clip: command::PreviewClip) -> command::PassSpec {
    command::PassSpec {
        kind: command::PassKind::PreviewClip,
        preview_clip: Some(clip),
        ..empty_spec(source)
    }
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn empty_spec(source: command::Source) -> command::PassSpec {
    command::PassSpec {
        kind: command::PassKind::Stills,
        source: Some(source),
        video: None,
        tracks: vec![],
        attachments: false,
        covers: false,
        threads: None,
        audio_arguments: vec![],
        length_us: None,
        compare: None,
        disc_read: None,
        title_read: None,
        stills: None,
        preview_clip: None,
        menu_text: None,
    }
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
/// A preview's source: a DVD's video objects (`dvd` the video codec its
/// IFO names) or a Blu-ray's transport stream.
fn source_of(dvd: Option<crate::transcoding::jobs::disc::DvdVideoCodec>) -> command::Source {
    command::Source {
        format: if dvd.is_some() {
            command::SourceFormat::Mpeg
        } else {
            command::SourceFormat::Mpegts
        },
        seek_cs: 0,
        probe: None,
        video_codec: dvd.map(crate::transcoding::jobs::pass_spec::dvd_video_codec),
    }
}

#[cfg(not(feature = "runtime-media-analysis"))]
mod prepare {
    use super::*;

    /// Without the disc reader no preview is made.
    pub fn prepare_blocking(
        _: &OpticalPreviews,
        _: &Path,
        _: &str,
        _: &OpticalPreviewRequest,
        _: Option<command::Tonemap>,
    ) -> Result<(TranscodeSource, command::PassSpec, u32), refusal::OpticalReason> {
        Err(refusal::OpticalReason::Disabled)
    }
}

#[cfg(feature = "runtime-media-analysis")]
pub(super) use prepare::{background_clip, is_dvd};

#[cfg(feature = "runtime-media-analysis")]
mod prepare {
    use super::*;
    use crate::transcoding::jobs::SourceExtent;
    use scryer_media_types::DiscTitle;

    /// Whether the disc of `listing` is a DVD.
    pub(in crate::optical) fn is_dvd(listing: &folder::Listing) -> bool {
        listing
            .files
            .iter()
            .any(|file| file.path.to_ascii_uppercase().starts_with("VIDEO_TS/"))
    }

    /// What the frame a menu page is drawn over is read from, as the disc
    /// folder `tree` names it, and how; `None` when the disc lists no such
    /// clip. A DVD's is MPEG-2, as every DVD menu's video object is.
    pub(in crate::optical) fn background_clip(
        files: &crate::media::disc_files::DiscFiles<'_>,
        tree: &Path,
        dvd: bool,
        background: &crate::optical::menu::OpticalMenuBackground,
    ) -> Option<(SourceExtent, command::Source)> {
        let played = files.of_background(&background.clip)?;
        let codec = dvd.then_some(crate::transcoding::jobs::disc::DvdVideoCodec::Mpeg2);
        Some((
            SourceExtent {
                path: tree.join(played.path),
                offset: played.offset,
                length: played.length,
            },
            source_of(codec),
        ))
    }

    /// The pass that makes `request` of import `id`, its source, and how
    /// many files it writes.
    pub fn prepare_blocking(
        state: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        request: &OpticalPreviewRequest,
        tonemap: Option<command::Tonemap>,
    ) -> Result<(TranscodeSource, command::PassSpec, u32), refusal::OpticalReason> {
        let listing = folder::read_listing_blocking(scratch, id)?;
        let dvd = is_dvd(&listing);
        // Only a title's preview needs the disc's titles.
        let disc = match request {
            OpticalPreviewRequest::Background { .. } => scryer_media_types::DiscMetadata::default(),
            OpticalPreviewRequest::ChapterFrames { title_id }
            | OpticalPreviewRequest::ScrubStrip { title_id }
            | OpticalPreviewRequest::Clip { title_id, .. } => {
                super::super::titles::probe_stored_titles_blocking(
                    scratch,
                    id,
                    [title_id.as_str()],
                )?
                .1
            }
        };
        let tree =
            folder::tree_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let files = super::super::titles::disc_files(&listing);
        let title_of = |title_id: &str| -> Result<&DiscTitle, refusal::OpticalReason> {
            disc.titles
                .iter()
                .find(|title| title.id == title_id)
                .ok_or(refusal::OpticalReason::PreviewNotFound)
        };
        // A DVD title's video is read as its IFO names it.
        use crate::transcoding::jobs::disc::DvdVideoCodec;
        let video_of =
            |title: &DiscTitle| -> Result<Option<DvdVideoCodec>, refusal::OpticalReason> {
                if !dvd {
                    return Ok(None);
                }
                title
                    .streams
                    .iter()
                    .find(|stream| stream.kind == scryer_media_types::StreamKind::Video)
                    .and_then(|video| video.codec.as_ref())
                    .and_then(|codec| DvdVideoCodec::of(codec.as_str()))
                    .map(Some)
                    .ok_or(refusal::OpticalReason::PreviewNotFound)
            };
        let extents = |title: &DiscTitle| -> Result<TranscodeSource, refusal::OpticalReason> {
            let extents: Vec<SourceExtent> = files
                .of_title(&disc, title)
                .ok_or(refusal::OpticalReason::ReadIncomplete)?
                .into_iter()
                .map(|range| SourceExtent {
                    path: tree.join(range.path),
                    offset: range.offset,
                    length: range.length,
                })
                .collect();
            if extents.is_empty() {
                return Err(refusal::OpticalReason::PreviewNotFound);
            }
            Ok(TranscodeSource::Extents(extents))
        };
        let duration_us =
            |title: &DiscTitle| title.duration_seconds.map(|seconds| (seconds * 1e6) as u64);
        let sheets = |stills: &command::Stills| stills.sheets();
        match request {
            OpticalPreviewRequest::Background { page } => {
                let menu = super::super::menu::cached_menu_blocking(state, scratch, id)?
                    .ok_or(refusal::OpticalReason::PreviewNotFound)?;
                let background = menu
                    .pages
                    .get(*page as usize)
                    .and_then(|page| page.background.as_ref())
                    .ok_or(refusal::OpticalReason::PreviewNotFound)?;
                let (played, source) = background_clip(&files, &tree, dvd, background)
                    .ok_or(refusal::OpticalReason::PreviewNotFound)?;
                let stills = command::Stills {
                    frames: vec![(background.time_seconds.max(0.0) * 1e6) as u64],
                    tile: None,
                    width: None,
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((
                    TranscodeSource::Extents(vec![played]),
                    still_spec(source, stills),
                    count,
                ))
            }
            OpticalPreviewRequest::ChapterFrames { title_id } => {
                let title = title_of(title_id)?;
                let marks: Vec<u64> = title
                    .chapters
                    .iter()
                    .map(|chapter| (chapter.start_seconds.max(0.0) * 1e6) as u64)
                    .collect();
                let frames = chapter_frames(&marks, duration_us(title));
                if frames.is_empty() {
                    return Err(refusal::OpticalReason::PreviewNotFound);
                }
                let stills = command::Stills {
                    frames,
                    tile: Some(CHAPTER_FRAMES as u32),
                    width: Some(SHEET_FRAME_WIDTH),
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((
                    extents(title)?,
                    still_spec(source_of(video_of(title)?), stills),
                    count,
                ))
            }
            OpticalPreviewRequest::ScrubStrip { title_id } => {
                let title = title_of(title_id)?;
                let frames = scrub_strip_frames(duration_us(title).unwrap_or(STRIP_HEAD_US));
                if frames.is_empty() {
                    return Err(refusal::OpticalReason::PreviewNotFound);
                }
                let stills = command::Stills {
                    frames,
                    tile: Some(STRIP_COLUMNS),
                    width: Some(SHEET_FRAME_WIDTH),
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((
                    extents(title)?,
                    still_spec(source_of(video_of(title)?), stills),
                    count,
                ))
            }
            OpticalPreviewRequest::Clip { title_id, start_ms } => {
                let title = title_of(title_id)?;
                let start = start_ms.saturating_mul(1000);
                let length = match duration_us(title) {
                    Some(end) if start >= end => return Err(refusal::OpticalReason::PreviewLimit),
                    Some(end) => (end - start).min(command::MAX_PREVIEW_CLIP_US),
                    None => command::MAX_PREVIEW_CLIP_US,
                };
                let clip = command::PreviewClip {
                    start,
                    length,
                    tonemap,
                };
                Ok((
                    extents(title)?,
                    clip_spec(source_of(video_of(title)?), clip),
                    1,
                ))
            }
        }
    }
}

/// Whether the caller of a preview request has just found the disc's copy
/// whole.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CopyKept {
    Known,
    Unknown,
}

fn preview_refusal(reason: refusal::OpticalReason) -> AppError {
    use refusal::OpticalReason;
    let refused = |message| AppError::validation_refused(reason.code(), message);
    if reason == OpticalReason::PreviewNotFound {
        AppError::not_found_reason(reason.code(), "The import has no such preview.".to_string())
    } else if reason == OpticalReason::ImportNotFound {
        AppError::not_found_reason(reason.code(), "No optical import has this id.".to_string())
    } else if reason == OpticalReason::PreviewLimit {
        refused("The preview is past the import's preview bounds.")
    } else if reason == OpticalReason::PreviewUnavailable {
        refused("No connected worker makes previews.")
    } else if reason == OpticalReason::Disabled {
        refused("Optical imports are disabled.")
    } else if reason == OpticalReason::PreviewCannotBeRemade {
        refused("The preview cannot be shown, and the disc's copy it is made from is gone.")
    } else {
        refused("The preview could not be made.")
    }
}

fn not_ready() -> AppError {
    AppError::validation_refused(
        refusal::OpticalReason::ImportNotReady.code(),
        "The disc's files are not all here.",
    )
}

fn limit_refused(bound: &'static str, value: impl ToString) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::OpticalReason::PreviewLimit.code(),
        "The preview is past the import's preview bounds.",
        vec![RefusalFact::new(bound, value.to_string())],
    )
}

impl AppUseCase {
    pub(crate) fn optical_previews_state(&self) -> std::sync::Arc<OpticalPreviews> {
        self.runtime.imports.optical_previews.clone()
    }

    fn optical_preview_scratch(&self) -> AppResult<PathBuf> {
        self.transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or_else(|| preview_refusal(refusal::OpticalReason::Disabled))
    }

    /// The import's previews, for a caller who may see the import: those
    /// kept, in the order they finished, then those waiting, running or
    /// failed, in request order. A kept still no browser can draw is asked
    /// for again here; until its new preview is open it is reported in its
    /// place, waiting for room or failed with why it is not made again:
    /// `OPTICAL_PREVIEW_CANNOT_BE_REMADE` once the disc's copy is gone.
    pub async fn optical_previews(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<Vec<OpticalPreview>> {
        let row = self.optical_import(actor, import_id).await?;
        let kept = self.checked_optical_previews(&row.id, |_| true).await?;
        let stalled = self.remake_undrawable_previews(&row, &kept).await;
        let mut previews: Vec<OpticalPreview> = kept
            .ready
            .iter()
            .filter_map(|kept| {
                if kept.is_undrawable() {
                    stalled.get(&kept.number).cloned()
                } else {
                    Some(KeptPreviews::view(kept))
                }
            })
            .collect();
        previews.extend(
            self.optical_previews_state()
                .lock()
                .iter()
                .filter(|open| open.import_id == row.id)
                .filter_map(OpenPreview::view),
        );
        Ok(previews)
    }

    /// The kept previews of the import `id`, those `asked` picks looked at.
    /// The folder's lock is taken only when one of them was not yet.
    async fn checked_optical_previews(
        &self,
        id: &str,
        asked: impl Fn(&KeptPreview) -> bool + Clone + Send + 'static,
    ) -> AppResult<std::sync::Arc<KeptPreviews>> {
        let failed = |_| preview_refusal(refusal::OpticalReason::ReadIncomplete);
        let scratch = self.optical_preview_scratch()?;
        let state = self.optical_previews_state();
        let (blocking_state, blocking_scratch, blocking_id) =
            (state.clone(), scratch.clone(), id.to_owned());
        let kept = tokio::task::spawn_blocking(move || {
            read_kept_blocking(&blocking_state, &blocking_scratch, &blocking_id)
        })
        .await
        .map_err(failed)?
        .map_err(preview_refusal)?;
        if !kept
            .ready
            .iter()
            .any(|kept| kept.is_unchecked() && asked(kept))
        {
            return Ok(kept);
        }
        let folder_lock = state.folders.lock(id).await;
        let blocking_id = id.to_owned();
        tokio::task::spawn_blocking(move || {
            let kept = check_kept_blocking(&state, &scratch, &blocking_id, asked);
            drop(folder_lock);
            kept
        })
        .await
        .map_err(failed)?
        .map_err(preview_refusal)
    }

    /// Ask again for each kept preview of the import no browser can draw,
    /// unless its request already has one open or failed. Returns, by the
    /// number each had, those with none open now, as they are reported.
    async fn remake_undrawable_previews(
        &self,
        row: &scryer_domain::OpticalImport,
        kept: &KeptPreviews,
    ) -> BTreeMap<u32, OpticalPreview> {
        let undrawable: Vec<&KeptPreview> = {
            let state = self.optical_previews_state();
            let open = state.lock();
            kept.ready
                .iter()
                .filter(|kept| {
                    kept.is_undrawable()
                        && !open
                            .iter()
                            .any(|open| open.import_id == row.id && open.request.is(&kept.request))
                })
                .collect()
        };
        let mut stalled = BTreeMap::new();
        if undrawable.is_empty() {
            return stalled;
        }
        // Why none of the rest can be asked for now.
        let mut stopped = (!self.optical_copy_is_kept(row).await)
            .then(|| StoredPreviewReason::from(refusal::OpticalReason::PreviewCannotBeRemade));
        for kept in undrawable {
            let reason = match &stopped {
                Some(reason) => reason.clone(),
                None => {
                    let asked = self
                        .ask_for_optical_preview(&row.id, kept.request.clone(), CopyKept::Known)
                        .await;
                    let error = match asked {
                        Err(error) => error,
                        Ok(made) => {
                            // Made since this read began: reported as it is.
                            if made.state == OpticalPreviewState::Ready {
                                stalled.insert(kept.number, made);
                            }
                            continue;
                        }
                    };
                    let reason = match error.reason() {
                        Some(reason) => StoredPreviewReason::parse(reason),
                        None => {
                            warn!(optical_import_id = %row.id, error = %error, "could not ask for a preview again");
                            refusal::OpticalReason::ReadIncomplete.into()
                        }
                    };
                    // Only a page or title the disc does not have is this
                    // preview's own.
                    if reason != refusal::OpticalReason::PreviewNotFound.into() {
                        stopped = Some(reason.clone());
                    }
                    reason
                }
            };
            // Past the bounds it waits for the open ones to end.
            let (state, reason) = if reason == refusal::OpticalReason::PreviewLimit.into() {
                (OpticalPreviewState::Waiting, None)
            } else {
                (OpticalPreviewState::Failed, Some(reason))
            };
            stalled.insert(
                kept.number,
                OpticalPreview {
                    number: kept.number,
                    request: kept.request.clone(),
                    state,
                    reason,
                    files: Vec::new(),
                },
            );
        }
        stalled
    }

    /// Whether the import is open and still has its disc's copy. Lists the
    /// copy's stream folders, so it is asked only for a preview to make
    /// again.
    async fn optical_copy_is_kept(&self, row: &scryer_domain::OpticalImport) -> bool {
        if super::menu::is_ended(row.state) {
            return false;
        }
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return false;
        };
        let id = row.id.clone();
        tokio::task::spawn_blocking(move || copy_is_kept_blocking(&scratch, &id))
            .await
            .unwrap_or(false)
    }

    /// The import's preview of `request`, when it has one.
    pub async fn optical_title_preview(
        &self,
        actor: &User,
        import_id: &str,
        request: &OpticalPreviewRequest,
    ) -> AppResult<Option<OpticalPreview>> {
        let previews = self.optical_previews(actor, import_id).await?;
        // A request asked again after a failure has its open entry last.
        Ok(previews
            .into_iter()
            .rev()
            .find(|preview| preview.request == *request))
    }

    /// Ask for a preview of the import, for a caller who may see it. A
    /// preview kept or open for the same request is answered as it is;
    /// one that failed, or that no browser can draw, is asked for again.
    /// Refused with `OPTICAL_PREVIEW_CANNOT_BE_REMADE` when one no browser
    /// can draw lost the disc's copy it was made from, with
    /// `TRANSCODE_DISABLED_BY_ENVIRONMENT` while the host turned transcoding
    /// off, `OPTICAL_PREVIEW_UNAVAILABLE` when no connected worker makes
    /// previews, `OPTICAL_PREVIEW_LIMIT` past the bounds,
    /// `OPTICAL_IMPORT_ENDED` once the import closed, and
    /// `OPTICAL_IMPORT_NOT_READY` before every file it needs has arrived.
    /// One made before the read has ended reads the files where they were
    /// accepted, and the disc folder once they moved there. Its work in
    /// the import's folder runs under the folder's lock, after reading
    /// there that the import is still open.
    pub async fn request_optical_title_preview(
        &self,
        actor: &User,
        import_id: &str,
        request: OpticalPreviewRequest,
    ) -> AppResult<OpticalPreview> {
        let row = self.optical_import(actor, import_id).await?;
        self.ask_for_optical_preview(&row.id, request, CopyKept::Unknown)
            .await
    }

    /// Ask for a preview of the import `import_id`, with no check of who
    /// asks.
    async fn ask_for_optical_preview(
        &self,
        import_id: &str,
        request: OpticalPreviewRequest,
        copy: CopyKept,
    ) -> AppResult<OpticalPreview> {
        self.ensure_transcoding_allowed()?;
        let scratch = self.optical_preview_scratch()?;
        let connections = self.services.config.transcode_worker_connections.clone();
        let state = self.optical_previews_state();
        // Until the previews an earlier process left are restored, none is
        // started.
        if !state.restored.load(Ordering::Acquire) || connections.preview_workers().is_empty() {
            return Err(preview_refusal(refusal::OpticalReason::PreviewUnavailable));
        }
        let folder_lock = state.folders.lock(import_id).await;
        let row = self.optical_import_under_lock(import_id).await?;
        super::menu::ensure_not_ended(&row)?;
        // The files here so far, while the disc is not here whole.
        let arrived = if row.disc_is_here() {
            None
        } else {
            let arrived = self.optical_files_arrived(&row, &scratch).await?;
            // A menu fetched ahead of the read brought its own clips.
            if arrived.is_empty() && !matches!(request, OpticalPreviewRequest::Background { .. }) {
                return Err(not_ready());
            }
            Some(arrived)
        };
        let early = arrived.is_some();
        let (blocking_state, blocking_scratch, id, asked) = (
            state.clone(),
            scratch.clone(),
            row.id.clone(),
            request.clone(),
        );
        let (kept, folder_lock) = tokio::task::spawn_blocking(move || {
            let kept = check_kept_blocking(&blocking_state, &blocking_scratch, &id, |kept| {
                kept.request == asked
            })
            .and_then(|kept| {
                let undrawable = kept
                    .ready
                    .iter()
                    .any(|kept| kept.request == asked && kept.is_undrawable());
                if undrawable
                    && copy == CopyKept::Unknown
                    && !copy_is_kept_blocking(&blocking_scratch, &id)
                {
                    return Err(refusal::OpticalReason::PreviewCannotBeRemade);
                }
                Ok(kept)
            });
            (kept, folder_lock)
        })
        .await
        .map_err(|_| preview_refusal(refusal::OpticalReason::ReadIncomplete))?;
        let kept = kept.map_err(preview_refusal)?;
        if let Some(ready) = kept
            .ready
            .iter()
            .find(|kept| kept.request == request && !kept.is_undrawable())
        {
            return Ok(KeptPreviews::view(ready));
        }
        // The budgets of the import's open previews, with this one's; kept
        // previews make room for them below.
        let needed = {
            let open = state.lock();
            if let Some(view) = open
                .iter()
                .find(|open| {
                    open.import_id == row.id && open.request.is(&request) && open.is_open()
                })
                .and_then(OpenPreview::view)
            {
                return Ok(view);
            }
            let is_open = |open: &&OpenPreview| open.is_open() && open.request.is_preview();
            let import_open = open
                .iter()
                .filter(|open| open.import_id == row.id && is_open(open))
                .count();
            if import_open >= MAX_OPEN_PREVIEWS_PER_IMPORT {
                return Err(limit_refused("openPreviews", MAX_OPEN_PREVIEWS_PER_IMPORT));
            }
            if open.iter().filter(is_open).count() >= MAX_OPEN_PREVIEWS {
                return Err(limit_refused("openPreviews", MAX_OPEN_PREVIEWS));
            }
            let needed = open
                .iter()
                .filter(|open| open.import_id == row.id && open.is_open())
                .fold(request.budget(), |sum, open| {
                    sum.saturating_add(open.request.budget())
                });
            if needed > MAX_IMPORT_PREVIEW_BYTES {
                return Err(limit_refused("bytes", MAX_IMPORT_PREVIEW_BYTES));
            }
            needed
        };
        let tonemap = (row.disc_type == Some(scryer_domain::OpticalDiscType::Uhd)).then_some(
            command::Tonemap {
                source: command::TonemapSource::Pq,
                peak_nits: None,
            },
        );
        let (blocking_state, blocking_scratch, id, asked) = (
            state.clone(),
            scratch.clone(),
            row.id.clone(),
            request.clone(),
        );
        // Room is made only for a preview that can be made.
        let (prepared, folder_lock) = tokio::task::spawn_blocking(move || {
            // With no file of the read here, only a menu fetched ahead of it
            // can have a background.
            let nothing_here = arrived.as_ref().is_some_and(|arrived| arrived.is_empty());
            let prepared =
                prepare::prepare_blocking(&blocking_state, &blocking_scratch, &id, &asked, tonemap)
                    .map_err(|reason| {
                        if nothing_here {
                            refusal::OpticalReason::ImportNotReady
                        } else {
                            reason
                        }
                    })
                    .and_then(|(source, spec, expected)| {
                        let (source, once_read) = match &arrived {
                            None => (source, None),
                            Some(arrived) => {
                                let tree = folder::tree_folder(&blocking_scratch, &id)
                                    .ok_or(refusal::OpticalReason::ImportNotFound)?;
                                match arrived.source(&source, &tree) {
                                    Some(here) => (here, Some(source)),
                                    None => (
                                        super::early_menu::background_source_blocking(
                                            &blocking_scratch,
                                            &id,
                                            &asked,
                                            &source,
                                            &tree,
                                        )
                                        .ok_or(refusal::OpticalReason::ImportNotReady)?,
                                        None,
                                    ),
                                }
                            }
                        };
                        make_room_blocking(&blocking_state, &blocking_scratch, &id, needed)?;
                        Ok::<_, refusal::OpticalReason>((source, once_read, spec, expected))
                    });
            (prepared, folder_lock)
        })
        .await
        .map_err(|_| preview_refusal(refusal::OpticalReason::ReadIncomplete))?;
        let (source, once_read, spec, expected) = prepared.map_err(preview_refusal)?;
        let job_id = format!("{PREVIEW_JOB_PREFIX}{}", uuid::Uuid::new_v4());
        let now = chrono::Utc::now();
        let deadline =
            now + chrono::Duration::from_std(PREVIEW_DEADLINE).unwrap_or(chrono::Duration::MAX);
        // The request's own failure is asked for again; concurrent requests
        // wait on the folder lock held here, so the number stays free.
        let (number, replaced) = {
            let open = state.lock();
            let number = open
                .iter()
                .filter(|open| open.import_id == row.id && open.request.is_preview())
                .map(|open| open.number.saturating_add(1))
                .chain(kept.ready.iter().map(|kept| kept.number.saturating_add(1)))
                .fold(kept.next, u32::max);
            let replaced: Vec<String> = open
                .iter()
                .filter(|open| open.import_id == row.id && open.request.is(&request))
                .map(|open| open.job_id.clone())
                .collect();
            (number, replaced)
        };
        let imports = &self.services.workflow.imports;
        for job in &replaced {
            imports.delete_optical_preview(job).await?;
        }
        imports
            .insert_optical_preview(&OpticalPreviewRecord {
                job_id: job_id.clone(),
                optical_import_id: row.id.clone(),
                number,
                request: request.clone(),
                state: OpticalPreviewState::Waiting,
                worker_id: None,
                reason: None,
                expected,
                deadline_at: deadline,
                created_at: now,
            })
            .await?;
        {
            let mut open = state.lock();
            open.retain(|open| !replaced.contains(&open.job_id));
            open.push(OpenPreview {
                job_id: job_id.clone(),
                import_id: row.id.clone(),
                number,
                stage: Stage::Waiting,
                start: Some(OpticalPreviewStart {
                    job_id: job_id.clone(),
                    output_budget: request.budget(),
                    source,
                    spec,
                }),
                once_read,
                held_for_read: false,
                deadline,
                request: OpenRequest::Preview(request.clone()),
                expected,
                arrived: BTreeMap::new(),
                refused: 0,
            });
        }
        // Stored and held before the lock goes, so a removal of the folder
        // that follows ends it and forgets its row.
        drop(folder_lock);
        info!(optical_import_id = %row.id, job_id = %job_id, "queued an optical preview");
        // The dispatcher wakes again by this preview's deadline.
        self.transcode_queue().ring();
        // The read may have ended since its files were looked for.
        if early {
            self.follow_ended_read(&row.id).await;
        }
        self.dispatch_optical_previews().await;
        Ok(self
            .optical_previews_state()
            .lock()
            .iter()
            .find(|open| open.job_id == job_id)
            .and_then(OpenPreview::view)
            .unwrap_or(OpticalPreview {
                number,
                request,
                state: OpticalPreviewState::Waiting,
                reason: None,
                files: Vec::new(),
            }))
    }

    /// Start waiting previews and menu text, in request order, each on a
    /// worker that does it and runs none of them now. With no such worker
    /// connected, a waiting preview fails with
    /// `OPTICAL_PREVIEW_UNAVAILABLE`, and menu text is forgotten.
    pub async fn dispatch_optical_previews(&self) {
        let connections = self.services.config.transcode_worker_connections.clone();
        let previewing = connections.preview_workers();
        let reading = connections.menu_text_workers();
        let reading_frames = connections.menu_frame_workers();
        let able = |request: &OpenRequest| match request {
            OpenRequest::Preview(_) => &previewing,
            OpenRequest::MenuText(job) if job.reads_frames() => &reading_frames,
            OpenRequest::MenuText(_) => &reading,
        };
        let connected = |worker: &String| previewing.contains(worker) || reading.contains(worker);
        let state = self.optical_previews_state();
        let mut changes = Vec::new();
        let mut gone = Vec::new();
        let held: Vec<String> = {
            let mut held = state.held_elsewhere();
            held.retain(|worker, _| connected(worker));
            held.keys().cloned().collect()
        };
        let starts: Vec<(String, OpticalPreviewStart)> = {
            let mut open = state.lock();
            for preview in open.iter_mut() {
                let able = able(&preview.request);
                let reason: StoredPreviewReason = match &preview.stage {
                    // A preview whose worker went away ends: its pass does
                    // not survive the connection.
                    Stage::Running { worker_id } if !connected(worker_id) => {
                        gone.push(preview.clone());
                        refusal::OpticalReason::WorkerDisconnected.into()
                    }
                    Stage::Waiting if able.is_empty() => {
                        if !preview.request.is_preview() {
                            gone.push(preview.clone());
                        }
                        refusal::OpticalReason::PreviewUnavailable.into()
                    }
                    Stage::Waiting | Stage::Running { .. } | Stage::Failed { .. } => continue,
                };
                changes.extend(preview.failed_change(&reason));
                preview.arrived.clear();
                preview.stage = Stage::Failed { reason };
            }
            open.retain(|preview| preview.is_open() || preview.request.is_preview());
            let mut busy = held;
            busy.extend(open.iter().filter_map(|preview| match &preview.stage {
                Stage::Running { worker_id } => Some(worker_id.clone()),
                Stage::Waiting | Stage::Failed { .. } => None,
            }));
            let mut starts = Vec::new();
            for preview in open.iter_mut() {
                if !matches!(preview.stage, Stage::Waiting) || preview.held_for_read {
                    continue;
                }
                let able = able(&preview.request);
                let Some(start) = preview.start.clone() else {
                    continue;
                };
                let Some(worker) = able.iter().rfind(|worker| !busy.contains(worker)) else {
                    continue;
                };
                busy.push(worker.clone());
                preview.stage = Stage::Running {
                    worker_id: worker.clone(),
                };
                if preview.request.is_preview() {
                    changes.push(OpticalPreviewChange {
                        job_id: start.job_id.clone(),
                        state: OpticalPreviewState::Running,
                        worker_id: Some(worker.clone()),
                        reason: None,
                    });
                }
                starts.push((worker.clone(), start));
            }
            starts
        };
        self.record_optical_preview_changes(&changes).await;
        for preview in &gone {
            self.tidy_optical_preview_job(preview, false).await;
        }
        let mut lost = Vec::new();
        let disconnected = refusal::OpticalReason::WorkerDisconnected.into();
        for (worker_id, start) in starts {
            info!(worker_id = %worker_id, job_id = %start.job_id, "pushing an optical preview to a transcode worker");
            if !connections.start_optical_preview(&worker_id, &start)
                && let Some(was) = state.fail(&start.job_id, &disconnected)
            {
                lost.extend(was.failed_change(&disconnected));
                self.tidy_optical_preview_job(&was, false).await;
            }
        }
        self.record_optical_preview_changes(&lost).await;
    }

    /// Store what changed of the open previews, in one write. A store that
    /// does not take them leaves this process's own view as it is.
    async fn record_optical_preview_changes(&self, changes: &[OpticalPreviewChange]) {
        if changes.is_empty() {
            return;
        }
        if let Err(error) = self
            .services
            .workflow
            .imports
            .change_optical_previews(changes, chrono::Utc::now())
            .await
        {
            warn!(changes = changes.len(), error = %error, "could not store optical previews' changes");
        }
    }

    /// End the previews whose deadline has passed by `now`; returns the
    /// earliest deadline of those still open. Reads only this process's
    /// view, so a pass with no preview open does nothing.
    pub(crate) async fn end_lapsed_optical_previews(
        &self,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Option<chrono::DateTime<chrono::Utc>> {
        let lapsed: Vec<String> = self
            .optical_previews_state()
            .lock()
            .iter()
            .filter(|preview| preview.is_open() && preview.deadline <= now)
            .map(|preview| preview.job_id.clone())
            .collect();
        for job_id in &lapsed {
            self.optical_preview_timed_out(job_id).await;
        }
        self.optical_previews_state()
            .lock()
            .iter()
            .filter(|preview| preview.is_open())
            .map(|preview| preview.deadline)
            .min()
    }

    /// At start-up: end the previews an earlier process left open, remove
    /// what the running ones' uploads left, in their job folders and in
    /// their imports' `previews/`, and read back the failures to report.
    /// Previews are asked for only once this has run, whatever it found.
    pub(crate) async fn restore_optical_previews(&self) {
        self.restore_left_optical_previews().await;
        self.optical_previews_state().mark_restored();
    }

    async fn restore_left_optical_previews(&self) {
        let imports = &self.services.workflow.imports;
        let ended = match imports
            .end_open_optical_previews(
                refusal::OpticalReason::WorkerDisconnected,
                chrono::Utc::now(),
            )
            .await
        {
            Ok(ended) => ended,
            Err(error) => {
                warn!(error = %error, "could not end the optical previews left open");
                return;
            }
        };
        if let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) {
            let running: Vec<(String, u32, bool)> = ended
                .iter()
                .filter(|preview| preview.state == OpticalPreviewState::Running)
                .map(|preview| {
                    (
                        preview.job_id.clone(),
                        preview.expected,
                        preview.request.is_clip(),
                    )
                })
                .collect();
            // A running preview may have moved files into its import's
            // `previews/` before the process ended. Its number is its own,
            // so its files are those no kept preview names; a preview kept
            // just before the end keeps its files through the index.
            let mut swept: Vec<String> = ended
                .iter()
                .filter(|preview| preview.state == OpticalPreviewState::Running)
                .map(|preview| preview.optical_import_id.clone())
                .collect();
            swept.sort_unstable();
            swept.dedup();
            if !running.is_empty() {
                let state = self.optical_previews_state();
                let _ = tokio::task::spawn_blocking(move || {
                    for (job_id, expected, clip) in running {
                        remove_job_files_blocking(&scratch, &job_id, expected, clip);
                    }
                    for id in swept {
                        match read_kept_blocking(&state, &scratch, &id) {
                            Ok(kept) => sweep_previews_blocking(&scratch, &id, &kept),
                            // Without the index nothing tells a kept file
                            // from a left one, so all stay.
                            Err(reason) => {
                                warn!(optical_import_id = %id, reason = reason.code(), "could not read an import's kept previews");
                            }
                        }
                    }
                })
                .await;
            }
        }
        let recorded = match imports.optical_previews().await {
            Ok(recorded) => recorded,
            Err(error) => {
                warn!(error = %error, "could not read the optical previews");
                return;
            }
        };
        let state = self.optical_previews_state();
        let mut open = state.lock();
        open.retain(|preview| preview.is_open());
        open.extend(
            recorded
                .into_iter()
                .filter(|preview| preview.state == OpticalPreviewState::Failed)
                .map(|preview| OpenPreview {
                    job_id: preview.job_id,
                    import_id: preview.optical_import_id,
                    number: preview.number,
                    request: OpenRequest::Preview(preview.request),
                    stage: Stage::Failed {
                        // A failure stored without a reason names none.
                        reason: preview
                            .reason
                            .unwrap_or_else(|| StoredPreviewReason::Unknown("".into())),
                    },
                    start: None,
                    once_read: None,
                    held_for_read: false,
                    deadline: preview.deadline_at,
                    expected: preview.expected,
                    arrived: BTreeMap::new(),
                    refused: 0,
                }),
        );
    }

    /// Forget the previews of the import `id`, whose folder went: its rows,
    /// every entry this process holds of it, and its indexes. Called under
    /// the import's folder lock, after its open previews ended.
    pub(crate) async fn forget_optical_previews(&self, id: &str) {
        if let Err(error) = self
            .services
            .workflow
            .imports
            .delete_optical_previews_of(id)
            .await
        {
            warn!(optical_import_id = id, error = %error, "could not forget an optical import's previews");
        }
        let state = self.optical_previews_state();
        state.lock().retain(|preview| preview.import_id != id);
        state.menus.forget(id);
        state.navigation.forget(id);
        state.kept.forget(id);
        state.title_files.forget(id);
        #[cfg(feature = "runtime-media-analysis")]
        state.menu_waits.forget(id);
        state.tickets.forget(id);
    }

    /// End every open preview of the import `id` with `reason`, as its
    /// import ends: a running one's pass is stopped on its worker, and what
    /// its uploads left is removed by name.
    pub(crate) async fn end_optical_previews_of(&self, id: &str, reason: refusal::OpticalReason) {
        let reason = reason.into();
        let state = self.optical_previews_state();
        // Its files are no longer served by ticket.
        state.tickets.forget(id);
        let jobs: Vec<String> = state
            .lock()
            .iter()
            .filter(|preview| preview.import_id == id && preview.is_open())
            .map(|preview| preview.job_id.clone())
            .collect();
        if jobs.is_empty() {
            return;
        }
        // Ended in memory, then stored in one write.
        let ended: Vec<OpenPreview> = jobs
            .iter()
            .filter_map(|job_id| state.fail(job_id, &reason))
            .collect();
        let changes: Vec<OpticalPreviewChange> = ended
            .iter()
            .filter_map(|was| was.failed_change(&reason))
            .collect();
        self.record_optical_preview_changes(&changes).await;
        for was in &ended {
            self.stop_and_tidy_optical_preview(was).await;
        }
        self.dispatch_optical_previews().await;
    }

    /// End the open preview `job_id` with `reason`: stored, stopped on its
    /// worker when it runs, and its uploads removed.
    async fn end_open_optical_preview(&self, job_id: &str, reason: refusal::OpticalReason) {
        let reason = reason.into();
        let Some(was) = self.optical_previews_state().fail(job_id, &reason) else {
            return;
        };
        self.record_optical_preview_changes(was.failed_change(&reason).as_slice())
            .await;
        self.stop_and_tidy_optical_preview(&was).await;
    }

    /// Stop an ended preview on its worker when it ran there, and remove
    /// its uploads.
    async fn stop_and_tidy_optical_preview(&self, was: &OpenPreview) {
        if let Stage::Running { worker_id } = &was.stage {
            self.services
                .config
                .transcode_worker_connections
                .stop_transcode_job(worker_id, &was.job_id);
        }
        self.tidy_optical_preview_job(was, false).await;
    }

    /// A file of a running preview arrived at `path`, in the transcode
    /// scratch. It is checked and moved into the import's `previews/`,
    /// under the import's folder lock. Returns false when no running
    /// preview of this worker wants it; the link then removes the file. A
    /// preview that ended while its file moved does not keep it: the file
    /// is removed from `previews/` by the name Scryer built for it.
    pub async fn record_optical_preview_file(
        &self,
        worker_id: &str,
        job_id: &str,
        target: Target,
        path: &Path,
        size: u64,
    ) -> bool {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return false;
        };
        if !inside_transcode_scratch(&scratch, path) {
            return false;
        }
        let state = self.optical_previews_state();
        let Some(import_id) = state
            .running(worker_id, job_id)
            .map(|preview| preview.import_id)
        else {
            return false;
        };
        let folder_lock = state.folders.lock(&import_id).await;
        // Read again under the lock: a removal of the folder ends the
        // preview before it lets the lock go.
        let (index, number, clip) = {
            let open = state.lock();
            let Some(preview) =
                OpticalPreviews::running_at(&open, worker_id, job_id).map(|at| &open[at])
            else {
                return false;
            };
            let index = match (target, preview.request.is_clip()) {
                (Target::Clip { run }, true) if run == PREVIEW_RUN => 0,
                (Target::Still { run, index }, false)
                    if run == PREVIEW_RUN && index < preview.expected =>
                {
                    index
                }
                _ => return false,
            };
            let held = preview
                .arrived
                .iter()
                .filter(|(at, _)| **at != index)
                .fold(0_u64, |sum, (_, size)| sum.saturating_add(*size));
            if held.saturating_add(size) > preview.request.budget() {
                return false;
            }
            (index, preview.number, preview.request.is_clip())
        };
        let from = path.to_path_buf();
        let (blocking_scratch, id) = (scratch.clone(), import_id.clone());
        let joined = tokio::task::spawn_blocking(move || {
            let moved = (|| {
                let disk = Disk::process();
                if !is_preview_file_blocking(&from, size, clip) {
                    return Err(refusal::OpticalReason::UploadVerificationFailed);
                }
                let previews = ensure_previews_folder_blocking(&blocking_scratch, &id)?;
                disk.move_replacing_blocking(
                    &from,
                    &previews.join(preview_file_name(number, index, clip)),
                )
                .map(|_| ())
                .map_err(|_| refusal::OpticalReason::ReadIncomplete)
            })();
            (moved, folder_lock)
        })
        .await;
        // A task that did not run to its end let the lock go with it.
        let Ok((moved, folder_lock)) = joined else {
            return false;
        };
        if let Err(reason) = moved {
            warn!(
                job_id,
                worker_id,
                reason = reason.code(),
                "an optical preview's file was not kept"
            );
            return false;
        }
        #[cfg(test)]
        if let Some(hook) = state.after_file_moved.lock().unwrap().take() {
            hook();
        }
        // The preview may have ended while its file moved: a deadline, a
        // worker gone or an end on the worker fail it without this lock.
        let kept = {
            let mut open = state.lock();
            match OpticalPreviews::running_at(&open, worker_id, job_id) {
                Some(at) => {
                    open[at].arrived.insert(index, size);
                    true
                }
                None => false,
            }
        };
        if !kept {
            let _ = tokio::task::spawn_blocking(move || {
                remove_preview_files_blocking(&scratch, &import_id, number, [index], clip);
                drop(folder_lock);
            })
            .await;
            return false;
        }
        drop(folder_lock);
        true
    }

    /// A preview's pass ended on its worker. It is kept when every file it
    /// writes arrived; a pass done without all of them fails with
    /// `OPTICAL_READ_INCOMPLETE`. The worker drops it either way, and the
    /// next waiting preview starts.
    pub async fn optical_preview_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        end: &TranscodePassEnd,
    ) -> TranscodeRunAnswer {
        let state = self.optical_previews_state();
        if let Some(preview) = state.running(worker_id, job_id) {
            if end.outcome == TranscodePassOutcome::NotHeld {
                // The worker never took it, as when it still held another.
                self.optical_preview_refused(worker_id, job_id, None).await;
                return TranscodeRunAnswer::Drop {
                    job_id: job_id.to_owned(),
                };
            }
            let complete = preview.expected > 0
                && (0..preview.expected).all(|index| preview.arrived.contains_key(&index));
            let reason: Option<StoredPreviewReason> = if end.outcome == TranscodePassOutcome::Done {
                (!complete).then(|| refusal::OpticalReason::ReadIncomplete.into())
            } else if end.outcome == TranscodePassOutcome::Cancelled {
                Some(refusal::OpticalReason::WorkerDisconnected.into())
            } else {
                Some(end.guard.as_deref().map_or_else(
                    || refusal::PreviewReason::Pass(end.code).into(),
                    StoredPreviewReason::parse,
                ))
            };
            match (&preview.request, reason) {
                (OpenRequest::MenuText(job), _) => {
                    self.keep_optical_menu_text(worker_id, &preview, job, end)
                        .await;
                }
                (OpenRequest::Preview(request), None) => {
                    let request = request.clone();
                    self.keep_optical_preview(worker_id, preview, request).await;
                }
                (OpenRequest::Preview(_), Some(reason)) => {
                    if !self.hold_optical_preview(worker_id, &preview).await {
                        self.end_finished_optical_preview(job_id, reason, Some(end.code))
                            .await;
                    }
                }
            }
        }
        // The worker holds the preview until it is told to drop it, and
        // takes its pushes in order: the next one goes after that.
        self.services
            .config
            .transcode_worker_connections
            .stop_transcode_job(worker_id, job_id);
        self.dispatch_optical_previews().await;
        TranscodeRunAnswer::Nothing
    }

    /// `worker_id` did not take the preview `job_id`, as it holds `held` or
    /// a job it did not name: the preview waits again, and the worker is
    /// given none until its status shows that job gone. One refused more
    /// than [`MOST_PREVIEW_REFUSALS`] times ends.
    pub(crate) async fn optical_preview_refused(
        &self,
        worker_id: &str,
        job_id: &str,
        held: Option<String>,
    ) {
        let state = self.optical_previews_state();
        let is_preview = state
            .running(worker_id, job_id)
            .is_some_and(|preview| preview.request.is_preview());
        let Some(refused) = state.refused(worker_id, job_id) else {
            return;
        };
        state.held_elsewhere().insert(worker_id.to_owned(), held);
        if refused > MOST_PREVIEW_REFUSALS {
            self.end_finished_optical_preview(job_id, refusal::OpticalReason::WorkerBusy, None)
                .await;
            return;
        }
        debug!(
            worker_id,
            job_id, refused, "a worker holds another preview; this one waits"
        );
        if is_preview {
            self.record_optical_preview_changes(&[OpticalPreviewChange {
                job_id: job_id.to_owned(),
                state: OpticalPreviewState::Waiting,
                worker_id: None,
                reason: None,
            }])
            .await;
        }
        // Another worker may be free to take it.
        self.dispatch_optical_previews().await;
    }

    /// A status of `worker_id` that reports the jobs `running`: once the
    /// job it refused a preview for is not among them, the waiting previews
    /// go to it. Returns whether it still holds that job.
    pub(crate) async fn optical_preview_still_held(
        &self,
        worker_id: &str,
        running: &[(&str, Option<u32>)],
    ) -> bool {
        let state = self.optical_previews_state();
        {
            let mut held = state.held_elsewhere();
            let Some(job) = held.get(worker_id) else {
                return false;
            };
            if job
                .as_deref()
                .is_some_and(|job| running.iter().any(|(id, _)| *id == job))
            {
                return true;
            }
            held.remove(worker_id);
        }
        self.dispatch_optical_previews().await;
        false
    }

    /// A preview ended on its worker without a pass end: the worker refused
    /// it, its source changed, or the worker no longer holds it.
    pub async fn optical_preview_ended_early(
        &self,
        worker_id: &str,
        job_id: &str,
        reason: refusal::OpticalReason,
    ) {
        if let Some(preview) = self.optical_previews_state().running(worker_id, job_id) {
            if !self.hold_optical_preview(worker_id, &preview).await {
                self.end_finished_optical_preview(job_id, reason, None)
                    .await;
            }
            // It may hold the preview still, as when its source changed.
            self.services
                .config
                .transcode_worker_connections
                .stop_transcode_job(worker_id, job_id);
        }
        self.dispatch_optical_previews().await;
    }

    /// The preview `was`, made from files that arrived early, did not
    /// finish. When the read's end moved those files, it waits for the disc
    /// folder and is made from there, once, as another job of the same
    /// number. Returns false when it ends instead.
    async fn hold_optical_preview(&self, worker_id: &str, was: &OpenPreview) -> bool {
        // Menu text is asked for again once the read ended.
        let OpenRequest::Preview(request) = &was.request else {
            return false;
        };
        if was.once_read.is_none() || !self.optical_read_places_its_files(&was.import_id).await {
            return false;
        }
        let state = self.optical_previews_state();
        let folder_lock = state.folders.lock(&was.import_id).await;
        // What ended it while the lock was waited for wins.
        if state.running(worker_id, &was.job_id).is_none() {
            return true;
        }
        self.tidy_optical_preview_job(was, false).await;
        let imports = &self.services.workflow.imports;
        let record = OpticalPreviewRecord {
            job_id: format!("{PREVIEW_JOB_PREFIX}{}", uuid::Uuid::new_v4()),
            optical_import_id: was.import_id.clone(),
            number: was.number,
            request: request.clone(),
            state: OpticalPreviewState::Waiting,
            worker_id: None,
            reason: None,
            expected: was.expected,
            deadline_at: was.deadline,
            created_at: chrono::Utc::now(),
        };
        if let Err(error) = imports.insert_optical_preview(&record).await {
            warn!(job_id = %was.job_id, error = %error, "could not store an optical preview that waits for its disc");
            return false;
        }
        let held = state.hold_for_read(worker_id, &was.job_id, &record.job_id);
        let gone = if held { &was.job_id } else { &record.job_id };
        if let Err(error) = imports.delete_optical_preview(gone).await {
            warn!(job_id = %gone, error = %error, "could not forget an optical preview's earlier job");
        }
        drop(folder_lock);
        if held {
            debug!(optical_import_id = %was.import_id, job_id = %record.job_id, "an optical preview waits for its disc folder");
            // The read may have ended before the preview was held.
            self.follow_ended_read(&was.import_id).await;
        }
        true
    }

    /// Whether the read of the import `id` has begun to move its files into
    /// the disc folder, or has done so.
    async fn optical_read_places_its_files(&self, id: &str) -> bool {
        let Ok(row) = self.optical_import_under_lock(id).await else {
            return false;
        };
        row.disc_is_here()
            || self
                .optical_read_on_its_way(&row)
                .await
                .ok()
                .flatten()
                .is_some_and(|job| {
                    matches!(
                        job.state,
                        TranscodeJobState::Running | TranscodeJobState::Placed
                    ) && job.optical.is_some_and(|read| read.placement.is_some())
                })
    }

    /// With the disc of the import `id` in its folder, its waiting previews
    /// are made from there; when it will not come there, those that waited
    /// for it end. Starts none itself.
    async fn follow_ended_read(&self, id: &str) {
        let state = self.optical_previews_state();
        let here = match self.optical_import_under_lock(id).await {
            Ok(row) => row.disc_is_here(),
            Err(_) => false,
        };
        if here {
            state.read_ended(id);
        } else if !self.optical_read_places_its_files(id).await {
            for job_id in state.held_for_read(id) {
                self.end_open_optical_preview(&job_id, refusal::OpticalReason::ImportNotReady)
                    .await;
            }
        }
    }

    /// The menu of the import `id` was replaced by another: the page
    /// backgrounds being made for the one before end.
    pub(crate) async fn end_open_menu_backgrounds(&self, id: &str) {
        let open: Vec<String> = self
            .optical_previews_state()
            .lock()
            .iter()
            .filter(|open| {
                open.import_id == id
                    && open.is_open()
                    && matches!(
                        open.request,
                        OpenRequest::Preview(OpticalPreviewRequest::Background { .. })
                    )
            })
            .map(|open| open.job_id.clone())
            .collect();
        for job_id in open {
            self.end_open_optical_preview(&job_id, refusal::OpticalReason::ImportNotReady)
                .await;
        }
    }

    /// The read of the import `id` ended: the previews that waited for it
    /// go on, or end with it.
    pub(crate) async fn optical_previews_after_read(&self, id: &str) {
        let waits = self
            .optical_previews_state()
            .lock()
            .iter()
            .any(|preview| preview.import_id == id && preview.once_read.is_some());
        if waits {
            self.follow_ended_read(id).await;
            self.dispatch_optical_previews().await;
        }
    }

    async fn optical_preview_timed_out(&self, job_id: &str) {
        self.end_open_optical_preview(job_id, refusal::OpticalReason::PreviewTimedOut)
            .await;
        self.dispatch_optical_previews().await;
    }

    /// Fail a preview whose pass ended on its worker without its files, as
    /// an end does, without stopping a job the worker already dropped.
    /// `end` is the code its pass ended with, when one did: the preview keeps
    /// `reason`, which may stand for several ends.
    async fn end_finished_optical_preview(
        &self,
        job_id: &str,
        reason: impl Into<StoredPreviewReason>,
        end: Option<PassEndCode>,
    ) {
        let reason = reason.into();
        let Some(was) = self.optical_previews_state().fail(job_id, &reason) else {
            return;
        };
        self.record_optical_preview_changes(was.failed_change(&reason).as_slice())
            .await;
        warn!(optical_import_id = %was.import_id, job_id, end = end.map(PassEndCode::code), reason = reason.code(), "an optical preview failed");
        self.tidy_optical_preview_job(&was, false).await;
    }

    /// Keep a preview whose files all arrived, under its import's folder
    /// lock: taken out of the open ones there only while it still runs, so
    /// a removal of the folder, an end or a deadline that came first wins,
    /// and none comes between it and its index. A keep that fails records
    /// why. Its uploads are tidied after.
    async fn keep_optical_preview(
        &self,
        worker_id: &str,
        preview: OpenPreview,
        request: OpticalPreviewRequest,
    ) {
        let state = self.optical_previews_state();
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            self.end_finished_optical_preview(
                &preview.job_id,
                refusal::OpticalReason::ReadIncomplete,
                None,
            )
            .await;
            return;
        };
        let folder_lock = state.folders.lock(&preview.import_id).await;
        let Some(preview) = state.take_running(worker_id, &preview.job_id) else {
            return;
        };
        let (blocking_state, id) = (state.clone(), preview.import_id.clone());
        let finished = KeptPreview {
            number: preview.number,
            request,
            files: preview.arrived.values().copied().collect(),
            // Each file was looked at as it arrived.
            pictures: KeptPictures::Drawable,
        };
        let kept = tokio::task::spawn_blocking(move || {
            let kept = keep_finished_blocking(&blocking_state, &scratch, &id, finished);
            drop(folder_lock);
            kept
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete));
        match kept {
            Ok(()) => {
                info!(optical_import_id = %preview.import_id, job_id = %preview.job_id, "an optical preview is ready");
                if let Err(error) = self
                    .services
                    .workflow
                    .imports
                    .delete_optical_preview(&preview.job_id)
                    .await
                {
                    warn!(job_id = %preview.job_id, error = %error, "could not forget a finished optical preview");
                }
            }
            Err(reason) => {
                self.record_optical_preview_changes(&[OpticalPreviewChange::failed(
                    &preview.job_id,
                    reason,
                )])
                .await;
                warn!(optical_import_id = %preview.import_id, job_id = %preview.job_id, reason = reason.code(), "an optical preview failed");
                let mut failed = preview.clone();
                failed.stage = Stage::Failed {
                    reason: reason.into(),
                };
                failed.arrived.clear();
                let mut open = state.lock();
                open.push(failed);
                let count = open.iter().filter(|preview| !preview.is_open()).count();
                if count > MAX_FAILED_PREVIEWS
                    && let Some(oldest) = open.iter().position(|preview| !preview.is_open())
                {
                    open.remove(oldest);
                }
            }
        }
        let is_kept = kept.is_ok();
        self.tidy_optical_preview_job(&preview, is_kept).await;
    }

    /// Keep what a finished menu text pass read, or that it failed, with the
    /// import's menu, under the import's folder lock and only while the job
    /// still runs, as [`Self::keep_optical_preview`] does. A pass that was
    /// cancelled, or read its source from a mapped folder that failed, keeps
    /// nothing, and neither does one whose files the read's end moved while
    /// it ran: the text is read again when it is next wanted.
    async fn keep_optical_menu_text(
        &self,
        worker_id: &str,
        preview: &OpenPreview,
        job: &MenuTextJob,
        end: &TranscodePassEnd,
    ) {
        let state = self.optical_previews_state();
        let moved = preview.once_read.is_some()
            && self.optical_read_places_its_files(&preview.import_id).await;
        let texts = match end.outcome {
            TranscodePassOutcome::Done => end.menu_text.clone(),
            TranscodePassOutcome::Refused
            | TranscodePassOutcome::Failed
            | TranscodePassOutcome::CopyLost(_)
            | TranscodePassOutcome::TitleChanged
            | TranscodePassOutcome::TitleNoRoom
            | TranscodePassOutcome::TitleJoinFailed(_)
            | TranscodePassOutcome::AudioPhase
                if !moved =>
            {
                None
            }
            TranscodePassOutcome::Refused
            | TranscodePassOutcome::Failed
            | TranscodePassOutcome::CopyLost(_)
            | TranscodePassOutcome::TitleChanged
            | TranscodePassOutcome::TitleNoRoom
            | TranscodePassOutcome::TitleJoinFailed(_)
            | TranscodePassOutcome::AudioPhase
            | TranscodePassOutcome::NotHeld
            | TranscodePassOutcome::Cancelled
            | TranscodePassOutcome::MappedReadFailed => {
                self.end_finished_optical_preview(
                    &preview.job_id,
                    refusal::OpticalReason::WorkerDisconnected,
                    Some(end.code),
                )
                .await;
                return;
            }
        };
        if texts.is_none() {
            warn!(optical_import_id = %preview.import_id, job_id = %preview.job_id, worker_id, end = end.code.code(), guard = end.guard.as_deref(), filter = end.guard_filter.as_deref(), "a menu's text was not read");
        }
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        let folder_lock = state.folders.lock(&preview.import_id).await;
        if state.take_running(worker_id, &preview.job_id).is_none() {
            return;
        }
        let (id, job) = (preview.import_id.clone(), job.clone());
        let kept = tokio::task::spawn_blocking(move || {
            let kept = super::menu_text::keep_blocking(&state, &scratch, &id, &job, texts);
            drop(folder_lock);
            kept
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete));
        if let Err(reason) = kept {
            warn!(optical_import_id = %preview.import_id, reason = reason.code(), "could not keep a menu's text");
        }
        self.tidy_optical_preview_job(preview, false).await;
    }

    /// Remove what a preview's uploads left in its job's scratch folder,
    /// and, unless it was kept, the files of it that had already moved into
    /// the import's `previews/`, by the names Scryer built for them. Its
    /// number is its own, so no kept preview's file has those names. Menu
    /// text uploads nothing: its source is removed, by the name Scryer built
    /// for the job.
    async fn tidy_optical_preview_job(&self, preview: &OpenPreview, kept: bool) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        if !preview.request.is_preview() {
            let (job_id, import_id) = (preview.job_id.clone(), preview.import_id.clone());
            let _ = tokio::task::spawn_blocking(move || {
                super::menu_text::remove_reel_blocking(&scratch, &import_id, &job_id);
            })
            .await;
            return;
        }
        let (job_id, expected, clip) = (
            preview.job_id.clone(),
            preview.expected,
            preview.request.is_clip(),
        );
        let moved: Vec<u32> = if kept {
            Vec::new()
        } else {
            preview.arrived.keys().copied().collect()
        };
        let (import_id, number) = (preview.import_id.clone(), preview.number);
        let _ = tokio::task::spawn_blocking(move || {
            remove_job_files_blocking(&scratch, &job_id, expected, clip);
            if !moved.is_empty() {
                remove_preview_files_blocking(&scratch, &import_id, number, moved, clip);
            }
        })
        .await;
    }

    /// One file of a finished preview, for a caller who may see the
    /// import: file `index` of preview `number`. Refused with
    /// `OPTICAL_PREVIEW_NOT_FOUND` for numbers the import's kept previews
    /// do not have.
    pub async fn optical_preview_file(
        &self,
        actor: &User,
        import_id: &str,
        number: u32,
        index: u32,
    ) -> AppResult<OpticalPreviewFile> {
        let row = self.optical_import(actor, import_id).await?;
        self.kept_optical_preview_file(row.id, number, index).await
    }

    /// File `index` of the kept preview `number` of the import `id`, with
    /// no check of who asks. A still no browser can draw is not served:
    /// `OPTICAL_PREVIEW_NOT_FOUND`.
    pub(crate) async fn kept_optical_preview_file(
        &self,
        id: String,
        number: u32,
        index: u32,
    ) -> AppResult<OpticalPreviewFile> {
        let scratch = self.optical_preview_scratch()?;
        let kept = self
            .checked_optical_previews(&id, move |kept| kept.number == number)
            .await?;
        let not_found = || preview_refusal(refusal::OpticalReason::PreviewNotFound);
        let preview = kept
            .ready
            .iter()
            .find(|kept| kept.number == number && !kept.is_undrawable())
            .ok_or_else(not_found)?;
        let size = *preview.files.get(index as usize).ok_or_else(not_found)?;
        let clip = preview.request.is_clip();
        Ok(OpticalPreviewFile {
            path: previews_folder(&scratch, &id)
                .ok_or_else(|| preview_refusal(refusal::OpticalReason::ImportNotFound))?
                .join(preview_file_name(number, index, clip)),
            size,
            media_type: preview.request.media_type(),
        })
    }
}

#[cfg(test)]
#[path = "previews_tests.rs"]
mod tests;
