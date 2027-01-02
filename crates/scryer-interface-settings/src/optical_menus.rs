//! An optical import's disc menu and its previews as the API gives them.
//! Pictures and preview files are never carried inline: each names the
//! authenticated route that serves it.
use graphql_turbo::{Enum, InputObject, OneofObject, SimpleObject};
#[cfg(feature = "resolvers")]
use scryer_domain::OpticalEarlyStillId;
use scryer_interface_media::types::Long;

use crate::optical_read_cause::OpticalReadCausePayload;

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

/// The route of one still that came ahead of the disc's read.
#[cfg(feature = "resolvers")]
pub fn optical_early_preview_path(import_id: &str, id: OpticalEarlyStillId) -> String {
    let (title, part, sample) = (id.title, id.part.unwrap_or(0), id.sample);
    format!("{OPTICAL_IMPORTS_PATH}/{import_id}/early-previews/{title}/{part}/{sample}")
}

/// What came of an import's early previews.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalEarlyPreviewsState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalEarlyPreviewsStateValue {
    /// Every still of every title came.
    Complete,
    /// Some came, and are good.
    Partial,
    /// None came.
    Failed,
    /// The worker said something this version does not know.
    Unknown,
}

/// Why an early preview, or all of them, did not come.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(
    name = "OpticalEarlyPreviewCause",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum OpticalEarlyPreviewCauseValue {
    /// The work was stopped, most often for a read that wanted the drive.
    Stopped,
    /// The disc's worker makes none.
    NotSupported,
    /// The worker's MakeMKV has no registration.
    NoRegistration,
    /// MakeMKV's library is not installed on the worker, or is too old.
    LibraryMissing,
    /// MakeMKV's library is on the worker and its system would not load it:
    /// it is for another processor, damaged, or not signed as the system asks.
    LibraryNotLoaded,
    /// MakeMKV did not open the disc.
    DiscNotOpened,
    /// The disc could not be read.
    DiscUnreadable,
    /// The drive holds another disc by now, or none.
    DiscChanged,
    /// Something else uses the drive.
    DriveBusy,
    /// The disc names no title that plays.
    NoTitles,
    /// The disc has more titles than are sampled; the rest were left out.
    TitleLimit,
    /// A protected DVD: its previews come during its read.
    Scrambled,
    /// The disc does not say where in the title's clip the place lies.
    NoAccessPoint,
    /// The title's clip is not on the disc, or ends before the place.
    ClipNotFound,
    /// The drive could not read the clip there.
    ClipUnreadable,
    /// MakeMKV did not decrypt the clip there.
    DecryptFailed,
    /// What was read there gave no picture.
    NotDecoded,
    /// The picture is larger than Scryer takes.
    TooLarge,
    /// The worker's scratch folder has no room.
    NoRoom,
    /// It took too long.
    TimedOut,
    /// The process that reads the disc did not start or ended early.
    HelperFailed,
    /// The picture did not reach Scryer, or could not be kept.
    UploadFailed,
    /// The worker gave a reason this version does not know, or none.
    Unknown,
}

/// One still of a title that came ahead of the disc's read.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEarlyStill")]
pub struct OpticalEarlyStillPayload {
    /// Its place among the title's stills, from 0.
    pub(crate) sample: i32,
    /// Where in the title it lies, in milliseconds.
    pub(crate) at_ms: Long,
    /// The title's chapter that starts there, from 1; null when none does.
    pub(crate) chapter: Option<i32>,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header. An AVIF
    /// picture.
    pub(crate) url: String,
    /// Its size in bytes.
    pub(crate) size_bytes: Long,
}

/// One still of a title that did not come.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEarlyStillMissing")]
pub struct OpticalEarlyStillMissingPayload {
    /// Its place among the title's stills, from 0.
    pub(crate) sample: i32,
    /// Why it did not come.
    pub(crate) cause: OpticalEarlyPreviewCauseValue,
}

/// The early previews of one disc title.
#[derive(SimpleObject)]
#[graphql(name = "OpticalTitleEarlyPreviews")]
pub struct OpticalTitleEarlyPreviewsPayload {
    /// The disc title, or the part of one, as `opticalDiscTitles` names it.
    pub(crate) disc_title_id: String,
    /// The stills that came, in the title's order; at most six.
    pub(crate) stills: Vec<OpticalEarlyStillPayload>,
    /// Those that did not, once the work on them ended.
    pub(crate) missing: Vec<OpticalEarlyStillMissingPayload>,
}

/// The stills of a disc's titles that come ahead of its read, on a worker
/// that can take them from the disc in its drive.
#[derive(SimpleObject)]
#[graphql(name = "OpticalEarlyPreviews")]
pub struct OpticalEarlyPreviewsPayload {
    /// Whether more may come now.
    pub(crate) running: bool,
    /// How the last work on them ended; null while none has.
    pub(crate) state: Option<OpticalEarlyPreviewsStateValue>,
    /// Why not all of them came.
    pub(crate) cause: Option<OpticalEarlyPreviewCauseValue>,
    /// By title; at most thirty. A title without any is left out.
    pub(crate) titles: Vec<OpticalTitleEarlyPreviewsPayload>,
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

/// A button's state, as its pictures are drawn.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuButtonState")]
pub enum OpticalMenuButtonStateValue {
    /// As the menu shows it.
    Normal,
    /// While it is highlighted.
    Selected,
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

/// One picture of the menu and where it is drawn on its page.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPicture")]
pub struct OpticalMenuPicturePayload {
    /// The button state it shows.
    pub(crate) state: OpticalMenuButtonStateValue,
    /// Where it is drawn on the page.
    pub(crate) rect: OpticalMenuRectPayload,
    /// Where it is served, from the server's root: a same-origin route that
    /// needs the caller's session in the `Authorization` header. It changes
    /// with the picture.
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
    /// The number, from 1, of the audio stream the button newly selects on
    /// the way. Null when it selects none, which is neither "no audio" nor
    /// the disc's default. Of titles played in turn, what was selected last.
    /// Buttons with one target and different selections are different choices.
    pub(crate) audio: Option<i32>,
    /// The number of the subtitle stream, as `audio`. It does not say whether
    /// subtitles are then shown.
    pub(crate) subtitle: Option<i32>,
    /// The number of the angle, as `audio`. Only a Java menu's buttons give
    /// one.
    pub(crate) angle: Option<i32>,
    /// Whether the disc computes the target while it plays.
    pub(crate) computed: bool,
    /// Whether a worker found the target by running the disc's commands,
    /// which came to it every time.
    pub(crate) by_running: bool,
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
    /// The part of the page's still that shows the button's words where they
    /// stand beside it: its own place is then a highlight alone. Null when
    /// its own place shows them.
    pub(crate) words_area: Option<OpticalMenuRectPayload>,
    /// Its pictures, one per state it has one in: opaque, each laid over the
    /// page's still at its `rect`.
    pub(crate) pictures: Vec<OpticalMenuPicturePayload>,
    /// What it leads to, in the order the disc names them.
    pub(crate) targets: Vec<OpticalMenuTargetPayload>,
    /// The words a Java menu's program wrote on it itself. No picture shows
    /// them. Null when it wrote none, and in every other menu.
    pub(crate) written: Option<String>,
    /// For a button that is not the disc's own but stands for a Java menu
    /// moving on to another page over an edge of this one: that edge. It has
    /// no pictures.
    pub(crate) edge: Option<OpticalMenuEdgeValue>,
    /// Why what a DVD's button leads to could not be settled: every target
    /// of it is then `UNRESOLVED`. Null for any other button.
    pub(crate) depends_on: Option<OpticalMenuDependsOnValue>,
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
    /// The shape to show the page in, its still and every area on it
    /// stretched to it: a DVD's pixels are not square. Null when the page's
    /// size gives its shape, or the shape is not known.
    pub(crate) aspect: Option<OpticalMenuPageAspectValue>,
    /// How the disc lets a `WIDE` page be shown on a 4:3 screen. The page's
    /// areas are those of the wide picture. Null when not known.
    pub(crate) wide_fit: Option<OpticalMenuWideFitValue>,
    /// Whether `still` has the video frame the page is drawn over.
    pub(crate) background: OpticalMenuBackgroundValue,
    /// The picture of the whole page with no button chosen, at the page's
    /// size. Null when none could be made.
    pub(crate) still: Option<OpticalMenuPicturePayload>,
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
    /// The menu's own files, fetched from the disc ahead of its read.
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
    /// The worker does not run the version of Scryer's own ffmpeg that disc
    /// and menu work needs.
    WorkerFfmpegUnsupported,
    /// MakeMKV's library is not installed on the worker.
    LibraryMissing,
    /// MakeMKV's library is on the worker and its system would not load it:
    /// it is for another processor, damaged, or not signed as the system asks.
    LibraryNotLoaded,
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

/// How a worker's work on a disc's menu went. The pages it made are the
/// menu's.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuPagesOutcome")]
pub struct OpticalMenuPagesOutcomePayload {
    /// How it ended.
    pub(crate) state: OpticalMenuPagesStateValue,
    /// For `PARTIAL`, what kept the rest from coming.
    pub(crate) stop_reason: Option<OpticalMenuPagesStopValue>,
    /// For `FAILED`, why it gave no pages.
    pub(crate) failure: Option<OpticalMenuPagesFaultValue>,
    /// For `FAILED`, the file it failed at, and how. Null when the worker
    /// told no more.
    pub(crate) cause: Option<OpticalReadCausePayload>,
}

/// What the worker of a running menu fetch does that takes long.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuFetchPhase", rename_items = "SCREAMING_SNAKE_CASE")]
pub enum OpticalMenuFetchPhaseValue {
    /// It reads a copy-protected menu from the disc.
    ReadingProtectedMenu,
}

/// How far a phase of a running menu fetch has come.
#[derive(SimpleObject)]
#[graphql(name = "OpticalMenuFetchProgress")]
pub struct OpticalMenuFetchProgressPayload {
    /// What the worker does.
    pub(crate) phase: OpticalMenuFetchPhaseValue,
    /// The bytes it has so far.
    pub(crate) read_bytes: Long,
    /// The bytes it needs.
    pub(crate) total_bytes: Long,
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
    /// What the menu was drawn from. Null without pages.
    pub(crate) origin: Option<OpticalMenuOriginValue>,
    /// Whether a worker is fetching and drawing the menu ahead of the disc's
    /// read now, which may take many minutes.
    pub(crate) fetching_ahead: bool,
    /// While that runs, how far the long part it is in has come. Null while
    /// it is in none, as once a protected menu is read and is being drawn,
    /// and when none runs.
    pub(crate) ahead_fetch_progress: Option<OpticalMenuFetchProgressPayload>,
    /// How the last fetch ahead of the read ended. Null when none ended.
    pub(crate) ahead_fetch: Option<OpticalMenuFetchValue>,
    /// Why the last fetch ahead of the read ended as `aheadFetch` says, with
    /// the file it failed at. Null when the worker told no more, and after
    /// Scryer restarted.
    pub(crate) ahead_fetch_cause: Option<OpticalReadCausePayload>,
    /// How a worker's work on the menu went. Null before one told.
    pub(crate) pages_outcome: Option<OpticalMenuPagesOutcomePayload>,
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
    /// The disc title, as `opticalDiscTitles` names it.
    pub(crate) title_id: String,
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

/// The shape a DVD menu page is shown in.
#[derive(Enum, Copy, Clone, Eq, PartialEq, Debug)]
#[graphql(name = "OpticalMenuPageAspect")]
pub enum OpticalMenuPageAspectValue {
    /// 4:3.
    Standard,
    /// 16:9.
    Wide,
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

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_application::optical::{
        OpticalMenuPagesFault, OpticalMenuPagesPartial, OpticalMenuPagesState,
    };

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
