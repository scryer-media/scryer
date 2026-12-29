//! File formats the artwork pipeline reads and writes directly: AVIF
//! encoding and decoding through avif-turbo, and WebP encoding and decoding
//! through webp-turbo.

pub mod avif;
pub mod avif_decode;
pub mod webp;

#[cfg(test)]
mod decode_tests;
