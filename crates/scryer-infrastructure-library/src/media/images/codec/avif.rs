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
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "the overlay renderer decodes into its canvas through this next"
        )
    )]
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
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "the overlay renderer checks this next")
    )]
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
        let max = f64::from((1u32 << depth) - 1);
        let shift = depth - 8;
        let full = matches!(picture.color_range(), pixel::YUVRange::Full);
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
        let (kr, kb) = match picture.matrix_coefficients() {
            pixel::MatrixCoefficients::Identity => (0.0, 0.0),
            pixel::MatrixCoefficients::BT709 => (0.2126, 0.0722),
            pixel::MatrixCoefficients::BT470M => (0.30, 0.11),
            pixel::MatrixCoefficients::ST240M => (0.212, 0.087),
            pixel::MatrixCoefficients::BT2020NonConstantLuminance
            | pixel::MatrixCoefficients::BT2020ConstantLuminance => (0.2627, 0.0593),
            _ => (0.299, 0.114),
        };
        let identity = matches!(
            picture.matrix_coefficients(),
            pixel::MatrixCoefficients::Identity
        );
        let kg = 1.0 - kr - kb;
        let to_8_bit = 255.0;
        let fixed = |value: f64| (value * ONE).round() as i32;
        Ok(Self {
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
        })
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
                for (((pixel, &l), &b), &r) in row
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(luma)
                    .zip(cb)
                    .zip(cr)
                {
                    let [red, green, blue] =
                        conversion.rgb(i32::from(l), i32::from(b), i32::from(r));
                    pixel.copy_from_slice(&[red, green, blue, 255]);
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

fn premultiply(out: &mut [u8]) {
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

fn demultiply(out: &mut [u8]) {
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
