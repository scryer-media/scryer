//! An optical import's disc menu and its previews as the API gives them.
//! Pictures and preview files are never carried inline: each names the
//! authenticated route that serves it.

use async_graphql::{Enum, InputObject, OneofObject, SimpleObject};
use scryer_application::optical::{
    OpticalDiscMenu, OpticalJavaMenu, OpticalJavaMenuFault, OpticalJavaMenuItem,
    OpticalJavaMenuState, OpticalJavaMenuStop, OpticalMenuButton, OpticalMenuButtonRef,
    OpticalMenuButtonState, OpticalMenuFetch, OpticalMenuOrigin, OpticalMenuPage,
    OpticalMenuPicture, OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget,
    OpticalMenuTargetKind, OpticalMenuTitleButtons, OpticalPreview, OpticalPreviewAvailability,
    OpticalPreviewRequest, OpticalPreviewState, OpticalRemoteKey, OpticalTitlePreviewAvailability,
    ResolvedMenuTarget,
};
use scryer_interface_media::types::Long;

/// Where an import's menu pictures and preview files are served, from the
/// server's root.
pub const OPTICAL_IMPORTS_PATH: &str = "/api/optical/imports";

fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

fn int(value: impl TryInto<i32>) -> i32 {
    value.try_into().unwrap_or(i32::MAX)
}

/// The route of one menu picture: a page's composite when `button` is
/// `None`, else that button's picture.
pub fn optical_menu_picture_path(
    import_id: &str,
    page: u32,
    button: Option<u32>,
    state: OpticalMenuButtonState,
) -> String {
    let state = state.as_str();
    match button {
        Some(button) => {
            format!("{OPTICAL_IMPORTS_PATH}/{import_id}/menu/{page}/buttons/{button}/{state}")
        }
        None => format!("{OPTICAL_IMPORTS_PATH}/{import_id}/menu/{page}/{state}"),
    }
}

/// The route of the picture of the Java menu's item that plays `playlist`.
pub fn optical_java_menu_picture_path(import_id: &str, playlist: u32) -> String {
    format!("{OPTICAL_IMPORTS_PATH}/{import_id}/menu/java/{playlist}")
}

/// Whether a title of an import's disc can be previewed, and why not.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalPreviewAvailability",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalPreviewAvailabilityValue {
    /// Every file the title plays is here.
    Available,
    /// A file the title plays has not arrived yet.
    NotCopiedYet,
    /// The disc could not be read.
    ReadFailed,
    /// Only chosen titles are read, so the disc's own files never arrive.
    SelectedTitlesOnly,
    /// The disc stays on the worker that read it, so its files never arrive.
    DiscOnWorker,
    /// The import completed, expired or was cancelled.
    ImportEnded,
}

impl From<OpticalPreviewAvailability> for OpticalPreviewAvailabilityValue {
    fn from(value: OpticalPreviewAvailability) -> Self {
        match value {
            OpticalPreviewAvailability::Available => Self::Available,
            OpticalPreviewAvailability::NotCopiedYet => Self::NotCopiedYet,
            OpticalPreviewAvailability::ReadFailed => Self::ReadFailed,
            OpticalPreviewAvailability::SelectedTitlesOnly => Self::SelectedTitlesOnly,
            OpticalPreviewAvailability::DiscOnWorker => Self::DiscOnWorker,
            OpticalPreviewAvailability::ImportEnded => Self::ImportEnded,
        }
    }
}

/// Whether one title of an import's disc can be previewed.
#[derive(SimpleObject, Clone, Debug)]
#[graphql(name = "OpticalTitlePreviewAvailability")]
pub struct OpticalTitlePreviewAvailabilityPayload {
    /// The disc title.
    pub title_id: String,
    /// Whether it can be previewed now, or why not.
    pub availability: OpticalPreviewAvailabilityValue,
}

impl From<OpticalTitlePreviewAvailability> for OpticalTitlePreviewAvailabilityPayload {
    fn from(title: OpticalTitlePreviewAvailability) -> Self {
        Self {
            title_id: title.title_id,
            availability: title.availability.into(),
        }
    }
}

/// The route of one file of a finished preview.
pub fn optical_preview_file_path(import_id: &str, number: u32, index: u32) -> String {
    format!("{OPTICAL_IMPORTS_PATH}/{import_id}/previews/{number}/{index}")
}

/// What Scryer knows of an import's menu.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuStatus")]
pub enum OpticalMenuStatusValue {
    /// The menu was read; its pages are listed.
    Available,
    /// The disc's menu is a Java program: it has no pages, and what running
    /// it found is in `javaMenu`.
    Java,
    /// The disc has no menu.
    None,
    /// The menu could not be read or drawn within its bounds.
    Unreadable,
    /// The disc's files have not all arrived yet.
    NotReady,
}

impl From<OpticalMenuStatus> for OpticalMenuStatusValue {
    fn from(value: OpticalMenuStatus) -> Self {
        match value {
            OpticalMenuStatus::Available => Self::Available,
            OpticalMenuStatus::Java => Self::Java,
            OpticalMenuStatus::None => Self::None,
            OpticalMenuStatus::Unreadable => Self::Unreadable,
            OpticalMenuStatus::NotReady => Self::NotReady,
        }
    }
}

/// A button's state, as its pictures are drawn.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuButtonState")]
pub enum OpticalMenuButtonStateValue {
    /// As the menu shows it.
    Normal,
    /// While it is highlighted.
    Selected,
    /// While it is pressed.
    Activated,
}

impl From<OpticalMenuButtonState> for OpticalMenuButtonStateValue {
    fn from(value: OpticalMenuButtonState) -> Self {
        match value {
            OpticalMenuButtonState::Normal => Self::Normal,
            OpticalMenuButtonState::Selected => Self::Selected,
            OpticalMenuButtonState::Activated => Self::Activated,
        }
    }
}

/// What the disc's menu calls a target, as it reads it.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuTargetKind")]
pub enum OpticalMenuTargetKindValue {
    /// A Blu-ray playlist.
    Playlist,
    /// A disc or index title.
    Title,
    /// A page of the menu.
    Page,
    /// A Blu-ray movie object.
    Object,
    /// A chapter of a title.
    Chapter,
    /// A menu that is not a page.
    Menu,
}

impl From<OpticalMenuTargetKind> for OpticalMenuTargetKindValue {
    fn from(value: OpticalMenuTargetKind) -> Self {
        match value {
            OpticalMenuTargetKind::Playlist => Self::Playlist,
            OpticalMenuTargetKind::Title => Self::Title,
            OpticalMenuTargetKind::Page => Self::Page,
            OpticalMenuTargetKind::Object => Self::Object,
            OpticalMenuTargetKind::Chapter => Self::Chapter,
            OpticalMenuTargetKind::Menu => Self::Menu,
        }
    }
}

/// What a button's target resolves to.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuResolvedKind")]
pub enum OpticalMenuResolvedKindValue {
    /// Disc titles, named in `titleIds`.
    Titles,
    /// Another page of the menu, named in `page`.
    Page,
    /// A menu that is not one of the pages: the top menu, first play, or a
    /// DVD menu program chain.
    Menu,
    /// The disc computes the target, or names something it does not have.
    Unresolved,
}

/// A rectangle on a menu page, in the page's pixels.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuRect")]
pub struct OpticalMenuRectPayload {
    /// From the page's left edge.
    x: i32,
    /// From the page's top edge.
    y: i32,
    /// Its width.
    width: i32,
    /// Its height.
    height: i32,
}

impl From<OpticalMenuRect> for OpticalMenuRectPayload {
    fn from(rect: OpticalMenuRect) -> Self {
        Self {
            x: rect.x.into(),
            y: rect.y.into(),
            width: rect.width.into(),
            height: rect.height.into(),
        }
    }
}

/// One PNG of the menu and where it is drawn on its page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPicture")]
pub struct OpticalMenuPicturePayload {
    /// The button state it shows.
    state: OpticalMenuButtonStateValue,
    /// Where it is drawn on the page.
    rect: OpticalMenuRectPayload,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header. It changes
    /// when the menu is drawn again from other clips.
    url: String,
}

impl OpticalMenuPicturePayload {
    fn new(import_id: &str, version: Option<&str>, picture: OpticalMenuPicture) -> Self {
        Self {
            state: picture.state.into(),
            rect: picture.at.into(),
            url: {
                let path = optical_menu_picture_path(
                    import_id,
                    picture.page,
                    picture.button,
                    picture.state,
                );
                match version {
                    Some(version) => format!("{path}?v={version}"),
                    None => path,
                }
            },
        }
    }
}

/// What one target of a button resolves to.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuResolvedTarget")]
pub struct OpticalMenuResolvedTargetPayload {
    /// What it resolves to.
    kind: OpticalMenuResolvedKindValue,
    /// For `TITLES`, the disc titles it plays, by the ids
    /// `opticalDiscTitles` gives them, in the order the disc names them.
    title_ids: Vec<String>,
    /// For `TITLES` on a chapter target, the chapter, from 1, it starts at,
    /// counted within the title in `titleIds`.
    chapter: Option<i32>,
    /// For `PAGE`, the page's number in the menu's pages.
    page: Option<i32>,
    /// For `TITLES`, whether the titles play one after another as a "play
    /// all": the button stands for none of them alone.
    play_all: bool,
}

impl From<ResolvedMenuTarget> for OpticalMenuResolvedTargetPayload {
    fn from(value: ResolvedMenuTarget) -> Self {
        let empty = |kind| Self {
            kind,
            title_ids: Vec::new(),
            chapter: None,
            page: None,
            play_all: false,
        };
        match value {
            ResolvedMenuTarget::Titles {
                title_ids,
                chapter,
                play_all,
            } => Self {
                kind: OpticalMenuResolvedKindValue::Titles,
                title_ids,
                chapter: chapter.map(int),
                page: None,
                play_all,
            },
            ResolvedMenuTarget::Page { page } => Self {
                page: Some(int(page)),
                ..empty(OpticalMenuResolvedKindValue::Page)
            },
            ResolvedMenuTarget::Menu => empty(OpticalMenuResolvedKindValue::Menu),
            ResolvedMenuTarget::Unresolved => empty(OpticalMenuResolvedKindValue::Unresolved),
        }
    }
}

/// One target of a button: what the menu names, and what it resolves to.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuTarget")]
pub struct OpticalMenuTargetPayload {
    /// What the menu names.
    kind: OpticalMenuTargetKindValue,
    /// The playlist, title, page, object or chapter's title number the menu
    /// names; null when it names none.
    number: Option<i32>,
    /// The chapter a chapter target names.
    chapter: Option<i32>,
    /// The DVD title set a menu target names.
    title_set: Option<i32>,
    /// Whether the disc computes the target while it plays.
    computed: bool,
    /// What it resolves to.
    resolved: OpticalMenuResolvedTargetPayload,
}

impl From<OpticalMenuTarget> for OpticalMenuTargetPayload {
    fn from(target: OpticalMenuTarget) -> Self {
        Self {
            kind: target.kind.into(),
            number: target.number.map(int),
            chapter: target.chapter.map(int),
            title_set: target.title_set.map(i32::from),
            computed: target.computed,
            resolved: target.resolved.into(),
        }
    }
}

/// One button of a menu page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuButton")]
pub struct OpticalMenuButtonPayload {
    /// The button's number in its page's buttons, from 0.
    number: i32,
    /// Whether the button acts as soon as it is selected: a page whose
    /// buttons all do only passes on.
    auto_action: bool,
    /// Its hot zone on the page.
    rect: OpticalMenuRectPayload,
    /// The part of the page that shows the button once it is cut from the
    /// page's `BACKGROUND` preview: where its words were read, else its own
    /// place. Null when a picture of its own shows it. The disc painted such
    /// a button's words into the page, and its pictures are only a
    /// highlight.
    background_area: Option<OpticalMenuRectPayload>,
    /// Its pictures, one per state it has one in. A picture may be fully
    /// transparent when the disc draws the button into the video.
    pictures: Vec<OpticalMenuPicturePayload>,
    /// What it leads to, in the order the disc names them.
    targets: Vec<OpticalMenuTargetPayload>,
}

impl OpticalMenuButtonPayload {
    fn new(
        import_id: &str,
        version: Option<&str>,
        button: OpticalMenuButton,
        painted_area: Option<OpticalMenuRect>,
    ) -> Self {
        Self {
            number: int(button.number),
            auto_action: button.auto_action,
            rect: button.rect.into(),
            background_area: painted_area.map(Into::into),
            pictures: button
                .pictures
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, version, picture))
                .collect(),
            targets: button.targets.into_iter().map(Into::into).collect(),
        }
    }
}

/// One page of a disc menu.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPage")]
pub struct OpticalMenuPagePayload {
    /// The page's number in the menu's pages, from 0.
    number: i32,
    /// Whether the page only passes on to another: it has buttons and every
    /// one acts as soon as it is selected. It is never shown for a choice.
    passes_on: bool,
    /// The page's width in pixels.
    width: i32,
    /// The page's height in pixels.
    height: i32,
    /// Whether the disc names a frame the page is drawn over, which a
    /// `BACKGROUND` preview makes.
    has_background: bool,
    /// Every button drawn at page size over a transparent page, one per
    /// state.
    composites: Vec<OpticalMenuPicturePayload>,
    /// The page's buttons.
    buttons: Vec<OpticalMenuButtonPayload>,
}

impl OpticalMenuPagePayload {
    fn new(import_id: &str, version: Option<&str>, page: OpticalMenuPage) -> Self {
        let painted_areas = page.painted_areas();
        Self {
            number: int(page.number),
            passes_on: page.passes_on,
            width: page.width.into(),
            height: page.height.into(),
            has_background: page.background.is_some(),
            composites: page
                .composites
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, version, picture))
                .collect(),
            buttons: page
                .buttons
                .into_iter()
                .zip(painted_areas)
                .map(|(button, area)| {
                    OpticalMenuButtonPayload::new(import_id, version, button, area)
                })
                .collect(),
        }
    }
}

/// A button, by its page's number and its own.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuButtonRef")]
pub struct OpticalMenuButtonRefPayload {
    /// The page's number.
    page: i32,
    /// The button's number in the page.
    button: i32,
}

impl From<OpticalMenuButtonRef> for OpticalMenuButtonRefPayload {
    fn from(value: OpticalMenuButtonRef) -> Self {
        Self {
            page: int(value.page),
            button: int(value.button),
        }
    }
}

/// The buttons that lead to one disc title.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuTitleButtons")]
pub struct OpticalMenuTitleButtonsPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    title_id: String,
    /// The buttons that play it.
    buttons: Vec<OpticalMenuButtonRefPayload>,
}

impl From<OpticalMenuTitleButtons> for OpticalMenuTitleButtonsPayload {
    fn from(value: OpticalMenuTitleButtons) -> Self {
        Self {
            title_id: value.title_id,
            buttons: value.buttons.into_iter().map(Into::into).collect(),
        }
    }
}

/// What the menu shown was drawn from.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuOrigin")]
pub enum OpticalMenuOriginValue {
    /// The menu's own clips, fetched from the disc ahead of its read. The
    /// read's files replace it once they arrive.
    LibraryFetch,
    /// Files of a read still under way.
    PartialRead,
    /// The whole read.
    FullRead,
}

impl From<OpticalMenuOrigin> for OpticalMenuOriginValue {
    fn from(value: OpticalMenuOrigin) -> Self {
        match value {
            OpticalMenuOrigin::LibraryFetch => Self::LibraryFetch,
            OpticalMenuOrigin::PartialRead => Self::PartialRead,
            OpticalMenuOrigin::FullRead => Self::FullRead,
        }
    }
}

/// How fetching a disc's menu ahead of its read ended. After every end but
/// `FETCHED` the menu comes with the read.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuFetch")]
pub enum OpticalMenuFetchValue {
    /// The menu was fetched.
    Fetched,
    /// The worker's MakeMKV has no registration.
    NoRegistration,
    /// The worker does not fetch menus.
    NotSupported,
    /// MakeMKV's library is not installed on the worker.
    LibraryMissing,
    /// MakeMKV did not open the disc.
    OpenFailed,
    /// It took too long.
    TimedOut,
    /// A clip the menu plays was not found on the disc.
    ClipNotFound,
    /// MakeMKV did not decrypt a clip.
    DecryptFailed,
    /// The menu is encrypted, and MakeMKV could not decrypt it before the read.
    Scrambled,
    /// The disc could not be read.
    DiscUnreadable,
    /// The menu's clips are larger than Scryer takes.
    TooLarge,
    /// No clip of the disc carries a menu.
    NoMenu,
    /// Another job had the drive.
    DriveBusy,
    /// The worker's fetch ended without an answer.
    HelperFailed,
    /// It was stopped, because the drive was needed for something else.
    DriveNeeded,
    /// The clips came, but no menu could be drawn from them.
    Undrawable,
    /// The files of the disc's Java menu are larger than Scryer takes.
    JavaTooLarge,
    /// The files of the disc's Java menu could not be read.
    JavaUnreadable,
    /// It failed for no named reason.
    Failed,
}

impl From<OpticalMenuFetch> for OpticalMenuFetchValue {
    fn from(value: OpticalMenuFetch) -> Self {
        match value {
            OpticalMenuFetch::Fetched => Self::Fetched,
            OpticalMenuFetch::NoRegistration => Self::NoRegistration,
            OpticalMenuFetch::NotSupported => Self::NotSupported,
            OpticalMenuFetch::LibraryMissing => Self::LibraryMissing,
            OpticalMenuFetch::OpenFailed => Self::OpenFailed,
            OpticalMenuFetch::TimedOut => Self::TimedOut,
            OpticalMenuFetch::ClipNotFound => Self::ClipNotFound,
            OpticalMenuFetch::DecryptFailed => Self::DecryptFailed,
            OpticalMenuFetch::Scrambled => Self::Scrambled,
            OpticalMenuFetch::DiscUnreadable => Self::DiscUnreadable,
            OpticalMenuFetch::TooLarge => Self::TooLarge,
            OpticalMenuFetch::NoMenu => Self::NoMenu,
            OpticalMenuFetch::DriveBusy => Self::DriveBusy,
            OpticalMenuFetch::HelperFailed => Self::HelperFailed,
            OpticalMenuFetch::DriveNeeded => Self::DriveNeeded,
            OpticalMenuFetch::Undrawable => Self::Undrawable,
            OpticalMenuFetch::JavaTooLarge => Self::JavaTooLarge,
            OpticalMenuFetch::JavaUnreadable => Self::JavaUnreadable,
            OpticalMenuFetch::Failed => Self::Failed,
        }
    }
}

/// A key of the remote control a disc's menu is used with.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalRemoteKey")]
pub enum OpticalRemoteKeyValue {
    /// The up arrow.
    Up,
    /// The down arrow.
    Down,
    /// The left arrow.
    Left,
    /// The right arrow.
    Right,
    /// Enter, which chooses what is highlighted.
    Enter,
    /// The popup menu key.
    Popup,
    /// The top menu key.
    TopMenu,
}

impl From<OpticalRemoteKey> for OpticalRemoteKeyValue {
    fn from(value: OpticalRemoteKey) -> Self {
        match value {
            OpticalRemoteKey::Up => Self::Up,
            OpticalRemoteKey::Down => Self::Down,
            OpticalRemoteKey::Left => Self::Left,
            OpticalRemoteKey::Right => Self::Right,
            OpticalRemoteKey::Enter => Self::Enter,
            OpticalRemoteKey::Popup => Self::Popup,
            OpticalRemoteKey::TopMenu => Self::TopMenu,
        }
    }
}

/// How running a disc's Java menu ended.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalJavaMenuState")]
pub enum OpticalJavaMenuStateValue {
    /// Every screen was tried.
    Complete,
    /// It stopped early, as `stopReason` says; what it found is listed.
    Partial,
    /// The menu could not be run; `failure` says why.
    Failed,
}

/// Why running a disc's Java menu stopped before every screen was tried.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalJavaMenuStop")]
pub enum OpticalJavaMenuStopValue {
    /// Its screens lie too many keys apart.
    Depth,
    /// It has too many screens.
    Screens,
    /// It took more steps than one menu is given.
    Instructions,
}

impl From<OpticalJavaMenuStop> for OpticalJavaMenuStopValue {
    fn from(value: OpticalJavaMenuStop) -> Self {
        match value {
            OpticalJavaMenuStop::Depth => Self::Depth,
            OpticalJavaMenuStop::Screens => Self::Screens,
            OpticalJavaMenuStop::Instructions => Self::Instructions,
        }
    }
}

/// Why a disc's Java menu could not be run.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalJavaMenuFault")]
pub enum OpticalJavaMenuFaultValue {
    /// The disc lacks a file the menu needs.
    FileMissing,
    /// A file of it could not be read.
    FileUnreadable,
    /// A file of it is damaged.
    FileMalformed,
    /// Its program is damaged.
    CodeMalformed,
    /// Its program does something Scryer does not run.
    CodeUnsupported,
    /// It needs more memory or time than one run is given.
    LimitReached,
    /// The disc names no Java program as its menu.
    NoJavaTitle,
    /// Its program ended by itself before it showed anything.
    ProgramEnded,
    /// It failed for no named reason.
    Failed,
}

impl From<OpticalJavaMenuFault> for OpticalJavaMenuFaultValue {
    fn from(value: OpticalJavaMenuFault) -> Self {
        match value {
            OpticalJavaMenuFault::FileMissing => Self::FileMissing,
            OpticalJavaMenuFault::FileUnreadable => Self::FileUnreadable,
            OpticalJavaMenuFault::FileMalformed => Self::FileMalformed,
            OpticalJavaMenuFault::CodeMalformed => Self::CodeMalformed,
            OpticalJavaMenuFault::CodeUnsupported => Self::CodeUnsupported,
            OpticalJavaMenuFault::LimitReached => Self::LimitReached,
            OpticalJavaMenuFault::NoJavaTitle => Self::NoJavaTitle,
            OpticalJavaMenuFault::ProgramEnded => Self::ProgramEnded,
            OpticalJavaMenuFault::Failed => Self::Failed,
        }
    }
}

/// The picture of one item of a Java menu.
#[derive(SimpleObject)]
#[graphql(name = "OpticalJavaMenuPicture")]
pub struct OpticalJavaMenuPicturePayload {
    /// Where it is on the menu's screen.
    rect: OpticalMenuRectPayload,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header.
    url: String,
}

/// The item of a Java menu that plays one playlist, by the fewest keys.
#[derive(SimpleObject)]
#[graphql(name = "OpticalJavaMenuItem")]
pub struct OpticalJavaMenuItemPayload {
    /// The playlist it plays.
    playlist: i32,
    /// The disc title that is this playlist, as `opticalDiscTitles` names
    /// it. Null when the disc lists none.
    title_id: Option<String>,
    /// The keys that reach and choose it, from the menu's start.
    keys: Vec<OpticalRemoteKeyValue>,
    /// The item as the menu highlights it. Null when the menu draws it
    /// without an image or does not set it apart.
    picture: Option<OpticalJavaMenuPicturePayload>,
    /// What the item says, where the menu draws it as text.
    texts: Vec<String>,
}

impl OpticalJavaMenuItemPayload {
    fn new(import_id: &str, item: OpticalJavaMenuItem) -> Self {
        Self {
            playlist: int(item.playlist),
            title_id: item.title_id,
            keys: item.keys.into_iter().map(Into::into).collect(),
            picture: item.picture.map(|at| OpticalJavaMenuPicturePayload {
                rect: OpticalMenuRectPayload {
                    x: at.x.into(),
                    y: at.y.into(),
                    width: at.width.into(),
                    height: at.height.into(),
                },
                url: optical_java_menu_picture_path(import_id, item.playlist),
            }),
            texts: item.texts,
        }
    }
}

/// What running a disc's Java menu found. It names and assigns nothing.
#[derive(SimpleObject)]
#[graphql(name = "OpticalJavaMenu")]
pub struct OpticalJavaMenuPayload {
    /// How the run ended.
    state: OpticalJavaMenuStateValue,
    /// For `PARTIAL`, why it stopped early.
    stop_reason: Option<OpticalJavaMenuStopValue>,
    /// For `FAILED`, why the menu could not be run.
    failure: Option<OpticalJavaMenuFaultValue>,
    /// Its items by playlist, one for each playlist, at most 512.
    items: Vec<OpticalJavaMenuItemPayload>,
}

impl OpticalJavaMenuPayload {
    fn new(import_id: &str, menu: OpticalJavaMenu) -> Self {
        let (state, stop_reason, failure) = match menu.state {
            OpticalJavaMenuState::Complete => (OpticalJavaMenuStateValue::Complete, None, None),
            OpticalJavaMenuState::Partial(stop) => {
                (OpticalJavaMenuStateValue::Partial, Some(stop.into()), None)
            }
            OpticalJavaMenuState::Failed(fault) => {
                (OpticalJavaMenuStateValue::Failed, None, Some(fault.into()))
            }
        };
        Self {
            state,
            stop_reason,
            failure,
            items: menu
                .items
                .into_iter()
                .map(|item| OpticalJavaMenuItemPayload::new(import_id, item))
                .collect(),
        }
    }
}

/// An import's disc menu.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDiscMenu")]
pub struct OpticalDiscMenuPayload {
    /// What Scryer knows of the menu.
    status: OpticalMenuStatusValue,
    /// The menu's pages, in order; empty unless `AVAILABLE`.
    pages: Vec<OpticalMenuPagePayload>,
    /// For each disc title a button leads to, those buttons.
    titles: Vec<OpticalMenuTitleButtonsPayload>,
    /// The menu language it was read and drawn in, a two-letter code: the
    /// instance's metadata language where the disc has it, else the disc's
    /// first. Null when the disc names none.
    language: Option<String>,
    /// What the menu was drawn from. Null before it is drawn, and for one
    /// drawn before Scryer kept this.
    origin: Option<OpticalMenuOriginValue>,
    /// Whether the menu is being fetched from the disc ahead of its read
    /// now, or run from what was fetched.
    fetching_ahead: bool,
    /// How the last fetch ahead of the read ended. Null when none ended.
    ahead_fetch: Option<OpticalMenuFetchValue>,
    /// For `JAVA`, what running the menu found. It is run once its files
    /// were fetched ahead of the read, for some minutes, while
    /// `fetchingAhead` is true. Null before it ended, and when the files
    /// were not fetched.
    java_menu: Option<OpticalJavaMenuPayload>,
}

impl OpticalDiscMenuPayload {
    /// `menu` of the import, with whether it is fetched ahead of the read
    /// now and how the last such fetch ended.
    pub fn new(
        import_id: &str,
        menu: OpticalDiscMenu,
        (fetching_ahead, ahead_fetch): (bool, Option<OpticalMenuFetch>),
    ) -> Self {
        // A menu drawn again has pictures of its own at the same places.
        let version = menu.read_hash.as_deref().and_then(|hash| hash.get(..16));
        Self {
            origin: menu.origin.map(Into::into),
            fetching_ahead,
            ahead_fetch: ahead_fetch.map(Into::into),
            status: menu.status.into(),
            pages: menu
                .pages
                .into_iter()
                .map(|page| OpticalMenuPagePayload::new(import_id, version, page))
                .collect(),
            titles: menu.titles.into_iter().map(Into::into).collect(),
            language: menu.language,
            java_menu: menu
                .java
                .map(|java| OpticalJavaMenuPayload::new(import_id, java)),
        }
    }
}

/// What a preview shows.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalPreviewKind")]
pub enum OpticalPreviewKindValue {
    /// The frame a menu page is drawn over, at full size.
    Background,
    /// Four frames after each chapter mark of a disc title, in sheets.
    ChapterFrames,
    /// A frame every 2 seconds over a disc title's first 4 minutes and last
    /// 2, in sheets of at most 60.
    ScrubStrip,
    /// Up to 60 seconds of a disc title.
    Clip,
}

/// Where a preview is.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalPreviewState")]
pub enum OpticalPreviewStateValue {
    /// Waiting for a worker that makes previews.
    Waiting,
    /// Being made.
    Running,
    /// Its files arrived.
    Ready,
    /// It ended without them; `reasonCode` says why.
    Failed,
}

impl From<OpticalPreviewState> for OpticalPreviewStateValue {
    fn from(value: OpticalPreviewState) -> Self {
        match value {
            OpticalPreviewState::Waiting => Self::Waiting,
            OpticalPreviewState::Running => Self::Running,
            OpticalPreviewState::Ready => Self::Ready,
            OpticalPreviewState::Failed => Self::Failed,
        }
    }
}

/// One file of a finished preview.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreviewFile")]
pub struct OpticalPreviewFilePayload {
    /// The file's index in its preview: a sheet or frame in order, or 0 for
    /// a clip.
    index: i32,
    /// Its size in bytes.
    size_bytes: Long,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header and answers
    /// byte ranges.
    url: String,
}

/// One preview of an import.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreview")]
pub struct OpticalPreviewPayload {
    /// The preview's number in its import.
    number: i32,
    /// What it shows.
    kind: OpticalPreviewKindValue,
    /// For `BACKGROUND`, the menu page's number.
    page: Option<i32>,
    /// For a title's preview, the disc title, as `opticalDiscTitles` names
    /// it.
    title_id: Option<String>,
    /// For `CLIP`, where it starts in the title, in milliseconds.
    start_ms: Option<Long>,
    /// Where it is.
    state: OpticalPreviewStateValue,
    /// The `OPTICAL_*` code a failed preview ended with.
    reason_code: Option<String>,
    /// The media type of its files: `image/avif` for stills, `video/mp4`
    /// for a clip.
    media_type: String,
    /// Its files once `READY`, by index; empty before.
    files: Vec<OpticalPreviewFilePayload>,
}

impl OpticalPreviewPayload {
    pub fn new(import_id: &str, preview: OpticalPreview) -> Self {
        let media_type = preview.request.media_type().to_owned();
        let (kind, page, title_id, start_ms) = match preview.request {
            OpticalPreviewRequest::Background { page } => (
                OpticalPreviewKindValue::Background,
                Some(int(page)),
                None,
                None,
            ),
            OpticalPreviewRequest::ChapterFrames { title_id } => (
                OpticalPreviewKindValue::ChapterFrames,
                None,
                Some(title_id),
                None,
            ),
            OpticalPreviewRequest::ScrubStrip { title_id } => (
                OpticalPreviewKindValue::ScrubStrip,
                None,
                Some(title_id),
                None,
            ),
            OpticalPreviewRequest::Clip { title_id, start_ms } => (
                OpticalPreviewKindValue::Clip,
                None,
                Some(title_id),
                Some(long(start_ms)),
            ),
        };
        let files = preview
            .files
            .iter()
            .enumerate()
            .map(|(index, size)| {
                let index = u32::try_from(index).unwrap_or(u32::MAX);
                OpticalPreviewFilePayload {
                    index: int(index),
                    size_bytes: long(*size),
                    url: optical_preview_file_path(import_id, preview.number, index),
                }
            })
            .collect();
        Self {
            number: int(preview.number),
            kind,
            page,
            title_id,
            start_ms,
            state: preview.state.into(),
            reason_code: preview
                .reason
                .as_ref()
                .map(|reason| reason.code().to_owned()),
            media_type,
            files,
        }
    }
}

/// The frame a menu page is drawn over.
#[derive(InputObject)]
#[graphql(name = "OpticalBackgroundPreviewInput")]
pub struct OpticalBackgroundPreviewInput {
    /// The page's number in the menu's pages.
    page: u32,
}

/// A preview of one disc title.
#[derive(InputObject)]
#[graphql(name = "OpticalTitlePreviewInput")]
pub struct OpticalTitlePreviewInput {
    /// The disc title, as `opticalDiscTitles` names it.
    title_id: String,
}

/// A clip of one disc title.
#[derive(InputObject)]
#[graphql(name = "OpticalClipPreviewInput")]
pub struct OpticalClipPreviewInput {
    /// The disc title, as `opticalDiscTitles` names it.
    title_id: String,
    /// Where the clip starts in the title, in milliseconds.
    start_ms: Long,
}

/// Which preview to make: exactly one.
#[derive(OneofObject)]
#[graphql(name = "OpticalPreviewRequestInput")]
pub enum OpticalPreviewRequestInput {
    /// The frame a menu page is drawn over.
    Background(OpticalBackgroundPreviewInput),
    /// Four frames after each chapter mark of a disc title.
    ChapterFrames(OpticalTitlePreviewInput),
    /// A frame every 2 seconds over a title's first 4 minutes and last 2.
    ScrubStrip(OpticalTitlePreviewInput),
    /// Up to 60 seconds of a disc title.
    Clip(OpticalClipPreviewInput),
}

impl From<OpticalPreviewRequestInput> for OpticalPreviewRequest {
    fn from(value: OpticalPreviewRequestInput) -> Self {
        match value {
            OpticalPreviewRequestInput::Background(input) => Self::Background { page: input.page },
            OpticalPreviewRequestInput::ChapterFrames(input) => Self::ChapterFrames {
                title_id: input.title_id,
            },
            OpticalPreviewRequestInput::ScrubStrip(input) => Self::ScrubStrip {
                title_id: input.title_id,
            },
            OpticalPreviewRequestInput::Clip(input) => Self::Clip {
                title_id: input.title_id,
                start_ms: u64::try_from(input.start_ms.0).unwrap_or(0),
            },
        }
    }
}

/// A ticket that opens one preview file for a player that cannot send the
/// session, until it lapses.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreviewTicket")]
pub struct OpticalPreviewTicketPayload {
    /// The ticket, sent as the file route's `ticket` query parameter.
    ticket: String,
    /// When it lapses; a new one is asked for then.
    expires_at: chrono::DateTime<chrono::Utc>,
}

impl From<scryer_application::optical::OpticalPreviewTicket> for OpticalPreviewTicketPayload {
    fn from(value: scryer_application::optical::OpticalPreviewTicket) -> Self {
        Self {
            ticket: value.ticket,
            expires_at: value.expires_at,
        }
    }
}
