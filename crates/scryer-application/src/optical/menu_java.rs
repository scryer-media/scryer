//! A Blu-ray's Java menu: what each of its items plays and the keys that
//! reach it, found by running the menu, with a picture of each item.
//!
//! Such a menu has no pages to draw. Its files come in the frame an ordinary
//! menu's clips come in ([`super::early_menu`]) and are run in a bounded
//! interpreter, off the async runtime and one disc at a time. What that found
//! is kept with the rest of the import's menu, in the same index
//! ([`super::OpticalDiscMenu::java`]), and the pictures beside the other
//! pictures, under names built from a playlist's number. It is an aid to the
//! person who maps the disc: nothing is named or assigned by it, and an item
//! belongs to a disc title only by the number of the playlist it plays.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::previews::OpticalPreviews;
use super::refusal::OpticalReason;

/// The most items kept of one menu. A menu has one for each thing it plays;
/// this only bounds a broken or hostile disc.
pub const MAX_JAVA_ITEMS: usize = 512;
/// The most texts kept of one item, and the most characters of each.
const MAX_ITEM_TEXTS: usize = 16;
const MAX_TEXT_CHARS: usize = 200;

/// A key of the remote control, as a menu is run with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalRemoteKey {
    Up,
    Down,
    Left,
    Right,
    Enter,
    Popup,
    TopMenu,
}

/// Why running a menu stopped before every screen was tried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalJavaMenuStop {
    /// Its screens lie too many keys apart.
    Depth,
    /// It has too many screens.
    Screens,
    /// It took more steps than one menu is given.
    Instructions,
}

/// Why a menu could not be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OpticalJavaMenuFault {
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
    /// The run failed for no named reason.
    Failed,
}

/// How running a menu ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", content = "reason", rename_all = "snake_case")]
pub enum OpticalJavaMenuState {
    /// Every screen was tried.
    Complete,
    /// It stopped early; what it found until then is listed.
    Partial(OpticalJavaMenuStop),
    /// Nothing could be found.
    Failed(OpticalJavaMenuFault),
}

/// Where an item's picture is on the menu's screen, in pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalJavaPicture {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// The menu item that plays one playlist, by the fewest keys.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalJavaMenuItem {
    pub playlist: u32,
    /// The disc title that is this playlist, by its number or as one the
    /// title stands for, as `optical_disc_titles` names it. `None` when the
    /// disc has no such title.
    pub title_id: Option<String>,
    /// The keys that reach and choose it, from the menu's start.
    pub keys: Vec<OpticalRemoteKey>,
    /// Its picture ([`java_picture_file_name`]); `None` when the menu does
    /// not tell the chosen item from its neighbours, or draws it without an
    /// image.
    pub picture: Option<OpticalJavaPicture>,
    /// What the item says where the menu draws it as text.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub texts: Vec<String>,
}

/// What running a disc's Java menu found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpticalJavaMenu {
    pub state: OpticalJavaMenuState,
    /// Its items by playlist number, one for each playlist, at most
    /// [`MAX_JAVA_ITEMS`].
    pub items: Vec<OpticalJavaMenuItem>,
}

/// The name in `previews/menu/` of the picture of the item that plays
/// `playlist`.
pub fn java_picture_file_name(playlist: u32) -> String {
    format!("j{playlist}.png")
}

/// The PNG of the kept menu's item that plays `playlist`.
pub(super) fn java_picture_blocking(
    previews: &OpticalPreviews,
    scratch: &Path,
    id: &str,
    playlist: u32,
) -> Result<Vec<u8>, OpticalReason> {
    super::menu::cached_menu_blocking(previews, scratch, id)?
        .as_ref()
        .and_then(|menu| menu.java.as_ref())
        .and_then(|java| java.items.iter().find(|item| item.playlist == playlist))
        .and_then(|item| item.picture)
        .ok_or(OpticalReason::MenuPictureNotFound)?;
    let path = super::menu::menu_folder(scratch, id)
        .ok_or(OpticalReason::ImportNotFound)?
        .join(java_picture_file_name(playlist));
    scryer_disk::Disk::process()
        .read_blocking(&path)
        .map_err(|_| OpticalReason::MenuPictureNotFound)
}

#[cfg(feature = "runtime-media-analysis")]
pub(super) mod walking {
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::time::Instant;

    use scryer_image_processing::Rgba8;
    use scryer_transcode_bdj::{
        BdjError, DiscEntry, DiscTree, EntryKind, Label, Labelled, Limits, MemoryDisc, MenuMap,
        MenuPath, ReadFault, Rect, RemoteKey, RunEnd, WalkLimits, WalkStop, image_resource,
        walk_menu_until,
    };
    use scryer_transcode_menu::{IMAGE_SIDE_LIMIT, Picture};

    use super::*;
    use crate::optical::folder;
    use crate::optical::menu::{
        self, MENU_CACHE_BYTES, MENU_DRAW_DEADLINE, OpticalDiscMenu, OpticalMenuOrigin,
        OpticalMenuStatus, PREVIEWS_FOLDER,
    };
    use crate::optical::menu_targets::MenuDisc;

    /// The steps one menu is given. The largest one measured took 17 billion.
    const WALK_INSTRUCTIONS: u64 = 30_000_000_000;
    /// The memory a walk may keep runs in to go on from.
    const WALK_SNAPSHOT_BYTES: u64 = 512 << 20;
    /// The most images drawn into one picture.
    const MAX_PICTURE_PARTS: usize = 512;
    /// The most bytes of decoded images held while pictures are made. An
    /// image is most often a sheet that many items are parts of.
    const DECODED_BYTES: usize = 128 << 20;
    /// The most images of a menu remembered at once, those that could not be
    /// decoded included.
    const DECODED_IMAGES: usize = 1_024;
    /// The most bytes the pictures of one menu may hold before they are
    /// written.
    const PICTURES_BYTES: usize = 64 << 20;

    /// The Java menu's files of a frame. A worker names them in upper case
    /// while a disc's program asks for them in any, so both are looked at in
    /// upper case.
    #[derive(Default)]
    pub(crate) struct FrameDisc(MemoryDisc);

    impl FrameDisc {
        pub(crate) fn insert(&mut self, path: &str, bytes: &[u8]) {
            self.0.insert(path.to_ascii_uppercase(), bytes);
        }
    }

    impl DiscTree for FrameDisc {
        fn stat(&self, path: &str) -> Option<EntryKind> {
            self.0.stat(&path.to_ascii_uppercase())
        }

        fn read(&self, path: &str) -> Result<Vec<u8>, ReadFault> {
            self.0.read(&path.to_ascii_uppercase())
        }

        fn list(&self, path: &str) -> Vec<DiscEntry> {
            self.0.list(&path.to_ascii_uppercase())
        }
    }

    /// What a menu's run found, with the PNG of each item that has one.
    #[derive(Debug)]
    pub(crate) struct WalkedMenu {
        pub(crate) menu: OpticalJavaMenu,
        pub(crate) pictures: Vec<(u32, Vec<u8>)>,
    }

    impl WalkedMenu {
        fn failed(fault: OpticalJavaMenuFault) -> Self {
            Self {
                menu: OpticalJavaMenu {
                    state: OpticalJavaMenuState::Failed(fault),
                    items: Vec::new(),
                },
                pictures: Vec::new(),
            }
        }
    }

    /// What became of a frame with a Java menu's files.
    #[derive(Debug)]
    pub(crate) enum Walk {
        Done(WalkedMenu),
        /// `stop` said so: nothing of it is kept.
        Stopped,
        /// The import's menu was run before.
        KnownAlready,
    }

    /// Run the Java menu whose files `frame` carries, for minutes. Blocks;
    /// ends soon after `stop` says so. Holds the files once, beside what the
    /// run itself takes.
    pub(crate) fn walk_frame_blocking(
        previews: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        frame: Vec<u8>,
        stop: &dyn Fn() -> bool,
    ) -> Result<Walk, OpticalReason> {
        let kept = menu::cached_menu_blocking(previews, scratch, id)?;
        if let Some(java) = kept.as_ref().and_then(|menu| menu.java.as_ref()) {
            match java.state {
                OpticalJavaMenuState::Complete | OpticalJavaMenuState::Partial(_) => {
                    return Ok(Walk::KnownAlready);
                }
                OpticalJavaMenuState::Failed(_) => {}
            }
        }
        let mut disc = FrameDisc::default();
        {
            // Every file's digest is checked here, before a byte is used.
            let files = scryer_transcode_link::menu_clips::decode(&frame)
                .map_err(|_| OpticalReason::ReadIncomplete)?;
            let listing = folder::read_listing_blocking(scratch, id)?;
            let listed: HashMap<String, u64> = listing
                .files
                .iter()
                .filter(|file| scryer_transcode_link::menu_clips::is_java_menu_file(&file.path))
                .map(|file| (file.path.to_ascii_uppercase(), file.length))
                .collect();
            for (file, bytes) in files.iter() {
                if !scryer_transcode_link::menu_clips::is_java_menu_file(&file.path) {
                    continue;
                }
                // The listing leaves out folders a read does not copy.
                if listed
                    .get(&file.path.to_ascii_uppercase())
                    .is_some_and(|length| *length != file.length)
                {
                    return Err(OpticalReason::DiscChanged);
                }
                disc.insert(&file.path, bytes);
            }
        }
        drop(frame);
        let disc = Rc::new(disc);
        let limits = WalkLimits {
            instructions: WALK_INSTRUCTIONS,
            snapshot_bytes: WALK_SNAPSHOT_BYTES,
            ..WalkLimits::default()
        };
        let walked = walk_menu_until(disc.clone(), Limits::default(), &limits, stop);
        if stop() {
            return Ok(Walk::Stopped);
        }
        let map = match walked {
            Ok(map) => map,
            Err(error) => {
                tracing::info!(optical_import_id = id, %error, "a disc's Java menu could not be run");
                return Ok(Walk::Done(WalkedMenu::failed(fault_of(&error))));
            }
        };
        tracing::info!(
            optical_import_id = id,
            playlists = map.playlists.len(),
            screens = map.screens,
            untried = map.untried,
            instructions = map.usage.instructions,
            "a disc's Java menu was run"
        );
        let resources = Limits::default();
        let deadline = Instant::now() + MENU_DRAW_DEADLINE;
        let walked = read_map(
            &map,
            &|| stop() || Instant::now() >= deadline,
            &mut |name| image_resource(&*disc, &resources, name).ok().flatten(),
        );
        if stop() {
            return Ok(Walk::Stopped);
        }
        Ok(walked.map_or(Walk::Stopped, Walk::Done))
    }

    /// The items of `map` with their pictures, not yet joined to the disc's
    /// titles, the files of its images read by `image`. Once `late` says so
    /// the items left get no picture. `None` for the map of a walk that was
    /// cancelled.
    pub(crate) fn read_map(
        map: &MenuMap,
        late: &dyn Fn() -> bool,
        image: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
    ) -> Option<WalkedMenu> {
        let state = match map.stopped {
            None => OpticalJavaMenuState::Complete,
            Some(WalkStop::Depth) => OpticalJavaMenuState::Partial(OpticalJavaMenuStop::Depth),
            Some(WalkStop::Screens) => OpticalJavaMenuState::Partial(OpticalJavaMenuStop::Screens),
            Some(WalkStop::Instructions) => {
                OpticalJavaMenuState::Partial(OpticalJavaMenuStop::Instructions)
            }
            Some(WalkStop::Cancelled) => return None,
        };
        // A run that ended before the first key, with nothing found, never
        // showed a menu.
        if map.playlists.is_empty()
            && let Some(ended) = map.faults.iter().find(|fault| fault.keys.is_empty())
        {
            return Some(WalkedMenu::failed(match &ended.end {
                RunEnd::Failed(error) => fault_of(error),
                RunEnd::Idle
                | RunEnd::LeftJava { .. }
                | RunEnd::UncaughtException { .. }
                | RunEnd::Finished => OpticalJavaMenuFault::ProgramEnded,
            }));
        }
        let mut images = Images::default();
        let (mut items, mut pictures, mut bytes) = (Vec::new(), Vec::new(), 0_usize);
        for list in &map.playlists {
            if items.len() >= MAX_JAVA_ITEMS {
                tracing::warn!(
                    playlists = map.playlists.len(),
                    kept = MAX_JAVA_ITEMS,
                    "a disc's Java menu plays more than is kept"
                );
                break;
            }
            let Some((path, keys)) = list
                .paths
                .iter()
                .find_map(|path| Some((path, keys_of(path)?)))
            else {
                continue;
            };
            let drawn = (!late() && bytes < PICTURES_BYTES)
                .then(|| compose(&path.highlighted, &mut |name| images.get(name, image)))
                .flatten();
            let picture = drawn.and_then(|(drawn, (x, y))| {
                let png = drawn.to_png().ok()?;
                bytes = bytes.saturating_add(png.len());
                pictures.push((list.playlist, png));
                Some(OpticalJavaPicture {
                    x,
                    y,
                    width: drawn.width,
                    height: drawn.height,
                })
            });
            items.push(OpticalJavaMenuItem {
                playlist: list.playlist,
                title_id: None,
                keys,
                picture,
                texts: texts_of(&path.highlighted),
            });
        }
        Some(WalkedMenu {
            menu: OpticalJavaMenu { state, items },
            pictures,
        })
    }

    /// The keys of `path`; `None` when it needs one no menu is run with.
    fn keys_of(path: &MenuPath) -> Option<Vec<OpticalRemoteKey>> {
        path.keys
            .iter()
            .map(|key| match key {
                RemoteKey::Up => Some(OpticalRemoteKey::Up),
                RemoteKey::Down => Some(OpticalRemoteKey::Down),
                RemoteKey::Left => Some(OpticalRemoteKey::Left),
                RemoteKey::Right => Some(OpticalRemoteKey::Right),
                RemoteKey::Enter => Some(OpticalRemoteKey::Enter),
                RemoteKey::Popup => Some(OpticalRemoteKey::Popup),
                RemoteKey::TopMenu => Some(OpticalRemoteKey::TopMenu),
                RemoteKey::Red
                | RemoteKey::Green
                | RemoteKey::Yellow
                | RemoteKey::Blue
                | RemoteKey::Digit(_)
                | RemoteKey::Play
                | RemoteKey::Stop
                | RemoteKey::Rewind
                | RemoteKey::FastForward
                | RemoteKey::Previous
                | RemoteKey::Next
                | RemoteKey::StillOff
                | RemoteKey::SecondaryAudio
                | RemoteKey::SecondaryVideo
                | RemoteKey::Subtitles => None,
            })
            .collect()
    }

    fn texts_of(labels: &[Labelled]) -> Vec<String> {
        labels
            .iter()
            .filter_map(|label| match &label.label {
                Label::Text { text } => Some(text.trim()),
                Label::Image { .. } => None,
            })
            .filter(|text| !text.is_empty())
            .take(MAX_ITEM_TEXTS)
            .map(|text| text.chars().take(MAX_TEXT_CHARS).collect())
            .collect()
    }

    fn fault_of(error: &BdjError) -> OpticalJavaMenuFault {
        match error {
            BdjError::MissingFile { .. } => OpticalJavaMenuFault::FileMissing,
            BdjError::UnreadableFile { .. } => OpticalJavaMenuFault::FileUnreadable,
            BdjError::MalformedFile { .. } => OpticalJavaMenuFault::FileMalformed,
            BdjError::MalformedClass { .. } | BdjError::MalformedCode { .. } => {
                OpticalJavaMenuFault::CodeMalformed
            }
            BdjError::UnsupportedInstruction { .. } => OpticalJavaMenuFault::CodeUnsupported,
            BdjError::Limit { .. } => OpticalJavaMenuFault::LimitReached,
            BdjError::NoJavaTitle => OpticalJavaMenuFault::NoJavaTitle,
        }
    }

    /// The images of a menu decoded lately.
    #[derive(Default)]
    struct Images {
        /// `None` for one that cannot be decoded.
        decoded: HashMap<String, Option<Rc<Rgba8>>>,
        bytes: usize,
    }

    impl Images {
        fn get(
            &mut self,
            name: &str,
            file: &mut dyn FnMut(&str) -> Option<Vec<u8>>,
        ) -> Option<Rc<Rgba8>> {
            if let Some(known) = self.decoded.get(name) {
                return known.clone();
            }
            let image = file(name).and_then(|bytes| decode(&bytes)).map(Rc::new);
            let size = image.as_ref().map_or(0, |image| image.as_bytes().len());
            if self.bytes.saturating_add(size) > DECODED_BYTES
                || self.decoded.len() >= DECODED_IMAGES
            {
                self.decoded.clear();
                self.bytes = 0;
            }
            self.bytes = self.bytes.saturating_add(size);
            self.decoded.insert(name.to_owned(), image.clone());
            image
        }
    }

    /// An image file of a disc, its size checked before it is decoded.
    fn decode(bytes: &[u8]) -> Option<Rgba8> {
        let side = u64::from(IMAGE_SIDE_LIMIT);
        let pixels = side * side;
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            scryer_image_processing::png::decode_png(bytes, pixels).ok()
        } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
            scryer_image_processing::jpeg::decode_jpeg(bytes, pixels).ok()
        } else {
            None
        }
    }

    /// A rectangle in pixels, its right and bottom edges past its last.
    #[derive(Clone, Copy)]
    struct Area {
        left: i64,
        top: i64,
        right: i64,
        bottom: i64,
    }

    impl Area {
        /// `None` for an empty one.
        fn of(rect: &Rect) -> Option<Self> {
            (rect.width > 0 && rect.height > 0).then(|| Self {
                left: i64::from(rect.x),
                top: i64::from(rect.y),
                right: i64::from(rect.x) + i64::from(rect.width),
                bottom: i64::from(rect.y) + i64::from(rect.height),
            })
        }

        fn width(&self) -> i64 {
            self.right - self.left
        }

        fn height(&self) -> i64 {
            self.bottom - self.top
        }
    }

    /// The images of `labels` drawn over one another where the menu has them,
    /// cut to the part of the screen they cover, and where on the screen that
    /// starts. `None` when they show nothing.
    pub(crate) fn compose(
        labels: &[Labelled],
        image: &mut dyn FnMut(&str) -> Option<Rc<Rgba8>>,
    ) -> Option<(Picture, (u16, u16))> {
        let parts: Vec<(&str, Area, Area)> = labels
            .iter()
            .filter_map(|label| match &label.label {
                Label::Image { name, source } => {
                    Some((name.as_str(), Area::of(source)?, Area::of(&label.place)?))
                }
                Label::Text { .. } => None,
            })
            .take(MAX_PICTURE_PARTS)
            .collect();
        // Nothing left of or above the screen is seen.
        let side = i64::from(IMAGE_SIDE_LIMIT);
        let shown = Area {
            left: parts.iter().map(|(.., at)| at.left).min()?.max(0),
            top: parts.iter().map(|(.., at)| at.top).min()?.max(0),
            right: parts.iter().map(|(.., at)| at.right).max()?.min(side),
            bottom: parts.iter().map(|(.., at)| at.bottom).max()?.min(side),
        };
        let width = usize::try_from(shown.width())
            .ok()
            .filter(|side| *side > 0)?;
        let height = usize::try_from(shown.height())
            .ok()
            .filter(|side| *side > 0)?;
        let mut canvas = vec![0_u8; width.checked_mul(height)?.checked_mul(4)?];
        for (name, source, at) in &parts {
            if let Some(image) = image(name) {
                draw(&mut canvas, width, &shown, &image, source, at);
            }
        }
        let (picture, (left, top)) = cut(&canvas, width)?;
        let at = |start: i64, cut: usize| u16::try_from(start + i64::try_from(cut).ok()?).ok();
        Some((picture, (at(shown.left, left)?, at(shown.top, top)?)))
    }

    /// Draw the part `source` of `image` at `at` on a canvas that shows
    /// `shown`, `width` pixels wide: the nearest pixel where the menu scales.
    fn draw(
        canvas: &mut [u8],
        width: usize,
        shown: &Area,
        image: &Rgba8,
        source: &Area,
        at: &Area,
    ) {
        let view = image.view();
        let columns = at.left.max(shown.left)..at.right.min(shown.right);
        for (row, y) in canvas.chunks_exact_mut(width * 4).zip(shown.top..) {
            if y < at.top || y >= at.bottom {
                continue;
            }
            let from = source.top + (y - at.top) * source.height() / at.height();
            let Some(from) = u32::try_from(from)
                .ok()
                .filter(|from| *from < image.height())
            else {
                continue;
            };
            let pixels = view.row(from);
            for x in columns.clone() {
                let column = source.left + (x - at.left) * source.width() / at.width();
                let pixel = usize::try_from(column)
                    .ok()
                    .and_then(|column| pixels.chunks_exact(4).nth(column));
                let under = usize::try_from(x - shown.left)
                    .ok()
                    .and_then(|x| row.get_mut(x * 4..x * 4 + 4));
                if let (Some(pixel), Some(under)) = (pixel, under) {
                    blend(under, pixel);
                }
            }
        }
    }

    /// `over` on top of `under`, both of straight alpha.
    fn blend(under: &mut [u8], over: &[u8]) {
        let ([red, green, blue, alpha], &[over_red, over_green, over_blue, over_alpha]) =
            (under, over)
        else {
            return;
        };
        if over_alpha == 0 {
            return;
        }
        let (a, b) = (
            u32::from(over_alpha) * 255,
            u32::from(*alpha) * (255 - u32::from(over_alpha)),
        );
        // Above zero, since `a` is.
        let whole = a + b;
        for (channel, over) in [(red, over_red), (green, over_green), (blue, over_blue)] {
            let mixed = (u32::from(over) * a + u32::from(*channel) * b + whole / 2) / whole;
            *channel = u8::try_from(mixed).unwrap_or(u8::MAX);
        }
        *alpha = u8::try_from((whole + 127) / 255).unwrap_or(u8::MAX);
    }

    /// `canvas`, `width` pixels wide, without the empty rows and columns
    /// around what it shows, and how many of each were cut before it; `None`
    /// when it shows nothing.
    fn cut(canvas: &[u8], width: usize) -> Option<(Picture, (usize, usize))> {
        let seen = |row: &[u8]| {
            let mut pixels = row.chunks_exact(4).map(|pixel| pixel.last() != Some(&0));
            let first = pixels.clone().position(|seen| seen)?;
            Some((first, pixels.rposition(|seen| seen)?))
        };
        let (mut rows, mut columns) = (None, None);
        for (y, row) in canvas.chunks_exact(width * 4).enumerate() {
            let Some((first, last)) = seen(row) else {
                continue;
            };
            rows = Some(rows.map_or((y, y), |(top, _)| (top, y)));
            columns = Some(
                columns.map_or((first, last), |(left, right): (usize, usize)| {
                    (left.min(first), right.max(last))
                }),
            );
        }
        let ((top, bottom), (left, right)) = (rows?, columns?);
        let rgba: Vec<u8> = canvas
            .chunks_exact(width * 4)
            .skip(top)
            .take(bottom - top + 1)
            .filter_map(|row| row.get(left * 4..(right + 1) * 4))
            .flatten()
            .copied()
            .collect();
        let picture = Picture {
            width: u16::try_from(right - left + 1).ok()?,
            height: u16::try_from(bottom - top + 1).ok()?,
            rgba,
        };
        Some((picture, (left, top)))
    }

    /// Keep what running the import's menu found with the rest of its menu:
    /// its items joined to the disc's titles, each picture, then the index
    /// that lists it. A disc whose read found another menu than a Java one
    /// keeps that. The caller holds the import's folder lock.
    pub(crate) fn keep_walked_blocking(
        previews: &OpticalPreviews,
        scratch: &Path,
        id: &str,
        walked: WalkedMenu,
    ) -> Result<(), OpticalReason> {
        let mut kept = match menu::cached_menu_blocking(previews, scratch, id)? {
            Some(before) if before.status == OpticalMenuStatus::Java => {
                OpticalDiscMenu::clone(&before)
            }
            Some(_) => return Ok(()),
            None => {
                let mut java = OpticalDiscMenu::of(OpticalMenuStatus::Java);
                java.origin = Some(OpticalMenuOrigin::LibraryFetch);
                java
            }
        };
        let import = folder::import_folder(scratch, id).ok_or(OpticalReason::ImportNotFound)?;
        let menus = menu::menu_folder(scratch, id).ok_or(OpticalReason::ImportNotFound)?;
        menu::ensure_folder_blocking(&import.join(PREVIEWS_FOLDER))?;
        menu::ensure_folder_blocking(&menus)?;
        let WalkedMenu { mut menu, pictures } = walked;
        let metadata = menu::reading::navigation_disc_blocking(scratch, id);
        let disc = MenuDisc::new(&metadata);
        for item in &mut menu.items {
            item.title_id = disc.title_of(&format!("{:05}", item.playlist));
        }
        let mut written = 0_u64;
        for (playlist, png) in &pictures {
            written = written.saturating_add(png.len() as u64);
            if written > MENU_CACHE_BYTES {
                if let Some(item) = menu.items.iter_mut().find(|i| i.playlist == *playlist) {
                    item.picture = None;
                }
                continue;
            }
            scryer_disk::Disk::process()
                .write_durable_blocking(
                    &menus.join(java_picture_file_name(*playlist)),
                    png,
                    scryer_disk::Replace::Allowed,
                    scryer_disk::Access::OwnerOnly,
                )
                .map_err(|_| OpticalReason::ReadIncomplete)?;
        }
        kept.java = Some(menu);
        menu::write_index_blocking(previews, scratch, id, kept).map(|_| ())
    }
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "menu_java_tests.rs"]
mod tests;
