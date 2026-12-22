//! The text of a disc menu's buttons, read by a worker from the pictures
//! Scryer drew of them, for suggesting which episode a button plays.
//!
//! The pictures of the buttons that lead to a disc title go to a worker
//! that reads menu text as one file, a reel of grey frames in the import's
//! `previews/menu/`, over the resource previews hold. What it read is kept
//! with those buttons in `menu.json`, so it goes with the pictures it was
//! read from: when the menu is drawn in another language, and with the
//! import's folder. The reel is removed as the pass ends.
//!
//! A menu is read once: as it is drawn, or when suggestions are asked for
//! and it was not. With no worker that reads menu text connected, or when
//! one goes away, nothing is kept and the next ask tries again. A pass the
//! worker ends without the text is kept as failed.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_disk::{Disk, Remove};
use scryer_transcode_command::menu_text::{MenuLanguage, PictureText};
use tracing::warn;

use super::menu::{
    OpticalDiscMenu, OpticalMenuButtonRef, OpticalMenuStatus, OpticalMenuTextRead,
    cached_menu_blocking, menu_folder, write_index_blocking,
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
    /// No connected worker reads menu text; the next ask tries again.
    Unavailable,
    /// A worker reads it, or it waits for one.
    Reading,
    /// It was read.
    Read,
    /// The worker could not read it.
    Failed,
}

/// What a menu text pass reads: the buttons whose pictures its frames are.
#[derive(Clone, Debug)]
pub(super) struct MenuTextJob {
    /// The button of each frame, in order.
    buttons: Vec<OpticalMenuButtonRef>,
    /// The language the menu was drawn in: a menu drawn again since is
    /// another one.
    drawn_in: Option<String>,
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

/// Keep `texts`, one per frame of `job`, with the import's kept menu;
/// `None`, or another number of them, keeps that the reading failed. A menu
/// drawn in another language since keeps nothing.
pub(super) fn keep_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    job: &MenuTextJob,
    texts: Option<Vec<PictureText>>,
) -> Result<(), &'static str> {
    let Some(kept) = cached_menu_blocking(previews, scratch, id)? else {
        return Ok(());
    };
    if kept.language != job.drawn_in || kept.text.is_some() {
        return Ok(());
    }
    let mut menu = OpticalDiscMenu::clone(&kept);
    menu.text = Some(OpticalMenuTextRead::Failed);
    if let Some(texts) = texts.filter(|texts| texts.len() == job.buttons.len()) {
        menu.text = Some(OpticalMenuTextRead::Read);
        for (at, text) in job.buttons.iter().zip(texts) {
            let button = menu
                .pages
                .get_mut(at.page as usize)
                .and_then(|page| page.buttons.get_mut(at.button as usize));
            if let Some(button) = button {
                button.text = match text {
                    text @ PictureText::Read { .. } if !text.within() => None,
                    PictureText::Read { text } => Some(text),
                    PictureText::Empty | PictureText::Failed | PictureText::Unknown => None,
                };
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
                .is_some_and(|button| button.text.is_some())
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
        menu_text::{MAX_MENU_PICTURES, Reel, Rgba},
    };
    use scryer_transcode_menu::Picture;

    use super::super::menu::{OpticalMenuButtonState, picture_file_name};
    use super::super::previews::{OpticalPreviewStart, empty_spec};
    use super::*;
    use crate::transcoding::jobs::TranscodeSource;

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

    /// Write the reel of the buttons of `menu` that lead to a disc title,
    /// and the job that reads it. `None` when none of them has a picture
    /// that shows anything.
    pub(super) fn prepare_blocking(
        scratch: &Path,
        id: &str,
        job_id: &str,
        menu: &OpticalDiscMenu,
    ) -> Result<Option<(MenuTextJob, OpticalPreviewStart)>, &'static str> {
        let menus = menu_folder(scratch, id).ok_or(refusal::IMPORT_NOT_FOUND)?;
        let path = reel_path(scratch, id, job_id).ok_or(refusal::IMPORT_NOT_FOUND)?;
        let disk = Disk::process();
        let leading: BTreeSet<(u32, u32)> = menu
            .titles
            .iter()
            .flat_map(|title| &title.buttons)
            .map(|at| (at.page, at.button))
            .collect();
        let mut pictures: Vec<(OpticalMenuButtonRef, Picture)> = Vec::new();
        let mut held = 0_usize;
        for (page, button) in leading {
            if pictures.len() == MAX_MENU_PICTURES {
                break;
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
        let Some(reel) = Reel::of(pictures.iter().map(|(_, picture)| Rgba {
            width: usize::from(picture.width),
            height: usize::from(picture.height),
            pixels: &picture.rgba,
        })) else {
            return Ok(None);
        };
        let buttons: Vec<OpticalMenuButtonRef> = reel
            .frames
            .iter()
            .filter_map(|index| pictures.get(*index).map(|(at, _)| *at))
            .collect();
        drop(pictures);
        disk.write_durable_blocking(&path, &reel.data, Replace::Allowed, Access::OwnerOnly)
            .map_err(|_| refusal::READ_INCOMPLETE)?;
        let start = OpticalPreviewStart {
            job_id: job_id.to_owned(),
            source: TranscodeSource::File {
                path,
                size: reel.data.len() as u64,
            },
            spec: PassSpec {
                kind: PassKind::MenuText,
                menu_text: Some(reel.menu_text(language_of(menu, buttons.iter().copied()))),
                ..empty_spec(Source {
                    format: Reel::FORMAT,
                    seek_cs: 0,
                    probe: None,
                    video_codec: None,
                })
            },
            output_budget: 0,
        };
        Ok(Some((
            MenuTextJob {
                buttons,
                drawn_in: menu.language.clone(),
            },
            start,
        )))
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
    /// waits for it.
    pub(crate) async fn optical_menu_text(
        &self,
        id: &str,
    ) -> (OpticalMenuTextStatus, Option<Arc<OpticalDiscMenu>>) {
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return (OpticalMenuTextStatus::Unavailable, None);
        };
        let state = self.optical_previews_state();
        let (held, folder, owned) = (state.clone(), scratch.clone(), id.to_owned());
        let menu =
            tokio::task::spawn_blocking(move || cached_menu_blocking(&held, &folder, &owned))
                .await
                .unwrap_or(Err(refusal::READ_INCOMPLETE))
                .ok()
                .flatten();
        if let Some(status) = status_of(menu.as_deref()) {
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
        let open = self
            .optical_import_under_lock(id)
            .await
            .and_then(|row| super::menu::ensure_not_ended(&row));
        if open.is_err() {
            return OpticalMenuTextStatus::NotReady;
        }
        // Another caller may have started it while this one waited.
        if state.menu_text_is_open(id) {
            return OpticalMenuTextStatus::Reading;
        }
        let (held, folder, owned) = (state.clone(), scratch.to_path_buf(), id.to_owned());
        let started = tokio::task::spawn_blocking(move || {
            let started = start_blocking(&held, &folder, &owned);
            drop(folder_lock);
            started
        })
        .await
        .unwrap_or(Err(refusal::READ_INCOMPLETE));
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
                    reason, "could not have a menu's text read"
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

/// Write the pictures of the import's menu and hold the job that reads
/// them. A menu whose buttons show nothing is read as it stands.
#[cfg(feature = "runtime-media-analysis")]
fn start_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
) -> Result<OpticalMenuTextStatus, &'static str> {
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
    let Some((job, start)) = prepare::prepare_blocking(scratch, id, &job_id, &menu)? else {
        let mut menu = OpticalDiscMenu::clone(&menu);
        menu.text = Some(OpticalMenuTextRead::Read);
        write_index_blocking(previews, scratch, id, menu)?;
        return Ok(OpticalMenuTextStatus::Read);
    };
    if previews.hold_menu_text(id, job, start) {
        return Ok(OpticalMenuTextStatus::Reading);
    }
    remove_reel_blocking(scratch, id, &job_id);
    Ok(OpticalMenuTextStatus::Unavailable)
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "menu_text_tests.rs"]
pub(super) mod tests;
