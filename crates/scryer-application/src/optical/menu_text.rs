//! The text of a disc menu's buttons, read by a worker, for suggesting
//! which episode a button plays.
//!
//! The buttons that lead to a disc title are read over the resource
//! previews hold. Their pictures go to the worker as one file, a reel of
//! grey frames in the import's `previews/menu/`. The words of a button whose
//! picture shows none are painted into the frame its page is drawn over:
//! the worker takes that frame from the disc's own clip and reads the areas
//! of it that [`super::menu_painted`] names. What it read is kept with those
//! buttons in `menu.json`, so it goes with the menu it was read from: when
//! that is drawn again, and with the import's folder. The reel is removed
//! as the pass ends.
//!
//! A menu is read once: as it is drawn, or when suggestions are asked for
//! and it was not. With no worker that reads menu text connected, or when
//! one goes away, nothing is kept and the next ask tries again. A worker
//! that reads pictures alone is given them alone, and nothing when no
//! button has one. A pass the worker ends without the text is kept as
//! failed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_disk::{Disk, Remove};
use scryer_transcode_command::menu_text::{MenuLanguage, PictureText};
use tracing::warn;

use super::menu::{
    OpticalDiscMenu, OpticalMenuButtonRef, OpticalMenuStatus, OpticalMenuTextRead,
    cached_menu_blocking, menu_before_read_blocking, menu_folder, write_index_blocking,
};
use super::previews::{OpticalPreviews, is_preview_job};
use super::refusal;
use crate::AppUseCase;

/// Where the text of an import's menu buttons stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpticalMenuTextStatus {
    /// The import is not for a series, so nothing is matched.
    NotSeries,
    /// The disc has no menu Scryer reads, or none of its buttons leads to a
    /// title.
    NoMenu,
    /// The menu is not drawn yet: the disc is still being read, or its menu
    /// drawn.
    NotReady,
    /// No connected worker reads this menu's text; the next ask tries again.
    Unavailable,
    /// A worker reads it, or it waits for one.
    Reading,
    /// It was read.
    Read,
    /// The worker could not read it.
    Failed,
}

/// Whose text one reading of a pass is.
#[derive(Clone, Copy, Debug)]
enum ReadOf {
    /// The button's picture.
    Picture(OpticalMenuButtonRef),
    /// The area at this place in the button's painted ones.
    Painted(OpticalMenuButtonRef, usize),
}

/// What a menu text pass reads.
#[derive(Clone, Debug)]
pub(super) struct MenuTextJob {
    /// Whose text each reading is, in order: the reel's pictures, then the
    /// frames' areas. Buttons that share a row share its area.
    readings: Vec<Vec<ReadOf>>,
    /// Whether any is of a page's frame.
    frames: bool,
    /// The language the menu was drawn in, and the hash of it as it was
    /// read: a menu drawn again since is another one.
    drawn: (Option<String>, Option<String>),
}

impl MenuTextJob {
    /// Whether it reads the disc's own clips, which not every worker that
    /// reads pictures does.
    pub(super) fn reads_frames(&self) -> bool {
        self.frames
    }
}

/// The file of a job's pictures, in the import's `previews/menu/`, named by
/// the job. `None` for ids that are not an import's and a preview job's.
fn reel_path(scratch: &Path, id: &str, job_id: &str) -> Option<PathBuf> {
    is_preview_job(job_id)
        .then(|| menu_folder(scratch, id))
        .flatten()
        .map(|menus| menus.join(format!("{job_id}.mkv")))
}

/// Remove a job's reel; one already gone is no error.
pub(super) fn remove_reel_blocking(scratch: &Path, id: &str, job_id: &str) {
    let Some(reel) = reel_path(scratch, id, job_id) else {
        return;
    };
    match Disk::process().remove_blocking(&reel, Remove::File) {
        Ok(_) => {}
        Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
        Err(error) => {
            warn!(
                optical_import_id = id,
                job_id,
                reason = error.reason(),
                "could not remove a menu's pictures for reading"
            );
        }
    }
}

/// Keep `texts`, one per reading of `job`, with the import's kept menu;
/// `None`, or another number of them, keeps that the reading failed. A menu
/// drawn again since keeps nothing.
pub(super) fn keep_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    job: &MenuTextJob,
    texts: Option<Vec<PictureText>>,
) -> Result<(), refusal::OpticalReason> {
    let Some(kept) = cached_menu_blocking(previews, scratch, id)? else {
        return Ok(());
    };
    let same = (&kept.language, &kept.read_hash) == (&job.drawn.0, &job.drawn.1);
    if !same || kept.text.is_some() {
        return Ok(());
    }
    let mut menu = OpticalDiscMenu::clone(&kept);
    menu.text = Some(OpticalMenuTextRead::Failed);
    if let Some(texts) = texts.filter(|texts| texts.len() == job.readings.len()) {
        menu.text = Some(OpticalMenuTextRead::Read);
        for (whose, text) in job.readings.iter().zip(texts) {
            let text = match text {
                text @ PictureText::Read { .. } if !text.within() => None,
                PictureText::Read { text } => Some(text),
                PictureText::Empty | PictureText::Failed | PictureText::Unknown => None,
            };
            for of in whose {
                let (ReadOf::Picture(at) | ReadOf::Painted(at, _)) = of;
                let Some(button) = menu
                    .pages
                    .get_mut(at.page as usize)
                    .and_then(|page| page.buttons.get_mut(at.button as usize))
                else {
                    continue;
                };
                match of {
                    ReadOf::Picture(_) => button.text = text.clone(),
                    ReadOf::Painted(_, place) => {
                        if let Some(painted) = button.painted.get_mut(*place) {
                            painted.text = text.clone();
                        }
                    }
                }
            }
        }
    }
    write_index_blocking(previews, scratch, id, menu).map(|_| ())
}

/// The language most of `buttons` have, going by their pages.
fn language_of(
    menu: &OpticalDiscMenu,
    buttons: impl IntoIterator<Item = OpticalMenuButtonRef>,
) -> MenuLanguage {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for at in buttons {
        if let Some(code) = menu
            .pages
            .get(at.page as usize)
            .and_then(|page| page.language.as_deref())
        {
            *counts.entry(code).or_default() += 1;
        }
    }
    counts
        .into_iter()
        .max_by_key(|(_, count)| *count)
        .map_or(MenuLanguage::Unknown, |(code, _)| {
            MenuLanguage::from_code(code)
        })
}

/// The language of the text that was read of `menu`'s title buttons.
pub(super) fn language_read(menu: &OpticalDiscMenu) -> MenuLanguage {
    let read: BTreeSet<(u32, u32)> = menu
        .titles
        .iter()
        .flat_map(|title| &title.buttons)
        .filter(|at| {
            menu.pages
                .get(at.page as usize)
                .and_then(|page| page.buttons.get(at.button as usize))
                .is_some_and(|button| {
                    button.text.is_some()
                        || button.painted.iter().any(|painted| painted.text.is_some())
                })
        })
        .map(|at| (at.page, at.button))
        .collect();
    language_of(
        menu,
        read.into_iter()
            .map(|(page, button)| OpticalMenuButtonRef { page, button }),
    )
}

#[cfg(feature = "runtime-media-analysis")]
mod prepare {
    use scryer_disk::{Access, Replace};
    use scryer_transcode_command::{
        PassKind, PassSpec, Source,
        menu_text::{
            MAX_MENU_FRAME_MS, MAX_MENU_FRAMES, MAX_MENU_PICTURES, MenuArea, MenuFrame, MenuText,
            Reel, Rgba,
        },
    };
    use scryer_transcode_menu::Picture;

    use super::super::early_menu::EarlyClips;
    use super::super::folder;
    use super::super::menu::OpticalMenuRect;
    use super::super::menu::{OpticalMenuButtonState, picture_file_name};
    use super::super::preview_availability::ArrivedFiles;
    use super::super::previews::{OpticalPreviewStart, background_clip, empty_spec, is_dvd};
    use super::super::titles::disc_files;
    use super::*;
    use crate::transcoding::jobs::{SourceExtent, TranscodeSource};

    /// The most pixel bytes of pictures held at once to make a reel; a
    /// picture past it is not read.
    const MAX_PICTURE_BYTES: usize = 64 << 20;

    /// The picture of a button that is read: its normal one, else the first
    /// state it has one in.
    fn picture_of(menu: &OpticalDiscMenu, at: OpticalMenuButtonRef) -> Option<(String, usize)> {
        OpticalMenuButtonState::ALL
            .into_iter()
            .find_map(|state| menu.picture(at.page, Some(at.button), state))
            .map(|picture| {
                (
                    picture_file_name(picture.page, picture.button, picture.state),
                    usize::from(picture.at.width) * usize::from(picture.at.height) * 4,
                )
            })
    }

    /// Why a menu's text is not given to a worker now.
    #[derive(Debug)]
    pub(super) enum NotGiven {
        /// The clip of a page has not arrived yet.
        ClipNotHere,
        /// Every worker here reads pictures alone, and no button has one.
        NoWorkerReadsIt,
        /// The import's folder could not be read or written, with its code.
        Folder(refusal::OpticalReason),
    }

    impl From<refusal::OpticalReason> for NotGiven {
        fn from(reason: refusal::OpticalReason) -> Self {
            Self::Folder(reason)
        }
    }

    /// The page frames a pass reads, with the clips they are in.
    #[derive(Default)]
    struct Frames {
        frames: Vec<MenuFrame>,
        /// The buttons of each frame's areas.
        readings: Vec<Vec<Vec<ReadOf>>>,
        /// The clips, each once, as they are now.
        clips: Vec<SourceExtent>,
        /// The same once the disc is in its folder, when they are files of
        /// a read that still runs.
        once_read: Vec<SourceExtent>,
    }

    impl Frames {
        fn count(&self) -> usize {
            self.readings.iter().map(Vec::len).sum()
        }
    }

    /// Where the clips the pages are drawn over can be read now.
    enum ClipsHere<'a> {
        /// In the disc folder.
        Read,
        /// Among the files of a running read, or those fetched ahead of it.
        OnTheWay(&'a ArrivedFiles, Option<EarlyClips>),
    }

    /// The frames of the pages with a button of `leading` whose words are
    /// painted into them, at most `room` areas. Refused while a clip is not
    /// here yet; a page whose clip the disc does not list has no frame.
    fn frames_blocking(
        scratch: &Path,
        id: &str,
        menu: &OpticalDiscMenu,
        leading: &BTreeSet<(u32, u32)>,
        arrived: Option<&ArrivedFiles>,
        room: usize,
    ) -> Result<Frames, NotGiven> {
        let mut found = Frames::default();
        let listing = folder::read_listing_blocking(scratch, id)?;
        let tree =
            folder::tree_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let (files, dvd) = (disc_files(&listing), is_dvd(&listing));
        let here = match arrived {
            None => ClipsHere::Read,
            Some(arrived) => ClipsHere::OnTheWay(arrived, EarlyClips::of_blocking(scratch, id)),
        };
        for page in &menu.pages {
            let Some(background) = &page.background else {
                continue;
            };
            // Areas several buttons share are read once.
            let mut areas: Vec<(OpticalMenuRect, Vec<ReadOf>)> = Vec::new();
            for button in &page.buttons {
                if !leading.contains(&(page.number, button.number)) {
                    continue;
                }
                let at = OpticalMenuButtonRef {
                    page: page.number,
                    button: button.number,
                };
                for (place, painted) in button.painted.iter().enumerate() {
                    let of = ReadOf::Painted(at, place);
                    match areas.iter_mut().find(|(area, _)| *area == painted.at) {
                        Some((_, whose)) => whose.push(of),
                        None => areas.push((painted.at, vec![of])),
                    }
                }
            }
            areas.truncate(room.saturating_sub(found.count()));
            let time_ms = (background.time_seconds.max(0.0) * 1e3) as u32;
            if areas.is_empty()
                || found.frames.len() == MAX_MENU_FRAMES
                || time_ms > MAX_MENU_FRAME_MS
            {
                continue;
            }
            let Some((played, source)) = background_clip(&files, &tree, dvd, background) else {
                continue;
            };
            let (clip, once_read) = match &here {
                ClipsHere::Read => (played.clone(), played),
                ClipsHere::OnTheWay(arrived, early) => {
                    let source = TranscodeSource::Extents(vec![played.clone()]);
                    let arrived = match arrived.source(&source, &tree) {
                        Some(TranscodeSource::Extents(mut clips)) => clips.pop(),
                        _ => None,
                    };
                    match arrived {
                        Some(clip) => (clip, played),
                        // The read moves none of those fetched ahead of it.
                        None => {
                            let clip = early
                                .as_ref()
                                .and_then(|early| early.extent(&played, &tree))
                                .ok_or(NotGiven::ClipNotHere)?;
                            (clip.clone(), clip)
                        }
                    }
                }
            };
            // Pages often share a clip.
            let mut at = 0_u64;
            let mut held = false;
            for before in &found.clips {
                if *before == clip {
                    held = true;
                    break;
                }
                at = at.saturating_add(before.length);
            }
            if !held {
                found.once_read.push(once_read);
                found.clips.push(clip);
            }
            let (rects, whose): (Vec<_>, Vec<_>) = areas.into_iter().unzip();
            found.frames.push(MenuFrame {
                at,
                source,
                time_ms,
                width: page.width,
                height: page.height,
                areas: rects
                    .into_iter()
                    .map(|area| MenuArea {
                        x: area.x,
                        y: area.y,
                        width: area.width,
                        height: area.height,
                    })
                    .collect(),
            });
            found.readings.push(whose);
        }
        Ok(found)
    }

    /// What a worker is given to read a menu's text.
    pub(super) struct Prepared {
        pub(super) job: MenuTextJob,
        pub(super) start: OpticalPreviewStart,
        /// Its source once the disc is in its folder, when it is made from
        /// files of a read that still runs.
        pub(super) once_read: Option<TranscodeSource>,
    }

    /// Write the reel of the buttons of `menu` that lead to a disc title and
    /// show words, find the frames the others' are painted into, and make
    /// the job that reads both. `arrived` is what is here of a disc that is
    /// not here whole. `None` when there is nothing to read.
    pub(super) fn prepare_blocking(
        scratch: &Path,
        id: &str,
        job_id: &str,
        menu: &OpticalDiscMenu,
        arrived: Option<&ArrivedFiles>,
        reads_frames: bool,
    ) -> Result<Option<Prepared>, NotGiven> {
        let menus = menu_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let path = reel_path(scratch, id, job_id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let disk = Disk::process();
        let leading: BTreeSet<(u32, u32)> = menu
            .titles
            .iter()
            .flat_map(|title| &title.buttons)
            .map(|at| (at.page, at.button))
            .collect();
        let is_painted = |page: u32, button: u32| {
            menu.pages
                .get(page as usize)
                .and_then(|page| page.buttons.get(button as usize))
                .is_some_and(|button| !button.painted.is_empty())
        };
        let mut painted = false;
        let mut pictures: Vec<(OpticalMenuButtonRef, Picture)> = Vec::new();
        let mut held = 0_usize;
        for (page, button) in leading.iter().copied() {
            if is_painted(page, button) {
                painted = true;
                continue;
            }
            if pictures.len() == MAX_MENU_PICTURES {
                continue;
            }
            let at = OpticalMenuButtonRef { page, button };
            let Some((name, bytes)) = picture_of(menu, at) else {
                continue;
            };
            if held.saturating_add(bytes) > MAX_PICTURE_BYTES {
                continue;
            }
            // One picture that cannot be read leaves its button without
            // text; the others are read.
            let picture = disk
                .read_blocking(&menus.join(&name))
                .ok()
                .and_then(|png| Picture::from_png(&png).ok());
            let Some(picture) = picture else {
                warn!(optical_import_id = id, file = %name, "could not read a menu picture back");
                continue;
            };
            held = held.saturating_add(picture.rgba.len());
            pictures.push((at, picture));
        }
        let reel = Reel::of(pictures.iter().map(|(_, picture)| Rgba {
            width: usize::from(picture.width),
            height: usize::from(picture.height),
            pixels: &picture.rgba,
        }));
        let mut readings: Vec<Vec<ReadOf>> = reel
            .iter()
            .flat_map(|reel| &reel.frames)
            .filter_map(|index| Some(vec![ReadOf::Picture(pictures.get(*index)?.0)]))
            .collect();
        drop(pictures);
        let frames = if !painted {
            Frames::default()
        } else if reads_frames {
            let room = MAX_MENU_PICTURES.saturating_sub(readings.len());
            frames_blocking(scratch, id, menu, &leading, arrived, room)?
        } else if readings.is_empty() {
            // Nothing the connected workers read; one may come that does.
            return Err(NotGiven::NoWorkerReadsIt);
        } else {
            Frames::default()
        };
        readings.extend(frames.readings.into_iter().flatten());
        if readings.is_empty() {
            return Ok(None);
        }
        let language = language_of(
            menu,
            readings
                .iter()
                .flatten()
                .map(|(ReadOf::Picture(at) | ReadOf::Painted(at, _))| *at),
        );
        let pictures = reel.as_ref().map_or(0, |reel| reel.frames.len() as u16);
        let reel = reel
            .map(|reel| {
                let size = reel.data.len() as u64;
                disk.write_durable_blocking(&path, &reel.data, Replace::Allowed, Access::OwnerOnly)
                    .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
                Ok::<_, refusal::OpticalReason>(SourceExtent {
                    path: path.clone(),
                    offset: 0,
                    length: size,
                })
            })
            .transpose()?;
        // The reel ends the source.
        let source_of = |clips: &[SourceExtent]| match (clips, &reel) {
            ([], Some(reel)) => TranscodeSource::File {
                path: reel.path.clone(),
                size: reel.length,
            },
            (clips, reel) => TranscodeSource::Extents(clips.iter().chain(reel).cloned().collect()),
        };
        let reel_at = match &reel {
            Some(_) => frames.clips.iter().map(|clip| clip.length).sum(),
            None => 0,
        };
        let start = OpticalPreviewStart {
            job_id: job_id.to_owned(),
            source: source_of(&frames.clips),
            spec: PassSpec {
                kind: PassKind::MenuText,
                menu_text: Some(MenuText {
                    pictures,
                    reel_at,
                    language,
                    frames: frames.frames,
                }),
                ..empty_spec(Source {
                    format: Reel::FORMAT,
                    seek_cs: 0,
                    probe: None,
                    video_codec: None,
                })
            },
            output_budget: 0,
        };
        Ok(Some(Prepared {
            once_read: (frames.clips != frames.once_read).then(|| source_of(&frames.once_read)),
            start,
            job: MenuTextJob {
                readings,
                frames: !frames.clips.is_empty(),
                drawn: (menu.language.clone(), menu.read_hash.clone()),
            },
        }))
    }
}

/// What the kept menu alone says of its text; `None` when it is to be read.
fn status_of(menu: Option<&OpticalDiscMenu>) -> Option<OpticalMenuTextStatus> {
    let Some(menu) = menu else {
        return Some(OpticalMenuTextStatus::NotReady);
    };
    match menu.status {
        OpticalMenuStatus::NotReady => return Some(OpticalMenuTextStatus::NotReady),
        OpticalMenuStatus::Java | OpticalMenuStatus::None | OpticalMenuStatus::Unreadable => {
            return Some(OpticalMenuTextStatus::NoMenu);
        }
        OpticalMenuStatus::Available => {}
    }
    match menu.text {
        Some(OpticalMenuTextRead::Read) => Some(OpticalMenuTextStatus::Read),
        Some(OpticalMenuTextRead::Failed) => Some(OpticalMenuTextStatus::Failed),
        None if menu.titles.is_empty() => Some(OpticalMenuTextStatus::NoMenu),
        None => None,
    }
}

impl AppUseCase {
    /// Where the text of the import `id`'s menu stands, with the kept menu.
    /// A menu whose text was not read yet is given to a worker now; nothing
    /// waits for it. Before a menu is kept, a disc whose navigation files say
    /// it has none, or a Java one, has no text to wait for.
    pub(crate) async fn optical_menu_text(
        &self,
        id: &str,
    ) -> (OpticalMenuTextStatus, Option<Arc<OpticalDiscMenu>>) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return (OpticalMenuTextStatus::Unavailable, None);
        };
        let state = self.optical_previews_state();
        let (held, folder, owned) = (state.clone(), scratch.clone(), id.to_owned());
        let (menu, known) = tokio::task::spawn_blocking(move || {
            let menu = cached_menu_blocking(&held, &folder, &owned).ok().flatten();
            // Read once for an import and then held.
            let known = match &menu {
                Some(_) => None,
                None => menu_before_read_blocking(&held, &folder, &owned).ok(),
            };
            (menu, known)
        })
        .await
        .unwrap_or_default();
        if let Some(status) = status_of(menu.as_deref().or(known.as_ref())) {
            return (status, menu);
        }
        if state.menu_text_is_open(id) {
            return (OpticalMenuTextStatus::Reading, menu);
        }
        let connections = &self.services.config.transcode_worker_connections;
        if self.ensure_transcoding_allowed().is_err() || connections.menu_text_workers().is_empty()
        {
            return (OpticalMenuTextStatus::Unavailable, menu);
        }
        let status = self.start_optical_menu_text(id, &scratch).await;
        (status, menu)
    }

    /// Give the text of the import's menu to a worker, under the import's
    /// folder lock and only while the import is open.
    #[cfg(feature = "runtime-media-analysis")]
    async fn start_optical_menu_text(&self, id: &str, scratch: &Path) -> OpticalMenuTextStatus {
        let state = self.optical_previews_state();
        let folder_lock = state.folders.lock(id).await;
        let row = match self.optical_import_under_lock(id).await {
            Ok(row) if super::menu::ensure_not_ended(&row).is_ok() => row,
            _ => return OpticalMenuTextStatus::NotReady,
        };
        // Another caller may have started it while this one waited.
        if state.menu_text_is_open(id) {
            return OpticalMenuTextStatus::Reading;
        }
        // The files here so far, while the disc is not here whole.
        let arrived = if row.disc_is_here() {
            None
        } else {
            match self.optical_files_arrived(&row, scratch).await {
                Ok(arrived) => Some(arrived),
                Err(_) => return OpticalMenuTextStatus::NotReady,
            }
        };
        let connections = &self.services.config.transcode_worker_connections;
        let reads_frames = !connections.menu_frame_workers().is_empty();
        let (held, folder, owned) = (state.clone(), scratch.to_path_buf(), id.to_owned());
        let started = tokio::task::spawn_blocking(move || {
            let started = start_blocking(&held, &folder, &owned, arrived.as_ref(), reads_frames);
            drop(folder_lock);
            started
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete));
        match started {
            Ok(OpticalMenuTextStatus::Reading) => {
                // The dispatcher wakes again by its deadline.
                self.transcode_queue().ring();
                self.dispatch_optical_previews().await;
                OpticalMenuTextStatus::Reading
            }
            Ok(status) => status,
            Err(reason) => {
                warn!(
                    optical_import_id = id,
                    reason = reason.code(),
                    "could not have a menu's text read"
                );
                OpticalMenuTextStatus::Unavailable
            }
        }
    }

    #[cfg(not(feature = "runtime-media-analysis"))]
    async fn start_optical_menu_text(&self, _: &str, _: &Path) -> OpticalMenuTextStatus {
        OpticalMenuTextStatus::Unavailable
    }
}

/// Hold the job that reads the text of the import's menu. A menu with
/// nothing to read, on its buttons or behind them, is read as it stands.
#[cfg(feature = "runtime-media-analysis")]
fn start_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    arrived: Option<&super::preview_availability::ArrivedFiles>,
    reads_frames: bool,
) -> Result<OpticalMenuTextStatus, refusal::OpticalReason> {
    let kept = cached_menu_blocking(previews, scratch, id)?;
    if let Some(status) = status_of(kept.as_deref()) {
        return Ok(status);
    }
    let Some(menu) = kept else {
        return Ok(OpticalMenuTextStatus::NotReady);
    };
    let job_id = format!(
        "{}{}",
        super::previews::PREVIEW_JOB_PREFIX,
        uuid::Uuid::new_v4()
    );
    let prepared =
        match prepare::prepare_blocking(scratch, id, &job_id, &menu, arrived, reads_frames) {
            Ok(prepared) => prepared,
            Err(prepare::NotGiven::ClipNotHere) => return Ok(OpticalMenuTextStatus::NotReady),
            Err(prepare::NotGiven::NoWorkerReadsIt) => {
                return Ok(OpticalMenuTextStatus::Unavailable);
            }
            Err(prepare::NotGiven::Folder(reason)) => return Err(reason),
        };
    let Some(prepared) = prepared else {
        let mut menu = OpticalDiscMenu::clone(&menu);
        menu.text = Some(OpticalMenuTextRead::Read);
        write_index_blocking(previews, scratch, id, menu)?;
        return Ok(OpticalMenuTextStatus::Read);
    };
    if previews.hold_menu_text(id, prepared.job, prepared.start, prepared.once_read) {
        return Ok(OpticalMenuTextStatus::Reading);
    }
    remove_reel_blocking(scratch, id, &job_id);
    Ok(OpticalMenuTextStatus::Unavailable)
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "menu_text_tests.rs"]
pub(super) mod tests;
