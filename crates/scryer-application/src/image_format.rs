//! The still image formats Scryer reads, stores and serves: each one's name,
//! which is also its file extension, and its MIME type. Also the one limit on
//! the size of a source image.

/// Most bytes a source image may have: title artwork, a proxied image, the
/// cached JPEG the proxy re-encodes, and an image read back from a media
/// server to draw an overlay on.
pub const MAX_SOURCE_IMAGE_BYTES: usize = 20 * 1024 * 1024;

/// A still image format.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageFormat {
    Jpeg,
    Png,
    Webp,
    Avif,
}

impl ImageFormat {
    pub const ALL: [Self; 4] = [Self::Jpeg, Self::Png, Self::Webp, Self::Avif];

    /// The format's stored name, which is also its file extension.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Webp => "webp",
            Self::Avif => "avif",
        }
    }

    /// The format's MIME type.
    pub const fn content_type(self) -> &'static str {
        match self {
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
            Self::Webp => "image/webp",
            Self::Avif => "image/avif",
        }
    }

    /// The format whose MIME type is exactly `content_type`.
    pub fn from_content_type(content_type: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|format| format.content_type() == content_type)
    }

    /// The format a stored name names exactly, `jpg` included.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "jpg" => Some(Self::Jpeg),
            name => Self::ALL.into_iter().find(|format| format.as_str() == name),
        }
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::ImageFormat;

    #[test]
    fn each_format_has_its_name_and_mime_type() {
        let table = ImageFormat::ALL.map(|format| (format.as_str(), format.content_type()));
        assert_eq!(
            table,
            [
                ("jpeg", "image/jpeg"),
                ("png", "image/png"),
                ("webp", "image/webp"),
                ("avif", "image/avif"),
            ]
        );
        for format in ImageFormat::ALL {
            assert_eq!(ImageFormat::from_name(format.as_str()), Some(format));
            assert_eq!(
                ImageFormat::from_content_type(format.content_type()),
                Some(format)
            );
        }
        assert_eq!(ImageFormat::from_name("jpg"), Some(ImageFormat::Jpeg));
        assert_eq!(ImageFormat::from_name("gif"), None);
        assert_eq!(ImageFormat::from_name("JPEG"), None);
        assert_eq!(ImageFormat::from_content_type("image/gif"), None);
        assert_eq!(ImageFormat::from_content_type("IMAGE/PNG"), None);
        assert_eq!(super::MAX_SOURCE_IMAGE_BYTES, 20 * 1024 * 1024);
    }
}
