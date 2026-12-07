//! WebP through libwebp: lossy encoding from borrowed RGBA pixels, and
//! decoding into a buffer the caller owns.

use std::ffi::{c_int, c_void};

use scryer_libwebp_sys as webp;

use crate::{ImageError, ImageResult, decode_failed};

/// libwebp's own compression effort for lossy output: its default, the
/// balance between size and speed.
const LOSSY_METHOD: c_int = 4;

/// How lossy WebP turns RGB into its half-resolution chroma.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WebpChroma {
    /// libwebp's plain conversion.
    Standard,
    /// libwebp's sharp conversion, which keeps saturated colour edges
    /// crisper at the cost of encode time.
    Sharp,
}

/// Encode `rgba` (straight alpha, `width * 4` bytes a row) as lossy WebP at
/// `quality` (0 to 100) with `chroma`, with `exif` attached when given. A
/// fully opaque image is written without an alpha channel. The pixels are
/// borrowed; libwebp keeps only its own copies while it encodes.
pub fn encode_webp_lossy(
    rgba: &[u8],
    width: u32,
    height: u32,
    quality: f32,
    chroma: WebpChroma,
    exif: Option<&[u8]>,
) -> ImageResult<Vec<u8>> {
    let (width_c, height_c) = match (c_int::try_from(width), c_int::try_from(height)) {
        (Ok(w), Ok(h)) if w > 0 && h > 0 && w <= MAX_DIMENSION && h <= MAX_DIMENSION => (w, h),
        _ => {
            return Err(encode_failed(format!(
                "{width}x{height} is not a WebP size"
            )));
        }
    };
    if rgba.len() != width as usize * height as usize * 4 {
        return Err(encode_failed("pixel buffer does not match the image size"));
    }
    let mut config = std::mem::MaybeUninit::<webp::WebPConfig>::uninit();
    // SAFETY: libwebp fills the whole config, checked by its return value.
    let initialised = unsafe {
        webp::WebPConfigInitInternal(
            config.as_mut_ptr(),
            webp::WebPPreset::WEBP_PRESET_DEFAULT,
            quality,
            ENCODER_ABI,
        )
    };
    if initialised == 0 {
        return Err(encode_failed("libwebp refused the encoder settings"));
    }
    // SAFETY: initialised by libwebp just above.
    let mut config = unsafe { config.assume_init() };
    config.method = LOSSY_METHOD;
    config.lossless = 0;
    config.use_sharp_yuv = c_int::from(chroma == WebpChroma::Sharp);
    // SAFETY: `config` was initialised by libwebp above.
    if unsafe { webp::WebPValidateConfig(&config) } == 0 {
        return Err(encode_failed("libwebp refused the encoder settings"));
    }
    let mut picture = std::mem::MaybeUninit::<webp::WebPPicture>::uninit();
    // SAFETY: libwebp fills the whole picture, checked by its return value.
    if unsafe { webp::WebPPictureInitInternal(picture.as_mut_ptr(), ENCODER_ABI) } == 0 {
        return Err(encode_failed("libwebp picture setup failed"));
    }
    // SAFETY: initialised by libwebp just above.
    let mut picture = Picture(unsafe { picture.assume_init() });
    // The sharp conversion runs inside the encode, from ARGB.
    picture.0.use_argb = c_int::from(chroma == WebpChroma::Sharp);
    picture.0.width = width_c;
    picture.0.height = height_c;
    let mut body = Vec::new();
    picture.0.writer = Some(append_to_vec);
    picture.0.custom_ptr = (&raw mut body).cast::<c_void>();
    // SAFETY: `rgba` holds `height` rows of `width * 4` bytes, checked above;
    // libwebp reads it only during this call, converting it into planes
    // owned by `picture`, which `Picture`'s drop frees.
    let imported =
        unsafe { webp::WebPPictureImportRGBA(&mut picture.0, rgba.as_ptr(), width_c * 4) };
    if imported == 0 {
        return Err(encode_failed("libwebp could not take the pixels"));
    }
    // SAFETY: `config` is valid, `picture` holds the imported planes, and its
    // writer appends to `body`, which outlives the call.
    let encoded = unsafe { webp::WebPEncode(&config, &mut picture.0) };
    if encoded == 0 {
        return Err(encode_failed(format!(
            "libwebp failed: {:?}",
            picture.0.error_code
        )));
    }
    drop(picture);
    match exif {
        Some(exif) => with_exif(&body, width, height, exif),
        None => Ok(body),
    }
}

/// Width and height of a WebP image, from its header.
pub fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let (mut width, mut height) = (0, 0);
    // SAFETY: libwebp reads at most `bytes.len()` bytes from `bytes`.
    let ok = unsafe { webp::WebPGetInfo(bytes.as_ptr(), bytes.len(), &mut width, &mut height) };
    (ok != 0)
        .then(|| (u32::try_from(width).ok(), u32::try_from(height).ok()))
        .and_then(|(width, height)| Some((width?, height?)))
}

/// Decode a WebP still into `out` as straight-alpha RGBA8, rows packed,
/// reusing `out`'s allocation. Refused before decoding when the header
/// declares more than `max_pixels`.
pub fn decode_webp_into(
    bytes: &[u8],
    max_pixels: u64,
    out: &mut Vec<u8>,
) -> ImageResult<(u32, u32)> {
    let (width, height) =
        webp_dimensions(bytes).ok_or_else(|| decode_failed("failed to read WebP header"))?;
    let pixels = u64::from(width) * u64::from(height);
    if pixels > max_pixels {
        return Err(ImageError::DimensionsTooLarge {
            width,
            height,
            max_pixels,
            pixels,
        });
    }
    let stride = width as usize * 4;
    let stride_c =
        c_int::try_from(stride).map_err(|_| decode_failed("WebP row is too wide to decode"))?;
    let len = stride * height as usize;
    out.clear();
    out.resize(len, 0);
    // SAFETY: `out` holds `len` writable bytes, `height` rows of `stride`;
    // libwebp writes only within that and reads at most `bytes.len()` bytes.
    let written = unsafe {
        webp::WebPDecodeRGBAInto(bytes.as_ptr(), bytes.len(), out.as_mut_ptr(), len, stride_c)
    };
    if written.is_null() {
        out.clear();
        return Err(decode_failed("failed to decode WebP image"));
    }
    Ok((width, height))
}

/// The encoder ABI these bindings were generated for; libwebp checks it.
const ENCODER_ABI: c_int = webp::WEBP_ENCODER_ABI_VERSION as c_int;

/// libwebp's largest canvas edge.
const MAX_DIMENSION: c_int = 16_383;

/// Frees libwebp's planes however encoding ends.
struct Picture(webp::WebPPicture);

impl Drop for Picture {
    fn drop(&mut self) {
        // SAFETY: the picture was initialised by libwebp; freeing
        // an empty or imported picture is valid.
        unsafe { webp::WebPPictureFree(&mut self.0) };
    }
}

/// libwebp's writer callback: appends each piece of output to the `Vec`
/// that `custom_ptr` points at.
unsafe extern "C" fn append_to_vec(
    data: *const u8,
    data_size: usize,
    picture: *const webp::WebPPicture,
) -> c_int {
    // SAFETY: libwebp passes the picture being encoded, whose `custom_ptr`
    // was set to a live `Vec<u8>` for the whole of `WebPEncode`, and
    // `data_size` readable bytes at `data`.
    unsafe {
        let body = &mut *(*picture).custom_ptr.cast::<Vec<u8>>();
        if data_size > 0 {
            body.extend_from_slice(std::slice::from_raw_parts(data, data_size));
        }
    }
    1
}

/// The simple-format file libwebp wrote, rewrapped as an extended file
/// carrying `exif`: RIFF header, `VP8X` with the EXIF flag, the image
/// chunks as written, then the `EXIF` chunk.
fn with_exif(simple: &[u8], width: u32, height: u32, exif: &[u8]) -> ImageResult<Vec<u8>> {
    const EXIF_FLAG: u8 = 0x08;
    if simple.len() < 12 || &simple[..4] != b"RIFF" || &simple[8..12] != b"WEBP" {
        return Err(encode_failed("libwebp wrote no RIFF header"));
    }
    let chunks = &simple[12..];
    let mut out = Vec::with_capacity(12 + 18 + chunks.len() + 8 + exif.len() + 1);
    out.extend_from_slice(b"RIFF\0\0\0\0WEBP");
    if chunks.starts_with(b"VP8X") {
        // libwebp already wrote an extended header (alpha): flag EXIF in it.
        out.extend_from_slice(chunks);
        out[12 + 8] |= EXIF_FLAG;
    } else {
        out.extend_from_slice(b"VP8X");
        out.extend_from_slice(&10u32.to_le_bytes());
        out.extend_from_slice(&[EXIF_FLAG, 0, 0, 0]);
        out.extend_from_slice(&(width - 1).to_le_bytes()[..3]);
        out.extend_from_slice(&(height - 1).to_le_bytes()[..3]);
        out.extend_from_slice(chunks);
    }
    let exif_len = u32::try_from(exif.len()).map_err(|_| encode_failed("EXIF block too large"))?;
    out.extend_from_slice(b"EXIF");
    out.extend_from_slice(&exif_len.to_le_bytes());
    out.extend_from_slice(exif);
    if exif.len() % 2 == 1 {
        out.push(0);
    }
    let riff_len =
        u32::try_from(out.len() - 8).map_err(|_| encode_failed("WebP file too large"))?;
    out[4..8].copy_from_slice(&riff_len.to_le_bytes());
    Ok(out)
}

fn encode_failed(detail: impl std::fmt::Display) -> ImageError {
    ImageError::EncodeFailed(format!("WebP image: {detail}"))
}
