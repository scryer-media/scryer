//! An optical import's disc menu, read once from its assembled folder and
//! kept in its `previews/menu/` folder: the pages with their buttons and
//! targets as one index file, and each picture as a PNG.
//!
//! Every name in `previews/menu/` is one Scryer builds from a page number,
//! a button number and a state. The cache goes with the import's folder.
//! Before the read ends, whether the disc runs a Java menu or has none is
//! answered from the stored navigation files alone.

use std::path::{Path, PathBuf};

use scryer_domain::OpticalReadPhase;
use serde::{Deserialize, Serialize};

use super::menu_targets::ResolvedMenuTarget;
use super::{folder, refusal};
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
    /// The disc runs a Java menu, which Scryer does not read.
    Java,
    /// The disc has no menu.
    None,
    /// The menu could not be read or drawn within its bounds.
    Unreadable,
    /// The disc's files have not all arrived yet.
    NotReady,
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
}

/// A button, by its page's number and its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuButtonRef {
    pub page: u32,
    pub button: u32,
}

/// The buttons that lead to one disc title.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalMenuTitleButtons {
    pub title_id: String,
    pub buttons: Vec<OpticalMenuButtonRef>,
}

/// An import's menu.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpticalDiscMenu {
    pub status: OpticalMenuStatus,
    pub pages: Vec<OpticalMenuPage>,
    /// For each disc title a button leads to, those buttons, by title id.
    pub titles: Vec<OpticalMenuTitleButtons>,
}

impl OpticalDiscMenu {
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    fn of(status: OpticalMenuStatus) -> Self {
        Self {
            status,
            pages: Vec::new(),
            titles: Vec::new(),
        }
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
pub(super) fn ensure_folder_blocking(path: &Path) -> Result<(), &'static str> {
    match scryer_disk::Disk::process().create_dir_as_blocking(
        path,
        scryer_disk::Parents::MustExist,
        scryer_disk::Access::OwnerOnly,
    ) {
        Ok(()) => Ok(()),
        Err(error) if error.reason() == scryer_disk::reason::DISK_DESTINATION_EXISTS => Ok(()),
        Err(_) => Err(refusal::READ_INCOMPLETE),
    }
}

/// The menu kept for the import, `None` when none is kept yet.
pub fn cached_menu_blocking(
    scratch: &Path,
    id: &str,
) -> Result<Option<OpticalDiscMenu>, &'static str> {
    let index = menu_folder(scratch, id)
        .ok_or(refusal::IMPORT_NOT_FOUND)?
        .join(MENU_INDEX_FILE);
    match scryer_disk::Disk::process().read_blocking(&index) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|_| refusal::READ_INCOMPLETE),
        Err(error) if error.reason() == scryer_disk::reason::DISK_PATH_MISSING => Ok(None),
        Err(_) => Err(refusal::READ_INCOMPLETE),
    }
}

/// The PNG of one picture of the kept menu.
pub fn menu_picture_blocking(
    scratch: &Path,
    id: &str,
    page: u32,
    button: Option<u32>,
    state: OpticalMenuButtonState,
) -> Result<Vec<u8>, &'static str> {
    let menu = cached_menu_blocking(scratch, id)?.ok_or(refusal::MENU_PICTURE_NOT_FOUND)?;
    menu.picture(page, button, state)
        .ok_or(refusal::MENU_PICTURE_NOT_FOUND)?;
    let path = menu_folder(scratch, id)
        .ok_or(refusal::IMPORT_NOT_FOUND)?
        .join(picture_file_name(page, button, state));
    scryer_disk::Disk::process()
        .read_blocking(&path)
        .map_err(|_| refusal::MENU_PICTURE_NOT_FOUND)
}

/// Whether the tree's menu is kept, or what the navigation files alone say.
#[cfg(feature = "runtime-media-analysis")]
mod reading {
    use super::*;
    use scryer_disk::{Access, Disk, Replace};
    use scryer_media_types::{
        DiscMenu, DiscMenuStatus, DiscMetadata, MenuPage, MenuTarget, MenuTargetKind,
    };
    use scryer_transcode_menu::{ButtonState, RenderedPage};
    use std::collections::BTreeMap;

    use super::super::menu_targets::resolve_button_targets;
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

    /// For each index title that plays pages of the menu, the page it
    /// shows: the first of its pages that offers a choice, or its first
    /// page when every one passes on.
    fn title_pages(pages: &[MenuPage]) -> Vec<(u32, u32)> {
        let mut shown: Vec<(u32, u32, bool)> = Vec::new();
        for (number, page) in pages.iter().enumerate() {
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
    /// is known from them; anything else waits for the read.
    pub fn navigation_status_blocking(scratch: &Path, id: &str) -> OpticalMenuStatus {
        let status = titles::with_stored_navigation_blocking(scratch, id, |nav| {
            mediaprobe::read_disc_menu(nav).status
        });
        match status {
            Ok(DiscMenuStatus::Java) => OpticalMenuStatus::Java,
            Ok(DiscMenuStatus::None) => OpticalMenuStatus::None,
            _ => OpticalMenuStatus::NotReady,
        }
    }

    /// The menu of the import's `tree/`, as the disc reader reads it.
    pub fn read_tree_menu_blocking(scratch: &Path, id: &str) -> Result<DiscMenu, &'static str> {
        let tree = folder::import_folder(scratch, id)
            .ok_or(refusal::IMPORT_NOT_FOUND)?
            .join(folder::TREE_FOLDER);
        let mut disc = crate::media::disc_folder::DiscFolderOnDisk::new(Disk::process(), tree);
        Ok(mediaprobe::read_disc_menu(&mut disc))
    }

    /// The disc as its stored navigation files describe it, for resolving
    /// targets; an empty disc when they cannot be read, so every target
    /// stays unresolved.
    pub fn navigation_disc_blocking(scratch: &Path, id: &str) -> DiscMetadata {
        titles::probe_stored_navigation_blocking(scratch, id)
            .map(|(_, disc)| disc)
            .unwrap_or_default()
    }

    /// Draw `menu` and keep it in the import's `previews/menu/`: each
    /// picture, then the index. Pictures an earlier attempt left are
    /// replaced. A page that cannot be drawn, or pictures past
    /// [`MENU_CACHE_BYTES`], keep the menu as unreadable.
    pub fn cache_menu_blocking(
        scratch: &Path,
        id: &str,
        menu: &DiscMenu,
        disc: &DiscMetadata,
    ) -> Result<OpticalDiscMenu, &'static str> {
        let folder = folder::import_folder(scratch, id).ok_or(refusal::IMPORT_NOT_FOUND)?;
        let menus = menu_folder(scratch, id).ok_or(refusal::IMPORT_NOT_FOUND)?;
        let disk = Disk::process();
        let failed = |_| refusal::READ_INCOMPLETE;
        ensure_folder_blocking(&folder.join(PREVIEWS_FOLDER))?;
        ensure_folder_blocking(&menus)?;
        let kept = match menu.status {
            DiscMenuStatus::Available => draw_pages(&menus, &menu.pages, disc)?
                .unwrap_or_else(|| OpticalDiscMenu::of(OpticalMenuStatus::Unreadable)),
            DiscMenuStatus::Java => OpticalDiscMenu::of(OpticalMenuStatus::Java),
            DiscMenuStatus::None => OpticalDiscMenu::of(OpticalMenuStatus::None),
            _ => OpticalDiscMenu::of(OpticalMenuStatus::Unreadable),
        };
        let encoded = serde_json::to_vec(&kept).map_err(|_| refusal::READ_INCOMPLETE)?;
        disk.write_durable_blocking(
            &menus.join(MENU_INDEX_FILE),
            &encoded,
            Replace::Allowed,
            Access::OwnerOnly,
        )
        .map_err(failed)?;
        Ok(kept)
    }

    /// Each page drawn and written, one page held at a time. `None` when a
    /// page cannot be drawn or the pictures pass their bound.
    fn draw_pages(
        menus: &Path,
        pages: &[MenuPage],
        disc: &DiscMetadata,
    ) -> Result<Option<OpticalDiscMenu>, &'static str> {
        let page_ids: Vec<u8> = pages.iter().map(|page| page.id).collect();
        let title_pages = title_pages(pages);
        let menu_playlists: Vec<u32> = pages.iter().filter_map(|page| page.playlist).collect();
        let disk = Disk::process();
        let mut written = 0_u64;
        let mut kept = Vec::with_capacity(pages.len());
        for (number, page) in pages.iter().enumerate() {
            let number = number as u32;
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
                disk.write_durable_blocking(
                    &menus.join(picture_file_name(number, button, state_of(state))),
                    png,
                    Replace::Allowed,
                    Access::OwnerOnly,
                )
                .map(|_| true)
                .map_err(|_| refusal::READ_INCOMPLETE)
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
                let targets: Vec<OpticalMenuTarget> = resolve_button_targets(
                    &button.targets,
                    disc,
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
                });
            }
            kept.push(OpticalMenuPage {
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
            });
        }
        pass_on(&mut kept);
        // The buttons that lead to each title on its own; a play all stands
        // for none of them.
        let mut titles: BTreeMap<String, Vec<OpticalMenuButtonRef>> = BTreeMap::new();
        for page in &kept {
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
                        let leading = titles.entry(title.clone()).or_default();
                        let at = OpticalMenuButtonRef {
                            page: page.number,
                            button: button.number,
                        };
                        if !leading.contains(&at) {
                            leading.push(at);
                        }
                    }
                }
            }
        }
        Ok(Some(OpticalDiscMenu {
            status: OpticalMenuStatus::Available,
            pages: kept,
            titles: titles
                .into_iter()
                .map(|(title_id, buttons)| OpticalMenuTitleButtons { title_id, buttons })
                .collect(),
        }))
    }
}

#[cfg(feature = "runtime-media-analysis")]
pub use reading::cache_menu_blocking;

impl AppUseCase {
    /// The import's disc menu, for a caller who may see the import. Read
    /// and drawn once, after the read, into the import's `previews/menu/`;
    /// every later call answers from there. Before the read a Java menu or
    /// none is known from the navigation files; anything else is
    /// [`OpticalMenuStatus::NotReady`].
    pub async fn optical_disc_menu(
        &self,
        actor: &User,
        import_id: &str,
    ) -> AppResult<OpticalDiscMenu> {
        let row = self.optical_import(actor, import_id).await?;
        let scratch = self.optical_menu_scratch()?;
        let id = row.id.clone();
        let ready = row.read_phase == OpticalReadPhase::Ready;
        let previews = self.runtime.imports.optical_previews.clone();
        // One menu is drawn at a time, so two calls never draw the same one
        // and the memory a page takes is held once.
        let _drawing = if ready {
            Some(previews.menu_drawing.lock().await)
        } else {
            None
        };
        let counted = previews.clone();
        tokio::task::spawn_blocking(move || menu_of_blocking(&scratch, &id, ready, &counted))
            .await
            .map_err(|_| {
                AppError::validation_refused(
                    refusal::READ_INCOMPLETE,
                    "The menu could not be read.",
                )
            })?
            .map_err(menu_refusal)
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
        let id = row.id;
        tokio::task::spawn_blocking(move || {
            menu_picture_blocking(&scratch, &id, page, button, state)
        })
        .await
        .map_err(|_| picture_not_found())?
        .map_err(menu_refusal)
    }

    fn optical_menu_scratch(&self) -> AppResult<PathBuf> {
        self.transcode_scratch()
            .map(Path::to_path_buf)
            .ok_or_else(|| {
                AppError::validation_refused(refusal::DISABLED, "Optical imports are disabled.")
            })
    }
}

/// The menu of import `id`: kept, drawn now when the read is ready, or what
/// the navigation files say.
fn menu_of_blocking(
    scratch: &Path,
    id: &str,
    ready: bool,
    previews: &super::previews::OpticalPreviews,
) -> Result<OpticalDiscMenu, &'static str> {
    if let Some(kept) = cached_menu_blocking(scratch, id)? {
        return Ok(kept);
    }
    #[cfg(feature = "runtime-media-analysis")]
    {
        if !ready {
            return Ok(OpticalDiscMenu::of(reading::navigation_status_blocking(
                scratch, id,
            )));
        }
        // The read's folder may have gone with a placed import.
        if !super::folder::tree_holds_streams_blocking(scratch, id).unwrap_or(false) {
            return Ok(OpticalDiscMenu::of(OpticalMenuStatus::NotReady));
        }
        let menu = reading::read_tree_menu_blocking(scratch, id)?;
        let disc = reading::navigation_disc_blocking(scratch, id);
        previews.note_menu_drawn();
        reading::cache_menu_blocking(scratch, id, &menu, &disc)
    }
    #[cfg(not(feature = "runtime-media-analysis"))]
    {
        let _ = (ready, previews);
        Err(refusal::DISABLED)
    }
}

fn picture_not_found() -> AppError {
    AppError::not_found_reason(
        refusal::MENU_PICTURE_NOT_FOUND,
        "The menu has no such picture.".to_string(),
    )
}

fn menu_refusal(code: &'static str) -> AppError {
    match code {
        refusal::MENU_PICTURE_NOT_FOUND => picture_not_found(),
        refusal::IMPORT_NOT_FOUND => AppError::not_found_reason(
            refusal::IMPORT_NOT_FOUND,
            "No optical import has this id.".to_string(),
        ),
        refusal::DISABLED => {
            AppError::validation_refused(refusal::DISABLED, "Optical imports are disabled.")
        }
        code => AppError::validation_refused(code, "The menu could not be read."),
    }
}

#[cfg(test)]
#[path = "menu_tests.rs"]
mod tests;
