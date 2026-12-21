//! Bindings to the parts of libwebp 1.6.0 Scryer uses: lossy encoding from
//! RGBA and decoding into a caller's buffer. The C library is compiled from
//! `libwebp/` by this crate's build script and linked statically.
//!
//! The declarations follow libwebp's `encode.h` and `decode.h` for ABI
//! version 0x0210, as bindgen writes them; a test checks the struct sizes
//! against the compiled headers.

#![allow(non_camel_case_types, non_snake_case)]

use core::ffi::{c_int, c_void};

pub const WEBP_ENCODER_ABI_VERSION: u32 = 0x0210;
pub const WEBP_DECODER_ABI_VERSION: u32 = 0x0210;
pub const WEBP_MAX_DIMENSION: u32 = 16383;

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum WebPImageHint {
    WEBP_HINT_DEFAULT = 0,
    WEBP_HINT_PICTURE = 1,
    WEBP_HINT_PHOTO = 2,
    WEBP_HINT_GRAPH = 3,
    WEBP_HINT_LAST = 4,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct WebPConfig {
    pub lossless: c_int,
    pub quality: f32,
    pub method: c_int,
    pub image_hint: WebPImageHint,
    pub target_size: c_int,
    pub target_PSNR: f32,
    pub segments: c_int,
    pub sns_strength: c_int,
    pub filter_strength: c_int,
    pub filter_sharpness: c_int,
    pub filter_type: c_int,
    pub autofilter: c_int,
    pub alpha_compression: c_int,
    pub alpha_filtering: c_int,
    pub alpha_quality: c_int,
    pub pass: c_int,
    pub show_compressed: c_int,
    pub preprocessing: c_int,
    pub partitions: c_int,
    pub partition_limit: c_int,
    pub emulate_jpeg_size: c_int,
    pub thread_level: c_int,
    pub low_memory: c_int,
    pub near_lossless: c_int,
    pub exact: c_int,
    pub use_delta_palette: c_int,
    pub use_sharp_yuv: c_int,
    pub qmin: c_int,
    pub qmax: c_int,
}

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum WebPPreset {
    WEBP_PRESET_DEFAULT = 0,
    WEBP_PRESET_PICTURE = 1,
    WEBP_PRESET_PHOTO = 2,
    WEBP_PRESET_DRAWING = 3,
    WEBP_PRESET_ICON = 4,
    WEBP_PRESET_TEXT = 5,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct WebPAuxStats {
    pub coded_size: c_int,
    pub PSNR: [f32; 5],
    pub block_count: [c_int; 3],
    pub header_bytes: [c_int; 2],
    pub residual_bytes: [[c_int; 4]; 3],
    pub segment_size: [c_int; 4],
    pub segment_quant: [c_int; 4],
    pub segment_level: [c_int; 4],
    pub alpha_data_size: c_int,
    pub layer_data_size: c_int,
    pub lossless_features: u32,
    pub histogram_bits: c_int,
    pub transform_bits: c_int,
    pub cache_bits: c_int,
    pub palette_size: c_int,
    pub lossless_size: c_int,
    pub lossless_hdr_size: c_int,
    pub lossless_data_size: c_int,
    pub cross_color_transform_bits: c_int,
    pub pad: [u32; 1],
}

pub type WebPWriterFunction = Option<
    unsafe extern "C" fn(data: *const u8, data_size: usize, picture: *const WebPPicture) -> c_int,
>;

pub type WebPProgressHook =
    Option<unsafe extern "C" fn(percent: c_int, picture: *const WebPPicture) -> c_int>;

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum WebPEncCSP {
    WEBP_YUV420 = 0,
    WEBP_YUV420A = 4,
    WEBP_CSP_UV_MASK = 3,
}

#[repr(u32)]
#[derive(Debug, Copy, Clone, Hash, PartialEq, Eq)]
pub enum WebPEncodingError {
    VP8_ENC_OK = 0,
    VP8_ENC_ERROR_OUT_OF_MEMORY = 1,
    VP8_ENC_ERROR_BITSTREAM_OUT_OF_MEMORY = 2,
    VP8_ENC_ERROR_NULL_PARAMETER = 3,
    VP8_ENC_ERROR_INVALID_CONFIGURATION = 4,
    VP8_ENC_ERROR_BAD_DIMENSION = 5,
    VP8_ENC_ERROR_PARTITION0_OVERFLOW = 6,
    VP8_ENC_ERROR_PARTITION_OVERFLOW = 7,
    VP8_ENC_ERROR_BAD_WRITE = 8,
    VP8_ENC_ERROR_FILE_TOO_BIG = 9,
    VP8_ENC_ERROR_USER_ABORT = 10,
    VP8_ENC_ERROR_LAST = 11,
}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct WebPPicture {
    pub use_argb: c_int,
    pub colorspace: WebPEncCSP,
    pub width: c_int,
    pub height: c_int,
    pub y: *mut u8,
    pub u: *mut u8,
    pub v: *mut u8,
    pub y_stride: c_int,
    pub uv_stride: c_int,
    pub a: *mut u8,
    pub a_stride: c_int,
    pub pad1: [u32; 2],
    pub argb: *mut u32,
    pub argb_stride: c_int,
    pub pad2: [u32; 3],
    pub writer: WebPWriterFunction,
    pub custom_ptr: *mut c_void,
    pub extra_info_type: c_int,
    pub extra_info: *mut u8,
    pub stats: *mut WebPAuxStats,
    pub error_code: WebPEncodingError,
    pub progress_hook: WebPProgressHook,
    pub user_data: *mut c_void,
    pub pad3: [u32; 3],
    pub pad4: *mut u8,
    pub pad5: *mut u8,
    pub pad6: [u32; 8],
    pub memory_: *mut c_void,
    pub memory_argb_: *mut c_void,
    pub pad7: [*mut c_void; 2],
}

unsafe extern "C" {
    pub fn WebPGetEncoderVersion() -> c_int;
    pub fn WebPGetDecoderVersion() -> c_int;
    pub fn WebPConfigInitInternal(
        config: *mut WebPConfig,
        preset: WebPPreset,
        quality: f32,
        version: c_int,
    ) -> c_int;
    pub fn WebPValidateConfig(config: *const WebPConfig) -> c_int;
    pub fn WebPPictureInitInternal(picture: *mut WebPPicture, version: c_int) -> c_int;
    pub fn WebPPictureFree(picture: *mut WebPPicture);
    pub fn WebPPictureImportRGBA(
        picture: *mut WebPPicture,
        rgba: *const u8,
        rgba_stride: c_int,
    ) -> c_int;
    pub fn WebPEncode(config: *const WebPConfig, picture: *mut WebPPicture) -> c_int;
    pub fn WebPGetInfo(
        data: *const u8,
        data_size: usize,
        width: *mut c_int,
        height: *mut c_int,
    ) -> c_int;
    pub fn WebPDecodeRGBAInto(
        data: *const u8,
        data_size: usize,
        output_buffer: *mut u8,
        output_buffer_size: usize,
        output_stride: c_int,
    ) -> *mut u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" {
        fn scryer_webp_sizeof_config() -> usize;
        fn scryer_webp_sizeof_picture() -> usize;
        fn scryer_webp_sizeof_aux_stats() -> usize;
    }

    #[test]
    fn struct_sizes_match_the_compiled_headers() {
        // SAFETY: the functions only return `sizeof` values.
        let (config, picture, stats) = unsafe {
            (
                scryer_webp_sizeof_config(),
                scryer_webp_sizeof_picture(),
                scryer_webp_sizeof_aux_stats(),
            )
        };
        assert_eq!(size_of::<WebPConfig>(), config);
        assert_eq!(size_of::<WebPPicture>(), picture);
        assert_eq!(size_of::<WebPAuxStats>(), stats);
    }

    #[test]
    fn linked_library_is_libwebp_1_6_0() {
        // SAFETY: plain version queries.
        let (encoder, decoder) = unsafe { (WebPGetEncoderVersion(), WebPGetDecoderVersion()) };
        assert_eq!(encoder, 0x01_06_00);
        assert_eq!(decoder, 0x01_06_00);
    }

    unsafe extern "C" fn append(
        data: *const u8,
        size: usize,
        picture: *const WebPPicture,
    ) -> c_int {
        // SAFETY: `custom_ptr` points at the test's live `Vec` during encoding.
        unsafe {
            let out = &mut *(*picture).custom_ptr.cast::<Vec<u8>>();
            out.extend_from_slice(core::slice::from_raw_parts(data, size));
        }
        1
    }

    /// A lossy round trip through whichever dsp paths the CPU selects.
    #[test]
    fn lossy_round_trip_keeps_size_and_colour() {
        let (width, height) = (96_i32, 64_i32);
        let rgba: Vec<u8> = (0..width * height)
            .flat_map(|i| {
                let (x, y) = (i % width, i / width);
                [(x * 2) as u8, (y * 3) as u8, 128, 255]
            })
            .collect();
        let version = WEBP_ENCODER_ABI_VERSION as c_int;
        let mut encoded = Vec::new();
        // SAFETY: config and picture are initialised by libwebp before use,
        // `rgba` holds `height` rows of `width * 4` bytes, and the writer
        // appends to `encoded`, which outlives the encode.
        unsafe {
            let mut config = core::mem::MaybeUninit::<WebPConfig>::uninit();
            assert_ne!(
                WebPConfigInitInternal(
                    config.as_mut_ptr(),
                    WebPPreset::WEBP_PRESET_DEFAULT,
                    90.0,
                    version
                ),
                0
            );
            let config = config.assume_init();
            let mut picture = core::mem::MaybeUninit::<WebPPicture>::uninit();
            assert_ne!(WebPPictureInitInternal(picture.as_mut_ptr(), version), 0);
            let mut picture = picture.assume_init();
            picture.width = width;
            picture.height = height;
            picture.writer = Some(append);
            picture.custom_ptr = (&raw mut encoded).cast::<c_void>();
            assert_ne!(
                WebPPictureImportRGBA(&mut picture, rgba.as_ptr(), width * 4),
                0
            );
            let ok = WebPEncode(&config, &mut picture);
            WebPPictureFree(&mut picture);
            assert_ne!(ok, 0);
        }
        let mut decoded = vec![0_u8; rgba.len()];
        let (mut w, mut h) = (0, 0);
        // SAFETY: `decoded` holds `height` rows of `width * 4` bytes.
        unsafe {
            assert_ne!(
                WebPGetInfo(encoded.as_ptr(), encoded.len(), &mut w, &mut h),
                0
            );
            assert!(
                !WebPDecodeRGBAInto(
                    encoded.as_ptr(),
                    encoded.len(),
                    decoded.as_mut_ptr(),
                    decoded.len(),
                    width * 4
                )
                .is_null()
            );
        }
        assert_eq!((w, h), (width, height));
        let worst = rgba
            .iter()
            .zip(&decoded)
            .map(|(a, b)| a.abs_diff(*b))
            .max()
            .unwrap_or(0);
        assert!(worst <= 24, "largest channel error {worst}");
    }
}
