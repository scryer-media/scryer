//! An optical import's disc menu and its previews as the API gives them.
//! Pictures and preview files are never carried inline: each names the
//! authenticated route that serves it.

use async_graphql::{Enum, InputObject, OneofObject, SimpleObject};
use scryer_application::optical::early_menu::{MenuFetchPhase, MenuFetchProgress, MenuFetchStatus};
use scryer_application::optical::{
    OpticalDiscMenu, OpticalMenuAspect, OpticalMenuBackground, OpticalMenuButton,
    OpticalMenuButtonRef, OpticalMenuButtonState, OpticalMenuDependsOn, OpticalMenuEdge,
    OpticalMenuFetch, OpticalMenuOrigin, OpticalMenuPage, OpticalMenuPagesFault,
    OpticalMenuPagesPartial, OpticalMenuPagesState, OpticalMenuPicture, OpticalMenuPictureFile,
    OpticalMenuRect, OpticalMenuStatus, OpticalMenuTarget, OpticalMenuTargetKind,
    OpticalMenuTitleButtons, OpticalMenuWideFit, OpticalPreview, OpticalPreviewAvailability,
    OpticalPreviewRequest, OpticalPreviewState, OpticalTitlePreviewAvailability,
    ResolvedMenuTarget,
};
use scryer_interface_media::types::Long;

use crate::optical_read_cause::OpticalReadCausePayload;

/// Where an import's menu pictures and preview files are served, from the
/// server's root.
pub const OPTICAL_IMPORTS_PATH: &str = "/api/optical/imports";

fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

fn int(value: impl TryInto<i32>) -> i32 {
    value.try_into().unwrap_or(i32::MAX)
}

/// The route of one menu picture: a page's still when `button` is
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
    /// A worker drew the menu; its pages are listed.
    Available,
    /// The disc's menu is a Java program and no page of it is known: none
    /// came yet, or its worker found none, as `pagesOutcome` says. Once its
    /// pages come the status is `AVAILABLE`.
    Java,
    /// The disc has no menu.
    None,
    /// The read ended and no page of the menu came; `pagesOutcome` says why
    /// where a worker told.
    Unreadable,
    /// No page of the menu came yet, and the read has not ended.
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
}

impl From<OpticalMenuButtonState> for OpticalMenuButtonStateValue {
    fn from(value: OpticalMenuButtonState) -> Self {
        match value {
            OpticalMenuButtonState::Normal => Self::Normal,
            OpticalMenuButtonState::Selected => Self::Selected,
        }
    }
}

/// Whether a page's still has the video frame the page is drawn over.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuBackground")]
pub enum OpticalMenuBackgroundValue {
    /// It has: the still is the finished page.
    Included,
    /// The page has a frame that could not be taken from the disc: the still
    /// is its graphics alone, over nothing.
    Missing,
    /// The page has no frame of its own, as one the disc shows over a
    /// playing title: the still is its graphics alone, over nothing.
    None,
}

impl From<OpticalMenuBackground> for OpticalMenuBackgroundValue {
    fn from(value: OpticalMenuBackground) -> Self {
        match value {
            OpticalMenuBackground::Included => Self::Included,
            OpticalMenuBackground::Missing => Self::Missing,
            OpticalMenuBackground::None => Self::None,
        }
    }
}

/// An edge of a menu page.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuEdge")]
pub enum OpticalMenuEdgeValue {
    /// The left edge of the page.
    Left,
    /// The right edge of the page.
    Right,
    /// The top edge of the page.
    Top,
    /// The bottom edge of the page.
    Bottom,
}

impl From<OpticalMenuEdge> for OpticalMenuEdgeValue {
    fn from(value: OpticalMenuEdge) -> Self {
        match value {
            OpticalMenuEdge::Left => Self::Left,
            OpticalMenuEdge::Right => Self::Right,
            OpticalMenuEdge::Top => Self::Top,
            OpticalMenuEdge::Bottom => Self::Bottom,
        }
    }
}

/// The shape a DVD menu page is shown in.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuPageAspect")]
pub enum OpticalMenuPageAspectValue {
    /// 4:3.
    Standard,
    /// 16:9.
    Wide,
}

impl From<OpticalMenuAspect> for OpticalMenuPageAspectValue {
    fn from(value: OpticalMenuAspect) -> Self {
        match value {
            OpticalMenuAspect::Standard => Self::Standard,
            OpticalMenuAspect::Wide => Self::Wide,
        }
    }
}

/// How the disc lets a 16:9 menu page be shown on a 4:3 screen.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuWideFit")]
pub enum OpticalMenuWideFitValue {
    /// Cut at the sides, or with bars above and below.
    PanScanOrLetterbox,
    /// Cut at the sides only.
    PanScan,
    /// With bars above and below only.
    Letterbox,
    /// Neither way is allowed.
    Neither,
}

impl From<OpticalMenuWideFit> for OpticalMenuWideFitValue {
    fn from(value: OpticalMenuWideFit) -> Self {
        match value {
            OpticalMenuWideFit::PanScanOrLetterbox => Self::PanScanOrLetterbox,
            OpticalMenuWideFit::PanScan => Self::PanScan,
            OpticalMenuWideFit::Letterbox => Self::Letterbox,
            OpticalMenuWideFit::Neither => Self::Neither,
        }
    }
}

/// What the outcome of a DVD menu button hangs on, so that it leads to no
/// title.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuDependsOn")]
pub enum OpticalMenuDependsOnValue {
    /// It goes on with the title that was playing when the menu was opened.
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
    /// A part of the menu that could not be read.
    Unread,
    /// Nothing: it leads nowhere the disc has.
    Nowhere,
    /// More commands than the worker follows.
    Limit,
    /// Something of a newer worker that this server does not know.
    Unknown,
}

impl From<OpticalMenuDependsOn> for OpticalMenuDependsOnValue {
    fn from(value: OpticalMenuDependsOn) -> Self {
        match value {
            OpticalMenuDependsOn::Resume => Self::Resume,
            OpticalMenuDependsOn::Before => Self::Before,
            OpticalMenuDependsOn::Random => Self::Random,
            OpticalMenuDependsOn::Timer => Self::Timer,
            OpticalMenuDependsOn::Selection => Self::Selection,
            OpticalMenuDependsOn::Position => Self::Position,
            OpticalMenuDependsOn::Unread => Self::Unread,
            OpticalMenuDependsOn::Nowhere => Self::Nowhere,
            OpticalMenuDependsOn::Limit => Self::Limit,
            OpticalMenuDependsOn::Unknown => Self::Unknown,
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

/// One picture of the menu and where it is drawn on its page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPicture")]
pub struct OpticalMenuPicturePayload {
    /// The button state it shows.
    state: OpticalMenuButtonStateValue,
    /// Where it is drawn on the page.
    rect: OpticalMenuRectPayload,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header. It changes
    /// with the picture.
    url: String,
}

impl OpticalMenuPicturePayload {
    fn new(import_id: &str, picture: OpticalMenuPicture) -> Self {
        // A menu that comes again may have another picture at the same place.
        let OpticalMenuPictureFile::Webp { blake3 } = picture.file;
        let [a, b, c, d, e, f, g, h, ..] = blake3;
        let version = u64::from_be_bytes([a, b, c, d, e, f, g, h]);
        Self {
            state: picture.state.into(),
            rect: picture.at.into(),
            url: format!(
                "{}?v={version:016x}",
                optical_menu_picture_path(import_id, picture.page, picture.button, picture.state)
            ),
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
    /// The number, from 1, of the audio stream the button newly selects on
    /// the way. Null when it selects none, which is neither "no audio" nor
    /// the disc's default. Of titles played in turn, what was selected last.
    /// Buttons with one target and different selections are different choices.
    audio: Option<i32>,
    /// The number of the subtitle stream, as `audio`. It does not say whether
    /// subtitles are then shown.
    subtitle: Option<i32>,
    /// The number of the angle, as `audio`. Only a Java menu's buttons give
    /// one.
    angle: Option<i32>,
    /// Whether the disc computes the target while it plays.
    computed: bool,
    /// Whether a worker found the target by running the disc's commands,
    /// which came to it every time.
    by_running: bool,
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
            audio: target.audio.map(i32::from),
            subtitle: target.subtitle.map(i32::from),
            angle: target.angle.map(i32::from),
            computed: target.computed,
            by_running: target.by_running,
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
    /// The part of the page's still that shows the button's words where they
    /// stand beside it: its own place is then a highlight alone. Null when
    /// its own place shows them.
    words_area: Option<OpticalMenuRectPayload>,
    /// Its pictures, one per state it has one in: opaque, each laid over the
    /// page's still at its `rect`.
    pictures: Vec<OpticalMenuPicturePayload>,
    /// What it leads to, in the order the disc names them.
    targets: Vec<OpticalMenuTargetPayload>,
    /// The words a Java menu's program wrote on it itself. No picture shows
    /// them. Null when it wrote none, and in every other menu.
    written: Option<String>,
    /// For a button that is not the disc's own but stands for a Java menu
    /// moving on to another page over an edge of this one: that edge. It has
    /// no pictures.
    edge: Option<OpticalMenuEdgeValue>,
    /// Why what a DVD's button leads to could not be settled: every target
    /// of it is then `UNRESOLVED`. Null for any other button.
    depends_on: Option<OpticalMenuDependsOnValue>,
}

impl OpticalMenuButtonPayload {
    fn new(
        import_id: &str,
        button: OpticalMenuButton,
        words_area: Option<OpticalMenuRect>,
    ) -> Self {
        Self {
            number: int(button.number),
            auto_action: button.auto_action,
            rect: button.rect.into(),
            words_area: words_area.map(Into::into),
            pictures: button
                .pictures
                .into_iter()
                .map(|picture| OpticalMenuPicturePayload::new(import_id, picture))
                .collect(),
            targets: button.targets.into_iter().map(Into::into).collect(),
            written: button.written,
            edge: button.edge.map(Into::into),
            depends_on: button.depends_on.map(Into::into),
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
    /// The shape to show the page in, its still and every area on it
    /// stretched to it: a DVD's pixels are not square. Null when the page's
    /// size gives its shape, or the shape is not known.
    aspect: Option<OpticalMenuPageAspectValue>,
    /// How the disc lets a `WIDE` page be shown on a 4:3 screen. The page's
    /// areas are those of the wide picture. Null when not known.
    wide_fit: Option<OpticalMenuWideFitValue>,
    /// Whether `still` has the video frame the page is drawn over.
    background: OpticalMenuBackgroundValue,
    /// The picture of the whole page with no button chosen, at the page's
    /// size. Null when none could be made.
    still: Option<OpticalMenuPicturePayload>,
    /// The page's buttons.
    buttons: Vec<OpticalMenuButtonPayload>,
}

impl OpticalMenuPagePayload {
    fn new(import_id: &str, page: OpticalMenuPage) -> Self {
        let words_areas = page.words_beside();
        Self {
            number: int(page.number),
            passes_on: page.passes_on,
            width: page.width.into(),
            height: page.height.into(),
            aspect: page.aspect.map(Into::into),
            wide_fit: page.wide_fit.map(Into::into),
            background: page.background.into(),
            still: page
                .still
                .map(|picture| OpticalMenuPicturePayload::new(import_id, picture)),
            buttons: page
                .buttons
                .into_iter()
                .zip(words_areas)
                .map(|(button, area)| OpticalMenuButtonPayload::new(import_id, button, area))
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
    /// The menu's own files, fetched from the disc ahead of its read.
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
    /// The worker does not run the version of Scryer's own ffmpeg that disc
    /// and menu work needs.
    WorkerFfmpegUnsupported,
    /// MakeMKV's library is not installed on the worker.
    LibraryMissing,
    /// MakeMKV did not open the disc.
    OpenFailed,
    /// It took too long.
    TimedOut,
    /// The disc gave no more data for ten minutes while a protected menu was
    /// read from it.
    Stalled,
    /// A clip the menu plays was not found on the disc.
    ClipNotFound,
    /// MakeMKV did not decrypt a clip.
    DecryptFailed,
    /// The disc's copy protection kept the worker from reading its menu before
    /// the read.
    Scrambled,
    /// The disc could not be read.
    DiscUnreadable,
    /// The menu's clips are larger than Scryer takes.
    TooLarge,
    /// The worker's scratch folder has no room for the menu's files:
    /// `aheadFetchCause` has the `expectedBytes` needed and the `actualBytes`
    /// free.
    NoRoom,
    /// No clip of the disc carries a menu.
    NoMenu,
    /// Another job had the drive.
    DriveBusy,
    /// The worker's fetch ended without an answer.
    HelperFailed,
    /// It was stopped, because the drive was needed for something else.
    DriveNeeded,
    /// The menu was fetched, but no page of it could be drawn, as
    /// `pagesOutcome` says.
    Undrawable,
    /// It failed for no named reason.
    Failed,
}

impl From<OpticalMenuFetch> for OpticalMenuFetchValue {
    fn from(value: OpticalMenuFetch) -> Self {
        match value {
            OpticalMenuFetch::Fetched => Self::Fetched,
            OpticalMenuFetch::NoRegistration => Self::NoRegistration,
            OpticalMenuFetch::NotSupported => Self::NotSupported,
            OpticalMenuFetch::WorkerFfmpegUnsupported => Self::WorkerFfmpegUnsupported,
            OpticalMenuFetch::LibraryMissing => Self::LibraryMissing,
            OpticalMenuFetch::OpenFailed => Self::OpenFailed,
            OpticalMenuFetch::TimedOut => Self::TimedOut,
            OpticalMenuFetch::Stalled => Self::Stalled,
            OpticalMenuFetch::ClipNotFound => Self::ClipNotFound,
            OpticalMenuFetch::DecryptFailed => Self::DecryptFailed,
            OpticalMenuFetch::Scrambled => Self::Scrambled,
            OpticalMenuFetch::DiscUnreadable => Self::DiscUnreadable,
            OpticalMenuFetch::TooLarge => Self::TooLarge,
            OpticalMenuFetch::NoRoom => Self::NoRoom,
            OpticalMenuFetch::NoMenu => Self::NoMenu,
            OpticalMenuFetch::DriveBusy => Self::DriveBusy,
            OpticalMenuFetch::HelperFailed => Self::HelperFailed,
            OpticalMenuFetch::DriveNeeded => Self::DriveNeeded,
            OpticalMenuFetch::Undrawable => Self::Undrawable,
            OpticalMenuFetch::Failed => Self::Failed,
        }
    }
}

/// How a worker's work on a disc's menu ended.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuPagesState")]
pub enum OpticalMenuPagesStateValue {
    /// Every page the menu has came.
    Complete,
    /// Something of it is missing, as `stopReason` says; what was made until
    /// then is the menu's.
    Partial,
    /// It gave no pages; `failure` says why.
    Failed,
    /// The worker is newer than Scryer and named an end Scryer does not know.
    Unknown,
}

/// What kept a disc's menu from coming whole.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuPagesStop")]
pub enum OpticalMenuPagesStopValue {
    /// A Java menu whose screens lie too many keys apart.
    Depth,
    /// A Java menu with too many screens.
    Screens,
    /// A Java menu that took more steps than one is given.
    Instructions,
    /// A Java menu that needs more memory or time than one is given.
    LimitReached,
    /// A Java menu that left itself while a way through it was tried.
    Strayed,
    /// A Java menu whose program ended while a way through it was tried.
    PathEnded,
    /// It has more pages than one menu may have.
    PageLimit,
    /// Its pictures are larger than one menu's may be.
    PictureBytesLimit,
    /// Drawing its pages took too long.
    DrawingDeadline,
    /// The video frame of a page could not be taken from the disc.
    BackgroundMissing,
    /// A picture of a page could not be made.
    PicturesMissing,
}

impl From<OpticalMenuPagesPartial> for OpticalMenuPagesStopValue {
    fn from(value: OpticalMenuPagesPartial) -> Self {
        match value {
            OpticalMenuPagesPartial::WalkDepth => Self::Depth,
            OpticalMenuPagesPartial::WalkScreens => Self::Screens,
            OpticalMenuPagesPartial::WalkInstructions => Self::Instructions,
            OpticalMenuPagesPartial::LimitReached => Self::LimitReached,
            OpticalMenuPagesPartial::Strayed => Self::Strayed,
            OpticalMenuPagesPartial::PathEnded => Self::PathEnded,
            OpticalMenuPagesPartial::PageLimit => Self::PageLimit,
            OpticalMenuPagesPartial::PictureBytesLimit => Self::PictureBytesLimit,
            OpticalMenuPagesPartial::DrawingDeadline => Self::DrawingDeadline,
            OpticalMenuPagesPartial::BackgroundMissing => Self::BackgroundMissing,
            OpticalMenuPagesPartial::PicturesMissing => Self::PicturesMissing,
        }
    }
}

/// Why a disc's menu gave no pages.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuPagesFault")]
pub enum OpticalMenuPagesFaultValue {
    /// The disc has no menu.
    NoMenu,
    /// The disc lacks a file the menu needs.
    FileMissing,
    /// A file of it could not be read.
    FileUnreadable,
    /// A file of it is encrypted.
    Scrambled,
    /// A file of it is damaged.
    FileMalformed,
    /// The menu itself is damaged.
    MenuMalformed,
    /// A Java menu whose program is damaged.
    CodeMalformed,
    /// A Java menu whose program does something the worker does not run.
    CodeUnsupported,
    /// It needs more memory or time than one menu is given.
    LimitReached,
    /// The disc names no Java program as its menu.
    NoJavaTitle,
    /// A Java menu whose program ended before it showed anything.
    ProgramEnded,
    /// No page with anything to choose was found.
    NoPage,
    /// It failed for no named reason.
    Failed,
}

impl From<OpticalMenuPagesFault> for OpticalMenuPagesFaultValue {
    fn from(value: OpticalMenuPagesFault) -> Self {
        match value {
            OpticalMenuPagesFault::NoMenu => Self::NoMenu,
            OpticalMenuPagesFault::FileMissing => Self::FileMissing,
            OpticalMenuPagesFault::FileUnreadable => Self::FileUnreadable,
            OpticalMenuPagesFault::Scrambled => Self::Scrambled,
            OpticalMenuPagesFault::FileMalformed => Self::FileMalformed,
            OpticalMenuPagesFault::MenuMalformed => Self::MenuMalformed,
            OpticalMenuPagesFault::CodeMalformed => Self::CodeMalformed,
            OpticalMenuPagesFault::CodeUnsupported => Self::CodeUnsupported,
            OpticalMenuPagesFault::LimitReached => Self::LimitReached,
            OpticalMenuPagesFault::NoJavaTitle => Self::NoJavaTitle,
            OpticalMenuPagesFault::ProgramEnded => Self::ProgramEnded,
            OpticalMenuPagesFault::NoPage => Self::NoPage,
            OpticalMenuPagesFault::Other => Self::Failed,
        }
    }
}

/// How a worker's work on a disc's menu went. The pages it made are the
/// menu's.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPagesOutcome")]
pub struct OpticalMenuPagesOutcomePayload {
    /// How it ended.
    state: OpticalMenuPagesStateValue,
    /// For `PARTIAL`, what kept the rest from coming.
    stop_reason: Option<OpticalMenuPagesStopValue>,
    /// For `FAILED`, why it gave no pages.
    failure: Option<OpticalMenuPagesFaultValue>,
    /// For `FAILED`, the file it failed at, and how. Null when the worker
    /// told no more.
    cause: Option<OpticalReadCausePayload>,
}

/// What the worker of a running menu fetch does that takes long.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuFetchPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalMenuFetchPhaseValue {
    /// It reads a copy-protected menu from the disc.
    ReadingProtectedMenu,
}

impl From<MenuFetchPhase> for OpticalMenuFetchPhaseValue {
    fn from(phase: MenuFetchPhase) -> Self {
        match phase {
            MenuFetchPhase::ReadingProtectedMenu => Self::ReadingProtectedMenu,
        }
    }
}

/// How far a phase of a running menu fetch has come.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuFetchProgress")]
pub struct OpticalMenuFetchProgressPayload {
    /// What the worker does.
    phase: OpticalMenuFetchPhaseValue,
    /// The bytes it has so far.
    read_bytes: Long,
    /// The bytes it needs.
    total_bytes: Long,
}

impl From<MenuFetchProgress> for OpticalMenuFetchProgressPayload {
    fn from(progress: MenuFetchProgress) -> Self {
        Self {
            phase: progress.phase.into(),
            read_bytes: long(progress.read_bytes),
            total_bytes: long(progress.total_bytes),
        }
    }
}

impl From<OpticalMenuPagesState> for OpticalMenuPagesOutcomePayload {
    fn from(state: OpticalMenuPagesState) -> Self {
        let (state, stop_reason, failure) = match state {
            OpticalMenuPagesState::Complete => (OpticalMenuPagesStateValue::Complete, None, None),
            OpticalMenuPagesState::Partial(stop) => {
                (OpticalMenuPagesStateValue::Partial, Some(stop.into()), None)
            }
            OpticalMenuPagesState::Failed(fault) => {
                (OpticalMenuPagesStateValue::Failed, None, Some(fault.into()))
            }
            OpticalMenuPagesState::Unknown(_) => (OpticalMenuPagesStateValue::Unknown, None, None),
        };
        Self {
            state,
            stop_reason,
            failure,
            cause: None,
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
    /// What the menu was drawn from. Null without pages.
    origin: Option<OpticalMenuOriginValue>,
    /// Whether a worker is fetching and drawing the menu ahead of the disc's
    /// read now, which may take many minutes.
    fetching_ahead: bool,
    /// While that runs, how far the long part it is in has come. Null while
    /// it is in none, as once a protected menu is read and is being drawn,
    /// and when none runs.
    ahead_fetch_progress: Option<OpticalMenuFetchProgressPayload>,
    /// How the last fetch ahead of the read ended. Null when none ended.
    ahead_fetch: Option<OpticalMenuFetchValue>,
    /// Why the last fetch ahead of the read ended as `aheadFetch` says, with
    /// the file it failed at. Null when the worker told no more, and after
    /// Scryer restarted.
    ahead_fetch_cause: Option<OpticalReadCausePayload>,
    /// How a worker's work on the menu went. Null before one told.
    pages_outcome: Option<OpticalMenuPagesOutcomePayload>,
}

impl OpticalDiscMenuPayload {
    /// `menu` of the import, with whether it is fetched ahead of the read
    /// now and how the last such fetch ended.
    pub fn new(import_id: &str, menu: OpticalDiscMenu, fetch: MenuFetchStatus) -> Self {
        Self {
            origin: menu.origin.map(Into::into),
            fetching_ahead: fetch.running,
            ahead_fetch_progress: fetch.progress.map(Into::into),
            ahead_fetch: fetch.outcome.map(Into::into),
            ahead_fetch_cause: fetch.cause.map(Into::into),
            status: menu.status.into(),
            pages: menu
                .pages
                .into_iter()
                .map(|page| OpticalMenuPagePayload::new(import_id, page))
                .collect(),
            titles: menu.titles.into_iter().map(Into::into).collect(),
            language: menu.language,
            pages_outcome: menu
                .pages_state
                .map(|state| OpticalMenuPagesOutcomePayload {
                    cause: menu.pages_cause.map(Into::into),
                    ..state.into()
                }),
        }
    }
}

/// What a preview shows.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalPreviewKind")]
pub enum OpticalPreviewKindValue {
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
    /// The disc title, as `opticalDiscTitles` names it.
    title_id: String,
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
        let (kind, title_id, start_ms) = match preview.request {
            OpticalPreviewRequest::ChapterFrames { title_id } => {
                (OpticalPreviewKindValue::ChapterFrames, title_id, None)
            }
            OpticalPreviewRequest::ScrubStrip { title_id } => {
                (OpticalPreviewKindValue::ScrubStrip, title_id, None)
            }
            OpticalPreviewRequest::Clip { title_id, start_ms } => (
                OpticalPreviewKindValue::Clip,
                title_id,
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn how_a_menu_ended_reaches_a_client_with_its_reason() {
        let told = |state| {
            let told = OpticalMenuPagesOutcomePayload::from(state);
            (told.state, told.stop_reason, told.failure)
        };
        assert_eq!(
            told(OpticalMenuPagesState::Complete),
            (OpticalMenuPagesStateValue::Complete, None, None)
        );
        assert_eq!(
            told(OpticalMenuPagesState::Partial(
                OpticalMenuPagesPartial::BackgroundMissing
            )),
            (
                OpticalMenuPagesStateValue::Partial,
                Some(OpticalMenuPagesStopValue::BackgroundMissing),
                None
            )
        );
        assert_eq!(
            told(OpticalMenuPagesState::Failed(
                OpticalMenuPagesFault::Scrambled
            )),
            (
                OpticalMenuPagesStateValue::Failed,
                None,
                Some(OpticalMenuPagesFaultValue::Scrambled)
            )
        );
        assert_eq!(
            told(OpticalMenuPagesState::Unknown("later".to_string())),
            (OpticalMenuPagesStateValue::Unknown, None, None)
        );
    }
}
