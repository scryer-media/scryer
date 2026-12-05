//! Which format artwork is, from its magic bytes alone. Each decoder reads
//! its own header and refuses oversized artwork before allocating pixels.

/// A still image format [`sniff`] recognises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
}

impl ImageFormat {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
        }
    }
}

/// The format `bytes` start with, or `None` for anything else. AVIF is
/// recognised by an `avif` or `avis` brand anywhere among the `ftyp` box's
/// first 64 bytes; the decoder decides whether the file is usable.
pub(crate) fn sniff(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(ImageFormat::Jpeg)
    } else if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some(ImageFormat::Png)
    } else if bytes.get(..4) == Some(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Some(ImageFormat::Webp)
    } else if bytes.get(4..8) == Some(b"ftyp")
        && let Some(brands) = bytes.get(8..bytes.len().min(64))
        && brands.chunks_exact(4).any(|b| b == b"avif" || b == b"avis")
    {
        Some(ImageFormat::Avif)
    } else {
        None
    }
}
