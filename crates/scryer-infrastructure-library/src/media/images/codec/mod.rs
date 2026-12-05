//! Image codecs the artwork pipeline drives directly: AVIF decoding through
//! rav1d, and WebP encoding and decoding through libwebp. AVIF encoding stays
//! with `image`'s rav1e encoder in the processor.

mod avif;
mod webp;

pub(crate) use avif::{AlphaOutput, decode_avif, demultiply, premultiply};
pub(crate) use webp::{decode_webp_into, encode_webp_lossy};

use scryer_application::AppError;

fn decode_failed(detail: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(
        crate::error_reasons::MEDIA_IMAGE_DECODE_FAILED,
        format!("failed to decode image: {detail}"),
    )
}

fn too_many_pixels(message: String, max_pixels: u64, pixels: Option<u64>) -> AppError {
    super::processor::oversized_image(message, max_pixels, pixels)
}

#[cfg(test)]
mod tests;
