//! Season posters and episode title cards on media servers.
//!
//! Scryer stores no artwork for seasons, so the image a season's countdown
//! badge is drawn on is the one the media server shows. It is read once,
//! before the first badge, kept on disk, and uploaded back unchanged to
//! restore the item. An episode in a library with episode overlays on is
//! drawn on Scryer's own episode master instead, and restored with the plain
//! master; nothing is read from the server for it.

use chrono::{DateTime, Utc};
use scryer_domain::MediaServerPlaybackEntityKind;

use super::ports::PlexPosterItem;
use super::push_format::{PushImageFormat, PushShape};

/// A media-server item whose own image a badge is drawn on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ItemArtworkKind {
    /// A season, whose image is its poster.
    #[default]
    Season,
    /// An episode, whose image is its title card (still).
    Episode,
}

impl ItemArtworkKind {
    /// The kind of a `media_server_playback_items` row; titles have stored
    /// artwork and go through the title calls instead.
    pub fn of(kind: MediaServerPlaybackEntityKind) -> Option<Self> {
        match kind {
            MediaServerPlaybackEntityKind::Season => Some(Self::Season),
            MediaServerPlaybackEntityKind::Episode => Some(Self::Episode),
            MediaServerPlaybackEntityKind::Title => None,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Season => "season",
            Self::Episode => "episode",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "season" => Some(Self::Season),
            "episode" => Some(Self::Episode),
            _ => None,
        }
    }

    /// Season posters are portrait; episode title cards are 16:9.
    pub const fn shape(self) -> PushShape {
        match self {
            Self::Season => PushShape::Portrait,
            Self::Episode => PushShape::Landscape,
        }
    }

    pub const ALL: [Self; 2] = [Self::Season, Self::Episode];
}

/// The image a server shows for an item, with the tag it shows it under.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemArtwork {
    pub bytes: Vec<u8>,
    /// Plex's `thumb`, the Jellyfin or Emby primary image tag, or Silo's
    /// thumbhash. Compared with the tag recorded after an upload, it tells
    /// an image Scryer uploaded from one the server or a user put there.
    pub tag: Option<String>,
}

/// What reading an item's image found.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemArtworkRead {
    Found(ItemArtwork),
    /// The server has no such item, or the item shows no image.
    Missing,
    /// The server cannot take images for this kind of item, so its image is
    /// not read.
    Unsupported,
    /// The image is larger than the server takes back in an upload, so it
    /// could not be restored and the item is left as it is.
    TooLarge,
}

/// What uploading an image to an item did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ItemArtworkUpload {
    /// The server stored the image and shows it. `tag` is the tag it shows
    /// it under when the upload answer says; `None` means read it back.
    /// `locked` is whether the item read back after the upload has its image
    /// locked against metadata refreshes; servers with no lock say `false`.
    Stored { tag: Option<String>, locked: bool },
    /// The server has no such item.
    NotFound,
    /// The server cannot take images for this kind of item. Nothing was
    /// sent.
    Unsupported,
    /// The server refused the image as too large (HTTP 413).
    TooLarge,
}

/// What uploading a title poster to Plex did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlexPosterUpload {
    /// Plex shows the upload; this is the item as read back after it, with
    /// the `thumb` the upload is shown under.
    Shown(PlexPosterItem),
    /// Plex no longer has the item.
    NotFound,
    /// Plex refused the image as too large (HTTP 413).
    TooLarge,
}

/// What an image read from a server is, as one record knows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeenImage {
    /// Scryer's: it carries the overlay marker, or it is the bytes last
    /// sent, whether or not that upload's answer arrived.
    Ours,
    /// The original captured before the first upload.
    Original,
    /// Anything else: an image Scryer did not put there.
    Other,
}

impl SeenImage {
    /// `marked` is whether the bytes carry the marker; `sent` the digest of
    /// the bytes last sent ([`super::fields::pushed_bytes_digest`]), and
    /// `original` the captured original's ([`super::fields::source_digest`]).
    pub fn of(bytes: &[u8], marked: bool, sent: Option<&str>, original: Option<&str>) -> Self {
        if marked || sent.is_some_and(|sent| sent == super::fields::pushed_bytes_digest(bytes)) {
            Self::Ours
        } else if original.is_some_and(|original| original == super::fields::source_digest(bytes)) {
            Self::Original
        } else {
            Self::Other
        }
    }
}

/// What Scryer did to one season or episode image on one connection.
///
/// A row with `original_digest` set has a captured original on disk, which
/// is uploaded back before the row and the file go. A row without one never
/// changed the server's image: the item was found not to take a badge
/// (`skip_reason`), its image was changed on the server, or a capture failed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemArtworkState {
    pub connection_id: String,
    pub entity_kind: ItemArtworkKind,
    /// The season's collection id or the episode's id.
    pub entity_id: String,
    pub title_id: String,
    /// The server item the image is on: a Plex `ratingKey`, a Jellyfin or
    /// Emby item id, or a Silo content id. `None` when the server has no
    /// item Scryer can address, such as a Silo episode.
    pub provider_item_id: Option<String>,
    /// The server's tag for the captured original, as read.
    pub original_tag: Option<String>,
    /// Digest of the captured original's bytes.
    pub original_digest: Option<String>,
    /// `image/jpeg`, `image/png`, `image/webp` or `image/avif`.
    pub original_format: Option<String>,
    /// The badge last handled: drawn and uploaded, or judged not to take a
    /// badge. A target with the same key needs no work.
    pub state_key: Option<String>,
    pub pushed_format: Option<PushImageFormat>,
    /// Digest of the bytes last sent, recorded before the upload so an
    /// upload whose answer was lost is still recognised as Scryer's.
    pub pushed_bytes_digest: Option<String>,
    /// The server's tag right after the upload. A different tag later means
    /// the image was changed on the server.
    pub pushed_tag: Option<String>,
    /// Why the item carries no badge, as a reason code: the server has no
    /// image, cannot take one for the item, or shows one too large to put
    /// back.
    pub skip_reason: Option<String>,
    /// The image was replaced on the server after a badge, and is left
    /// alone.
    pub changed_on_server: bool,
    pub last_error: Option<String>,
    pub captured_at: Option<DateTime<Utc>>,
    /// When the server confirmed the last upload.
    pub pushed_at: Option<DateTime<Utc>>,
    /// The badge is drawn on Scryer's own episode master, not on an image
    /// captured from the server: nothing is captured, and restoring the item
    /// uploads the plain master.
    pub master_base: bool,
}

impl ItemArtworkState {
    /// A captured original is kept on disk for this row.
    pub fn has_original(&self) -> bool {
        self.original_digest.is_some()
    }

    /// The server confirmed showing a badge Scryer uploaded, as far as the
    /// row knows.
    pub fn is_badged(&self) -> bool {
        self.pushed_at.is_some()
    }

    /// Bytes were sent whose upload was never confirmed: the server may show
    /// them or not.
    pub fn sent_unconfirmed(&self) -> bool {
        self.pushed_bytes_digest.is_some() && self.pushed_at.is_none()
    }

    /// What `bytes`, read from the server for this item, are.
    pub fn see(&self, bytes: &[u8], marked: bool) -> SeenImage {
        SeenImage::of(
            bytes,
            marked,
            self.pushed_bytes_digest.as_deref(),
            self.original_digest.as_deref(),
        )
    }

    /// An image Scryer uploaded may still be on the server, so the item is
    /// restored before the row goes: a captured original is kept, or bytes
    /// drawn on the episode master were sent.
    pub fn needs_restore(&self) -> bool {
        self.has_original() || (self.master_base && self.pushed_bytes_digest.is_some())
    }

    /// `(connection id, kind, entity id)`, the row's key.
    pub fn key(&self) -> (String, ItemArtworkKind, String) {
        (
            self.connection_id.clone(),
            self.entity_kind,
            self.entity_id.clone(),
        )
    }
}

/// Item badge totals of one kind on one connection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemBadgeCounts {
    pub connection_id: String,
    pub kind: ItemArtworkKind,
    /// Items showing artwork Scryer uploaded: a countdown badge, an episode
    /// overlay, or both.
    pub badged: i64,
    /// Items whose server cannot take an image for them.
    pub unsupported: i64,
    /// Items with no image to draw on, or one too large to put back.
    pub skipped: i64,
    /// Items whose image was changed on the server, left alone.
    pub changed: i64,
    /// Items whose last badge or restore failed.
    pub failed: i64,
}
