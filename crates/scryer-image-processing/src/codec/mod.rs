//! File formats the artwork pipeline reads and writes directly: AVIF
//! encoding and decoding through dav1fe, and WebP encoding and decoding
//! through zenwebp.

pub mod avif;
pub mod avif_decode;
pub mod webp;

#[cfg(test)]
mod decode_tests;
