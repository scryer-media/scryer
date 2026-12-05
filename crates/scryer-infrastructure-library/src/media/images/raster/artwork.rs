//! The artwork pipeline on [`Rgba8`]: load (sniff, decode with the
//! decoder's own size refusal, EXIF orientation), resize to width variants in linear
//! light, and encode each variant as AVIF on the artwork pool.

use scryer_application::{AppError, AppResult, TitleImageVariantRecord, TitleImageVariantSpec};

use super::sniff::{ImageFormat, sniff};
use super::{Rgba8, Rgba8View, decode_failed, orient};
use crate::media::images::avif_encoder::{self, AvifEncodeError};
use crate::media::images::title_image_blob_digest;

/// Decodes source artwork to upright RGBA8. Each decoder reads its own
/// header and refuses more than `max_pixels` before any pixel buffer
/// exists.
pub(crate) fn load(bytes: &[u8], max_pixels: u64) -> AppResult<(ImageFormat, Rgba8)> {
    let Some(format) = sniff(bytes) else {
        return Err(if other_image_format(bytes) {
            AppError::validation_refused(
                crate::error_reasons::MEDIA_IMAGE_FORMAT_UNSUPPORTED,
                "unsupported image format".to_string(),
            )
        } else {
            AppError::validation_refused(
                crate::error_reasons::MEDIA_IMAGE_FORMAT_DETECTION_FAILED,
                "failed to detect image format".to_string(),
            )
        });
    };
    let picture = match format {
        ImageFormat::Jpeg => super::jpeg::decode_jpeg(bytes, max_pixels)?,
        ImageFormat::Png => super::png::decode_png(bytes, max_pixels)?,
        ImageFormat::Webp => decode_webp(bytes, max_pixels)?,
        ImageFormat::Avif => decode_avif(bytes, max_pixels)?,
    };
    let picture = orient::orient(picture, read_exif_orientation(bytes).unwrap_or(1));
    Ok((format, picture))
}

/// WebP input decoding lives with libwebp in the codec module.
fn decode_webp(_bytes: &[u8], _max_pixels: u64) -> AppResult<Rgba8> {
    Err(decode_failed(
        "WebP decoding is not built into this pipeline",
    ))
}

/// AVIF input decoding lives with rav1d in the codec module.
fn decode_avif(_bytes: &[u8], _max_pixels: u64) -> AppResult<Rgba8> {
    Err(decode_failed(
        "AVIF decoding is not built into this pipeline",
    ))
}

/// Image formats artwork is never accepted in, so they are refused as
/// unsupported rather than unrecognised.
fn other_image_format(bytes: &[u8]) -> bool {
    const SIGNATURES: [&[u8]; 18] = [
        b"GIF89a",
        b"GIF87a",
        b"MM\x00*",
        b"II*\x00",
        b"DDS ",
        b"BM",
        &[0, 0, 1, 0],
        b"#?RADIANCE",
        &[0x76, 0x2f, 0x31, 0x01],
        b"qoif",
        b"P1",
        b"P2",
        b"P3",
        b"P4",
        b"P5",
        b"P6",
        b"P7",
        b"farbfeld",
    ];
    SIGNATURES
        .iter()
        .any(|signature| bytes.starts_with(signature))
}

pub(super) fn read_exif_orientation(bytes: &[u8]) -> Option<u16> {
    let mut cursor = std::io::Cursor::new(bytes);
    let reader = exif::Reader::new().read_from_container(&mut cursor).ok()?;
    reader
        .get_field(exif::Tag::Orientation, exif::In::PRIMARY)
        .and_then(|field| field.value.get_uint(0))
        .map(|value| value as u16)
}

/// One AVIF variant per spec, each no wider than the source, at `speed`
/// and `quality`. Runs on an artwork worker only. Every narrower variant
/// comes out of one pass over the source rows.
pub(crate) fn build_width_variants(
    picture: &Rgba8,
    specs: &[TitleImageVariantSpec],
    speed: u8,
    quality: u8,
) -> AppResult<Vec<TitleImageVariantRecord>> {
    let sizes: Vec<(u32, u32)> = specs
        .iter()
        .map(|spec| {
            let width = picture.width().min(spec.width);
            (
                width,
                scaled_height(picture.width(), picture.height(), width),
            )
        })
        .collect();
    let narrower: Vec<(u32, u32)> = sizes
        .iter()
        .copied()
        .filter(|(width, _)| *width < picture.width())
        .collect();
    let mut resized = resize_many(picture.view(), &narrower)?.into_iter();
    let mut variants = Vec::with_capacity(specs.len());
    for (spec, (width, height)) in specs.iter().zip(sizes) {
        let bytes = if width == picture.width() {
            encode_avif(picture.view(), speed, quality)?
        } else {
            let variant = resized
                .next()
                .ok_or_else(|| AppError::Repository("resize produced no pixels".into()))?;
            encode_avif(variant.view(), speed, quality)?
        };
        variants.push(TitleImageVariantRecord {
            variant_key: spec.variant_key.clone(),
            format: ImageFormat::Avif.as_str().to_string(),
            width: width as i32,
            height: height as i32,
            digest: title_image_blob_digest(&bytes),
            bytes,
        });
    }
    Ok(variants)
}

/// Height for `target_width` at the source's aspect, rounded down and at
/// least 1; the source height when the target is not narrower.
pub(crate) fn scaled_height(source_width: u32, source_height: u32, target_width: u32) -> u32 {
    if target_width >= source_width {
        source_height
    } else {
        ((u64::from(source_height) * u64::from(target_width)) / u64::from(source_width)).max(1)
            as u32
    }
}

/// AVIF on an artwork worker; a strided view is packed first.
pub(crate) fn encode_avif(picture: Rgba8View<'_>, speed: u8, quality: u8) -> AppResult<Vec<u8>> {
    let packed;
    let data = match picture.as_packed() {
        Some(data) => data,
        None => {
            packed = picture.to_owned();
            packed.as_bytes()
        }
    };
    avif_encoder::encode_rgba8(
        data,
        picture.width(),
        picture.height(),
        speed,
        quality,
        None,
    )
    .map_err(|error| match error {
        AvifEncodeError::NotArtworkWorker => {
            AppError::Repository("AVIF encoding requires an artwork worker".into())
        }
        error => AppError::Repository(format!("failed to encode AVIF image: {error}")),
    })
}

/// Box-resizes `picture` to `width` by `height` in premultiplied linear
/// light, with alpha applied once.
pub(crate) fn resize(picture: Rgba8View<'_>, width: u32, height: u32) -> AppResult<Rgba8> {
    resize_many(picture, &[(width, height)])?
        .pop()
        .ok_or_else(|| AppError::Repository("resize produced no pixels".into()))
}

/// Box-resizes `picture` to each of `sizes` in premultiplied linear light,
/// in one pass over its rows; see [`linear_box`](super::linear_box).
pub(crate) fn resize_many(picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> AppResult<Vec<Rgba8>> {
    if sizes
        .iter()
        .any(|&(width, height)| width == 0 || height == 0)
    {
        return Err(AppError::Repository(
            "failed to resize image: a target size is empty".into(),
        ));
    }
    Ok(super::linear_box::resize_many(picture, sizes))
}
