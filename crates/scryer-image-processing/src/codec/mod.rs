//! File formats the artwork pipeline reads and writes directly: AVIF
//! encoding through rav1e, AVIF decoding through rav1d, and WebP encoding
//! and decoding through libwebp.

pub mod avif;
pub mod avif_decode;
pub mod webp;

#[cfg(test)]
mod decode_tests;
