//! The speed and quality of every image Scryer encodes, named for what the
//! image is for. AVIF speeds are rav1e's (lower is slower and smaller);
//! qualities run to 100.

use scryer_application::TitleImageKind;
use scryer_image_processing::codec::webp::WebpChroma;
use scryer_image_processing::png::PngCompression;

/// Title posters, their width copies and the overlay copies the UI serves
/// and media servers receive. Their size matters, so they take the slower,
/// smaller encode.
pub(crate) const POSTER_AVIF_SPEED: u8 = 4;
pub(crate) const POSTER_AVIF_QUALITY: u8 = 85;

/// Backgrounds are large and shown behind other content, so they encode
/// faster and smaller than posters. Only new encodes use this: a stored
/// variant is re-encoded only when its source changes or it is missing.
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

/// PNG for a countdown layer drawn for one request and not kept.
pub(crate) const COUNTDOWN_LAYER_PNG_COMPRESSION: PngCompression = PngCompression::Fast;

/// PNG for an uploaded collection logo as stored.
pub(crate) const COLLECTION_LOGO_PNG_COMPRESSION: PngCompression = PngCompression::Balanced;

/// Lossy WebP for a proxied discovery image re-encoded from its cached JPEG.
pub(crate) const PROXY_WEBP_QUALITY: f32 = 70.0;
/// Chroma conversion of a proxied discovery image.
pub(crate) const PROXY_WEBP_CHROMA: WebpChroma = WebpChroma::Sharp;

/// AVIF speed and quality for one kind of title artwork.
pub(crate) const fn title_artwork_avif(kind: TitleImageKind) -> (u8, u8) {
    match kind {
        TitleImageKind::Poster => (POSTER_AVIF_SPEED, POSTER_AVIF_QUALITY),
        TitleImageKind::Fanart => (BACKGROUND_AVIF_SPEED, BACKGROUND_AVIF_QUALITY),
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
        assert_eq!(COUNTDOWN_LAYER_PNG_COMPRESSION, PngCompression::Fast);
        assert_eq!(COLLECTION_LOGO_PNG_COMPRESSION, PngCompression::Balanced);
        assert_eq!(PROXY_WEBP_QUALITY, 70.0);
        assert_eq!(PROXY_WEBP_CHROMA, WebpChroma::Sharp);
        assert_eq!(title_artwork_avif(TitleImageKind::Poster), (4, 85));
        assert_eq!(title_artwork_avif(TitleImageKind::Fanart), (7, 80));
    }
}
