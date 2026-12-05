//! AVIF decoding: `avif-parse` reads the container, rav1d decodes the AV1
//! picture, and the YUV planes are converted straight into a buffer the
//! caller owns. The decoder's planes are the only other full-size copy.

use rav1d::dav1d::{Decoder, Error as Rav1dError, PixelLayout, PlanarImageComponent, Settings};
use rav1d::dav1d::{Picture, pixel};
use scryer_application::{AppError, AppResult};

use super::{decode_failed, too_many_pixels};

/// How alpha lands in the output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AlphaOutput {
    /// Colour not multiplied by alpha, as `image` and the encoders expect.
    Straight,
    /// Colour multiplied by alpha, as tiny-skia's canvas holds it.
    Premultiplied,
}

/// A decoded AVIF still: the decoder's YUV planes, not yet converted.
pub(crate) struct AvifPicture {
    color: Picture,
    alpha: Option<Picture>,
    alpha_premultiplied: bool,
}

impl AvifPicture {
    pub(crate) fn width(&self) -> u32 {
        self.color.width()
    }

    pub(crate) fn height(&self) -> u32 {
        self.color.height()
    }

    /// Bytes [`Self::write_rgba`] fills.
    pub(crate) fn rgba_len(&self) -> usize {
        self.width() as usize * self.height() as usize * 4
    }

    /// True when the image carries an alpha plane.
    pub(crate) fn has_alpha(&self) -> bool {
        self.alpha.is_some()
    }

    /// Convert the picture into `out` as RGBA8, `rgba_len` bytes, rows
    /// packed. Without an alpha plane every pixel is opaque, so both
    /// [`AlphaOutput`]s write the same bytes.
    pub(crate) fn write_rgba(&self, out: &mut [u8], alpha: AlphaOutput) -> AppResult<()> {
        if out.len() != self.rgba_len() {
            return Err(AppError::Repository(format!(
                "AVIF output buffer holds {} bytes, the picture needs {}",
                out.len(),
                self.rgba_len()
            )));
        }
        let conversion = Conversion::of(&self.color)?;
        let planes = Planes::of(&self.color)?;
        let (width, height) = (self.width() as usize, self.height() as usize);
        for (y, row) in out.chunks_exact_mut(width * 4).enumerate().take(height) {
            planes.convert_row(&conversion, y, row);
        }
        if let Some(alpha_picture) = &self.alpha {
            if (alpha_picture.width(), alpha_picture.height()) != (self.width(), self.height()) {
                return Err(decode_failed(
                    "AVIF alpha plane does not match the image size",
                ));
            }
            write_alpha(alpha_picture, out, width, height)?;
            match (self.alpha_premultiplied, alpha) {
                (true, AlphaOutput::Straight) => demultiply(out),
                (false, AlphaOutput::Premultiplied) => premultiply(out),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Parse and decode an AVIF still, refusing it before decoding when its
/// sequence header declares more than `max_pixels`.
pub(crate) fn decode_avif(bytes: &[u8], max_pixels: u64) -> AppResult<AvifPicture> {
    // avif-parse checks its own parser state with debug assertions, so a
    // malformed container panics in debug builds where release builds get its
    // error. Either way the caller sees a refused decode.
    let data = std::panic::catch_unwind(|| avif_parse::read_avif(&mut &bytes[..]))
        .map_err(|_| decode_failed("failed to read AVIF container"))?
        .map_err(|error| decode_failed(format!("failed to read AVIF container: {error}")))?;
    let metadata = data
        .primary_item_metadata()
        .map_err(|error| decode_failed(format!("failed to read AV1 sequence header: {error}")))?;
    let pixels =
        u64::from(metadata.max_frame_width.get()) * u64::from(metadata.max_frame_height.get());
    if pixels > max_pixels {
        return Err(too_many_pixels(
            format!(
                "image is {}x{}, more than the {max_pixels} pixels artwork may have",
                metadata.max_frame_width, metadata.max_frame_height
            ),
            max_pixels,
            Some(pixels),
        ));
    }
    let alpha_premultiplied = data.premultiplied_alpha;
    let color = decode_av1(data.primary_item, max_pixels)?;
    let alpha = data
        .alpha_item
        .map(|item| decode_av1(item, max_pixels))
        .transpose()?;
    Ok(AvifPicture {
        color,
        alpha,
        alpha_premultiplied,
    })
}

/// One AV1 still frame through rav1d. A single decoder thread: the caller
/// is already one of the artwork pool's parallel workers. The item's bytes
/// move into the decoder without a copy.
fn decode_av1(
    obu: impl AsRef<[u8]> + Send + Sync + 'static,
    max_pixels: u64,
) -> AppResult<Picture> {
    let mut settings = Settings::new();
    settings.set_n_threads(1);
    settings.set_max_frame_delay(1);
    settings.set_frame_size_limit(u32::try_from(max_pixels).unwrap_or(u32::MAX));
    let mut decoder = Decoder::with_settings(&settings)
        .map_err(|error| AppError::Repository(format!("failed to start AV1 decoder: {error}")))?;
    let mut pending = match decoder.send_data(obu, None, None, None) {
        Ok(()) => false,
        Err(Rav1dError::Again) => true,
        Err(error) => return Err(av1_failed(error)),
    };
    // A still image is one frame; the bound only stops a stream that never
    // yields one.
    for _ in 0..16 {
        match decoder.get_picture() {
            Ok(picture) => return Ok(picture),
            Err(Rav1dError::Again) if pending => match decoder.send_pending_data() {
                Ok(()) => pending = false,
                Err(Rav1dError::Again) => {}
                Err(error) => return Err(av1_failed(error)),
            },
            Err(Rav1dError::Again) => {}
            Err(error) => return Err(av1_failed(error)),
        }
    }
    Err(decode_failed("AV1 data holds no picture"))
}

fn av1_failed(error: Rav1dError) -> AppError {
    match error {
        Rav1dError::NotEnoughMemory => {
            AppError::Repository("AV1 decoder ran out of memory".to_string())
        }
        error => decode_failed(format!("failed to decode AV1 picture: {error}")),
    }
}

/// Fixed-point YUV to RGB for one picture: 16 fractional bits, with the
/// range offsets and the scale to 8 bits folded in.
struct Conversion {
    identity: bool,
    luma_offset: i32,
    chroma_offset: i32,
    luma_scale: i32,
    cr_to_r: i32,
    cb_to_g: i32,
    cr_to_g: i32,
    cb_to_b: i32,
    chroma_scale: i32,
}

const FRACTION_BITS: u32 = 16;
const ONE: f64 = (1u32 << FRACTION_BITS) as f64;

impl Conversion {
    fn of(picture: &Picture) -> AppResult<Self> {
        let depth = match picture.bits_per_component() {
            Some(bits) if matches!(bits.0, 8 | 10 | 12) => bits.0 as u32,
            _ => return Err(decode_failed("AVIF has an unsupported bit depth")),
        };
        Ok(Self::new(
            depth,
            matches!(picture.color_range(), pixel::YUVRange::Full),
            picture.matrix_coefficients(),
        ))
    }

    /// The conversion for a bit depth, range and matrix.
    fn new(depth: u32, full: bool, matrix: pixel::MatrixCoefficients) -> Self {
        let max = f64::from((1u32 << depth) - 1);
        let shift = depth - 8;
        // Sample ranges: full spans 0..=max; limited puts black at 16 and
        // white at 235 (chroma 16..=240), scaled to the bit depth.
        let (luma_offset, luma_span, chroma_span) = if full {
            (0.0, max, max)
        } else {
            (
                f64::from(16u32 << shift),
                f64::from(219u32 << shift),
                f64::from(224u32 << shift),
            )
        };
        let chroma_offset = f64::from(128u32 << shift);
        // Unspecified matrices are read as BT.601, the AVIF default.
        let (kr, kb) = match matrix {
            pixel::MatrixCoefficients::Identity => (0.0, 0.0),
            pixel::MatrixCoefficients::BT709 => (0.2126, 0.0722),
            pixel::MatrixCoefficients::BT470M => (0.30, 0.11),
            pixel::MatrixCoefficients::ST240M => (0.212, 0.087),
            pixel::MatrixCoefficients::BT2020NonConstantLuminance
            | pixel::MatrixCoefficients::BT2020ConstantLuminance => (0.2627, 0.0593),
            _ => (0.299, 0.114),
        };
        let identity = matches!(matrix, pixel::MatrixCoefficients::Identity);
        let kg = 1.0 - kr - kb;
        let to_8_bit = 255.0;
        let fixed = |value: f64| (value * ONE).round() as i32;
        Self {
            identity,
            luma_offset: luma_offset as i32,
            chroma_offset: chroma_offset as i32,
            luma_scale: fixed(to_8_bit / luma_span),
            cr_to_r: fixed(to_8_bit * 2.0 * (1.0 - kr) / chroma_span),
            cb_to_g: if identity {
                0
            } else {
                fixed(to_8_bit * 2.0 * kb * (1.0 - kb) / kg / chroma_span)
            },
            cr_to_g: if identity {
                0
            } else {
                fixed(to_8_bit * 2.0 * kr * (1.0 - kr) / kg / chroma_span)
            },
            cb_to_b: fixed(to_8_bit * 2.0 * (1.0 - kb) / chroma_span),
            // Identity stores G, B and R as three full planes, each with the
            // luma range.
            chroma_scale: fixed(to_8_bit / luma_span),
        }
    }

    #[inline(always)]
    fn rgb(&self, y: i32, cb: i32, cr: i32) -> [u8; 3] {
        const ROUND: i32 = 1 << (FRACTION_BITS - 1);
        let clamp = |value: i32| ((value + ROUND) >> FRACTION_BITS).clamp(0, 255) as u8;
        if self.identity {
            // AV1's identity matrix carries G in Y, B in U and R in V.
            let scale = |value: i32| clamp((value - self.luma_offset) * self.chroma_scale);
            return [scale(cr), scale(y), scale(cb)];
        }
        self.rgb_matrix(y, cb, cr)
    }

    /// A 4:4:4 8-bit row through the matrix, opaque. NEON on ARM64, sixteen
    /// pixels at a time, with the same fixed-point steps as
    /// [`Self::rgb_matrix`] and so the same bytes; the rest one by one.
    fn matrix_row(&self, luma: &[u8], cb: &[u8], cr: &[u8], pixels: &mut [[u8; 4]]) {
        let len = pixels.len().min(luma.len()).min(cb.len()).min(cr.len());
        #[cfg(target_arch = "aarch64")]
        let done = self.matrix_row_neon(&luma[..len], &cb[..len], &cr[..len], &mut pixels[..len]);
        #[cfg(not(target_arch = "aarch64"))]
        let done = 0;
        for (((pixel, &l), &b), &r) in pixels[done..len]
            .iter_mut()
            .zip(&luma[done..len])
            .zip(&cb[done..len])
            .zip(&cr[done..len])
        {
            let [red, green, blue] = self.rgb_matrix(i32::from(l), i32::from(b), i32::from(r));
            *pixel = [red, green, blue, 255];
        }
    }

    /// The whole sixteen-pixel blocks of a row; returns how many pixels it
    /// wrote. Every slice is `pixels.len()` long.
    #[cfg(target_arch = "aarch64")]
    fn matrix_row_neon(&self, luma: &[u8], cb: &[u8], cr: &[u8], pixels: &mut [[u8; 4]]) -> usize {
        use std::arch::aarch64::*;
        const ROUND: i32 = 1 << (FRACTION_BITS - 1);
        let blocks = pixels.len() / 16;
        // SAFETY: NEON is part of the ARM64 baseline. Each block reads 16
        // bytes from each plane at `at` and writes 64 bytes to `pixels` at
        // `at`, and `at + 16 <= pixels.len()`, which every slice equals.
        unsafe {
            let luma_offset = vdupq_n_s16(self.luma_offset as i16);
            let chroma_offset = vdupq_n_s16(self.chroma_offset as i16);
            let luma_scale = vdupq_n_s32(self.luma_scale);
            let cr_to_r = vdupq_n_s32(self.cr_to_r);
            let cb_to_g = vdupq_n_s32(self.cb_to_g);
            let cr_to_g = vdupq_n_s32(self.cr_to_g);
            let cb_to_b = vdupq_n_s32(self.cb_to_b);
            let round = vdupq_n_s32(ROUND);
            let opaque = vdupq_n_u8(255);
            // Eight samples, offset, as two i32x4 halves.
            let widen = |half: uint8x8_t, offset: int16x8_t| {
                let centred = vsubq_s16(vreinterpretq_s16_u16(vmovl_u8(half)), offset);
                (vmovl_s16(vget_low_s16(centred)), vmovl_high_s16(centred))
            };
            // (value + ROUND) >> FRACTION_BITS, clamped to 0..=255, for
            // sixteen values held as four i32x4.
            let pack = |v: [int32x4_t; 4]| {
                let shifted = v.map(|value| vshrq_n_s32::<16>(vaddq_s32(value, round)));
                let low = vcombine_u16(vqmovun_s32(shifted[0]), vqmovun_s32(shifted[1]));
                let high = vcombine_u16(vqmovun_s32(shifted[2]), vqmovun_s32(shifted[3]));
                vcombine_u8(vqmovn_u16(low), vqmovn_u16(high))
            };
            for block in 0..blocks {
                let at = block * 16;
                let l = vld1q_u8(luma.as_ptr().add(at));
                let b = vld1q_u8(cb.as_ptr().add(at));
                let r = vld1q_u8(cr.as_ptr().add(at));
                let (l0, l1) = widen(vget_low_u8(l), luma_offset);
                let (l2, l3) = widen(vget_high_u8(l), luma_offset);
                let (b0, b1) = widen(vget_low_u8(b), chroma_offset);
                let (b2, b3) = widen(vget_high_u8(b), chroma_offset);
                let (r0, r1) = widen(vget_low_u8(r), chroma_offset);
                let (r2, r3) = widen(vget_high_u8(r), chroma_offset);
                let luma = [l0, l1, l2, l3].map(|value| vmulq_s32(value, luma_scale));
                let (cbs, crs) = ([b0, b1, b2, b3], [r0, r1, r2, r3]);
                let red = pack(std::array::from_fn(|i| vmlaq_s32(luma[i], crs[i], cr_to_r)));
                let green = pack(std::array::from_fn(|i| {
                    vmlsq_s32(vmlsq_s32(luma[i], cbs[i], cb_to_g), crs[i], cr_to_g)
                }));
                let blue = pack(std::array::from_fn(|i| vmlaq_s32(luma[i], cbs[i], cb_to_b)));
                vst4q_u8(
                    pixels.as_mut_ptr().add(at).cast::<u8>(),
                    uint8x16x4_t(red, green, blue, opaque),
                );
            }
        }
        blocks * 16
    }

    /// [`Self::rgb`] for a picture whose matrix is not identity.
    #[inline(always)]
    fn rgb_matrix(&self, y: i32, cb: i32, cr: i32) -> [u8; 3] {
        const ROUND: i32 = 1 << (FRACTION_BITS - 1);
        let clamp = |value: i32| ((value + ROUND) >> FRACTION_BITS).clamp(0, 255) as u8;
        let luma = (y - self.luma_offset) * self.luma_scale;
        let cb = cb - self.chroma_offset;
        let cr = cr - self.chroma_offset;
        [
            clamp(luma + self.cr_to_r * cr),
            clamp(luma - self.cb_to_g * cb - self.cr_to_g * cr),
            clamp(luma + self.cb_to_b * cb),
        ]
    }
}

/// The picture's planes, borrowed from the decoder.
struct Planes<'a> {
    luma: &'a [u8],
    cb: &'a [u8],
    cr: &'a [u8],
    luma_stride: usize,
    chroma_stride: usize,
    /// Horizontal and vertical chroma subsampling shifts; `None` for
    /// monochrome.
    chroma_shift: Option<(usize, usize)>,
    high_bit_depth: bool,
    width: usize,
}

impl<'a> Planes<'a> {
    fn of(picture: &'a Picture) -> AppResult<Self> {
        let (width, height) = (picture.width() as usize, picture.height() as usize);
        let high_bit_depth = picture.bit_depth() > 8;
        let bytes_per_sample = if high_bit_depth { 2 } else { 1 };
        let chroma_shift = match picture.pixel_layout() {
            PixelLayout::I400 => None,
            PixelLayout::I420 => Some((1, 1)),
            PixelLayout::I422 => Some((1, 0)),
            PixelLayout::I444 => Some((0, 0)),
        };
        let luma = plane_slice(
            picture,
            PlanarImageComponent::Y,
            width * bytes_per_sample,
            height,
        )?;
        let luma_stride = picture.stride(PlanarImageComponent::Y) as usize;
        let (cb, cr, chroma_stride) = match chroma_shift {
            Some((shift_x, shift_y)) => {
                let chroma_width = width.div_ceil(1 << shift_x) * bytes_per_sample;
                let chroma_height = height.div_ceil(1 << shift_y);
                (
                    plane_slice(
                        picture,
                        PlanarImageComponent::U,
                        chroma_width,
                        chroma_height,
                    )?,
                    plane_slice(
                        picture,
                        PlanarImageComponent::V,
                        chroma_width,
                        chroma_height,
                    )?,
                    picture.stride(PlanarImageComponent::U) as usize,
                )
            }
            None => (&[][..], &[][..], 0),
        };
        Ok(Self {
            luma,
            cb,
            cr,
            luma_stride,
            chroma_stride,
            chroma_shift,
            high_bit_depth,
            width,
        })
    }

    #[inline(always)]
    fn sample(&self, plane: &[u8], stride: usize, x: usize, y: usize) -> i32 {
        if self.high_bit_depth {
            let at = y * stride + x * 2;
            i32::from(u16::from_ne_bytes([plane[at], plane[at + 1]]))
        } else {
            i32::from(plane[y * stride + x])
        }
    }

    /// One output row, RGB only; alpha is set opaque here and replaced by
    /// the alpha plane when there is one. Subsampled chroma is taken from
    /// the nearest sample; upstream 4:2:0 and 4:2:2 AVIF posters take this
    /// path, while Scryer's own 4:4:4 encodes take the fast one.
    fn convert_row(&self, conversion: &Conversion, y: usize, row: &mut [u8]) {
        match self.chroma_shift {
            Some((0, 0)) if !self.high_bit_depth => {
                let luma = &self.luma[y * self.luma_stride..][..self.width];
                let cb = &self.cb[y * self.chroma_stride..][..self.width];
                let cr = &self.cr[y * self.chroma_stride..][..self.width];
                let pixels = row.as_chunks_mut::<4>().0;
                // The matrix is chosen once per row, so the loop body has no
                // branch and the compiler vectorises it.
                if conversion.identity {
                    for (((pixel, &l), &b), &r) in pixels.iter_mut().zip(luma).zip(cb).zip(cr) {
                        let [red, green, blue] =
                            conversion.rgb(i32::from(l), i32::from(b), i32::from(r));
                        *pixel = [red, green, blue, 255];
                    }
                } else {
                    conversion.matrix_row(luma, cb, cr, pixels);
                }
            }
            Some((shift_x, shift_y)) => {
                let chroma_y = y >> shift_y;
                for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let l = self.sample(self.luma, self.luma_stride, x, y);
                    let b = self.sample(self.cb, self.chroma_stride, x >> shift_x, chroma_y);
                    let r = self.sample(self.cr, self.chroma_stride, x >> shift_x, chroma_y);
                    let [red, green, blue] = conversion.rgb(l, b, r);
                    pixel.copy_from_slice(&[red, green, blue, 255]);
                }
            }
            None => {
                let neutral = conversion.chroma_offset;
                for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
                    let l = self.sample(self.luma, self.luma_stride, x, y);
                    let [red, green, blue] = conversion.rgb(l, neutral, neutral);
                    pixel.copy_from_slice(&[red, green, blue, 255]);
                }
            }
        }
    }
}

/// The bytes of one plane as the decoder holds them, checked to cover
/// `row_bytes` on each of `rows` rows.
fn plane_slice(
    picture: &Picture,
    component: PlanarImageComponent,
    row_bytes: usize,
    rows: usize,
) -> AppResult<&[u8]> {
    let stride = picture.stride(component) as usize;
    let len = if rows == 0 {
        0
    } else {
        stride * (rows - 1) + row_bytes
    };
    if stride < row_bytes {
        return Err(decode_failed("AV1 plane stride is narrower than the image"));
    }
    let data = picture.plane_data_ptr(component).cast::<u8>().cast_const();
    // SAFETY: rav1d allocates each plane as `stride` bytes for each of the
    // plane's rows (the picture's height, halved for 4:2:0 chroma), so the
    // `len` bytes from its start are inside that allocation. `picture` holds
    // a reference on the allocation for the returned borrow's lifetime, and
    // nothing writes to a picture once the decoder has returned it.
    Ok(unsafe { std::slice::from_raw_parts(data, len) })
}

/// The alpha plane's luma, scaled to 8 bits, into every fourth byte.
fn write_alpha(picture: &Picture, out: &mut [u8], width: usize, height: usize) -> AppResult<()> {
    let high_bit_depth = picture.bit_depth() > 8;
    let bytes_per_sample = if high_bit_depth { 2 } else { 1 };
    let plane = plane_slice(
        picture,
        PlanarImageComponent::Y,
        width * bytes_per_sample,
        height,
    )?;
    let stride = picture.stride(PlanarImageComponent::Y) as usize;
    let depth = picture.bits_per_component().map_or(8, |bits| bits.0 as u32);
    let full = matches!(picture.color_range(), pixel::YUVRange::Full);
    let max = (1u32 << depth) - 1;
    let shift = depth.saturating_sub(8);
    let (offset, span) = if full {
        (0, max)
    } else {
        (16 << shift, 219 << shift)
    };
    for (y, row) in out.chunks_exact_mut(width * 4).enumerate().take(height) {
        let line = &plane[y * stride..];
        for (x, pixel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let sample = if high_bit_depth {
                u32::from(u16::from_ne_bytes([line[x * 2], line[x * 2 + 1]]))
            } else {
                u32::from(line[x])
            };
            let value = sample.saturating_sub(offset).min(span);
            pixel[3] = ((value * 255 + span / 2) / span) as u8;
        }
    }
    Ok(())
}

/// Multiply each RGBA pixel's colour by its alpha, in place.
pub(crate) fn premultiply(out: &mut [u8]) {
    for pixel in out.as_chunks_mut::<4>().0.iter_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            *channel = ((u32::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
}

/// Divide each premultiplied RGBA pixel's colour by its alpha, in place.
pub(crate) fn demultiply(out: &mut [u8]) {
    for pixel in out.as_chunks_mut::<4>().0.iter_mut() {
        let alpha = u32::from(pixel[3]);
        if alpha == 255 {
            continue;
        }
        for channel in &mut pixel[..3] {
            // Fully transparent colour has no value to recover: zero.
            *channel = (u32::from(*channel) * 255 + alpha / 2)
                .checked_div(alpha)
                .map_or(0, |value| value.min(255)) as u8;
        }
    }
}

#[cfg(test)]
mod conversion_tests {
    use super::*;

    /// Every 8-bit (Y, Cb, Cr) through the row kernel gives the bytes the
    /// per-pixel form gives, for each range and the common matrices, with
    /// rows that end part way through a sixteen-pixel block.
    #[test]
    fn the_matrix_row_matches_the_per_pixel_form_for_every_sample() {
        for full in [false, true] {
            for matrix in [
                pixel::MatrixCoefficients::BT470BG,
                pixel::MatrixCoefficients::BT709,
                pixel::MatrixCoefficients::BT2020NonConstantLuminance,
            ] {
                let conversion = Conversion::new(8, full, matrix);
                // One row per (Y, Cb) pair holds every Cr, plus a tail of
                // three that the vector loop leaves to the scalar one.
                let width = 259;
                let cr = (0..width).map(|v| (v % 256) as u8).collect::<Vec<_>>();
                let mut row = vec![[0_u8; 4]; width];
                for y in 0..=255_u8 {
                    for b in 0..=255_u8 {
                        let luma = vec![y; width];
                        let cb = vec![b; width];
                        conversion.matrix_row(&luma, &cb, &cr, &mut row);
                        for (x, pixel) in row.iter().enumerate() {
                            let [red, green, blue] =
                                conversion.rgb_matrix(i32::from(y), i32::from(b), i32::from(cr[x]));
                            assert_eq!(
                                *pixel,
                                [red, green, blue, 255],
                                "full {full}, {matrix:?}, Y {y} Cb {b} Cr {}",
                                cr[x]
                            );
                        }
                    }
                }
            }
        }
    }

    /// The row kernel against the per-pixel form over a 1000x1500 picture,
    /// alternating, median of each. Run with `--cargo-profile release-thin
    /// --run-ignored only --no-capture`.
    #[test]
    #[ignore = "measurement"]
    fn measure_the_matrix_row_against_the_per_pixel_form() {
        let (width, height) = (1000, 1500);
        let mut state = 0x9E37_79B9_7F4A_7C15_u64;
        let mut plane = || {
            (0..width * height)
                .map(|_| {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    state as u8
                })
                .collect::<Vec<_>>()
        };
        let (luma, cb, cr) = (plane(), plane(), plane());
        let conversion = Conversion::new(8, false, pixel::MatrixCoefficients::BT470BG);
        let mut out = vec![[0_u8; 4]; width * height];
        let per_pixel = |out: &mut [[u8; 4]]| {
            for y in 0..height {
                let rows = y * width..(y + 1) * width;
                for (((pixel, &l), &b), &r) in out[rows.clone()]
                    .iter_mut()
                    .zip(&luma[rows.clone()])
                    .zip(&cb[rows.clone()])
                    .zip(&cr[rows])
                {
                    let [red, green, blue] =
                        conversion.rgb_matrix(i32::from(l), i32::from(b), i32::from(r));
                    *pixel = [red, green, blue, 255];
                }
            }
        };
        let kernel = |out: &mut [[u8; 4]]| {
            for y in 0..height {
                let rows = y * width..(y + 1) * width;
                conversion.matrix_row(
                    &luma[rows.clone()],
                    &cb[rows.clone()],
                    &cr[rows.clone()],
                    &mut out[rows],
                );
            }
        };
        let (mut a, mut b) = (Vec::new(), Vec::new());
        for _ in 0..41 {
            let clock = std::time::Instant::now();
            per_pixel(std::hint::black_box(&mut out));
            a.push(clock.elapsed().as_secs_f64() * 1000.0);
            let clock = std::time::Instant::now();
            kernel(std::hint::black_box(&mut out));
            b.push(clock.elapsed().as_secs_f64() * 1000.0);
        }
        a.sort_by(f64::total_cmp);
        b.sort_by(f64::total_cmp);
        eprintln!(
            "1000x1500 4:4:4 to RGBA: per pixel {:.3} ms, row kernel {:.3} ms (min {:.3} / {:.3})",
            a[a.len() / 2],
            b[b.len() / 2],
            a[0],
            b[0]
        );
    }
}
