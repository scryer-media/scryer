//! Season posters and episode title cards on media servers.
//!
//! Scryer stores no artwork for seasons, and the episode stills metadata
//! supplies are small, so the image an overlay is drawn on is the one the
//! media server shows. It is read once, before the first overlay, kept, and
//! uploaded back unchanged to restore the item.
//!
//! The calls live on the Plex and Jellyfin poster clients, behind the
//! application's poster client ports; this module holds the read limits and
//! re-exports the outcomes those ports define. A refused image type is still
//! the coded `OVERLAY_PUSH_FORMAT_UNSUPPORTED` error, so the push steps to
//! the next format the same way it does for titles.

pub use scryer_application::overlays::{
    ItemArtwork, ItemArtworkKind, ItemArtworkRead, ItemArtworkUpload,
};
use scryer_application::{AppError, AppResult, overlays};

/// Largest image read back from a media server: the ceiling the title-image
/// pipeline puts on every source image, since an overlay is drawn on it.
pub use scryer_application::MAX_SOURCE_IMAGE_BYTES as MAX_SERVER_IMAGE_BYTES;

/// Largest image Silo takes as an item's poster (`MaxUploadedImageBytes`).
/// A season poster past it could not be put back, so it is not read.
pub const SILO_MAX_UPLOAD_BYTES: usize = 10 * 1024 * 1024;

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
