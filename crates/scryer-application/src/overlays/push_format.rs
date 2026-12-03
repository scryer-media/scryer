//! What a poster copy pushed to a media server looks like: its image format,
//! per server type, and its size.
//!
//! Formats are tried in a fixed order of preference: AVIF, then lossless
//! WebP, then PNG, then JPEG only where nothing lossless is taken. Lossy
//! WebP is never produced. A server that refuses a format as unsupported (HTTP 415) moves
//! its connection to the next format in its row, and the connection keeps
//! that format from then on.

use scryer_domain::{MediaServerConnection, MediaServerProvider};

/// An image format a poster copy can be pushed in, in order of preference.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PushImageFormat {
    /// AVIF at the poster pipeline's speed and quality.
    Avif,
    /// Lossless (VP8L) WebP.
    WebpLossless,
    /// PNG, lossless.
    Png,
    /// Baseline JPEG, 4:4:4.
    Jpeg,
}

impl PushImageFormat {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Avif => "avif",
            Self::WebpLossless => "webp_lossless",
            Self::Png => "png",
            Self::Jpeg => "jpeg",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "avif" => Some(Self::Avif),
            "webp_lossless" => Some(Self::WebpLossless),
            "png" => Some(Self::Png),
            "jpeg" => Some(Self::Jpeg),
            _ => None,
        }
    }

    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Avif => "image/avif",
            Self::WebpLossless => "image/webp",
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
        }
    }
}

/// A server type posters are pushed to. Silo is reached through a Jellyfin
/// connection but takes posters through its own API.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PushServer {
    Plex,
    Jellyfin,
    Emby,
    Silo,
}

impl PushServer {
    pub fn of(connection: &MediaServerConnection) -> Self {
        match connection.provider {
            MediaServerProvider::Plex => Self::Plex,
            MediaServerProvider::Jellyfin if connection.is_silo() => Self::Silo,
            MediaServerProvider::Jellyfin => Self::Jellyfin,
            MediaServerProvider::Emby => Self::Emby,
        }
    }

    /// The formats this server type is sent, best first. No server is
    /// known to decode AVIF posters yet, so no row starts with it; adding it
    /// to a row is all it takes to push AVIF there. Emby is only known to
    /// take PNG and JPEG: a WebP it accepted but could not show would be
    /// worse than a larger file.
    pub const fn formats(self) -> &'static [PushImageFormat] {
        match self {
            Self::Plex | Self::Jellyfin | Self::Silo => &[
                PushImageFormat::WebpLossless,
                PushImageFormat::Png,
                PushImageFormat::Jpeg,
            ],
            Self::Emby => &[PushImageFormat::Png, PushImageFormat::Jpeg],
        }
    }

    /// The formats left to try on a connection that last had `accepted`
    /// taken: from that format on, or the whole row when it is not in it.
    pub fn formats_from(self, accepted: Option<PushImageFormat>) -> &'static [PushImageFormat] {
        let formats = self.formats();
        accepted
            .and_then(|format| formats.iter().position(|candidate| *candidate == format))
            .map_or(formats, |index| &formats[index..])
    }
}

/// The shape a poster copy is fitted into before it is encoded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PushShape {
    /// Title, season and collection posters.
    Portrait,
    /// Episode title cards.
    Landscape,
}

/// Portrait posters are pushed no larger than this, keeping their shape.
pub const PORTRAIT_PUSH_BOUNDS: (u32, u32) = (1000, 1500);
/// Episode title cards are pushed no larger than this, keeping their shape.
pub const LANDSCAPE_PUSH_BOUNDS: (u32, u32) = (1920, 1080);
/// A pushed copy larger than this is downscaled again before it is sent.
pub const MAX_PUSH_BYTES: usize = 8 * 1024 * 1024;
/// Each downscale for size keeps this share of each edge, in percent.
pub const PUSH_SIZE_STEP_PERCENT: u32 = 75;
/// How many times a copy is downscaled for size before the push fails.
pub const MAX_PUSH_SIZE_STEPS: u32 = 2;

impl PushShape {
    pub const fn bounds(self) -> (u32, u32) {
        match self {
            Self::Portrait => PORTRAIT_PUSH_BOUNDS,
            Self::Landscape => LANDSCAPE_PUSH_BOUNDS,
        }
    }
}

/// The size an image of `width` x `height` is pushed at: fitted within
/// `bounds`, shape kept, never enlarged.
pub fn fit_within(width: u32, height: u32, bounds: (u32, u32)) -> (u32, u32) {
    let (max_width, max_height) = bounds;
    if width <= max_width && height <= max_height {
        return (width, height);
    }
    // Compare max_width/width with max_height/height without floats.
    if u64::from(max_width) * u64::from(height) <= u64::from(max_height) * u64::from(width) {
        let scaled = (u64::from(height) * u64::from(max_width) / u64::from(width)).max(1);
        (max_width, scaled as u32)
    } else {
        let scaled = (u64::from(width) * u64::from(max_height) / u64::from(height)).max(1);
        (scaled as u32, max_height)
    }
}

/// The `Content-Type` of an image to upload, read from its first bytes:
/// JPEG, PNG, WebP or AVIF. Used for originals, which are sent back as they
/// were fetched.
pub fn image_content_type(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("image/webp")
    } else if bytes.len() >= 12
        && &bytes[4..8] == b"ftyp"
        && matches!(&bytes[8..12], b"avif" | b"avis")
    {
        Some("image/avif")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_server_type_has_its_formats_in_order() {
        use PushImageFormat::*;
        assert_eq!(PushServer::Plex.formats(), &[WebpLossless, Png, Jpeg]);
        assert_eq!(PushServer::Jellyfin.formats(), &[WebpLossless, Png, Jpeg]);
        assert_eq!(PushServer::Silo.formats(), &[WebpLossless, Png, Jpeg]);
        assert_eq!(PushServer::Emby.formats(), &[Png, Jpeg]);
        // Preference order is AVIF, lossless WebP, PNG, JPEG, and every row
        // keeps it.
        assert!(Avif < WebpLossless && WebpLossless < Png && Png < Jpeg);
        for server in [
            PushServer::Plex,
            PushServer::Jellyfin,
            PushServer::Emby,
            PushServer::Silo,
        ] {
            assert!(server.formats().windows(2).all(|pair| pair[0] < pair[1]));
        }
    }

    #[test]
    fn a_remembered_format_starts_the_row_there() {
        use PushImageFormat::*;
        assert_eq!(
            PushServer::Plex.formats_from(None),
            &[WebpLossless, Png, Jpeg]
        );
        assert_eq!(PushServer::Plex.formats_from(Some(Png)), &[Png, Jpeg]);
        assert_eq!(PushServer::Plex.formats_from(Some(Jpeg)), &[Jpeg]);
        assert_eq!(PushServer::Emby.formats_from(Some(Png)), &[Png, Jpeg]);
        // A format no longer in the row starts it from the top.
        assert_eq!(
            PushServer::Emby.formats_from(Some(WebpLossless)),
            &[Png, Jpeg]
        );
        assert_eq!(
            PushServer::Silo.formats_from(Some(Avif)),
            &[WebpLossless, Png, Jpeg]
        );
    }

    #[test]
    fn formats_round_trip_their_stored_names() {
        for format in [
            PushImageFormat::Avif,
            PushImageFormat::WebpLossless,
            PushImageFormat::Png,
            PushImageFormat::Jpeg,
        ] {
            assert_eq!(PushImageFormat::parse(format.as_str()), Some(format));
        }
        assert_eq!(PushImageFormat::parse("webp"), None);
    }

    #[test]
    fn copies_are_fitted_without_enlarging() {
        assert_eq!(fit_within(2000, 3000, PORTRAIT_PUSH_BOUNDS), (1000, 1500));
        assert_eq!(fit_within(1400, 2400, PORTRAIT_PUSH_BOUNDS), (875, 1500));
        assert_eq!(fit_within(600, 900, PORTRAIT_PUSH_BOUNDS), (600, 900));
        assert_eq!(fit_within(3840, 2160, LANDSCAPE_PUSH_BOUNDS), (1920, 1080));
        assert_eq!(fit_within(4000, 1000, LANDSCAPE_PUSH_BOUNDS), (1920, 480));
    }

    #[test]
    fn content_types_are_read_from_the_bytes() {
        assert_eq!(
            image_content_type(&[0xFF, 0xD8, 0xFF, 0xE0]),
            Some("image/jpeg")
        );
        assert_eq!(
            image_content_type(b"\x89PNG\r\n\x1a\n...."),
            Some("image/png")
        );
        assert_eq!(
            image_content_type(b"RIFF\0\0\0\0WEBPVP8L"),
            Some("image/webp")
        );
        assert_eq!(
            image_content_type(b"\0\0\0\x1cftypavif"),
            Some("image/avif")
        );
        assert_eq!(image_content_type(b"GIF89a"), None);
    }
}
