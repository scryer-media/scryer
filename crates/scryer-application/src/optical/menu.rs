//! An optical import's disc menu, read once from its assembled folder and
//! kept in its `previews/menu/` folder: the pages with their buttons and
//! targets as one index file, and each picture as a PNG.
//!
//! Every name in `previews/menu/` is one Scryer builds from a page number,
//! a button number and a state. The cache goes with the import's folder.
//! The menu is drawn on a task of its own as the read ends, and again when
//! the metadata language changes; a request that finds it not drawn waits
//! for that task, never drawing on its own. While the disc arrives it is
//! drawn as soon as every file it shows is here, or before its read from
//! clips a worker fetched ahead of it. The kept menu says which it was; one
//! not drawn from the whole read is read again as the read ends, and drawn
//! again only when it differs. Before any of these, whether
//! the disc runs a Java menu or has none is answered from the stored
//! navigation files alone, read once.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::menu_java::{OpticalJavaMenu, java_picture_file_name};
use super::menu_painted::OpticalPaintedWords;
use super::menu_targets::ResolvedMenuTarget;
use super::previews::OpticalPreviews;
use super::{folder, refusal};
#[cfg(feature = "runtime-media-analysis")]
use crate::transcoding::jobs::OpticalRead;
use crate::transcoding::jobs::TranscodeJob;
use crate::{AppError, AppResult, AppUseCase, User};

/// The previews of an import, in its folder.
pub const PREVIEWS_FOLDER: &str = "previews";
/// The menu's pictures and index, in `previews/`.
pub const MENU_FOLDER: &str = "menu";
/// The menu's index, in `previews/menu/`, written after every picture.
pub const MENU_INDEX_FILE: &str = "menu.json";
/// The most the pictures of one menu may hold on disk together. A menu
/// past it is unreadable.
pub const MENU_CACHE_BYTES: u64 = 256 << 20;

/// What Scryer knows of an import's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuStatus {
    /// The menu was read; its pages are listed.
    Available,
    /// The disc runs a Java menu: it has no pages here, and what running it
    /// found is in [`OpticalDiscMenu::java`].
    Java,
    /// The disc has no menu.
    None,
    /// The menu could not be read or drawn within its bounds.
    Unreadable,
    /// The disc's files have not all arrived yet.
    NotReady,
}

/// What a kept menu was drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuOrigin {
    /// The menu's clips, fetched ahead of the disc's read.
    LibraryFetch,
    /// The read's own files, before it ended.
    PartialRead,
    /// The whole read.
    FullRead,
}

/// A button's state, as its pictures are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuButtonState {
    Normal,
    Selected,
    Activated,
}

impl OpticalMenuButtonState {
    pub const ALL: [Self; 3] = [Self::Normal, Self::Selected, Self::Activated];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Selected => "selected",
            Self::Activated => "activated",
        }
    }
}

/// A rectangle on a page, in the page's pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuRect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// One picture of the menu and where it is drawn on its page. `page`,
/// `button` and `state` name it to [`AppUseCase::optical_menu_picture`];
/// `button` is `None` for the page's composite.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuPicture {
    pub page: u32,
    pub button: Option<u32>,
    pub state: OpticalMenuButtonState,
    pub at: OpticalMenuRect,
}

/// The frame a page is drawn over: a clip of the disc at a time in it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpticalMenuBackground {
    /// The clip's path in the disc folder.
    pub clip: String,
    /// Seconds into the clip of the frame shown: one where the menu's
    /// artwork has settled, not the fade it opens with.
    pub time_seconds: f64,
}

/// What the disc's menu calls a target, as it reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuTargetKind {
    Playlist,
    Title,
    Page,
    Object,
    Chapter,
    Menu,
}

/// One target of a button: what the menu names, and what it resolves to.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuTarget {
    pub kind: OpticalMenuTargetKind,
    pub number: Option<u32>,
    pub chapter: Option<u32>,
    pub title_set: Option<u8>,
    pub audio: Option<u16>,
    pub subtitle: Option<u16>,
    pub computed: bool,
    /// Blu-ray: the playlists of the run this target starts, in the order
    /// the disc plays them; empty when it plays one.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub run: Vec<u32>,
    pub resolved: ResolvedMenuTarget,
}

/// One button of a page.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpticalMenuButton {
    /// The button's number in its page's buttons, from 0.
    pub number: u32,
    /// The disc's id for the button.
    pub id: u16,
    /// Whether the button acts as soon as it is selected (Blu-ray).
    pub auto_action: bool,
    /// Its hot zone.
    pub rect: OpticalMenuRect,
    /// Its pictures, one per state it has one in.
    pub pictures: Vec<OpticalMenuPicture>,
    pub targets: Vec<OpticalMenuTarget>,
    /// What a worker read of its picture; `None` when nothing was read, or
    /// not yet, as the menu's [`OpticalDiscMenu::text`] says. Read off an
    /// untrusted disc and bounded: only ever compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// For a button whose picture shows no words, on a page drawn over a
    /// frame: where in that frame they may be, and what a worker read
    /// there, as `text` is.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub painted: Vec<OpticalPaintedWords>,
}

/// One page of the menu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpticalMenuPage {
    /// The page's number in the menu's pages, from 0.
    pub number: u32,
    /// The disc's id for the page.
    pub id: u8,
    /// Blu-ray: the playlist whose graphics carry the page, and the index
    /// titles found to play it (0 the top menu, 65535 first play).
    pub playlist: Option<u32>,
    pub menu_titles: Vec<u32>,
    /// Whether the page only passes on to another: it has buttons and every
    /// one acts as soon as it is selected. It is never shown for a choice.
    pub passes_on: bool,
    pub width: u16,
    pub height: u16,
    /// `None` when the disc names no clip.
    pub background: Option<OpticalMenuBackground>,
    /// Every button drawn at page size over a transparent page, one per
    /// state.
    pub composites: Vec<OpticalMenuPicture>,
    pub buttons: Vec<OpticalMenuButton>,
    /// The language the disc gives the page, a two-letter code; `None` when
    /// it gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
}

/// A button, by its page's number and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuButtonRef {
    pub page: u32,
    pub button: u32,
}

/// How the reading of a menu's button pictures ended. What was read is with
/// each button, in the same index as the pictures it was read from: it goes
/// with them, when the menu is drawn again or the import's folder goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuTextRead {
    /// They were read; a button without text had none that could be read.
    Read,
    /// The worker's pass failed; it is not asked for again.
    Failed,
}

/// The buttons that lead to one disc title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuTitleButtons {
    pub title_id: String,
    pub buttons: Vec<OpticalMenuButtonRef>,
}

/// The buttons that lead to each title on its own, by title id; a play all
/// stands for none of its titles.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn title_buttons(pages: &[OpticalMenuPage]) -> Vec<OpticalMenuTitleButtons> {
    let mut titles: BTreeMap<&str, Vec<OpticalMenuButtonRef>> = BTreeMap::new();
    for page in pages {
        for button in &page.buttons {
            for target in &button.targets {
                let ResolvedMenuTarget::Titles {
                    title_ids,
                    play_all: false,
                    ..
                } = &target.resolved
                else {
                    continue;
                };
                for title in title_ids {
                    let leading = titles.entry(title.as_str()).or_default();
                    let at = OpticalMenuButtonRef {
                        page: page.number,
                        button: button.number,
                    };
                    // One button's targets come one after another.
                    if leading.last() != Some(&at) {
                        leading.push(at);
                    }
                }
            }
        }
    }
    titles
        .into_iter()
        .map(|(title_id, buttons)| OpticalMenuTitleButtons {
            title_id: title_id.to_owned(),
            buttons,
        })
        .collect()
}

/// An import's menu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpticalDiscMenu {
    pub status: OpticalMenuStatus,
    pub pages: Vec<OpticalMenuPage>,
    /// For each disc title a button leads to, those buttons, by title id.
    pub titles: Vec<OpticalMenuTitleButtons>,
    /// The menu language, a two-letter code, it was read and drawn in; the
    /// menu is drawn again when the metadata language changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// How reading its buttons' text ended; `None` while it has not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<OpticalMenuTextRead>,
    /// What it was drawn from; `None` when nothing was drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<OpticalMenuOrigin>,
    /// The BLAKE3 of the menu as the disc reader read it, in hex: a menu read
    /// again is drawn again only when it differs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_hash: Option<String>,
    /// What running the disc's Java menu found; `None` while it has not been
    /// run, and on every other disc.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub java: Option<OpticalJavaMenu>,
}

impl OpticalDiscMenu {
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(super) fn of(status: OpticalMenuStatus) -> Self {
        Self {
            status,
            pages: Vec::new(),
            titles: Vec::new(),
            language: None,
            text: None,
            origin: None,
            read_hash: None,
            java: None,
        }
    }

    /// Whether nothing is left to draw once the read ended: it was drawn in
    /// `language` from the whole read.
    fn is_final(&self, language: Option<&str>) -> bool {
        self.language.as_deref() == language && self.origin == Some(OpticalMenuOrigin::FullRead)
    }

    /// Every picture's file name in `previews/menu/`.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    fn picture_names(&self) -> Vec<String> {
        self.pages
            .iter()
            .flat_map(|page| {
                page.composites
                    .iter()
                    .chain(page.buttons.iter().flat_map(|button| &button.pictures))
            })
            .map(|picture| picture_file_name(picture.page, picture.button, picture.state))
            .chain(
                self.java
                    .iter()
                    .flat_map(|java| &java.items)
                    .filter(|item| item.picture.is_some())
                    .map(|item| java_picture_file_name(item.playlist)),
            )
            .collect()
    }

    /// The picture `page`, `button` and `state` name, when the menu has it.
    pub fn picture(
        &self,
        page: u32,
        button: Option<u32>,
        state: OpticalMenuButtonState,
    ) -> Option<&OpticalMenuPicture> {
        let page = self.pages.get(page as usize)?;
        let pictures = match button {
            None => &page.composites,
            Some(button) => &page.buttons.get(button as usize)?.pictures,
        };
        pictures.iter().find(|picture| picture.state == state)
    }
}

/// The name of a picture's PNG in `previews/menu/`, built from its numbers.
pub fn picture_file_name(page: u32, button: Option<u32>, state: OpticalMenuButtonState) -> String {
    match button {
        None => format!("p{page}-{}.png", state.as_str()),
        Some(button) => format!("p{page}-b{button}-{}.png", state.as_str()),
    }
}

/// `previews/menu/` of the import `id`; `None` for an id that is not one.
pub fn menu_folder(scratch: &Path, id: &str) -> Option<PathBuf> {
    Some(
        folder::import_folder(scratch, id)?
            .join(PREVIEWS_FOLDER)
            .join(MENU_FOLDER),
    )
}

/// Make `path`, a folder Scryer names in the import's folder, unless it is
/// there already; the import's folder itself must exist.
pub(super) fn ensure_folder_blocking(path: &Path) -> Result<(), refusal::OpticalReason> {
    match scryer_disk::Disk::process().create_dir_as_blocking(
        path,
        scryer_disk::Parents::MustExist,
        scryer_disk::Access::OwnerOnly,
    ) {
        Ok(()) => Ok(()),
        Err(error) if error.reason() == scryer_disk::reason::DISK_DESTINATION_EXISTS => Ok(()),
        Err(_) => Err(refusal::OpticalReason::ReadIncomplete),
    }
}

/// The menu kept for the import, `None` when none is kept yet: held in
/// memory, else read from `menu.json`.
pub fn cached_menu_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
) -> Result<Option<Arc<OpticalDiscMenu>>, refusal::OpticalReason> {
    let index = menu_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ImportNotFound)?
        .join(MENU_INDEX_FILE);
    previews.menus.read_through(id, || {
        match scryer_disk::Disk::process().read_blocking(&index) {
            Ok(bytes) => scryer_codec::json::from_slice(&bytes)
                .map(|menu| Some(Arc::new(menu)))
                .map_err(|_| refusal::OpticalReason::ReadIncomplete),
            Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => Ok(None),
            Err(_) => Err(refusal::OpticalReason::ReadIncomplete),
        }
    })
}

/// Write the import's `menu.json` and hold it in memory. A write that fails
/// leaves nothing held, so the next read goes to the disk.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub(super) fn write_index_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    menu: OpticalDiscMenu,
) -> Result<Arc<OpticalDiscMenu>, refusal::OpticalReason> {
    let index = menu_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ImportNotFound)?
        .join(MENU_INDEX_FILE);
    let encoded =
        scryer_codec::json::to_vec(&menu).map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    let written = scryer_disk::Disk::process().write_durable_blocking(
        &index,
        &encoded,
        scryer_disk::Replace::Allowed,
        scryer_disk::Access::OwnerOnly,
    );
    if written.is_err() {
        previews.menus.forget(id);
        return Err(refusal::OpticalReason::ReadIncomplete);
    }
    let menu = Arc::new(menu);
    previews.menus.put(id, menu.clone());
    Ok(menu)
}

/// The PNG of one picture of the kept menu.
pub fn menu_picture_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    page: u32,
    button: Option<u32>,
    state: OpticalMenuButtonState,
) -> Result<Vec<u8>, refusal::OpticalReason> {
    let menu = cached_menu_blocking(previews, scratch, id)?
        .ok_or(refusal::OpticalReason::MenuPictureNotFound)?;
    menu.picture(page, button, state)
        .ok_or(refusal::OpticalReason::MenuPictureNotFound)?;
    let path = menu_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ImportNotFound)?
        .join(picture_file_name(page, button, state));
    scryer_disk::Disk::process()
        .read_blocking(&path)
        .map_err(|_| refusal::OpticalReason::MenuPictureNotFound)
}

/// Whether the tree's menu is kept, or what the navigation files alone say.
#[cfg(feature = "runtime-media-analysis")]
pub(super) mod reading {
    use super::*;
    use scryer_disk::{Access, Disk, Replace};
    use scryer_media_types::{
        DiscMenu, DiscMenuStatus, DiscMetadata, MenuPage, MenuTarget, MenuTargetKind,
    };
    use scryer_transcode_menu::{ButtonState, RenderedPage};

    use super::super::menu_painted::shows_no_words;
    use super::super::menu_targets::{MenuDisc, resolve_button_targets};
    use super::super::titles;

    fn state_of(state: ButtonState) -> OpticalMenuButtonState {
        match state {
            ButtonState::Normal => OpticalMenuButtonState::Normal,
            ButtonState::Selected => OpticalMenuButtonState::Selected,
            ButtonState::Activated => OpticalMenuButtonState::Activated,
        }
    }

    fn kind_of(kind: MenuTargetKind) -> OpticalMenuTargetKind {
        match kind {
            MenuTargetKind::Playlist => OpticalMenuTargetKind::Playlist,
            MenuTargetKind::Title => OpticalMenuTargetKind::Title,
            MenuTargetKind::Page => OpticalMenuTargetKind::Page,
            MenuTargetKind::Object => OpticalMenuTargetKind::Object,
            MenuTargetKind::Chapter => OpticalMenuTargetKind::Chapter,
            MenuTargetKind::Menu => OpticalMenuTargetKind::Menu,
        }
    }

    fn target_of(
        target: &MenuTarget,
        run: Vec<u32>,
        resolved: ResolvedMenuTarget,
    ) -> OpticalMenuTarget {
        OpticalMenuTarget {
            kind: kind_of(target.kind),
            number: target.number,
            chapter: target.chapter,
            title_set: target.title_set,
            audio: target.audio,
            subtitle: target.subtitle,
            computed: target.computed,
            run,
            resolved,
        }
    }

    /// The most pages that only pass on followed for one target.
    const PASS_ON_DEPTH: usize = 8;

    /// A target that moves to a page that only passes on leads where that
    /// page's buttons all lead, when they agree on one place: an auto page
    /// is never shown for a choice. Followed to [`PASS_ON_DEPTH`] pages; a
    /// page whose buttons disagree, or lead nowhere known, stays the target.
    fn pass_on(pages: &mut [OpticalMenuPage]) {
        let leads: Vec<Option<ResolvedMenuTarget>> = pages
            .iter()
            .map(|page| {
                if !page.passes_on {
                    return None;
                }
                let mut onward = page.buttons.iter().flat_map(|button| &button.targets);
                let first = onward.next()?.resolved.clone();
                (first != ResolvedMenuTarget::Unresolved
                    && onward.all(|target| target.resolved == first))
                .then_some(first)
            })
            .collect();
        let follow = |mut resolved: ResolvedMenuTarget| {
            for _ in 0..PASS_ON_DEPTH {
                let ResolvedMenuTarget::Page { page } = resolved else {
                    break;
                };
                match leads.get(page as usize).cloned().flatten() {
                    Some(onward) => resolved = onward,
                    None => break,
                }
            }
            resolved
        };
        for target in pages
            .iter_mut()
            .flat_map(|page| &mut page.buttons)
            .flat_map(|button| &mut button.targets)
        {
            target.resolved = follow(target.resolved.clone());
        }
    }

    fn passes_on(page: &MenuPage) -> bool {
        !page.buttons.is_empty() && page.buttons.iter().all(|button| button.auto_action)
    }

    /// The language the disc gives a page, as a two-letter code: a DVD's
    /// language unit, or a Blu-ray's own word for the graphics of the
    /// playlist that carries it.
    fn page_language(page: &MenuPage, disc: &DiscMetadata) -> Option<String> {
        if let Some(chain) = &page.program_chain {
            return chain.language.clone();
        }
        let playlist = format!("{:05}", page.playlist?);
        let title = disc.titles.iter().find(|title| title.id == playlist)?;
        let code = title
            .stream_tables
            .iter()
            .flat_map(|table| &table.menus)
            .find_map(|menu| menu.language.as_deref())?;
        crate::media::language::two_letter_language_code(code).map(str::to_owned)
    }

    /// For each index title that plays pages of the menu, the page it
    /// shows: the first of its pages that offers a choice, or its first
    /// page when every one passes on. A pop-up page is a title's own menu,
    /// shown over the title as it plays: its title is not a menu, and a
    /// button that leads to it plays the title.
    fn title_pages(pages: &[MenuPage]) -> Vec<(u32, u32)> {
        let mut shown: Vec<(u32, u32, bool)> = Vec::new();
        for (number, page) in pages.iter().enumerate().filter(|(_, page)| !page.pop_up) {
            let choice = !passes_on(page);
            for title in &page.titles {
                match shown.iter_mut().find(|(known, ..)| known == title) {
                    Some(entry) if !entry.2 && choice => *entry = (*title, number as u32, true),
                    Some(_) => {}
                    None => shown.push((*title, number as u32, choice)),
                }
            }
        }
        shown
            .into_iter()
            .map(|(title, page, _)| (title, page))
            .collect()
    }

    /// What the stored navigation files say of the menu: a Java menu or none
    /// is known from them; anything else waits for the read. `None` while
    /// they cannot be read.
    pub fn navigation_status_blocking(scratch: &Path, id: &str) -> Option<OpticalMenuStatus> {
        let status = titles::with_stored_navigation_blocking(scratch, id, |nav| {
            mediaprobe::read_disc_menu(nav).status
        })
        .ok()?;
        Some(match status {
            DiscMenuStatus::Java => OpticalMenuStatus::Java,
            DiscMenuStatus::None => OpticalMenuStatus::None,
            _ => OpticalMenuStatus::NotReady,
        })
    }

    /// The menu of the import's `tree/`, as the disc reader reads it: a
    /// DVD's pages in the menu language `language`, a two-letter code,
    /// where the disc has it, and from its first language otherwise.
    /// The menu read from the import's `tree/` in `language`, failing with
    /// `OPTICAL_MENU_TIMED_OUT` when `deadline` passes during the read:
    /// from then on each listing and read of the tree fails, so the reader
    /// stops at its next one.
    pub(crate) fn read_tree_menu_until_blocking(
        scratch: &Path,
        id: &str,
        language: Option<&str>,
        deadline: Option<std::time::Instant>,
    ) -> Result<DiscMenu, refusal::OpticalReason> {
        let tree =
            folder::tree_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let mut disc = crate::media::disc_folder::DiscFolderOnDisk::new(Disk::process(), tree);
        if let Some(deadline) = deadline {
            disc = disc.until(deadline);
        }
        let menu = match language {
            Some(language) => mediaprobe::read_disc_menu_in(&mut disc, language),
            None => mediaprobe::read_disc_menu(&mut disc),
        };
        if disc.lapsed() {
            return Err(refusal::OpticalReason::MenuTimedOut);
        }
        Ok(menu)
    }

    /// The menu in `language` from the stream files of the import that are
    /// here so far, as [`read_tree_menu_until_blocking`] reads the whole disc's.
    pub(crate) fn read_arriving_menu_blocking(
        scratch: &Path,
        id: &str,
        streams: titles::StreamsHere<'_>,
        language: Option<&str>,
        deadline: std::time::Instant,
    ) -> Result<titles::ArrivingRead<DiscMenu>, refusal::OpticalReason> {
        titles::with_arriving_disc_blocking(scratch, id, streams, deadline, |disc| match language {
            Some(language) => mediaprobe::read_disc_menu_in(disc, language),
            None => mediaprobe::read_disc_menu(disc),
        })
    }

    /// The disc as its stored navigation files describe it, for resolving
    /// targets; an empty disc when they cannot be read, so every target
    /// stays unresolved.
    pub fn navigation_disc_blocking(scratch: &Path, id: &str) -> DiscMetadata {
        titles::probe_stored_navigation_blocking(scratch, id)
            .map(|(_, disc)| disc)
            .unwrap_or_default()
    }

    /// Draw `menu`, read in `language`, and keep it in the import's
    /// `previews/menu/`: each picture, then the index, which is held in
    /// memory as it is written. Pictures an earlier attempt left are
    /// replaced; those of the menu kept before, and those this attempt
    /// wrote, that the new index does not list are removed by their names.
    /// A page that cannot be drawn, or pictures past [`MENU_CACHE_BYTES`],
    /// keep the menu as unreadable.
    pub fn cache_menu_blocking(
        previews: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        menu: &DiscMenu,
        disc: &DiscMetadata,
        language: Option<&str>,
    ) -> Result<Arc<OpticalDiscMenu>, refusal::OpticalReason> {
        let origin = OpticalMenuOrigin::FullRead;
        cache_menu_until_blocking(previews, scratch, id, menu, disc, language, origin, None)
            .map(|cached| cached.menu)
    }

    /// [`cache_menu_blocking`], stopping with `OPTICAL_MENU_TIMED_OUT` at
    /// the first page that starts past `deadline`. The menu kept before
    /// stays as it was then. When that one was read the same, in the same
    /// language, only `origin` is noted and nothing is drawn. When it
    /// differs, the page backgrounds made for it go with it.
    #[expect(
        clippy::too_many_arguments,
        reason = "one caller path; each names a distinct input of the draw"
    )]
    pub(crate) fn cache_menu_until_blocking(
        previews: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        menu: &DiscMenu,
        disc: &DiscMetadata,
        language: Option<&str>,
        origin: OpticalMenuOrigin,
        deadline: Option<std::time::Instant>,
    ) -> Result<CachedMenu, refusal::OpticalReason> {
        let folder =
            folder::import_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let menus = menu_folder(scratch, id).ok_or(refusal::OpticalReason::ImportNotFound)?;
        let disk = Disk::process();
        ensure_folder_blocking(&folder.join(PREVIEWS_FOLDER))?;
        ensure_folder_blocking(&menus)?;
        let before = cached_menu_blocking(previews, scratch, id).ok().flatten();
        let read_hash = read_hash(menu).ok_or(refusal::OpticalReason::ReadIncomplete)?;
        let same = before
            .as_ref()
            .filter(|before| {
                before.language.as_deref() == language
                    && before.read_hash.as_deref() == Some(read_hash.as_str())
            })
            .map(|before| OpticalDiscMenu::clone(before));
        let drawn = same.is_none();
        let mut stale: Vec<String> = before
            .as_ref()
            .filter(|_| drawn)
            .map(|before| before.picture_names())
            .unwrap_or_default();
        let mut kept = match same {
            Some(same) => same,
            None => match menu.status {
                DiscMenuStatus::Available => {
                    draw_pages(&menus, &menu.pages, disc, &mut stale, deadline)?
                        .unwrap_or_else(|| OpticalDiscMenu::of(OpticalMenuStatus::Unreadable))
                }
                // What running it found stays: that does not depend on how
                // much of the disc was here, nor on the language.
                DiscMenuStatus::Java => OpticalDiscMenu {
                    java: before.as_ref().and_then(|before| before.java.clone()),
                    ..OpticalDiscMenu::of(OpticalMenuStatus::Java)
                },
                DiscMenuStatus::None => OpticalDiscMenu::of(OpticalMenuStatus::None),
                _ => OpticalDiscMenu::of(OpticalMenuStatus::Unreadable),
            },
        };
        kept.language = language.map(str::to_owned);
        kept.origin = Some(origin);
        kept.read_hash = Some(read_hash);
        let kept = write_index_blocking(previews, scratch, id, kept)?;
        let listed: std::collections::HashSet<String> = kept.picture_names().into_iter().collect();
        stale.sort_unstable();
        stale.dedup();
        for name in stale.iter().filter(|name| !listed.contains(*name)) {
            match disk.remove_blocking(&menus.join(name), scryer_disk::Remove::File) {
                Ok(_) => {}
                Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => {}
                Err(error) => {
                    tracing::warn!(optical_import_id = id, file = %name, reason = error.reason(), "could not remove a menu picture no longer listed");
                }
            }
        }
        let replaced = drawn && before.is_some();
        if replaced {
            super::super::previews::drop_backgrounds_blocking(previews, scratch, id);
        }
        Ok(CachedMenu {
            menu: kept,
            drawn,
            replaced,
        })
    }

    /// The BLAKE3 of a menu as it was read, hashed as it is encoded.
    fn read_hash(menu: &DiscMenu) -> Option<String> {
        let mut hasher = std::io::BufWriter::new(blake3::Hasher::new());
        scryer_codec::json::to_writer(&mut hasher, menu).ok()?;
        let hasher = hasher.into_inner().ok()?;
        Some(hasher.finalize().to_hex().to_string())
    }

    /// Each page drawn and written, one page held at a time, adding each
    /// picture's name to `written`. `None` when a page cannot be drawn or
    /// the pictures pass their bound.
    fn draw_pages(
        menus: &Path,
        pages: &[MenuPage],
        disc: &DiscMetadata,
        written_names: &mut Vec<String>,
        deadline: Option<std::time::Instant>,
    ) -> Result<Option<OpticalDiscMenu>, refusal::OpticalReason> {
        let page_ids: Vec<u8> = pages.iter().map(|page| page.id).collect();
        let title_pages = title_pages(pages);
        // A playlist with only a pop-up menu is a title, and counts in a run.
        let menu_playlists: Vec<u32> = pages
            .iter()
            .filter(|page| !page.pop_up)
            .filter_map(|page| page.playlist)
            .collect();
        let metadata = disc;
        let disc = MenuDisc::new(metadata);
        let disk = Disk::process();
        let mut written = 0_u64;
        let mut kept = Vec::with_capacity(pages.len());
        for (number, page) in pages.iter().enumerate() {
            let number = number as u32;
            if deadline.is_some_and(|deadline| std::time::Instant::now() >= deadline) {
                return Err(refusal::OpticalReason::MenuTimedOut);
            }
            let Ok(rendered) = scryer_transcode_menu::render_page(page) else {
                return Ok(None);
            };
            let RenderedPage {
                buttons: drawn,
                composites,
                ..
            } = rendered;
            let mut write = |button: Option<u32>, state: ButtonState, png: &[u8]| {
                written = written.saturating_add(png.len() as u64);
                if written > MENU_CACHE_BYTES {
                    return Ok(false);
                }
                let name = picture_file_name(number, button, state_of(state));
                written_names.push(name.clone());
                disk.write_durable_blocking(
                    &menus.join(name),
                    png,
                    Replace::Allowed,
                    Access::OwnerOnly,
                )
                .map(|_| true)
                .map_err(|_| refusal::OpticalReason::ReadIncomplete)
            };
            let mut page_composites = Vec::with_capacity(composites.len());
            for composite in &composites {
                if !write(None, composite.state, &composite.png)? {
                    return Ok(None);
                }
                page_composites.push(OpticalMenuPicture {
                    page: number,
                    button: None,
                    state: state_of(composite.state),
                    at: OpticalMenuRect {
                        x: 0,
                        y: 0,
                        width: composite.picture.width,
                        height: composite.picture.height,
                    },
                });
            }
            let mut buttons = Vec::with_capacity(page.buttons.len());
            let mut wordless = Vec::with_capacity(page.buttons.len());
            for (index, button) in page.buttons.iter().enumerate() {
                let index = index as u32;
                let mut pictures = Vec::new();
                // A page's buttons have distinct ids; a picture is the first
                // drawn for its button and state.
                for picture in drawn.iter().filter(|picture| picture.id == button.id) {
                    let state = state_of(picture.state);
                    if pictures
                        .iter()
                        .any(|kept: &OpticalMenuPicture| kept.state == state)
                    {
                        continue;
                    }
                    if !write(Some(index), picture.state, &picture.png)? {
                        return Ok(None);
                    }
                    pictures.push(OpticalMenuPicture {
                        page: number,
                        button: Some(index),
                        state,
                        at: OpticalMenuRect {
                            x: picture.x,
                            y: picture.y,
                            width: picture.picture.width,
                            height: picture.picture.height,
                        },
                    });
                }
                // Going by the picture its text would be read from.
                let read = OpticalMenuButtonState::ALL.into_iter().find_map(|state| {
                    drawn
                        .iter()
                        .find(|picture| picture.id == button.id && state_of(picture.state) == state)
                });
                wordless.push(
                    read.is_none_or(|drawn| {
                        shows_no_words(drawn.picture.width, &drawn.picture.rgba)
                    }),
                );
                let targets: Vec<OpticalMenuTarget> = resolve_button_targets(
                    &button.targets,
                    &disc,
                    &page_ids,
                    &title_pages,
                    &menu_playlists,
                )
                .into_iter()
                .map(|(at, run, resolved)| target_of(&button.targets[at], run, resolved))
                .collect();
                buttons.push(OpticalMenuButton {
                    number: index,
                    id: button.id,
                    auto_action: button.auto_action,
                    rect: OpticalMenuRect {
                        x: button.rect.x,
                        y: button.rect.y,
                        width: button.rect.width,
                        height: button.rect.height,
                    },
                    pictures,
                    targets,
                    text: None,
                    painted: Vec::new(),
                });
            }
            let mut page = OpticalMenuPage {
                number,
                id: page.id,
                playlist: page.playlist,
                menu_titles: page.titles.clone(),
                passes_on: passes_on(page),
                width: page.width,
                height: page.height,
                background: (!page.background.clip.is_empty()).then(|| OpticalMenuBackground {
                    clip: page.background.clip.clone(),
                    time_seconds: page.background.frame,
                }),
                composites: page_composites,
                buttons,
                language: page_language(page, metadata),
            };
            page.look_behind(&wordless);
            kept.push(page);
        }
        pass_on(&mut kept);
        Ok(Some(OpticalDiscMenu {
            status: OpticalMenuStatus::Available,
            titles: title_buttons(&kept),
            pages: kept,
            language: None,
            text: None,
            origin: None,
            read_hash: None,
            java: None,
        }))
    }
}

#[cfg(feature = "runtime-media-analysis")]
pub use reading::cache_menu_blocking;

impl AppUseCase {
    /// The import's disc menu, for a caller who may see the import: its
    /// pages, buttons and targets, with the pictures named for
    /// [`Self::optical_menu_picture`]. Drawn once, as the read ends, into
    /// the import's `previews/menu/`, and again when the metadata language
    /// changes. For a series, a button at a chapter of a title that holds
    /// several episodes leads to the part of the title that holds the
    /// chapter, as `optical_disc_titles` lists it. A call that finds it not drawn in the current language
    /// waits for the draw on its own task. While the disc arrives it is drawn
    /// as soon as every file it shows is here. Before that a Java menu or
    /// none is known from the navigation files, read once; anything else
    /// is [`OpticalMenuStatus::NotReady`]. Refused with
    /// `OPTICAL_IMPORT_ENDED` once the import completed, expired or was
    /// cancelled; its folder is read under the folder's lock, after reading
    /// there that the import has not ended.
    pub async fn optical_disc_menu(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<OpticalDiscMenu> {
        let row = self.optical_import(actor, import_id).await?;
        let menu = self.optical_menu_as_kept(&row).await?;
        #[cfg(feature = "runtime-media-analysis")]
        let menu = self.optical_menu_on_pieces(&row, menu).await;
        Ok(menu)
    }

    /// The menu of the import `first` as it is kept, its targets those of
    /// the disc's own titles.
    async fn optical_menu_as_kept(
        &self,
        first: &scryer_domain::OpticalImport,
    ) -> AppResult<OpticalDiscMenu> {
        ensure_not_ended(first)?;
        let scratch = self.optical_menu_scratch()?;
        let previews = self.runtime.imports.optical_previews.clone();
        let failed = |_| {
            AppError::validation_refused(
                refusal::OpticalReason::ReadIncomplete.code(),
                "The menu could not be read.",
            )
        };
        let language = self.optical_menu_language().await;
        let folder_lock = previews.folders.lock(&first.id).await;
        let row = self.optical_import_under_lock(&first.id).await?;
        ensure_not_ended(&row)?;
        let id = row.id.clone();
        if !row.disc_is_here() {
            return tokio::task::spawn_blocking(move || {
                let menu = menu_before_read_blocking(&previews, &scratch, &id);
                drop(folder_lock);
                menu
            })
            .await
            .map_err(failed)?
            .map_err(menu_refusal);
        }
        let kept = tokio::task::spawn_blocking(move || {
            let kept = cached_menu_blocking(&previews, &scratch, &id);
            drop(folder_lock);
            kept
        })
        .await
        .map_err(failed)?
        .map_err(menu_refusal)?;
        if let Some(kept) = kept.filter(|kept| kept.is_final(language)) {
            return Ok(OpticalDiscMenu::clone(&kept));
        }
        // On a task of its own, so a caller that goes away does not end a
        // draw another caller then waits for.
        let (app, id) = (self.clone(), row.id.clone());
        tokio::spawn(async move { app.draw_optical_menu(&id, language).await })
            .await
            .map_err(failed)?
            .map(|menu| OpticalDiscMenu::clone(&menu))
            .map_err(menu_refusal)
    }

    /// The menu language, a two-letter code: a DVD's menu is shown in the
    /// instance's metadata language.
    pub(super) async fn optical_menu_language(&self) -> Option<&'static str> {
        crate::media::language::two_letter_language_code(&self.metadata_language().await)
    }

    /// Draw the menu of the import `id`, whose read just ended, so a
    /// request finds it drawn, and have the text of its buttons read.
    pub(crate) async fn draw_optical_menu_after_read(&self, id: &str) {
        let language = self.optical_menu_language().await;
        if let Err(reason) = self.draw_optical_menu(id, language).await {
            tracing::debug!(
                optical_import_id = id,
                reason = reason.code(),
                "an optical import's menu was not drawn"
            );
            return;
        }
        self.optical_menu_text(id).await;
    }

    /// The menu of the import `id` drawn in `language`: the kept one when
    /// it was, else read and drawn now, under the import's folder lock and
    /// only while the import is open with its read ended. One menu is drawn
    /// at a time in the process, so the memory a page takes is held once;
    /// two callers never draw the same one, and a removal of another
    /// import's folder never waits on a draw. The read of the menu from the
    /// tree and its drawing share one [`MENU_DRAW_DEADLINE`]: past it the
    /// read stops at its next listing or read of the tree, and the drawing
    /// at its next page, with `OPTICAL_MENU_TIMED_OUT`.
    async fn draw_optical_menu(
        &self,
        id: &str,
        language: Option<&'static str>,
    ) -> Result<Arc<OpticalDiscMenu>, refusal::OpticalReason> {
        let scratch = self
            .transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or(refusal::OpticalReason::Disabled)?;
        let previews = self.runtime.imports.optical_previews.clone();
        let folder_lock = previews.folders.lock(id).await;
        let row = self.optical_import_under_lock(id).await.map_err(|error| {
            refusal::OpticalReason::of(&error)
                .filter(|reason| *reason == refusal::OpticalReason::ImportNotFound)
                .unwrap_or(refusal::OpticalReason::ReadIncomplete)
        })?;
        if is_ended(row.state) {
            return Err(refusal::OpticalReason::ImportEnded);
        }
        if !row.disc_is_here() {
            return Err(refusal::OpticalReason::ImportNotReady);
        }
        let drawing = previews.drawing.clone().lock_owned().await;
        let deadline = std::time::Instant::now() + MENU_DRAW_DEADLINE;
        let held = previews.clone();
        let import = id.to_owned();
        let drawn = tokio::task::spawn_blocking(move || {
            let drawn = draw_menu_blocking(&held, &scratch, &import, language, deadline);
            drop(drawing);
            drop(folder_lock);
            drawn
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete))?;
        if drawn.replaced {
            self.end_open_menu_backgrounds(id).await;
        }
        Ok(drawn.menu)
    }

    /// The PNG of one picture of the import's menu, for a caller who may
    /// see the import: page `page`'s composite in `state` when `button` is
    /// `None`, else that button's picture in `state`. Refused with
    /// `OPTICAL_MENU_PICTURE_NOT_FOUND` for numbers the kept menu does not
    /// have, and before the menu is kept.
    pub async fn optical_menu_picture(
        &self,
        actor: &User,
        import_id: &str,
        page: u32,
        button: Option<u32>,
        state: OpticalMenuButtonState,
    ) -> AppResult<Vec<u8>> {
        let row = self.optical_import(actor, import_id).await?;
        let scratch = self.optical_menu_scratch()?;
        let (id, previews) = (row.id, self.runtime.imports.optical_previews.clone());
        tokio::task::spawn_blocking(move || {
            menu_picture_blocking(&previews, &scratch, &id, page, button, state)
        })
        .await
        .map_err(|_| picture_not_found())?
        .map_err(menu_refusal)
    }

    /// The PNG of the item of the import's Java menu that plays the playlist
    /// `playlist`, for a caller who may see the import. Refused with
    /// `OPTICAL_MENU_PICTURE_NOT_FOUND` for a playlist without one.
    pub async fn optical_java_menu_picture(
        &self,
        actor: &User,
        import_id: &str,
        playlist: u32,
    ) -> AppResult<Vec<u8>> {
        let row = self.optical_import(actor, import_id).await?;
        let scratch = self.optical_menu_scratch()?;
        let (id, previews) = (row.id, self.runtime.imports.optical_previews.clone());
        tokio::task::spawn_blocking(move || {
            super::menu_java::java_picture_blocking(&previews, &scratch, &id, playlist)
        })
        .await
        .map_err(|_| picture_not_found())?
        .map_err(menu_refusal)
    }

    /// The import `id` read again under its folder lock, for a caller
    /// already allowed to see it: what closed it shows here.
    pub(crate) async fn optical_import_under_lock(
        &self,
        id: &str,
    ) -> AppResult<scryer_domain::OpticalImport> {
        self.services
            .workflow
            .imports
            .optical_import_summary(id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    refusal::OpticalReason::ImportNotFound.code(),
                    "No optical import has this id.".to_string(),
                )
            })
    }

    fn optical_menu_scratch(&self) -> AppResult<PathBuf> {
        self.transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or_else(|| {
                AppError::validation_refused(
                    refusal::OpticalReason::Disabled.code(),
                    "Optical imports are disabled.",
                )
            })
    }
}

/// The menu of import `id` before its read ends: one kept by an earlier
/// read, else what the stored navigation files say, read once and then
/// held.
pub(super) fn menu_before_read_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
) -> Result<OpticalDiscMenu, refusal::OpticalReason> {
    if let Some(kept) = cached_menu_blocking(previews, scratch, id)? {
        return Ok(OpticalDiscMenu::clone(&kept));
    }
    #[cfg(feature = "runtime-media-analysis")]
    {
        let status = previews
            .navigation
            .read_through(id, || {
                Ok::<_, ()>(reading::navigation_status_blocking(scratch, id))
            })
            .ok()
            .flatten()
            .unwrap_or(OpticalMenuStatus::NotReady);
        Ok(OpticalDiscMenu::of(status))
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        Err(refusal::OpticalReason::Disabled)
    }
}

/// A menu as it is kept now.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
#[derive(Debug)]
pub(crate) struct CachedMenu {
    pub(crate) menu: Arc<OpticalDiscMenu>,
    /// Whether it was drawn now, not found the same as the one before.
    pub(crate) drawn: bool,
    /// Whether it took the place of another.
    pub(crate) replaced: bool,
}

impl CachedMenu {
    fn kept(menu: Arc<OpticalDiscMenu>) -> Self {
        Self {
            menu,
            drawn: false,
            replaced: false,
        }
    }
}

/// The menu of import `id` drawn in `language` from the whole read: the
/// kept one when it was, else read from `tree/` and drawn now. With the
/// tree gone, as it goes with a placed import, the kept one in any
/// language, or not ready. What was fetched ahead of the read is not
/// needed from then on.
fn draw_menu_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    language: Option<&'static str>,
    deadline: std::time::Instant,
) -> Result<CachedMenu, refusal::OpticalReason> {
    let kept = cached_menu_blocking(previews, scratch, id)?;
    if let Some(kept) = &kept
        && kept.is_final(language)
    {
        return Ok(CachedMenu::kept(kept.clone()));
    }
    #[cfg(feature = "runtime-media-analysis")]
    {
        if !super::folder::tree_holds_streams_blocking(scratch, id).unwrap_or(false) {
            return Ok(CachedMenu::kept(kept.unwrap_or_else(|| {
                Arc::new(OpticalDiscMenu::of(OpticalMenuStatus::NotReady))
            })));
        }
        let read = reading::read_tree_menu_until_blocking(scratch, id, language, Some(deadline));
        let menu = match (read, kept) {
            (Ok(menu), _) => menu,
            // One drawn whole before stays when the tree cannot be read.
            (Err(_), Some(kept)) if kept.language.as_deref() == language => {
                return Ok(CachedMenu::kept(kept));
            }
            (Err(reason), _) => return Err(reason),
        };
        let disc = reading::navigation_disc_blocking(scratch, id);
        let cached = reading::cache_menu_until_blocking(
            previews,
            scratch,
            id,
            &menu,
            &disc,
            language,
            OpticalMenuOrigin::FullRead,
            Some(deadline),
        )?;
        if cached.drawn {
            previews.note_menu_drawn();
        }
        if !previews.reads_menu_clips(id) {
            super::early_menu::remove_clips_blocking(scratch, id);
        }
        Ok(cached)
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (kept, language, deadline);
        Err(refusal::OpticalReason::Disabled)
    }
}

/// What an import's menu waits for while its disc arrives.
#[cfg(feature = "runtime-media-analysis")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum MenuWait {
    /// It is being read now.
    Reading,
    /// This stream file, by its disc path.
    File(String),
    /// Any file: its read was between two attempts when it was looked at.
    NextFile,
    /// Nothing before the read's end: it is drawn, or cannot be earlier.
    ReadEnd,
}

#[cfg(feature = "runtime-media-analysis")]
impl AppUseCase {
    /// A file of the read `job` arrived. The menu of its import `id` is
    /// drawn once every file it shows is here: which those are is known only
    /// by reading it, so a read that needs one not yet here names it, and
    /// the next read of the menu waits for that file.
    pub(crate) fn draw_optical_menu_as_it_arrives(&self, job: &TranscodeJob, id: &str) {
        let waits = &self.runtime.imports.optical_previews.menu_waits;
        match waits.get(id) {
            Some(MenuWait::Reading | MenuWait::ReadEnd) => return,
            Some(MenuWait::File(path)) if !has_arrived(job, &path) => return,
            Some(MenuWait::File(_) | MenuWait::NextFile) | None => {}
        }
        if job.optical.as_ref().is_none_or(OpticalRead::reads_titles) {
            return;
        }
        waits.put(id, MenuWait::Reading);
        let (app, id) = (self.clone(), id.to_owned());
        self.transcode_queue().spawn_optical(async move {
            app.draw_arriving_optical_menu(&id).await;
        });
    }

    /// Read the menu of the import `id` from what arrived, and again while
    /// the file it needed came meanwhile.
    pub(super) async fn draw_arriving_optical_menu(&self, id: &str) {
        let previews = self.runtime.imports.optical_previews.clone();
        loop {
            let wait = self
                .read_arriving_optical_menu(id)
                .await
                .unwrap_or(MenuWait::ReadEnd);
            previews.menu_waits.put(id, wait.clone());
            let MenuWait::File(path) = wait else {
                return;
            };
            // One that came during the read rang for nothing.
            let came = match self.optical_import_under_lock(id).await {
                Ok(row) => match self.optical_read_on_its_way(&row).await {
                    Ok(Some(job)) => has_arrived(&job, &path),
                    Ok(None) | Err(_) => false,
                },
                Err(_) => false,
            };
            if !came {
                return;
            }
        }
    }

    /// One read of the arriving menu, drawn and kept when all it shows is
    /// here; `None` when it is left to the read's end.
    async fn read_arriving_optical_menu(&self, id: &str) -> Option<MenuWait> {
        let scratch = self.transcode_scratch().map(Path::to_path_buf)?;
        let language = self.optical_menu_language().await;
        let previews = self.runtime.imports.optical_previews.clone();
        let folder_lock = previews.folders.lock(id).await;
        let row = self.optical_import_under_lock(id).await.ok()?;
        if is_ended(row.state) {
            return None;
        }
        let arrived = self.optical_files_arrived(&row, &scratch).await.ok()?;
        if arrived.is_empty() {
            // Its attempt failed meanwhile: what the next one brings, or
            // finds held, asks for the menu again.
            return Some(MenuWait::NextFile);
        }
        let drawing = previews.drawing.clone().lock_owned().await;
        let deadline = std::time::Instant::now() + MENU_DRAW_DEADLINE;
        let import = id.to_owned();
        let read = tokio::task::spawn_blocking(move || {
            let read = (|| {
                // One drawn from the read's own files stays until its end.
                if cached_menu_blocking(&previews, &scratch, &import)?
                    .is_some_and(|kept| kept.origin != Some(OpticalMenuOrigin::LibraryFetch))
                {
                    return Ok((None, false));
                }
                let menu = match reading::read_arriving_menu_blocking(
                    &scratch,
                    &import,
                    super::titles::StreamsHere::Read(&arrived),
                    language,
                    deadline,
                )? {
                    super::titles::ArrivingRead::Needs(path) => {
                        return Ok((Some(MenuWait::File(path)), false));
                    }
                    super::titles::ArrivingRead::Lapsed => {
                        return Err(refusal::OpticalReason::MenuTimedOut);
                    }
                    super::titles::ArrivingRead::Whole(menu) => menu,
                };
                // What is no menu now is told apart from the whole disc.
                if menu.status != scryer_media_types::DiscMenuStatus::Available {
                    return Ok((None, false));
                }
                let disc = reading::navigation_disc_blocking(&scratch, &import);
                let cached = reading::cache_menu_until_blocking(
                    &previews,
                    &scratch,
                    &import,
                    &menu,
                    &disc,
                    language,
                    OpticalMenuOrigin::PartialRead,
                    Some(deadline),
                )?;
                if cached.drawn {
                    previews.note_menu_drawn();
                }
                if !previews.reads_menu_clips(&import) {
                    super::early_menu::remove_clips_blocking(&scratch, &import);
                }
                Ok::<_, refusal::OpticalReason>((Some(MenuWait::ReadEnd), cached.replaced))
            })();
            drop(drawing);
            drop(folder_lock);
            read
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete));
        if matches!(read, Ok((_, true))) {
            self.end_open_menu_backgrounds(id).await;
        }
        match read.map(|(wait, _)| wait) {
            Ok(Some(MenuWait::ReadEnd)) => {
                self.announce_optical_import(id).await;
                Some(MenuWait::ReadEnd)
            }
            Ok(wait) => wait,
            Err(reason) => {
                tracing::debug!(
                    optical_import_id = id,
                    reason = reason.code(),
                    "an arriving disc's menu was not drawn"
                );
                None
            }
        }
    }
}

/// Whether the current run of the read `job` delivered the disc file `path`.
#[cfg(feature = "runtime-media-analysis")]
fn has_arrived(job: &TranscodeJob, path: &str) -> bool {
    job.optical
        .as_ref()
        .and_then(|read| {
            read.files
                .iter()
                .position(|file| file.path.eq_ignore_ascii_case(path))
        })
        .and_then(|index| u32::try_from(index).ok())
        .is_some_and(|index| {
            job.ledger
                .pieces
                .iter()
                .any(|piece| piece.run == job.run && piece.item == Some(index))
        })
}

/// Without the disc reader no menu is drawn.
#[cfg(not(feature = "runtime-media-analysis"))]
impl AppUseCase {
    pub(crate) fn draw_optical_menu_as_it_arrives(&self, _: &TranscodeJob, _: &str) {}
}

/// How long one menu may take to be read and drawn.
pub(crate) const MENU_DRAW_DEADLINE: std::time::Duration = std::time::Duration::from_secs(120);

/// Whether the import completed, expired or was cancelled: its folder goes
/// then, and nothing more is drawn or previewed there.
pub(crate) fn is_ended(state: scryer_domain::OpticalImportState) -> bool {
    !matches!(
        state,
        scryer_domain::OpticalImportState::Open | scryer_domain::OpticalImportState::Failed
    )
}

/// Refuse with `OPTICAL_IMPORT_ENDED` once the import ended.
pub(crate) fn ensure_not_ended(row: &scryer_domain::OpticalImport) -> AppResult<()> {
    if is_ended(row.state) {
        return Err(AppError::validation_refused(
            refusal::OpticalReason::ImportEnded.code(),
            "The optical import has already ended.",
        ));
    }
    Ok(())
}

fn picture_not_found() -> AppError {
    AppError::not_found_reason(
        refusal::OpticalReason::MenuPictureNotFound.code(),
        "The menu has no such picture.".to_string(),
    )
}

fn menu_refusal(reason: refusal::OpticalReason) -> AppError {
    use refusal::OpticalReason;
    if reason == OpticalReason::MenuPictureNotFound {
        picture_not_found()
    } else if reason == OpticalReason::ImportNotFound {
        AppError::not_found_reason(reason.code(), "No optical import has this id.".to_string())
    } else if reason == OpticalReason::Disabled {
        AppError::validation_refused(reason.code(), "Optical imports are disabled.")
    } else {
        AppError::validation_refused(reason.code(), "The menu could not be read.")
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
