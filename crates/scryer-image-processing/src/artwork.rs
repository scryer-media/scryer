//! Artwork pixels on [`Rgba8`]: EXIF orientation, resizing to width
//! variants, and AVIF encoding on the artwork pool.

use super::{ImageError, ImageResult, Rgba8, Rgba8View};
#[cfg(feature = "codecs")]
use crate::codec::avif as avif_encoder;

/// The EXIF orientation of `bytes`, when the container carries one.
#[cfg(feature = "codecs")]
pub fn read_exif_orientation(bytes: &[u8]) -> Option<u16> {
    let mut cursor = std::io::Cursor::new(bytes);
    let reader = exif::Reader::new().read_from_container(&mut cursor).ok()?;
    reader
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|field| field.value.get_uint(0))
        .map(|value| value as u16)
}

/// Height for `target_width` at the source's aspect, rounded down and at
/// least 1; the source height when the target is not narrower.
pub fn scaled_height(source_width: u32, source_height: u32, target_width: u32) -> u32 {
    if target_width >= source_width {
        source_height
    } else {
        ((u64::from(source_height) * u64::from(target_width)) / u64::from(source_width)).max(1)
            as u32
    }
}

/// AVIF on an artwork worker, on up to `threads` threads of its pool, which
/// the bytes do not depend on; a strided view is packed first.
#[cfg(feature = "codecs")]
pub fn encode_avif(
    picture: Rgba8View<'_>,
    speed: u8,
    quality: u8,
    threads: u16,
) -> ImageResult<Vec<u8>> {
    let packed;
    let data = match picture.as_packed() {
        Some(data) => data,
        None => {
            packed = picture.to_owned();
            packed.as_bytes()
        }
    };
    Ok(avif_encoder::encode_on(
        data.into(),
        picture.width(),
        picture.height(),
        speed,
        quality,
        threads,
    )?)
}

/// [`encode_avif`] of a picture the caller gives up: its pixels are freed
/// before the encode runs, once the encoder has read them. Same bytes.
#[cfg(feature = "codecs")]
pub fn encode_avif_owned(
    picture: Rgba8,
    speed: u8,
    quality: u8,
    threads: u16,
) -> ImageResult<Vec<u8>> {
    let (width, height) = (picture.width(), picture.height());
    Ok(avif_encoder::encode_on(
        picture.into_vec().into(),
        width,
        height,
        speed,
        quality,
        threads,
    )?)
}

/// Resizes `picture` to `width` by `height`; see [`resize_many`].
pub fn resize(picture: Rgba8View<'_>, width: u32, height: u32) -> ImageResult<Rgba8> {
    resize_many(picture, &[(width, height)])?
        .pop()
        .ok_or(ImageError::NoPixels)
}

/// Resizes `picture` to each of `sizes` in one pass over its rows, by the
/// crate's one resize: Lanczos3 in sRGB gamma, in fixed point, by the
/// fastest kernel this host runs. An opaque picture is filtered as it is;
/// any other is premultiplied by its alpha first.
pub fn resize_many(picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> ImageResult<Vec<Rgba8>> {
    if sizes
        .iter()
        .any(|&(width, height)| width == 0 || height == 0)
    {
        return Err(ImageError::TargetEmpty);
    }
    let kernel = crate::Kernel::dispatched();
    Ok(if picture.is_opaque() {
        crate::resize_opaque(kernel, picture, sizes)
    } else {
        crate::resize_translucent(kernel, picture, sizes)
    })
}
