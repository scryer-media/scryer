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

#[cfg(test)]
mod tests {
    use image::{DynamicImage, ExtendedColorType, ImageEncoder, RgbaImage};

    use super::{ImageFormat, sniff};

    fn pattern(width: u32, height: u32) -> RgbaImage {
        RgbaImage::from_fn(width, height, |x, y| {
            image::Rgba([
                (x * 37 + y * 11) as u8,
                (x * 5 + y * 71) as u8,
                (x * y + 3) as u8,
                (200 + x + y) as u8,
            ])
        })
    }

    fn jpeg_of(image: &DynamicImage) -> Vec<u8> {
        let mut out = Vec::new();
        image
            .write_to(
                &mut std::io::Cursor::new(&mut out),
                image::ImageFormat::Jpeg,
            )
            .unwrap();
        out
    }

    fn png_of(data: &[u8], width: u32, height: u32, color: ExtendedColorType) -> Vec<u8> {
        let mut out = Vec::new();
        image::codecs::png::PngEncoder::new(&mut out)
            .write_image(data, width, height, color)
            .unwrap();
        out
    }

    #[test]
    fn sniff_names_the_format() {
        let rgba = pattern(21, 13);
        let png = png_of(rgba.as_raw(), 21, 13, ExtendedColorType::Rgba8);
        let jpeg = jpeg_of(&DynamicImage::ImageRgba8(rgba.clone()).to_rgb8().into());
        let mut webp = Vec::new();
        image::codecs::webp::WebPEncoder::new_lossless(&mut webp)
            .write_image(rgba.as_raw(), 21, 13, ExtendedColorType::Rgba8)
            .unwrap();
        for (bytes, format) in [
            (&png, ImageFormat::Png),
            (&jpeg, ImageFormat::Jpeg),
            (&webp, ImageFormat::Webp),
        ] {
            assert_eq!(sniff(bytes), Some(format));
        }
        assert_eq!(
            sniff(b"\0\0\0\x1cftypavif\0\0\0\0avifmif1miaf"),
            Some(ImageFormat::Avif)
        );
        assert_eq!(
            sniff(b"\0\0\0\x1cftypmif1\0\0\0\0mif1avis"),
            Some(ImageFormat::Avif)
        );
        assert_eq!(sniff(b"\0\0\0\x14ftypisom\0\0\0\0mp41"), None);
        assert_eq!(sniff(b"GIF89a"), None);
        assert_eq!(sniff(&png[..7]), None);
    }
}
