//! An optical import's disc menu and its previews as the API gives them.
//! Pictures and preview files are never carried inline: each names the
//! authenticated route that serves it.

use async_graphql::{Enum, InputObject, OneofObject, SimpleObject};

use scryer_interface_media::types::Long;

/// Where an import's menu pictures and preview files are served, from the
/// server's root.
pub const OPTICAL_IMPORTS_PATH: &str = "/api/optical/imports";

pub(crate) fn long(value: u64) -> Long {
    Long(i64::try_from(value).unwrap_or(i64::MAX))
}

pub(crate) fn int(value: impl TryInto<i32>) -> i32 {
    value.try_into().unwrap_or(i32::MAX)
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

/// Whether one title of an import's disc can be previewed.
#[derive(SimpleObject, Clone, Debug)]
#[graphql(name = "OpticalTitlePreviewAvailability")]
pub struct OpticalTitlePreviewAvailabilityPayload {
    /// The disc title.
    pub title_id: String,
    /// Whether it can be previewed now, or why not.
    pub availability: OpticalPreviewAvailabilityValue,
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
    pub(crate) x: i32,
    /// From the page's top edge.
    pub(crate) y: i32,
    /// Its width.
    pub(crate) width: i32,
    /// Its height.
    pub(crate) height: i32,
}

/// One PNG of the menu and where it is drawn on its page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPicture")]
pub struct OpticalMenuPicturePayload {
    /// The button state it shows.
    pub(crate) state: OpticalMenuButtonStateValue,
    /// Where it is drawn on the page.
    pub(crate) rect: OpticalMenuRectPayload,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header. It changes
    /// when the menu is drawn again from other clips.
    pub(crate) url: String,
}

/// What one target of a button resolves to.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuResolvedTarget")]
pub struct OpticalMenuResolvedTargetPayload {
    /// What it resolves to.
    pub(crate) kind: OpticalMenuResolvedKindValue,
    /// For `TITLES`, the disc titles it plays, by the ids
    /// `opticalDiscTitles` gives them, in the order the disc names them.
    pub(crate) title_ids: Vec<String>,
    /// For `TITLES` on a chapter target, the chapter, from 1, it starts at,
    /// counted within the title in `titleIds`.
    pub(crate) chapter: Option<i32>,
    /// For `PAGE`, the page's number in the menu's pages.
    pub(crate) page: Option<i32>,
    /// For `TITLES`, whether the titles play one after another as a "play
    /// all": the button stands for none of them alone.
    pub(crate) play_all: bool,
}

/// One target of a button: what the menu names, and what it resolves to.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuTarget")]
pub struct OpticalMenuTargetPayload {
    /// What the menu names.
    pub(crate) kind: OpticalMenuTargetKindValue,
    /// The playlist, title, page, object or chapter's title number the menu
    /// names; null when it names none.
    pub(crate) number: Option<i32>,
    /// The chapter a chapter target names.
    pub(crate) chapter: Option<i32>,
    /// The DVD title set a menu target names.
    pub(crate) title_set: Option<i32>,
    /// Whether the disc computes the target while it plays.
    pub(crate) computed: bool,
    /// What it resolves to.
    pub(crate) resolved: OpticalMenuResolvedTargetPayload,
}

/// One button of a menu page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuButton")]
pub struct OpticalMenuButtonPayload {
    /// The button's number in its page's buttons, from 0.
    pub(crate) number: i32,
    /// Whether the button acts as soon as it is selected: a page whose
    /// buttons all do only passes on.
    pub(crate) auto_action: bool,
    /// Its hot zone on the page.
    pub(crate) rect: OpticalMenuRectPayload,
    /// The part of the page that shows the button once it is cut from the
    /// page's `BACKGROUND` preview: where its words were read, else its own
    /// place. Null when a picture of its own shows it. The disc painted such
    /// a button's words into the page, and its pictures are only a
    /// highlight.
    pub(crate) background_area: Option<OpticalMenuRectPayload>,
    /// Its pictures, one per state it has one in. A picture may be fully
    /// transparent when the disc draws the button into the video.
    pub(crate) pictures: Vec<OpticalMenuPicturePayload>,
    /// What it leads to, in the order the disc names them.
    pub(crate) targets: Vec<OpticalMenuTargetPayload>,
}

/// One page of a disc menu.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPage")]
pub struct OpticalMenuPagePayload {
    /// The page's number in the menu's pages, from 0.
    pub(crate) number: i32,
    /// Whether the page only passes on to another: it has buttons and every
    /// one acts as soon as it is selected. It is never shown for a choice.
    pub(crate) passes_on: bool,
    /// The page's width in pixels.
    pub(crate) width: i32,
    /// The page's height in pixels.
    pub(crate) height: i32,
    /// Whether the disc names a frame the page is drawn over, which a
    /// `BACKGROUND` preview makes.
    pub(crate) has_background: bool,
    /// Every button drawn at page size over a transparent page, one per
    /// state.
    pub(crate) composites: Vec<OpticalMenuPicturePayload>,
    /// The page's buttons.
    pub(crate) buttons: Vec<OpticalMenuButtonPayload>,
}

/// A button, by its page's number and its own.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuButtonRef")]
pub struct OpticalMenuButtonRefPayload {
    /// The page's number.
    pub(crate) page: i32,
    /// The button's number in the page.
    pub(crate) button: i32,
}

/// The buttons that lead to one disc title.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuTitleButtons")]
pub struct OpticalMenuTitleButtonsPayload {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) title_id: String,
    /// The buttons that play it.
    pub(crate) buttons: Vec<OpticalMenuButtonRefPayload>,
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
    /// It failed for no named reason.
    Failed,
}

/// An import's disc menu.
#[derive(SimpleObject)]
#[graphql(name = "OpticalDiscMenu")]
pub struct OpticalDiscMenuPayload {
    /// What Scryer knows of the menu.
    pub(crate) status: OpticalMenuStatusValue,
    /// The menu's pages, in order; empty unless `AVAILABLE`.
    pub(crate) pages: Vec<OpticalMenuPagePayload>,
    /// For each disc title a button leads to, those buttons.
    pub(crate) titles: Vec<OpticalMenuTitleButtonsPayload>,
    /// The menu language it was read and drawn in, a two-letter code: the
    /// instance's metadata language where the disc has it, else the disc's
    /// first. Null when the disc names none.
    pub(crate) language: Option<String>,
    /// What the menu was drawn from. Null before it is drawn, and for one
    /// drawn before Scryer kept this.
    pub(crate) origin: Option<OpticalMenuOriginValue>,
    /// Whether the menu is being fetched from the disc ahead of its read
    /// now.
    pub(crate) fetching_ahead: bool,
    /// How the last fetch ahead of the read ended. Null when none ended.
    pub(crate) ahead_fetch: Option<OpticalMenuFetchValue>,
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

/// One file of a finished preview.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreviewFile")]
pub struct OpticalPreviewFilePayload {
    /// The file's index in its preview: a sheet or frame in order, or 0 for
    /// a clip.
    pub(crate) index: i32,
    /// Its size in bytes.
    pub(crate) size_bytes: Long,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header and answers
    /// byte ranges.
    pub(crate) url: String,
}

/// One preview of an import.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreview")]
pub struct OpticalPreviewPayload {
    /// The preview's number in its import.
    pub(crate) number: i32,
    /// What it shows.
    pub(crate) kind: OpticalPreviewKindValue,
    /// For `BACKGROUND`, the menu page's number.
    pub(crate) page: Option<i32>,
    /// For a title's preview, the disc title, as `opticalDiscTitles` names
    /// it.
    pub(crate) title_id: Option<String>,
    /// For `CLIP`, where it starts in the title, in milliseconds.
    pub(crate) start_ms: Option<Long>,
    /// Where it is.
    pub(crate) state: OpticalPreviewStateValue,
    /// The `OPTICAL_*` code a failed preview ended with.
    pub(crate) reason_code: Option<String>,
    /// The media type of its files: `image/avif` for stills, `video/mp4`
    /// for a clip.
    pub(crate) media_type: String,
    /// Its files once `READY`, by index; empty before.
    pub(crate) files: Vec<OpticalPreviewFilePayload>,
}

/// The frame a menu page is drawn over.
#[derive(InputObject)]
#[graphql(name = "OpticalBackgroundPreviewInput")]
pub struct OpticalBackgroundPreviewInput {
    /// The page's number in the menu's pages.
    pub(crate) page: u32,
}

/// A preview of one disc title.
#[derive(InputObject)]
#[graphql(name = "OpticalTitlePreviewInput")]
pub struct OpticalTitlePreviewInput {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) title_id: String,
}

/// A clip of one disc title.
#[derive(InputObject)]
#[graphql(name = "OpticalClipPreviewInput")]
pub struct OpticalClipPreviewInput {
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) title_id: String,
    /// Where the clip starts in the title, in milliseconds.
    pub(crate) start_ms: Long,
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

/// A ticket that opens one preview file for a player that cannot send the
/// session, until it lapses.
#[derive(SimpleObject)]
#[graphql(name = "OpticalPreviewTicket")]
pub struct OpticalPreviewTicketPayload {
    /// The ticket, sent as the file route's `ticket` query parameter.
    pub(crate) ticket: String,
    /// When it lapses; a new one is asked for then.
    pub(crate) expires_at: chrono::DateTime<chrono::Utc>,
}
