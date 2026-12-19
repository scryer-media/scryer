//! Previews of an optical import: a menu page's background, a title's
//! chapter frames and scrub strip, and short clips. Each is a `Stills` or
//! `PreviewClip` pass started directly on a worker that makes previews,
//! holding that worker's `preview` resource, over the import's own `tree/`
//! served as a copy pass's source is. Its uploads arrive through the link
//! as every upload does and move into the import's `previews/`, under names
//! Scryer builds from the preview's number and the file's index.
//!
//! A preview that waits or runs lives in memory only: it does not survive
//! a reconnect or a restart, and ends with `OPTICAL_WORKER_DISCONNECTED`.
//! Finished previews are listed in `previews/previews.json` and go with the
//! import's folder.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use scryer_disk::{Access, Disk, Remove, Replace};
use scryer_domain::OpticalReadPhase;
use scryer_transcode_command as command;
use scryer_transcode_link::api::Target;
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use super::menu::PREVIEWS_FOLDER;
use super::{folder, refusal};
use crate::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodeRunAnswer, TranscodeSource,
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
/// together. A request past it is refused with `OPTICAL_PREVIEW_LIMIT`.
pub const MAX_IMPORT_PREVIEW_BYTES: u64 = 2 << 30;
/// The most previews one import may have waiting or running.
pub const MAX_OPEN_PREVIEWS_PER_IMPORT: usize = 4;
/// The most previews Scryer has waiting or running at once.
pub const MAX_OPEN_PREVIEWS: usize = 32;
/// The most previews that ended without files kept in memory to report.
const MAX_FAILED_PREVIEWS: usize = 64;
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
            "image/jpeg"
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

/// One preview of an import.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalPreview {
    /// The preview's number in its import, which names it to
    /// [`AppUseCase::optical_preview_file`].
    pub number: u32,
    pub request: OpticalPreviewRequest,
    pub state: OpticalPreviewState,
    /// The code a failed preview ended with.
    pub reason: Option<String>,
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
}

impl KeptPreviews {
    fn bytes(&self) -> u64 {
        self.ready
            .iter()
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

#[derive(Clone, Debug)]
enum Stage {
    Waiting,
    Running { worker_id: String },
    Failed { reason: String },
}

#[derive(Clone, Debug)]
struct OpenPreview {
    job_id: String,
    import_id: String,
    number: u32,
    request: OpticalPreviewRequest,
    stage: Stage,
    start: OpticalPreviewStart,
    /// The files the pass writes.
    expected: u32,
    /// The size of each file that arrived, by index.
    arrived: BTreeMap<u32, u64>,
}

impl OpenPreview {
    fn is_open(&self) -> bool {
        !matches!(self.stage, Stage::Failed { .. })
    }

    fn view(&self) -> OpticalPreview {
        let (state, reason) = match &self.stage {
            Stage::Waiting => (OpticalPreviewState::Waiting, None),
            Stage::Running { .. } => (OpticalPreviewState::Running, None),
            Stage::Failed { reason } => (OpticalPreviewState::Failed, Some(reason.clone())),
        };
        OpticalPreview {
            number: self.number,
            request: self.request.clone(),
            state,
            reason,
            files: Vec::new(),
        }
    }
}

/// The previews this process has waiting, running or failed, and the lock
/// one menu is drawn under.
#[derive(Default)]
pub struct OpticalPreviews {
    /// Held while a menu is read and drawn.
    pub(crate) menu_drawing: tokio::sync::Mutex<()>,
    /// Held while an import's `previews.json` is read and written.
    index_writing: tokio::sync::Mutex<()>,
    menus_drawn: AtomicUsize,
    /// In request order.
    open: std::sync::Mutex<Vec<OpenPreview>>,
}

impl OpticalPreviews {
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

    /// End the open preview `job_id` with `reason`; returns it as it was.
    fn fail(&self, job_id: &str, reason: &str) -> Option<OpenPreview> {
        let mut open = self.lock();
        let preview = open
            .iter_mut()
            .find(|preview| preview.job_id == job_id && preview.is_open())?;
        let was = preview.clone();
        preview.stage = Stage::Failed {
            reason: reason.to_owned(),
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

    /// Take the running preview `job_id` of `worker_id` out.
    fn take_running(&self, worker_id: &str, job_id: &str) -> Option<OpenPreview> {
        let mut open = self.lock();
        let at = open.iter().position(|preview| {
            preview.job_id == job_id
                && matches!(&preview.stage, Stage::Running { worker_id: on } if on == worker_id)
        })?;
        Some(open.remove(at))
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
        format!("{number}-{index}.jpg")
    }
}

fn read_kept_blocking(scratch: &Path, id: &str) -> Result<KeptPreviews, &'static str> {
    let index = previews_folder(scratch, id)
        .ok_or(refusal::IMPORT_NOT_FOUND)?
        .join(PREVIEW_INDEX_FILE);
    match Disk::process().read_blocking(&index) {
        Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| refusal::READ_INCOMPLETE),
        Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {
            Ok(KeptPreviews::default())
        }
        Err(_) => Err(refusal::READ_INCOMPLETE),
    }
}

fn ensure_previews_folder_blocking(scratch: &Path, id: &str) -> Result<PathBuf, &'static str> {
    let previews = previews_folder(scratch, id).ok_or(refusal::IMPORT_NOT_FOUND)?;
    super::menu::ensure_folder_blocking(&previews)?;
    Ok(previews)
}

fn write_kept_blocking(scratch: &Path, id: &str, kept: &KeptPreviews) -> Result<(), &'static str> {
    let previews = ensure_previews_folder_blocking(scratch, id)?;
    let encoded = serde_json::to_vec(kept).map_err(|_| refusal::READ_INCOMPLETE)?;
    Disk::process()
        .write_durable_blocking(
            &previews.join(PREVIEW_INDEX_FILE),
            &encoded,
            Replace::Allowed,
            Access::OwnerOnly,
        )
        .map(|_| ())
        .map_err(|_| refusal::READ_INCOMPLETE)
}

/// Keep a finished preview, dropping the oldest clips past
/// [`MAX_PREVIEW_CLIPS`] and removing their files by name.
fn keep_finished_blocking(
    scratch: &Path,
    id: &str,
    preview: KeptPreview,
) -> Result<(), &'static str> {
    let mut kept = read_kept_blocking(scratch, id)?;
    kept.next = kept.next.max(preview.number.saturating_add(1));
    kept.ready
        .retain(|earlier| earlier.request != preview.request);
    kept.ready.push(preview);
    let mut dropped = Vec::new();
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
        dropped.push(kept.ready.remove(oldest).number);
    }
    write_kept_blocking(scratch, id, &kept)?;
    let previews = previews_folder(scratch, id).ok_or(refusal::IMPORT_NOT_FOUND)?;
    for number in dropped {
        let name = preview_file_name(number, 0, true);
        if let Err(error) = Disk::process().remove_blocking(&previews.join(&name), Remove::File) {
            warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not remove a dropped preview clip");
        }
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
        let extension = if clip { "mp4" } else { "jpg" };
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

/// Whether `head`, a file's first bytes, starts as the preview's files do:
/// a JPEG's start of image, or an MP4's `ftyp` box.
fn looks_like(head: &[u8], clip: bool) -> bool {
    if clip {
        head.get(4..8) == Some(b"ftyp")
    } else {
        head.starts_with(&[0xff, 0xd8, 0xff])
    }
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
fn empty_spec(source: command::Source) -> command::PassSpec {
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
        stills: None,
        preview_clip: None,
    }
}

#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
fn source_of(dvd: bool) -> command::Source {
    command::Source {
        format: if dvd {
            command::SourceFormat::Mpeg
        } else {
            command::SourceFormat::Mpegts
        },
        seek_cs: 0,
        probe: None,
    }
}

#[cfg(not(feature = "runtime-media-analysis"))]
mod prepare {
    use super::*;

    /// Without the disc reader no preview is made.
    pub fn prepare_blocking(
        _: &Path,
        _: &str,
        _: &OpticalPreviewRequest,
        _: Option<command::Tonemap>,
    ) -> Result<(TranscodeSource, command::PassSpec, u32), &'static str> {
        Err(refusal::DISABLED)
    }
}

#[cfg(feature = "runtime-media-analysis")]
mod prepare {
    use super::*;
    use crate::transcoding::jobs::SourceExtent;
    use scryer_media_types::DiscTitle;

    /// The pass that makes `request` of import `id`, its source, and how
    /// many files it writes.
    pub fn prepare_blocking(
        scratch: &Path,
        id: &str,
        request: &OpticalPreviewRequest,
        tonemap: Option<command::Tonemap>,
    ) -> Result<(TranscodeSource, command::PassSpec, u32), &'static str> {
        let listing = folder::read_listing_blocking(scratch, id)?;
        let dvd = listing
            .files
            .iter()
            .any(|file| file.path.to_ascii_uppercase().starts_with("VIDEO_TS/"));
        // Only a title's preview needs the disc's titles.
        let disc = match request {
            OpticalPreviewRequest::Background { .. } => scryer_media_types::DiscMetadata::default(),
            _ => super::super::titles::probe_stored_navigation_blocking(scratch, id)?.1,
        };
        let tree = folder::import_folder(scratch, id)
            .ok_or(refusal::IMPORT_NOT_FOUND)?
            .join(folder::TREE_FOLDER);
        // A disc path as the read spelled it, and its length.
        let by_path: std::collections::HashMap<String, &super::super::folder::ListedFile> = listing
            .files
            .iter()
            .map(|file| (file.path.to_ascii_uppercase(), file))
            .collect();
        let listed = |path: &str| by_path.get(&path.to_ascii_uppercase()).copied();
        let title_of = |title_id: &str| -> Result<&DiscTitle, &'static str> {
            disc.titles
                .iter()
                .find(|title| title.id == title_id)
                .ok_or(refusal::PREVIEW_NOT_FOUND)
        };
        let extents = |title: &DiscTitle| -> Result<TranscodeSource, &'static str> {
            let mut extents = Vec::with_capacity(title.segments.len());
            for (index, segment) in title.segments.iter().enumerate() {
                let file = listed(&segment.path).ok_or(refusal::READ_INCOMPLETE)?;
                let item = title.play_items.get(index);
                let offset = item.and_then(|item| item.byte_offset).unwrap_or(0);
                let length = item
                    .and_then(|item| item.byte_length)
                    .unwrap_or_else(|| file.length.saturating_sub(offset));
                extents.push(SourceExtent {
                    path: tree.join(&file.path),
                    offset,
                    length,
                });
            }
            if extents.is_empty() {
                return Err(refusal::PREVIEW_NOT_FOUND);
            }
            Ok(TranscodeSource::Extents(extents))
        };
        let duration_us =
            |title: &DiscTitle| title.duration_seconds.map(|seconds| (seconds * 1e6) as u64);
        let sheets = |stills: &command::Stills| stills.sheets();
        match request {
            OpticalPreviewRequest::Background { page } => {
                let menu = super::super::menu::cached_menu_blocking(scratch, id)?
                    .ok_or(refusal::PREVIEW_NOT_FOUND)?;
                let background = menu
                    .pages
                    .get(*page as usize)
                    .and_then(|page| page.background.as_ref())
                    .ok_or(refusal::PREVIEW_NOT_FOUND)?;
                let file = listed(&background.clip).ok_or(refusal::PREVIEW_NOT_FOUND)?;
                let stills = command::Stills {
                    frames: vec![(background.time_seconds.max(0.0) * 1e6) as u64],
                    tile: None,
                    width: None,
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((
                    TranscodeSource::File {
                        path: tree.join(&file.path),
                        size: file.length,
                    },
                    still_spec(source_of(dvd), stills),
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
                    return Err(refusal::PREVIEW_NOT_FOUND);
                }
                let stills = command::Stills {
                    frames,
                    tile: Some(CHAPTER_FRAMES as u32),
                    width: Some(SHEET_FRAME_WIDTH),
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((extents(title)?, still_spec(source_of(dvd), stills), count))
            }
            OpticalPreviewRequest::ScrubStrip { title_id } => {
                let title = title_of(title_id)?;
                let frames = scrub_strip_frames(duration_us(title).unwrap_or(STRIP_HEAD_US));
                if frames.is_empty() {
                    return Err(refusal::PREVIEW_NOT_FOUND);
                }
                let stills = command::Stills {
                    frames,
                    tile: Some(STRIP_COLUMNS),
                    width: Some(SHEET_FRAME_WIDTH),
                    tonemap,
                };
                let count = sheets(&stills);
                Ok((extents(title)?, still_spec(source_of(dvd), stills), count))
            }
            OpticalPreviewRequest::Clip { title_id, start_ms } => {
                let title = title_of(title_id)?;
                let start = start_ms.saturating_mul(1000);
                let length = match duration_us(title) {
                    Some(end) if start >= end => return Err(refusal::PREVIEW_LIMIT),
                    Some(end) => (end - start).min(command::MAX_PREVIEW_CLIP_US),
                    None => command::MAX_PREVIEW_CLIP_US,
                };
                let clip = command::PreviewClip {
                    start,
                    length,
                    tonemap,
                };
                Ok((extents(title)?, clip_spec(source_of(dvd), clip), 1))
            }
        }
    }
}

fn preview_refusal(code: &'static str) -> AppError {
    match code {
        refusal::PREVIEW_NOT_FOUND => AppError::not_found_reason(
            refusal::PREVIEW_NOT_FOUND,
            "The import has no such preview.".to_string(),
        ),
        refusal::IMPORT_NOT_FOUND => AppError::not_found_reason(
            refusal::IMPORT_NOT_FOUND,
            "No optical import has this id.".to_string(),
        ),
        refusal::PREVIEW_LIMIT => AppError::validation_refused(
            refusal::PREVIEW_LIMIT,
            "The preview is past the import's preview bounds.",
        ),
        refusal::PREVIEW_UNAVAILABLE => AppError::validation_refused(
            refusal::PREVIEW_UNAVAILABLE,
            "No connected worker makes previews.",
        ),
        refusal::DISABLED => {
            AppError::validation_refused(refusal::DISABLED, "Optical imports are disabled.")
        }
        code => AppError::validation_refused(code, "The preview could not be made."),
    }
}

fn limit_refused(bound: &'static str, value: impl ToString) -> AppError {
    AppError::validation_refused_with_facts(
        refusal::PREVIEW_LIMIT,
        "The preview is past the import's preview bounds.",
        vec![RefusalFact::new(bound, value.to_string())],
    )
}

impl AppUseCase {
    fn optical_previews_state(&self) -> std::sync::Arc<OpticalPreviews> {
        self.runtime.imports.optical_previews.clone()
    }

    fn optical_preview_scratch(&self) -> AppResult<PathBuf> {
        self.transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or_else(|| preview_refusal(refusal::DISABLED))
    }

    /// The import's previews, for a caller who may see the import: those
    /// kept, in the order they finished, then those waiting, running or
    /// failed, in request order.
    pub async fn optical_previews(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<Vec<OpticalPreview>> {
        let row = self.optical_import(actor, import_id).await?;
        let scratch = self.optical_preview_scratch()?;
        let id = row.id.clone();
        let kept = tokio::task::spawn_blocking(move || read_kept_blocking(&scratch, &id))
            .await
            .map_err(|_| preview_refusal(refusal::READ_INCOMPLETE))?
            .map_err(preview_refusal)?;
        let mut previews: Vec<OpticalPreview> = kept.ready.iter().map(KeptPreviews::view).collect();
        previews.extend(
            self.optical_previews_state()
                .lock()
                .iter()
                .filter(|open| open.import_id == row.id)
                .map(OpenPreview::view),
        );
        Ok(previews)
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
    /// one that failed is asked for again. Refused with
    /// `OPTICAL_PREVIEW_UNAVAILABLE` when no connected worker makes
    /// previews, `OPTICAL_PREVIEW_LIMIT` past the bounds, and
    /// `OPTICAL_IMPORT_NOT_READY` before the read has ended.
    pub async fn request_optical_title_preview(
        &self,
        actor: &User,
        import_id: &str,
        request: OpticalPreviewRequest,
    ) -> AppResult<OpticalPreview> {
        let row = self.optical_import(actor, import_id).await?;
        if row.read_phase != OpticalReadPhase::Ready {
            return Err(AppError::validation_refused(
                refusal::IMPORT_NOT_READY,
                "The disc's files have not all arrived yet.",
            ));
        }
        let scratch = self.optical_preview_scratch()?;
        let connections = self.services.config.transcode_worker_connections.clone();
        if connections.preview_workers().is_empty() {
            return Err(preview_refusal(refusal::PREVIEW_UNAVAILABLE));
        }
        let state = self.optical_previews_state();
        let _writing = state.index_writing.lock().await;
        let (blocking_scratch, id) = (scratch.clone(), row.id.clone());
        let kept = tokio::task::spawn_blocking(move || read_kept_blocking(&blocking_scratch, &id))
            .await
            .map_err(|_| preview_refusal(refusal::READ_INCOMPLETE))?
            .map_err(preview_refusal)?;
        if let Some(ready) = kept.ready.iter().find(|kept| kept.request == request) {
            return Ok(KeptPreviews::view(ready));
        }
        {
            let open = state.lock();
            if let Some(open) = open
                .iter()
                .find(|open| open.import_id == row.id && open.request == request && open.is_open())
            {
                return Ok(open.view());
            }
            let import_open = open
                .iter()
                .filter(|open| open.import_id == row.id && open.is_open())
                .count();
            if import_open >= MAX_OPEN_PREVIEWS_PER_IMPORT {
                return Err(limit_refused("openPreviews", MAX_OPEN_PREVIEWS_PER_IMPORT));
            }
            if open.iter().filter(|open| open.is_open()).count() >= MAX_OPEN_PREVIEWS {
                return Err(limit_refused("openPreviews", MAX_OPEN_PREVIEWS));
            }
            let expected = open
                .iter()
                .filter(|open| open.import_id == row.id && open.is_open())
                .fold(kept.bytes(), |sum, open| {
                    sum.saturating_add(open.start.output_budget)
                });
            if expected.saturating_add(request.budget()) > MAX_IMPORT_PREVIEW_BYTES {
                return Err(limit_refused("bytes", MAX_IMPORT_PREVIEW_BYTES));
            }
        }
        let tonemap = (row.disc_type == Some(scryer_domain::OpticalDiscType::Uhd)).then_some(
            command::Tonemap {
                source: command::TonemapSource::Pq,
                peak_nits: None,
            },
        );
        let (blocking_scratch, id, asked) = (scratch.clone(), row.id.clone(), request.clone());
        let (source, spec, expected) = tokio::task::spawn_blocking(move || {
            prepare::prepare_blocking(&blocking_scratch, &id, &asked, tonemap)
        })
        .await
        .map_err(|_| preview_refusal(refusal::READ_INCOMPLETE))?
        .map_err(preview_refusal)?;
        let job_id = format!("{PREVIEW_JOB_PREFIX}{}", uuid::Uuid::new_v4());
        let view = {
            let mut open = state.lock();
            // A failed preview of the same request is asked for again.
            open.retain(|open| !(open.import_id == row.id && open.request == request));
            let number = open
                .iter()
                .filter(|open| open.import_id == row.id)
                .map(|open| open.number.saturating_add(1))
                .chain(kept.ready.iter().map(|kept| kept.number.saturating_add(1)))
                .fold(kept.next, u32::max);
            let preview = OpenPreview {
                job_id: job_id.clone(),
                import_id: row.id.clone(),
                number,
                stage: Stage::Waiting,
                start: OpticalPreviewStart {
                    job_id: job_id.clone(),
                    output_budget: request.budget(),
                    source,
                    spec,
                },
                request,
                expected,
                arrived: BTreeMap::new(),
            };
            let view = preview.view();
            open.push(preview);
            view
        };
        drop(_writing);
        info!(optical_import_id = %row.id, job_id = %job_id, "queued an optical preview");
        let app = self.clone();
        let deadline_job = job_id.clone();
        tokio::spawn(async move {
            tokio::time::sleep(PREVIEW_DEADLINE).await;
            app.optical_preview_timed_out(&deadline_job).await;
        });
        self.dispatch_optical_previews();
        Ok(self
            .optical_previews_state()
            .lock()
            .iter()
            .find(|open| open.job_id == job_id)
            .map_or(view, OpenPreview::view))
    }

    /// Start waiting previews, in request order, on workers that make
    /// previews and run none of them now. With no such worker connected,
    /// every waiting preview fails with `OPTICAL_PREVIEW_UNAVAILABLE`.
    pub fn dispatch_optical_previews(&self) {
        let connections = self.services.config.transcode_worker_connections.clone();
        let workers = connections.preview_workers();
        let state = self.optical_previews_state();
        let starts: Vec<(String, OpticalPreviewStart)> = {
            let mut open = state.lock();
            // A preview whose worker went away ends: its pass does not
            // survive the connection.
            for preview in open.iter_mut() {
                if matches!(&preview.stage, Stage::Running { worker_id } if !workers.contains(worker_id))
                {
                    preview.stage = Stage::Failed {
                        reason: refusal::WORKER_DISCONNECTED.to_owned(),
                    };
                }
            }
            if workers.is_empty() {
                for preview in open
                    .iter_mut()
                    .filter(|preview| matches!(preview.stage, Stage::Waiting))
                {
                    preview.stage = Stage::Failed {
                        reason: refusal::PREVIEW_UNAVAILABLE.to_owned(),
                    };
                }
                return;
            }
            let mut free: Vec<&String> = workers
                .iter()
                .filter(|worker| {
                    !open.iter().any(|preview| {
                        matches!(&preview.stage, Stage::Running { worker_id } if worker_id == *worker)
                    })
                })
                .collect();
            let mut starts = Vec::new();
            for preview in open
                .iter_mut()
                .filter(|preview| matches!(preview.stage, Stage::Waiting))
            {
                let Some(worker) = free.pop() else {
                    break;
                };
                preview.stage = Stage::Running {
                    worker_id: worker.clone(),
                };
                starts.push((worker.clone(), preview.start.clone()));
            }
            starts
        };
        for (worker_id, start) in starts {
            info!(worker_id = %worker_id, job_id = %start.job_id, "pushing an optical preview to a transcode worker");
            if !connections.start_optical_preview(&worker_id, &start) {
                state.fail(&start.job_id, refusal::WORKER_DISCONNECTED);
            }
        }
    }

    /// A file of a running preview arrived at `path`, in the transcode
    /// scratch. It is checked and moved into the import's `previews/`.
    /// Returns false when no running preview of this worker wants it; the
    /// link then removes the file.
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
        let (index, wanted) = {
            let open = state.lock();
            let Some(preview) = open.iter().find(|preview| {
                preview.job_id == job_id
                    && matches!(&preview.stage, Stage::Running { worker_id: on } if on == worker_id)
            }) else {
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
            if held.saturating_add(size) > preview.start.output_budget {
                return false;
            }
            (
                index,
                (
                    preview.import_id.clone(),
                    preview.number,
                    preview.request.is_clip(),
                ),
            )
        };
        let (import_id, number, clip) = wanted;
        let from = path.to_path_buf();
        let moved = tokio::task::spawn_blocking(move || {
            let disk = Disk::process();
            let mut head = [0_u8; 12];
            let file = disk
                .open_blocking(&from, scryer_disk::Open::read())
                .map_err(|_| refusal::UPLOAD_VERIFICATION_FAILED)?;
            let read = disk
                .read_exact_at_blocking(&from, &file, &mut head, 0)
                .map(|_| head.len())
                .unwrap_or(0);
            drop(file);
            if !looks_like(&head[..read], clip) {
                return Err(refusal::UPLOAD_VERIFICATION_FAILED);
            }
            let previews = ensure_previews_folder_blocking(&scratch, &import_id)?;
            disk.move_replacing_blocking(
                &from,
                &previews.join(preview_file_name(number, index, clip)),
            )
            .map(|_| ())
            .map_err(|_| refusal::READ_INCOMPLETE)
        })
        .await
        .unwrap_or(Err(refusal::READ_INCOMPLETE));
        if let Err(reason) = moved {
            warn!(
                job_id,
                worker_id, reason, "an optical preview's file was not kept"
            );
            return false;
        }
        let mut open = state.lock();
        if let Some(preview) = open.iter_mut().find(|preview| preview.job_id == job_id) {
            preview.arrived.insert(index, size);
        }
        true
    }

    /// A preview's pass ended on its worker. It is kept when every file it
    /// wrote arrived; the worker drops it either way, and the next waiting
    /// preview starts.
    pub async fn optical_preview_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        end: &TranscodePassEnd,
    ) -> TranscodeRunAnswer {
        let state = self.optical_previews_state();
        if let Some(preview) = state.take_running(worker_id, job_id) {
            let done = end.outcome == TranscodePassOutcome::Done && !preview.arrived.is_empty();
            let reason = if done {
                None
            } else if matches!(
                end.outcome,
                TranscodePassOutcome::NotHeld | TranscodePassOutcome::Cancelled
            ) {
                Some(refusal::WORKER_DISCONNECTED.to_owned())
            } else {
                Some(end.guard.clone().unwrap_or_else(|| end.code.clone()))
            };
            self.finish_optical_preview(preview, reason).await;
        }
        self.dispatch_optical_previews();
        TranscodeRunAnswer::Drop {
            job_id: job_id.to_owned(),
        }
    }

    /// A preview ended on its worker without a pass end: the worker refused
    /// it, its source changed, or the worker no longer holds it.
    pub async fn optical_preview_ended_early(&self, worker_id: &str, job_id: &str, reason: &str) {
        let state = self.optical_previews_state();
        if let Some(preview) = state.take_running(worker_id, job_id) {
            self.finish_optical_preview(preview, Some(reason.to_owned()))
                .await;
        }
        self.dispatch_optical_previews();
    }

    async fn optical_preview_timed_out(&self, job_id: &str) {
        let state = self.optical_previews_state();
        let Some(was) = state.fail(job_id, refusal::WORKER_DISCONNECTED) else {
            return;
        };
        if let Stage::Running { worker_id } = &was.stage {
            self.services
                .config
                .transcode_worker_connections
                .stop_transcode_job(worker_id, job_id);
        }
        self.tidy_optical_preview_job(&was).await;
        self.dispatch_optical_previews();
    }

    /// Keep a finished preview, or record why it failed; then tidy its
    /// uploads.
    async fn finish_optical_preview(&self, preview: OpenPreview, reason: Option<String>) {
        let state = self.optical_previews_state();
        let kept = match (&reason, self.transcode_scratch()) {
            (None, Some(scratch)) => {
                let _writing = state.index_writing.lock().await;
                let scratch = scratch.to_path_buf();
                let id = preview.import_id.clone();
                let finished = KeptPreview {
                    number: preview.number,
                    request: preview.request.clone(),
                    files: (0..preview.arrived.keys().max().map_or(0, |last| last + 1))
                        .map(|index| preview.arrived.get(&index).copied().unwrap_or(0))
                        .collect(),
                };
                tokio::task::spawn_blocking(move || keep_finished_blocking(&scratch, &id, finished))
                    .await
                    .unwrap_or(Err(refusal::READ_INCOMPLETE))
            }
            _ => Err(refusal::READ_INCOMPLETE),
        };
        match (kept, reason) {
            (Ok(()), _) => {
                info!(optical_import_id = %preview.import_id, job_id = %preview.job_id, "an optical preview is ready");
            }
            (Err(code), reason) => {
                let reason = reason.unwrap_or_else(|| code.to_owned());
                info!(optical_import_id = %preview.import_id, job_id = %preview.job_id, reason = %reason, "an optical preview failed");
                let mut failed = preview.clone();
                failed.stage = Stage::Failed { reason };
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
        self.tidy_optical_preview_job(&preview).await;
    }

    async fn tidy_optical_preview_job(&self, preview: &OpenPreview) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        let (job_id, expected, clip) = (
            preview.job_id.clone(),
            preview.expected,
            preview.request.is_clip(),
        );
        let _ = tokio::task::spawn_blocking(move || {
            remove_job_files_blocking(&scratch, &job_id, expected, clip)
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
        let scratch = self.optical_preview_scratch()?;
        let id = row.id;
        tokio::task::spawn_blocking(move || {
            let kept = read_kept_blocking(&scratch, &id)?;
            let preview = kept
                .ready
                .iter()
                .find(|kept| kept.number == number)
                .ok_or(refusal::PREVIEW_NOT_FOUND)?;
            let size = *preview
                .files
                .get(index as usize)
                .ok_or(refusal::PREVIEW_NOT_FOUND)?;
            let clip = preview.request.is_clip();
            Ok(OpticalPreviewFile {
                path: previews_folder(&scratch, &id)
                    .ok_or(refusal::IMPORT_NOT_FOUND)?
                    .join(preview_file_name(number, index, clip)),
                size,
                media_type: preview.request.media_type(),
            })
        })
        .await
        .map_err(|_| preview_refusal(refusal::PREVIEW_NOT_FOUND))?
        .map_err(preview_refusal)
    }
}

#[cfg(test)]
#[path = "previews_tests.rs"]
mod tests;
