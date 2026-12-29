//! The speed and quality of every image Scryer encodes, named for what the
//! image is for. AVIF speeds are avif-turbo's (lower is slower and smaller);
//! qualities run to 100.

use crate::media::images::raster::codec::webp::WebpChroma;
use crate::media::images::raster::png::PngCompression;
use scryer_application::TitleImageKind;
use scryer_application::host_tier::HostTier;

/// Title posters, their width copies and the overlay copies the UI serves
/// and media servers receive. Their size matters, so they take the slower,
/// smaller encode.
pub(crate) const POSTER_AVIF_SPEED: u8 = 4;
pub(crate) const POSTER_AVIF_QUALITY: u8 = 85;

/// Backgrounds are large and shown behind other content, so on a standard
/// host they encode faster and smaller than posters. Only new encodes use
/// this: a stored variant is re-encoded only when its source changes or it
/// is missing.
pub(crate) const BACKGROUND_AVIF_SPEED: u8 = 7;
pub(crate) const BACKGROUND_AVIF_QUALITY: u8 = 80;

/// Overlay masters: encoded once, decoded for every render and never
/// served, so they take the faster encode at the poster quality.
pub(crate) const OVERLAY_MASTER_AVIF_SPEED: u8 = 6;
pub(crate) const OVERLAY_MASTER_AVIF_QUALITY: u8 = POSTER_AVIF_QUALITY;

/// Lossy WebP for poster copies pushed to media servers and for images
/// drawn for one request.
pub(crate) const PUSHED_WEBP_QUALITY: f32 = 90.0;
/// Chroma conversion of a pushed or per-request WebP.
pub(crate) const PUSHED_WEBP_CHROMA: WebpChroma = WebpChroma::Standard;
/// Lossless PNG for a poster copy pushed to a media server that refuses
/// WebP: it is sent and kept, so it takes the smallest encode.
pub(crate) const PUSHED_PNG_COMPRESSION: PngCompression = PngCompression::High;

/// Lossy WebP for the template editor's previews, which are shown once and
/// never stored.
pub(crate) const TEMPLATE_PREVIEW_WEBP_QUALITY: f32 = 70.0;
/// Chroma conversion of a template editor preview.
pub(crate) const TEMPLATE_PREVIEW_WEBP_CHROMA: WebpChroma = WebpChroma::Standard;

/// Lossy WebP for episode masters and their small copies.
pub(crate) const EPISODE_MASTER_WEBP_QUALITY: f32 = 90.0;
/// Chroma conversion of an episode master and its small copy.
pub(crate) const EPISODE_MASTER_WEBP_CHROMA: WebpChroma = WebpChroma::Standard;

/// PNG for an uploaded collection logo as stored.
pub(crate) const COLLECTION_LOGO_PNG_COMPRESSION: PngCompression = PngCompression::Balanced;

/// Lossy WebP for a proxied discovery image re-encoded from its cached JPEG.
pub(crate) const PROXY_WEBP_QUALITY: f32 = 70.0;
/// Chroma conversion of a proxied discovery image.
pub(crate) const PROXY_WEBP_CHROMA: WebpChroma = WebpChroma::Sharp;

/// Posters on a small host (a NAS, a single-board computer): the fastest
/// AVIF encode, which takes about a tenth of the poster encode's processor
/// time. One step of quality makes up what the speed loses, for files about
/// a sixth larger; such a host has storage to spare and little processor.
pub(crate) const SMALL_HOST_POSTER_AVIF_SPEED: u8 = 10;
pub(crate) const SMALL_HOST_POSTER_AVIF_QUALITY: u8 = 86;

/// Backgrounds on a small host: the fastest encode at the background
/// quality.
pub(crate) const SMALL_HOST_BACKGROUND_AVIF_SPEED: u8 = 10;
pub(crate) const SMALL_HOST_BACKGROUND_AVIF_QUALITY: u8 = BACKGROUND_AVIF_QUALITY;

/// AVIF speed and quality of a poster copy that is stored and served on a
/// host of `tier`: title posters, their width copies and the overlay copies.
///
/// Only a new encode follows it. A copy is encoded when its title is new,
/// its artwork changes or it is missing, never because of how it was
/// encoded, so a host that upgrades, or whose tier changes, keeps the copies
/// it has and replaces them one by one as artwork changes.
pub(crate) const fn poster_avif(tier: HostTier) -> (u8, u8) {
    match tier {
        HostTier::Small => (SMALL_HOST_POSTER_AVIF_SPEED, SMALL_HOST_POSTER_AVIF_QUALITY),
        HostTier::Standard => (POSTER_AVIF_SPEED, POSTER_AVIF_QUALITY),
    }
}

/// AVIF speed and quality for one kind of title artwork on a host of
/// `tier`, under [`poster_avif`]'s rule for what is encoded. Overlay
/// masters take their own speed on every tier.
pub(crate) const fn title_artwork_avif(kind: TitleImageKind, tier: HostTier) -> (u8, u8) {
    match (kind, tier) {
        (TitleImageKind::Poster, tier) => poster_avif(tier),
        (TitleImageKind::Fanart, HostTier::Small) => (
            SMALL_HOST_BACKGROUND_AVIF_SPEED,
            SMALL_HOST_BACKGROUND_AVIF_QUALITY,
        ),
        (TitleImageKind::Fanart, HostTier::Standard) => {
            (BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_encode_keeps_its_speed_and_quality() {
        assert_eq!((POSTER_AVIF_SPEED, POSTER_AVIF_QUALITY), (4, 85));
        assert_eq!((BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY), (7, 80));
        assert_eq!(
            (OVERLAY_MASTER_AVIF_SPEED, OVERLAY_MASTER_AVIF_QUALITY),
            (6, 85)
        );
        assert_eq!(PUSHED_WEBP_QUALITY, 90.0);
        assert_eq!(PUSHED_WEBP_CHROMA, WebpChroma::Standard);
        assert_eq!(PUSHED_PNG_COMPRESSION, PngCompression::High);
        assert_eq!(TEMPLATE_PREVIEW_WEBP_QUALITY, 70.0);
        assert_eq!(TEMPLATE_PREVIEW_WEBP_CHROMA, WebpChroma::Standard);
        assert_eq!(EPISODE_MASTER_WEBP_QUALITY, 90.0);
        assert_eq!(EPISODE_MASTER_WEBP_CHROMA, WebpChroma::Standard);
        assert_eq!(COLLECTION_LOGO_PNG_COMPRESSION, PngCompression::Balanced);
        assert_eq!(PROXY_WEBP_QUALITY, 70.0);
        assert_eq!(PROXY_WEBP_CHROMA, WebpChroma::Sharp);
    }

    #[test]
    fn a_small_host_takes_the_fastest_encode() {
        assert_eq!(poster_avif(HostTier::Standard), (4, 85));
        assert_eq!(poster_avif(HostTier::Small), (10, 86));
        for tier in [HostTier::Small, HostTier::Standard] {
            assert_eq!(
                title_artwork_avif(TitleImageKind::Poster, tier),
                poster_avif(tier)
            );
        }
        assert_eq!(
            title_artwork_avif(TitleImageKind::Fanart, HostTier::Standard),
            (7, 80)
        );
        assert_eq!(
            title_artwork_avif(TitleImageKind::Fanart, HostTier::Small),
            (10, 80)
        );
    }
}
