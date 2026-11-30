//! Season posters and episode title cards on media servers.
//!
//! Scryer stores no artwork for seasons, and the episode stills metadata
//! supplies are small, so the image an overlay is drawn on is the one the
//! media server shows. It is read once, before the first overlay, kept, and
//! uploaded back unchanged to restore the item.
//!
//! The calls live on the Plex and Jellyfin poster clients; this module holds
//! the outcomes they share and the read limit. A refused image type is still
//! the coded `OVERLAY_PUSH_FORMAT_UNSUPPORTED` error, so the push steps to
//! the next format the same way it does for titles.

use scryer_application::{AppError, AppResult, overlays};
use scryer_domain::MediaServerPlaybackEntityKind;

/// Largest image read back from a media server, the same ceiling the
/// title-image pipeline puts on a source poster.
pub const MAX_SERVER_IMAGE_BYTES: usize = 20 * 1024 * 1024;

/// Largest image Silo takes as an item's poster (`MaxUploadedImageBytes`).
/// A season poster past it could not be put back, so it is not read.
pub const SILO_MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

/// A media-server item whose own image an overlay is drawn on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ItemArtworkKind {
    /// A season, whose image is its poster.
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
    Stored { tag: Option<String> },
    /// The server has no such item.
    NotFound,
    /// The server cannot take images for this kind of item. Nothing was
    /// sent.
    Unsupported,
    /// The server refused the image as too large (HTTP 413).
    TooLarge,
}

/// Read a server's image body within [`MAX_SERVER_IMAGE_BYTES`] and check it
/// is a JPEG, PNG, WebP or AVIF image.
pub(crate) async fn read_image_body(
    server: &str,
    response: reqwest::Response,
) -> AppResult<Vec<u8>> {
    read_image_body_within(server, response, MAX_SERVER_IMAGE_BYTES)
        .await?
        .ok_or_else(|| {
            AppError::Repository(format!(
                "{server} sent an image larger than {} MiB",
                MAX_SERVER_IMAGE_BYTES / (1024 * 1024)
            ))
        })
}

/// Read a server's image body of at most `limit` bytes, `None` when it is
/// larger, and check it is a JPEG, PNG, WebP or AVIF image.
pub(crate) async fn read_image_body_within(
    server: &str,
    response: reqwest::Response,
    limit: usize,
) -> AppResult<Option<Vec<u8>>> {
    let bytes = match scryer_outbound_http::read_body_bounded(response, limit).await {
        Ok(bytes) => bytes,
        Err(scryer_outbound_http::BoundedBodyError::TooLarge { .. }) => return Ok(None),
        Err(scryer_outbound_http::BoundedBodyError::Read(_)) => {
            return Err(AppError::Repository(format!("{server} image read failed")));
        }
    };
    if overlays::image_content_type(&bytes).is_none() {
        return Err(AppError::Repository(format!(
            "{server} sent an image that is not a JPEG, PNG, WebP or AVIF"
        )));
    }
    Ok(Some(bytes))
}
