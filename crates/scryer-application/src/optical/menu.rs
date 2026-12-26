//! An optical import's disc menu, as a worker drew it and kept in the
//! import's `previews/menu/` folder: the pages with their buttons and targets
//! as one index file, and each picture as a file of its own.
//!
//! Every name in `previews/menu/` is one Scryer builds: the index's, and for
//! each picture that of its content ([`picture_file_name`]). They go with the
//! import's folder. Nothing is drawn here: how pages come and which are kept
//! is [`super::menu_pages`]'s. Before any come, whether the disc runs a Java
//! menu or has none is answered from the stored navigation files alone, read
//! once.

use std::collections::BTreeMap;
#[cfg(any(feature = "runtime-media-analysis", test))]
use std::collections::{BTreeSet, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::menu_pages::OpticalMenuPagesState;
use super::menu_painted::OpticalPaintedWords;
use super::menu_targets::ResolvedMenuTarget;
use super::previews::OpticalPreviews;
use super::{folder, refusal};
#[cfg(any(feature = "runtime-media-analysis", test))]
use crate::media::disc_selection::MenuPlayAlls;
use crate::{AppError, AppResult, AppUseCase, User};

/// The previews of an import, in its folder.
pub const PREVIEWS_FOLDER: &str = "previews";
/// The menu's pictures and index, in `previews/`.
pub const MENU_FOLDER: &str = "menu";
/// The menu's index, in `previews/menu/`, written after every picture.
pub const MENU_INDEX_FILE: &str = "menu.json";
/// The most the pictures of one menu may hold on disk together.
#[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
pub const MENU_CACHE_BYTES: u64 = 256 << 20;

/// What Scryer knows of an import's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuStatus {
    /// A worker drew the menu; its pages are listed.
    Available,
    /// The disc runs a Java menu, and no page of it is known: none came yet,
    /// or its worker found none, as [`OpticalDiscMenu::pages_state`] says.
    /// One whose pages came is [`Self::Available`].
    Java,
    /// The disc has no menu.
    None,
    /// The read ended and no page of the menu came, as
    /// [`OpticalDiscMenu::pages_state`] says where a worker told why.
    Unreadable,
    /// No page of the menu came yet, and the read has not ended.
    NotReady,
}

/// What a kept menu was drawn from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuOrigin {
    /// The menu's files, fetched ahead of the disc's read.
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
}

impl OpticalMenuButtonState {
    pub const ALL: [Self; 2] = [Self::Normal, Self::Selected];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Selected => "selected",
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

/// How a picture is kept: what its file is called and what is in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OpticalMenuPictureFile {
    /// A WebP a worker sent, named by the BLAKE3 of its bytes: one may be
    /// shown in many places.
    Webp { blake3: [u8; 32] },
}

impl OpticalMenuPictureFile {
    /// The type the picture is served as.
    pub fn content_type(self) -> &'static str {
        match self {
            Self::Webp { .. } => "image/webp",
        }
    }
}

/// One picture of the menu and where it is drawn on its page. `page`,
/// `button` and `state` name it to [`AppUseCase::optical_menu_picture`];
/// `button` is `None` for the page's still.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuPicture {
    pub page: u32,
    pub button: Option<u32>,
    pub state: OpticalMenuButtonState,
    pub at: OpticalMenuRect,
    pub file: OpticalMenuPictureFile,
}

/// The edge of a page an arrow points over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuEdge {
    Left,
    Right,
    Top,
    Bottom,
}

/// Whether a page's still has the video frame the page is drawn over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuBackground {
    /// It has: the still is the finished, opaque page.
    Included,
    /// The page has a frame, and the worker could not take it from the disc:
    /// the still is the graphics alone.
    Missing,
    /// The page has no frame of its own, as one shown over a playing title:
    /// the still is the graphics alone.
    None,
}

/// The shape a DVD's page is shown in; its pixels are not square.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuAspect {
    /// 4:3.
    Standard,
    /// 16:9.
    Wide,
}

/// How the disc lets a 16:9 page be shown on a 4:3 screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuWideFit {
    PanScanOrLetterbox,
    PanScan,
    Letterbox,
    /// It allows neither.
    Neither,
}

/// Why what a DVD's button leads to could not be settled: what the outcome
/// of its commands hangs on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuDependsOn {
    /// The title that was playing when the menu was called: it goes on there.
    Resume,
    /// What was chosen or played before its page came up.
    Before,
    /// A random number.
    Random,
    /// A running timer.
    Timer,
    /// Which button was selected on a page that was left without choosing.
    Selection,
    /// How far a title had been played.
    Position,
    /// Menu video on the way that could not be read.
    Unread,
    /// Nothing: its commands lead nowhere the disc has.
    Nowhere,
    /// More than the worker follows.
    Limit,
    /// Something of a newer worker that this build does not know.
    Unknown,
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
    /// The audio stream, by its number from 1, the button newly selects on
    /// the way. `None` says it selects none: neither that there is no audio
    /// nor that the disc's default plays. Of a run, what was selected last.
    pub audio: Option<u16>,
    /// The subtitle stream, as `audio`. Whether subtitles are then shown is
    /// not known.
    pub subtitle: Option<u16>,
    /// Java: the angle, as `audio`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub angle: Option<u16>,
    pub computed: bool,
    /// DVD: found by running the button's commands, which came to it every
    /// time.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_running: bool,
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
    /// Its hot zone; empty when the disc gives it none, and it is not shown.
    pub rect: OpticalMenuRect,
    /// Its pictures, one per state it has one in: opaque, and laid over the
    /// page's still at its hot zone.
    pub pictures: Vec<OpticalMenuPicture>,
    pub targets: Vec<OpticalMenuTarget>,
    /// What a worker read of its picture; `None` when nothing was read, or
    /// not yet, as the menu's [`OpticalDiscMenu::text`] says. Read off an
    /// untrusted disc and bounded: only ever compared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// What the disc's own menu program wrote on it, for a Java menu; it is
    /// not a guess at a picture as `text` is. Bounded, and only ever compared
    /// and shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub written: Option<String>,
    /// For a button that stands for an arrow of a Java menu's page, the edge
    /// it points over. The disc has no picture for it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edge: Option<OpticalMenuEdge>,
    /// DVD: why what it leads to could not be settled. Every target of it is
    /// then unresolved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depends_on: Option<OpticalMenuDependsOn>,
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
    /// DVD: the shape to show the page in, its still and its buttons' areas
    /// stretched to it; `None` when its size gives its shape.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<OpticalMenuAspect>,
    /// DVD: of a wide page, how it may be shown on a 4:3 screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wide_fit: Option<OpticalMenuWideFit>,
    pub background: OpticalMenuBackground,
    /// The picture of the whole page with no button chosen; `None` when none
    /// could be made.
    pub still: Option<OpticalMenuPicture>,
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

/// How the worker's reading of a menu's buttons ended. What it read is with
/// each button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalMenuTextRead {
    /// They were read; a button without text had none that could be read.
    Read,
    /// The worker tried and could not read them.
    Failed,
    /// The worker that drew the menu read nothing of it.
    NotAttempted,
}

/// The buttons that lead to one disc title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuTitleButtons {
    pub title_id: String,
    pub buttons: Vec<OpticalMenuButtonRef>,
}

#[cfg(any(feature = "runtime-media-analysis", test))]
impl OpticalDiscMenu {
    /// The play-alls its buttons start, each once: those of titles that
    /// other buttons start one by one, from the beginning.
    pub(crate) fn play_alls(&self) -> MenuPlayAlls {
        let targets = || {
            self.pages
                .iter()
                .flat_map(|page| &page.buttons)
                .flat_map(|button| &button.targets)
        };
        let alone: HashSet<&str> = targets()
            .filter_map(|target| match &target.resolved {
                ResolvedMenuTarget::Titles {
                    title_ids,
                    chapter: None | Some(1),
                    play_all: false,
                } => match title_ids.as_slice() {
                    [id] => Some(id.as_str()),
                    _ => None,
                },
                ResolvedMenuTarget::Titles { .. }
                | ResolvedMenuTarget::Page { .. }
                | ResolvedMenuTarget::Menu
                | ResolvedMenuTarget::Unresolved => None,
            })
            .collect();
        let together: BTreeSet<&Vec<String>> = targets()
            .filter_map(|target| match &target.resolved {
                ResolvedMenuTarget::Titles {
                    title_ids,
                    play_all: true,
                    ..
                } => title_ids
                    .iter()
                    .all(|id| alone.contains(id.as_str()))
                    .then_some(title_ids),
                ResolvedMenuTarget::Titles { .. }
                | ResolvedMenuTarget::Page { .. }
                | ResolvedMenuTarget::Menu
                | ResolvedMenuTarget::Unresolved => None,
            })
            .collect();
        MenuPlayAlls(together.into_iter().cloned().collect())
    }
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
    /// The language it is drawn in, of those the disc has, a two-letter code;
    /// `None` when the disc names none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The menu language it was asked for in, a two-letter code: the metadata
    /// language of then.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub asked_language: Option<String>,
    /// How reading its buttons' text ended; `None` without pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<OpticalMenuTextRead>,
    /// What it was drawn from; `None` without pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<OpticalMenuOrigin>,
    /// Which menu it is, as its worker tells one from another, in hex.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub menu_hash: Option<String>,
    /// How the worker's work on the menu ended, kept as the code it travels
    /// as; one this build does not know stays that code. `None` while no
    /// worker told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages_state: Option<OpticalMenuPagesState>,
    /// When that work failed, what failed and at which file, where the worker
    /// told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pages_cause: Option<scryer_domain::OpticalReadCause>,
}

impl OpticalDiscMenu {
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(super) fn of(status: OpticalMenuStatus) -> Self {
        Self {
            status,
            pages: Vec::new(),
            titles: Vec::new(),
            language: None,
            asked_language: None,
            text: None,
            origin: None,
            menu_hash: None,
            pages_state: None,
            pages_cause: None,
        }
    }

    /// Every picture, each as often as it is shown.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(super) fn pictures(&self) -> impl Iterator<Item = &OpticalMenuPicture> {
        self.pages.iter().flat_map(|page| {
            page.still
                .iter()
                .chain(page.buttons.iter().flat_map(|button| &button.pictures))
        })
    }

    /// The picture `page`, `button` and `state` name, when the menu has it.
    pub fn picture(
        &self,
        page: u32,
        button: Option<u32>,
        state: OpticalMenuButtonState,
    ) -> Option<&OpticalMenuPicture> {
        let page = self.pages.get(page as usize)?;
        match button {
            None => page.still.as_ref().filter(|still| still.state == state),
            Some(button) => page
                .buttons
                .get(button as usize)?
                .pictures
                .iter()
                .find(|picture| picture.state == state),
        }
    }
}

/// The name of a picture's file in `previews/menu/`, built from the hash of
/// its bytes.
pub fn picture_file_name(picture: &OpticalMenuPicture) -> String {
    match picture.file {
        OpticalMenuPictureFile::Webp { blake3 } => {
            format!("{}.webp", blake3::Hash::from_bytes(blake3).to_hex())
        }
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

/// The file of one picture of the kept menu, and what kind it is.
pub fn menu_picture_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    page: u32,
    button: Option<u32>,
    state: OpticalMenuButtonState,
) -> Result<(OpticalMenuPictureFile, Vec<u8>), refusal::OpticalReason> {
    let menu = cached_menu_blocking(previews, scratch, id)?
        .ok_or(refusal::OpticalReason::MenuPictureNotFound)?;
    let picture = menu
        .picture(page, button, state)
        .ok_or(refusal::OpticalReason::MenuPictureNotFound)?;
    let path = menu_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ImportNotFound)?
        .join(picture_file_name(picture));
    scryer_disk::Disk::process()
        .read_blocking(&path)
        .map(|bytes| (picture.file, bytes))
        .map_err(|_| refusal::OpticalReason::MenuPictureNotFound)
}

/// What a menu's targets resolve against, and what the navigation files alone
/// say of it.
#[cfg(feature = "runtime-media-analysis")]
pub(super) mod reading {
    use super::*;
    use scryer_media_types::{DiscMenuStatus, DiscMetadata, MenuTarget, MenuTargetKind};
    use scryer_transcode_link::menu_pages::DrawnPage;

    use super::super::titles;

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

    /// `target` as the menu keeps it.
    pub(in crate::optical) fn target_of(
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
            // The navigation files name none.
            angle: None,
            computed: target.computed,
            by_running: false,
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
    pub(in crate::optical) fn pass_on(pages: &mut [OpticalMenuPage]) {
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

    /// For each index title that plays pages of the menu, the page it
    /// shows: the first of its pages that offers a choice, or its first
    /// page when every one passes on. A pop-up page is a title's own menu,
    /// shown over the title as it plays: its title is not a menu, and a
    /// button that leads to it plays the title.
    pub(in crate::optical) fn title_pages(pages: &[DrawnPage]) -> Vec<(u32, u32)> {
        let mut shown: Vec<(u32, u32, bool)> = Vec::new();
        for (number, page) in (0_u32..).zip(pages).filter(|(_, page)| !page.pop_up) {
            let choice = !page.passes_on();
            for title in &page.titles {
                match shown.iter_mut().find(|(known, ..)| known == title) {
                    Some(entry) if !entry.2 && choice => *entry = (*title, number, true),
                    Some(_) => {}
                    None => shown.push((*title, number, choice)),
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

    /// The disc as its stored navigation files describe it, for resolving
    /// targets; an empty disc when they cannot be read, so every target
    /// stays unresolved.
    pub fn navigation_disc_blocking(scratch: &Path, id: &str) -> DiscMetadata {
        titles::probe_stored_navigation_blocking(scratch, id)
            .map(|(_, disc)| disc)
            .unwrap_or_default()
    }
}

impl AppUseCase {
    /// The import's disc menu, for a caller who may see the import: its
    /// pages, buttons and targets, with the pictures named for
    /// [`Self::optical_menu_picture`], as a worker sent them last. For a
    /// series, a button at a chapter of a title that holds several episodes
    /// leads to the part of the title that holds the chapter, as
    /// `optical_disc_titles` lists it. Before any page came a Java menu or
    /// none is known from the navigation files, read once; anything else is
    /// [`OpticalMenuStatus::NotReady`] until the read ends. Pages asked for in
    /// another language than the metadata language of now are asked for again
    /// behind this, where the disc is still in its drive, and stay until then.
    /// Refused with `OPTICAL_IMPORT_ENDED` once the import completed, expired
    /// or was cancelled; its folder is read under the folder's lock, after
    /// reading there that the import has not ended.
    pub async fn optical_disc_menu(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<OpticalDiscMenu> {
        let row = self.optical_import(actor, import_id).await?;
        let menu = self.optical_menu_as_kept(&row).await?;
        #[cfg(feature = "runtime-media-analysis")]
        {
            self.ask_for_menu_in_language(&row, &menu).await;
            Ok(self.optical_menu_on_pieces(&row, menu).await)
        }
        #[cfg(not(feature = "runtime-media-analysis"))]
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
        let folder_lock = previews.folders.lock(&first.id).await;
        let row = self.optical_import_under_lock(&first.id).await?;
        ensure_not_ended(&row)?;
        let id = row.id.clone();
        let mut menu = tokio::task::spawn_blocking(move || {
            let menu = menu_before_read_blocking(&previews, &scratch, &id);
            drop(folder_lock);
            menu
        })
        .await
        .map_err(|_| menu_refusal(refusal::OpticalReason::ReadIncomplete))?
        .map_err(menu_refusal)?;
        if menu.status == OpticalMenuStatus::NotReady && self.optical_menu_is_settled(&row) {
            menu.status = OpticalMenuStatus::Unreadable;
        }
        Ok(menu)
    }

    /// Whether nothing more comes of the menu of the import `row` by itself:
    /// its read ended, and no menu fetch runs.
    pub(super) fn optical_menu_is_settled(&self, row: &scryer_domain::OpticalImport) -> bool {
        row.read_phase == scryer_domain::OpticalReadPhase::Ready
            && !self.runtime.imports.optical_menu_fetches.runs(&row.id)
    }

    /// Keep what the worker of the disc read `job_id` brought of the disc's
    /// menu, asked for in the menu language `language`, behind the caller:
    /// the pages, or why there are none. Under the import's folder lock, and
    /// only while the import is open. It never touches the read.
    #[cfg(feature = "runtime-media-analysis")]
    pub fn keep_optical_menu_of_read(
        &self,
        job_id: &str,
        language: Option<&'static str>,
        menu: super::early_menu::FetchedMenu,
    ) {
        let (app, job_id) = (self.clone(), job_id.to_owned());
        self.transcode_queue().spawn_optical(async move {
            let job = app.services.config.transcode_jobs.get(&job_id).await;
            let import = match &job {
                Ok(Some(job)) => job.subject.optical_import_id(),
                Ok(None) => None,
                Err(error) => {
                    tracing::warn!(%job_id, %error, "a menu a disc's read brought was not kept: its job could not be read");
                    None
                }
            };
            if let Some(import) = import {
                app.keep_optical_menu_brought(import, language, menu).await;
            }
        });
    }

    #[cfg(feature = "runtime-media-analysis")]
    pub(super) async fn keep_optical_menu_brought(
        &self,
        id: &str,
        language: Option<&'static str>,
        menu: super::early_menu::FetchedMenu,
    ) {
        use super::menu_pages::receiving::{Kept, keep_blocking};
        let Some(scratch) = self.transcode_scratch().map(Path::to_path_buf) else {
            return;
        };
        let previews = self.runtime.imports.optical_previews.clone();
        let folder_lock = previews.folders.lock(id).await;
        match self.optical_import_under_lock(id).await {
            Ok(row) if !is_ended(row.state) => {}
            Ok(_) | Err(_) => return,
        }
        let import = id.to_owned();
        let kept = tokio::task::spawn_blocking(move || {
            let kept = keep_blocking(&previews, &scratch, &import, language, menu);
            drop(folder_lock);
            kept
        })
        .await
        .unwrap_or(Err(refusal::OpticalReason::ReadIncomplete));
        match kept {
            Ok(Kept::Taken) => self.announce_optical_import(id).await,
            Ok(Kept::AsBefore) => {}
            Err(reason) => tracing::warn!(
                optical_import_id = id,
                reason = reason.code(),
                "a menu a disc's read brought was not kept"
            ),
        }
    }

    /// Without the disc reader no menu is kept.
    #[cfg(not(feature = "runtime-media-analysis"))]
    pub fn keep_optical_menu_of_read(
        &self,
        _: &str,
        _: Option<&'static str>,
        _: super::early_menu::FetchedMenu,
    ) {
    }

    /// The menu language workers are asked for, a two-letter code: the
    /// instance's metadata language.
    pub(crate) async fn optical_menu_language(&self) -> Option<&'static str> {
        crate::media::language::two_letter_language_code(&self.metadata_language().await)
    }

    /// The file of one picture of the import's menu, with what kind it is,
    /// for a caller who may see the import: page `page`'s still when `button`
    /// is `None` and `state` normal, else that button's picture in `state`.
    /// Refused with `OPTICAL_MENU_PICTURE_NOT_FOUND` for numbers the kept menu
    /// does not have, and before the menu is kept.
    pub async fn optical_menu_picture(
        &self,
        actor: &User,
        import_id: &str,
        page: u32,
        button: Option<u32>,
        state: OpticalMenuButtonState,
    ) -> AppResult<(OpticalMenuPictureFile, Vec<u8>)> {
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

/// The menu of import `id` as it is kept, else what the stored navigation
/// files say, read once and then held.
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

/// Whether the import completed, expired or was cancelled: its folder goes
/// then, and nothing more is kept or previewed there.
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
