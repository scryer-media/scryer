//! The boundary between the application and the pixel code in
//! [`raster`](super::raster): the format sniff, artwork and proxy input policy, title image variant
//! records, the AVIF encodes, which run only on an artwork worker, and the
//! one mapping of each [`ImageError`] to the application's reason codes.

use std::borrow::Cow;

use scryer_application::host_tier::{HostTier, host_tier};
use scryer_application::{
    AppError, AppResult, RefusalFact, TitleImageVariantRecord, TitleImageVariantSpec,
};

use crate::media::images::raster::artwork::{
    self, read_exif_orientation, resize_many, scaled_height,
};
use crate::media::images::raster::codec::avif::AvifRows;
use crate::media::images::raster::codec::avif_decode::{
    self, AlphaOutput, AvifStill, DecodeLimits,
};
use crate::media::images::raster::codec::webp;
use crate::media::images::raster::{ImageError, Rgba8, Rgba8View, alpha, jpeg, orient, png, proxy};

use super::MAX_SOURCE_BYTES;
use super::encode_policy::{PROXY_WEBP_CHROMA, PROXY_WEBP_QUALITY};
use super::processor::{
    PROGRESSIVE_ROWS, encoder_threads, require_artwork_worker, source_pixel_limit,
};
use super::sniff::{ImageFormat, sniff};
use super::title_image_blob_digest;
use crate::error_reasons;

/// Widest proxy image.
const PROXY_MAX_TARGET_WIDTH: u32 = 1280;

/// An artwork refusal or failure as the application reports it.
pub(crate) fn artwork_error(error: ImageError) -> AppError {
    match error {
        ImageError::DimensionsEmpty => AppError::validation_refused(
            error_reasons::ImageDecodeReason::DimensionsEmpty,
            error.to_string(),
        ),
        ImageError::DimensionsTooLarge {
            max_pixels, pixels, ..
        } => AppError::validation_refused_with_facts(
            error_reasons::ImageDecodeReason::DimensionsTooLarge,
            error.to_string(),
            vec![
                RefusalFact::new("maxPixels", max_pixels.to_string()),
                RefusalFact::new("pixels", pixels.to_string()),
            ],
        ),
        ImageError::DecodeFailed(_)
        | ImageError::DecodeTooMuchMemory { .. }
        | ImageError::ResizeRefused(_) => AppError::validation_refused(
            error_reasons::ImageDecodeReason::DecodeFailed,
            error.to_string(),
        ),
        ImageError::JpegSamplingUnsupported => AppError::validation_refused(
            error_reasons::ImageDecodeReason::JpegSamplingUnsupported,
            error.to_string(),
        ),
        ImageError::JpegTruncated => AppError::validation_refused(
            error_reasons::ImageDecodeReason::Truncated,
            error.to_string(),
        ),
        ImageError::Decoder(_)
        | ImageError::EncodeFailed(_)
        | ImageError::TargetEmpty
        | ImageError::NoPixels
        | ImageError::RowLength { .. }
        | ImageError::RowCount { .. }
        | ImageError::ResizeFailed(_)
        | ImageError::Avif(_) => AppError::Repository(error.to_string()),
    }
}

/// A cached-JPEG proxy refusal or failure as the application reports it:
/// anything the decode refuses is a failed cached JPEG, except a JPEG cut
/// short, which keeps [`error_reasons::ImageDecodeReason::Truncated`] so the cache
/// can tell it apart.
pub(crate) fn proxy_error(error: ImageError) -> AppError {
    match error {
        ImageError::DimensionsEmpty
        | ImageError::DimensionsTooLarge { .. }
        | ImageError::DecodeFailed(_) => AppError::validation_refused(
            error_reasons::CachedImageReason::JpegDecodeFailed,
            format!("failed to decode cached JPEG: {error}"),
        ),
        error => artwork_error(error),
    }
}

/// Decodes source artwork to upright RGBA8 within this host's
/// [`source_pixel_limit`].
pub(crate) fn load(bytes: &[u8]) -> AppResult<(ImageFormat, Rgba8)> {
    load_within(bytes, source_pixel_limit())
}

/// Decodes source artwork to upright RGBA8. Each decoder reads its own
/// header and refuses more than `max_pixels` before any pixel buffer
/// exists.
pub(crate) fn load_within(bytes: &[u8], max_pixels: u64) -> AppResult<(ImageFormat, Rgba8)> {
    let Some(format) = sniff(bytes) else {
        return Err(if other_image_format(bytes) {
            AppError::validation_refused(
                error_reasons::ImageDecodeReason::FormatUnsupported,
                "unsupported image format".to_string(),
            )
        } else {
            AppError::validation_refused(
                error_reasons::ImageDecodeReason::FormatDetectionFailed,
                "failed to detect image format".to_string(),
            )
        });
    };
    // An AVIF whose container turns it comes upright from the decoder, and
    // its EXIF orientation, if any, describes that same turn. A JPEG's rows
    // are written upright as they are decoded, so it has no other copy.
    let (picture, upright) = match format {
        ImageFormat::Jpeg => jpeg::decode_jpeg_upright(
            bytes,
            max_pixels,
            PROGRESSIVE_ROWS,
            read_exif_orientation(bytes).unwrap_or(1),
        )
        .map(|picture| (picture, true)),
        ImageFormat::Png => png::decode_png(bytes, max_pixels).map(|picture| (picture, false)),
        ImageFormat::Webp => decode_webp(bytes, max_pixels).map(|picture| (picture, false)),
        ImageFormat::Avif => decode_avif(bytes, max_pixels, AlphaOutput::Straight),
    }
    .map_err(artwork_error)?;
    let orientation = if upright {
        1
    } else {
        read_exif_orientation(bytes).unwrap_or(1)
    };
    Ok((format, orient::orient(picture, orientation)))
}

/// Source artwork as [`load`] decodes it, at the size `fitted` gives for its
/// upright size: resized to it, or as decoded when that is its size already.
/// A JPEG or an AVIF goes by its rows, as
/// [`resize_jpeg_rows`](jpeg::resize_jpeg_rows) and
/// [`resize_avif_rows`](avif_decode::resize_avif_rows) take them.
pub(crate) fn load_fitted(
    bytes: &[u8],
    fitted: impl FnOnce((u32, u32)) -> (u32, u32),
) -> AppResult<Rgba8> {
    let max_pixels = source_pixel_limit();
    if let Some(rows) = SourceRows::read(bytes, max_pixels, PROGRESSIVE_ROWS)? {
        let source = rows.upright_size();
        let size = fitted(source);
        if size != source || rows.is_opaque() {
            return rows
                .resize(&[size])
                .and_then(|mut pictures| pictures.pop().ok_or(ImageError::NoPixels))
                .map_err(artwork_error);
        }
        return Ok(load_within(bytes, max_pixels)?.1);
    }
    let (_, picture) = load_within(bytes, max_pixels)?;
    let source = (picture.width(), picture.height());
    let (width, height) = fitted(source);
    if (width, height) == source {
        Ok(picture)
    } else {
        artwork::resize(picture.view(), width, height).map_err(artwork_error)
    }
}

/// Source artwork whose decoder hands over rows, its headers read and within
/// the limits, and nothing decoded yet.
enum SourceRows<'a> {
    Jpeg {
        bytes: &'a [u8],
        max_pixels: u64,
        progressive: jpeg::ProgressiveRows,
        stored: (u32, u32),
        orientation: u16,
    },
    Avif {
        still: Box<AvifStill<'a>>,
        orientation: u16,
    },
}

impl<'a> SourceRows<'a> {
    /// `None` for a format that is decoded whole. `progressive` chooses how a
    /// progressive JPEG's rows are decoded.
    fn read(
        bytes: &'a [u8],
        max_pixels: u64,
        progressive: jpeg::ProgressiveRows,
    ) -> AppResult<Option<Self>> {
        let rows = match sniff(bytes) {
            Some(ImageFormat::Jpeg) => Self::Jpeg {
                bytes,
                max_pixels,
                progressive,
                stored: jpeg::jpeg_dimensions(bytes, max_pixels).map_err(artwork_error)?,
                orientation: read_exif_orientation(bytes).unwrap_or(1),
            },
            Some(ImageFormat::Avif) => {
                let still = Box::new(read_avif(bytes, max_pixels).map_err(artwork_error)?);
                // As in `load_within`: a container that turns the picture
                // says what its EXIF orientation says.
                let orientation = if still.is_turned() {
                    1
                } else {
                    read_exif_orientation(bytes).unwrap_or(1)
                };
                Self::Avif { still, orientation }
            }
            _ => return Ok(None),
        };
        Ok(Some(rows))
    }

    fn format(&self) -> ImageFormat {
        match self {
            Self::Jpeg { .. } => ImageFormat::Jpeg,
            Self::Avif { .. } => ImageFormat::Avif,
        }
    }

    fn upright_size(&self) -> (u32, u32) {
        match self {
            Self::Jpeg {
                stored,
                orientation,
                ..
            } => orient::upright_size(*stored, *orientation),
            Self::Avif { still, orientation } => {
                orient::upright_size((still.width(), still.height()), *orientation)
            }
        }
    }

    /// Whether the format says that there is no alpha. Such a picture resized
    /// to its own size keeps its pixels, and its rows may go to an encoder.
    fn is_opaque(&self) -> bool {
        match self {
            Self::Jpeg { .. } => true,
            Self::Avif { still, .. } => !still.has_alpha(),
        }
    }

    /// The upright picture resized to each of `sizes` in one decode.
    fn resize(&self, sizes: &[(u32, u32)]) -> Result<Vec<Rgba8>, ImageError> {
        match self {
            &Self::Jpeg {
                bytes,
                max_pixels,
                progressive,
                orientation,
                ..
            } => jpeg::resize_jpeg_rows(bytes, max_pixels, progressive, orientation, sizes),
            Self::Avif { still, orientation } => {
                avif_decode::resize_avif_rows(still, *orientation, sizes)
            }
        }
    }

    /// An encoder for each of `sizes` that has taken all of its rows: the
    /// decoder's rows go through the resize into the encoders, so neither the
    /// source nor a resized picture is held. Each is encoded by
    /// [`finish_avif`]. Only for an opaque source.
    fn to_avif(
        &self,
        sizes: &[(u32, u32)],
        speed: u8,
        quality: u8,
    ) -> Result<Vec<AvifRows>, ImageError> {
        let mut encoders: Vec<AvifRows> = sizes
            .iter()
            .map(|&(width, height)| AvifRows::new(width, height, speed, quality, encoder_threads))
            .collect();
        let targets = encoders.iter_mut().map(AvifRows::target).collect();
        match self {
            &Self::Jpeg {
                bytes,
                max_pixels,
                progressive,
                orientation,
                ..
            } => jpeg::resize_jpeg_rows_into(bytes, max_pixels, progressive, orientation, targets),
            Self::Avif { still, orientation } => {
                avif_decode::resize_avif_rows_into(still, *orientation, targets)
            }
        }?;
        Ok(encoders)
    }
}

/// The AVIF of the rows `encoder` has taken. Refused off an artwork worker.
fn finish_avif(encoder: AvifRows) -> AppResult<Vec<u8>> {
    require_artwork_worker()?;
    encoder
        .finish()
        .map_err(|error| artwork_error(error.into()))
}

/// Source artwork at the size `fitted` gives for its upright size, as
/// [`load_fitted`] makes it, as AVIF at `speed` and `quality`. Owned `bytes`
/// are freed before the encode. Refused off an artwork worker.
pub(crate) fn encode_fitted_avif(
    bytes: impl AsRef<[u8]>,
    fitted: impl FnOnce((u32, u32)) -> (u32, u32),
    speed: u8,
    quality: u8,
) -> AppResult<Vec<u8>> {
    let source_bytes = bytes.as_ref();
    let rows = SourceRows::read(source_bytes, source_pixel_limit(), PROGRESSIVE_ROWS)?;
    if let Some(rows) = rows.filter(SourceRows::is_opaque) {
        let mut encoders = rows
            .to_avif(&[fitted(rows.upright_size())], speed, quality)
            .map_err(artwork_error)?;
        drop(rows);
        drop(bytes);
        let encoder = encoders
            .pop()
            .ok_or_else(|| artwork_error(ImageError::NoPixels))?;
        return finish_avif(encoder);
    }
    let picture = load_fitted(source_bytes, fitted)?;
    drop(bytes);
    encode_avif_owned(picture, speed, quality)
}

/// A WebP through webp-turbo, as straight-alpha RGBA.
fn decode_webp(bytes: &[u8], max_pixels: u64) -> Result<Rgba8, ImageError> {
    let mut rgba = Vec::new();
    let (width, height) = webp::decode_webp_into(bytes, max_pixels, &mut rgba)?;
    Rgba8::from_vec(width, height, rgba).ok_or(ImageError::DimensionsEmpty)
}

/// The most memory decoding one AVIF may take beside its pixels on a host of
/// `tier`. The decoder holds a few rows of an ordinary still; one whose
/// coding tools need all of the picture at once is refused past this, on its
/// headers.
pub(super) fn avif_decode_memory(tier: HostTier) -> u64 {
    match tier {
        HostTier::Small => 128 << 20,
        HostTier::Standard => 512 << 20,
    }
}

/// The headers of an AVIF within `max_pixels` and this host's memory for a
/// decode, which each decode of the still is held to by what it takes itself:
/// a few rows, or the working memory of a whole picture.
fn read_avif(bytes: &[u8], max_pixels: u64) -> Result<AvifStill<'_>, ImageError> {
    let limits = DecodeLimits::from(max_pixels).with_max_memory(avif_decode_memory(host_tier()));
    let still = avif_decode::read_avif(bytes, limits)?;
    if still.width() == 0 || still.height() == 0 {
        return Err(ImageError::DimensionsEmpty);
    }
    Ok(still)
}

/// An AVIF with its alpha as `alpha` asks, and whether its container turned
/// it upright.
fn decode_avif(
    bytes: &[u8],
    max_pixels: u64,
    alpha: AlphaOutput,
) -> Result<(Rgba8, bool), ImageError> {
    let picture = read_avif(bytes, max_pixels)?;
    Ok((picture.to_rgba(alpha)?, picture.is_turned()))
}

/// Artwork decoded as premultiplied RGBA, the layout a tiny-skia canvas
/// holds, in a buffer the caller can draw on without copying it.
pub(crate) struct PremultipliedArtwork {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) rgba: Vec<u8>,
    /// False when every pixel is opaque: the bytes are then straight RGBA
    /// as well.
    pub(crate) has_alpha: bool,
}

/// [`load`] into premultiplied RGBA, within this host's
/// [`source_pixel_limit`]. An AVIF without an EXIF rotation, which is what
/// a poster master is, is decoded straight into the buffer; anything else
/// is loaded upright and multiplied in place.
pub(crate) fn load_premultiplied(bytes: &[u8]) -> AppResult<PremultipliedArtwork> {
    let max_pixels = source_pixel_limit();
    let plain_avif = sniff(bytes) == Some(ImageFormat::Avif)
        && read_exif_orientation(bytes).is_none_or(|orientation| orientation == 1);
    let (picture, premultiplied) = if plain_avif {
        let (picture, _) =
            decode_avif(bytes, max_pixels, AlphaOutput::Premultiplied).map_err(artwork_error)?;
        (picture, true)
    } else {
        (load_within(bytes, max_pixels)?.1, false)
    };
    let has_alpha = !picture.is_opaque();
    let (width, height) = (picture.width(), picture.height());
    let mut rgba = picture.into_vec();
    if has_alpha && !premultiplied {
        alpha::premultiply(&mut rgba);
    }
    Ok(PremultipliedArtwork {
        width,
        height,
        rgba,
        has_alpha,
    })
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

/// `picture` as AVIF at `speed` and `quality`, with no metadata. Refused
/// off an artwork worker.
pub(crate) fn encode_avif(picture: Rgba8View<'_>, speed: u8, quality: u8) -> AppResult<Vec<u8>> {
    require_artwork_worker()?;
    artwork::encode_avif(picture, speed, quality, encoder_threads()).map_err(artwork_error)
}

/// [`encode_avif`] of a picture the caller gives up, freed once the
/// encoder has read it. Refused off an artwork worker.
pub(crate) fn encode_avif_owned(picture: Rgba8, speed: u8, quality: u8) -> AppResult<Vec<u8>> {
    require_artwork_worker()?;
    artwork::encode_avif_owned(picture, speed, quality, encoder_threads()).map_err(artwork_error)
}

/// One AVIF variant per spec, each no wider than the source, at `speed`
/// and `quality`. Runs on an artwork worker only. Every narrower variant
/// comes out of one pass over the source rows and is encoded first; the
/// full-size copy is encoded last, once. An owned `picture` is freed as
/// soon as nothing needs it: right after that pass when no variant is as
/// wide as it, else once the full-size encode has read it.
pub(crate) fn build_width_variants(
    picture: Cow<'_, Rgba8>,
    specs: &[TitleImageVariantSpec],
    speed: u8,
    quality: u8,
) -> AppResult<Vec<TitleImageVariantRecord>> {
    let (source_width, source_height) = (picture.width(), picture.height());
    let sizes = variant_sizes((source_width, source_height), specs);
    let narrower: Vec<(u32, u32)> = sizes
        .iter()
        .copied()
        .filter(|(width, _)| *width < source_width)
        .collect();
    let mut resized = resize_many(picture.view(), &narrower)
        .map_err(artwork_error)?
        .into_iter();
    // An owned source no variant is as wide as is freed now, before any
    // encode.
    let full_size = sizes.iter().any(|&(width, _)| width == source_width);
    let picture = full_size.then_some(picture);
    let mut encoded: Vec<Option<Vec<u8>>> = vec![None; specs.len()];
    for (slot, &(width, _)) in encoded.iter_mut().zip(&sizes) {
        if width < source_width {
            let variant = resized
                .next()
                .ok_or_else(|| artwork_error(ImageError::NoPixels))?;
            *slot = Some(encode_avif_owned(variant, speed, quality)?);
        }
    }
    if let Some(picture) = picture {
        let full = match picture {
            Cow::Owned(picture) => encode_avif_owned(picture, speed, quality),
            Cow::Borrowed(picture) => encode_avif(picture.view(), speed, quality),
        }?;
        for slot in encoded.iter_mut().filter(|slot| slot.is_none()) {
            *slot = Some(full.clone());
        }
    }
    variant_records(specs, sizes, encoded)
}

/// [`load_width_variants_within`] this host's [`source_pixel_limit`].
pub(crate) fn load_width_variants(
    bytes: impl AsRef<[u8]>,
    progressive: jpeg::ProgressiveRows,
    specs: &[TitleImageVariantSpec],
    speed: u8,
    quality: u8,
) -> AppResult<(ImageFormat, (u32, u32), Vec<TitleImageVariantRecord>)> {
    load_width_variants_within(
        bytes,
        source_pixel_limit(),
        progressive,
        specs,
        speed,
        quality,
    )
}

/// Title artwork's source format, upright size and AVIF width variants,
/// straight from its bytes, at `speed` and `quality`, refusing more than
/// `max_pixels`. Runs on an artwork worker only. Owned `bytes` are freed
/// once they are decoded, before any encode.
///
/// A JPEG, and an AVIF without alpha, goes by its rows through one resize for
/// every variant, a variant as wide as the source among them, into the
/// encoders, and each size is encoded once. An AVIF with alpha goes by its
/// rows into the resized pictures when every variant is narrower than it.
/// Anything else is [`load`]ed whole and goes through
/// [`build_width_variants`]. `progressive` chooses how a progressive JPEG's
/// rows are decoded.
pub(crate) fn load_width_variants_within(
    bytes: impl AsRef<[u8]>,
    max_pixels: u64,
    progressive: jpeg::ProgressiveRows,
    specs: &[TitleImageVariantSpec],
    speed: u8,
    quality: u8,
) -> AppResult<(ImageFormat, (u32, u32), Vec<TitleImageVariantRecord>)> {
    let source_bytes = bytes.as_ref();
    if let Some(rows) = SourceRows::read(source_bytes, max_pixels, progressive)? {
        let (format, source) = (rows.format(), rows.upright_size());
        let sizes = variant_sizes(source, specs);
        let distinct = distinct_sizes(&sizes);
        // A translucent picture as large as the source is the source itself,
        // which is then needed whole.
        if rows.is_opaque() || !distinct.contains(&source) {
            let encoded = if rows.is_opaque() {
                let encoders = rows
                    .to_avif(&distinct, speed, quality)
                    .map_err(artwork_error)?;
                drop(rows);
                drop(bytes);
                encoders
                    .into_iter()
                    .map(finish_avif)
                    .collect::<AppResult<Vec<_>>>()?
            } else {
                let pictures = rows.resize(&distinct).map_err(artwork_error)?;
                drop(rows);
                drop(bytes);
                pictures
                    .into_iter()
                    .map(|picture| encode_avif_owned(picture, speed, quality))
                    .collect::<AppResult<Vec<_>>>()?
            };
            let encoded = for_each_size(&sizes, &distinct, encoded);
            let variants = variant_records(specs, sizes, encoded)?;
            return Ok((format, source, variants));
        }
    }
    let (format, picture) = load_within(source_bytes, max_pixels)?;
    drop(bytes);
    let source = (picture.width(), picture.height());
    let variants = build_width_variants(Cow::Owned(picture), specs, speed, quality)?;
    Ok((format, source, variants))
}

/// The size of each spec's variant: its width, never wider than the
/// source, at the source's aspect.
fn variant_sizes(source: (u32, u32), specs: &[TitleImageVariantSpec]) -> Vec<(u32, u32)> {
    specs
        .iter()
        .map(|spec| {
            let width = source.0.min(spec.width);
            (width, scaled_height(source.0, source.1, width))
        })
        .collect()
}

/// Each of `sizes` once, in the order they first come.
fn distinct_sizes(sizes: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let mut distinct = Vec::new();
    for size in sizes {
        if !distinct.contains(size) {
            distinct.push(*size);
        }
    }
    distinct
}

/// The file of each of `sizes`, from the one file `encoded` holds for each
/// of `distinct`; copied only for a size that comes again.
fn for_each_size(
    sizes: &[(u32, u32)],
    distinct: &[(u32, u32)],
    encoded: Vec<Vec<u8>>,
) -> Vec<Option<Vec<u8>>> {
    let mut encoded: Vec<Option<Vec<u8>>> = encoded.into_iter().map(Some).collect();
    sizes
        .iter()
        .enumerate()
        .map(|(at, size)| {
            let file = distinct.iter().position(|of| of == size)?;
            if sizes[at + 1..].contains(size) {
                encoded.get(file)?.clone()
            } else {
                encoded.get_mut(file)?.take()
            }
        })
        .collect()
}

/// One variant record per spec, from its size and its encoded bytes.
fn variant_records(
    specs: &[TitleImageVariantSpec],
    sizes: Vec<(u32, u32)>,
    encoded: Vec<Option<Vec<u8>>>,
) -> AppResult<Vec<TitleImageVariantRecord>> {
    let mut variants = Vec::with_capacity(specs.len());
    for ((spec, (width, height)), bytes) in specs.iter().zip(sizes).zip(encoded) {
        let bytes = bytes.ok_or_else(|| artwork_error(ImageError::NoPixels))?;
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

/// A cached JPEG as lossy WebP with sharp chroma, no wider than `width`.
/// Runs on an artwork worker. `progressive` chooses how a progressive JPEG's
/// rows are decoded. Owned `bytes` are freed before the encode, and the
/// decoded picture once the encoder has read it.
pub(crate) fn encode_proxy_webp(
    bytes: impl AsRef<[u8]>,
    width: u32,
    progressive: jpeg::ProgressiveRows,
) -> AppResult<Vec<u8>> {
    let picture = proxy_picture(bytes.as_ref(), width, progressive)?;
    drop(bytes);
    let (width, height) = (picture.width(), picture.height());
    webp::encode_webp_lossy(
        picture.into_vec(),
        width,
        height,
        PROXY_WEBP_QUALITY,
        PROXY_WEBP_CHROMA,
        None,
    )
    .map_err(proxy_error)
}

/// The upright cached JPEG, downscaled to `width` when it is wider.
pub(crate) fn proxy_picture(
    bytes: &[u8],
    width: u32,
    progressive: jpeg::ProgressiveRows,
) -> AppResult<Rgba8> {
    if bytes.len() > MAX_SOURCE_BYTES || width == 0 || width > PROXY_MAX_TARGET_WIDTH {
        return Err(AppError::validation_refused(
            error_reasons::CachedImageReason::JpegDimensionsInvalid,
            "invalid cached JPEG size or target width",
        ));
    }
    if sniff(bytes) != Some(ImageFormat::Jpeg) {
        return Err(AppError::validation_refused(
            error_reasons::CachedImageReason::ImageNotJpeg,
            "cached image is not a JPEG",
        ));
    }
    proxy::upright_jpeg(bytes, width, progressive).map_err(proxy_error)
}
