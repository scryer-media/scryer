//! Box resizing in premultiplied linear light, a source row at a time.
//!
//! The arithmetic is `fast_image_resize`'s convolution, step for step: the
//! same box coefficients in `f64`, each output sample summed in `f64` in
//! coefficient order from its `f32` inputs and stored as `f32`, across each
//! row first and then down each column. Its scalar, SSE4.1 and AVX2 kernels
//! all do exactly that, so the output matches it on every host. Rows are
//! converted and filtered across as they are read, and each output row is
//! filtered down as soon as its last source row is in, so no buffer larger
//! than a few rows exists besides the source and the output.
//!
//! Opaque pictures carry no alpha through the passes: alpha would come out
//! of both passes as exactly 1.0, so dividing by it changes nothing.
//!
//! No path of this crate resizes with it any more; it stays only as the
//! former artwork resize that comparison tests and benches measure against.

use std::hint::black_box;
use std::sync::OnceLock;

use super::{Rgba8, Rgba8View};

/// One output sample's source range and normalised weights.
pub(super) struct Tap {
    pub(super) start: usize,
    pub(super) weights: Vec<f64>,
}

/// `fast_image_resize`'s coefficients for its box filter with the kernel
/// widened to the scale, for `from` samples to `to`.
pub(super) fn box_taps(from: u32, to: u32) -> Vec<Tap> {
    let scale = f64::from(from) / f64::from(to);
    let filter_scale = scale.max(1.0);
    let radius = 0.5 * filter_scale;
    let recip = 1.0 / filter_scale;
    (0..to)
        .map(|out| {
            let centre = (f64::from(out) + 0.5) * scale;
            let min = (centre - radius).floor().max(0.) as u32;
            let max = (centre + radius).ceil().min(f64::from(from)) as u32;
            let centre = centre - 0.5;
            let (mut start, mut end) = (min, max);
            let mut weights = Vec::with_capacity((max - min) as usize);
            let mut sum = 0.0;
            for x in min..max {
                let offset = (f64::from(x) - centre) * recip;
                let w = if offset > -0.5 && offset <= 0.5 {
                    1.0
                } else {
                    0.0
                };
                if x == start && w == 0. {
                    start += 1;
                } else {
                    weights.push(w);
                    sum += w;
                }
            }
            for &w in weights.iter().rev() {
                if end <= start || w != 0. {
                    break;
                }
                end -= 1;
            }
            if sum != 0.0 {
                weights.iter_mut().for_each(|w| *w /= sum);
            }
            weights.truncate((end - start) as usize);
            Tap {
                start: start as usize,
                weights,
            }
        })
        .collect()
}

/// sRGB levels to linear light, once per process.
pub(super) fn to_linear() -> &'static [f32; 256] {
    static TABLE: OnceLock<[f32; 256]> = OnceLock::new();
    TABLE.get_or_init(|| std::array::from_fn(|level| srgb_to_linear(level as u8)))
}

pub(super) fn srgb_to_linear(value: u8) -> f32 {
    let channel = f32::from(value) / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

/// The level [`linear_to_srgb_u8_reference`] gives, found by comparison
/// against the least input of each level instead of a `powf` per sample.
pub(super) struct SrgbEncoder {
    /// `thresholds[k]` is the least `f32` the reference turns into `k + 1`;
    /// the last entry is a sentinel no input reaches.
    thresholds: [f32; 256],
    /// Levels already passed at the start of each 1/4096 of the range.
    start: [u8; BUCKETS + 1],
}

const BUCKETS: usize = 4096;

impl SrgbEncoder {
    pub(super) fn get() -> &'static Self {
        static ENCODER: OnceLock<SrgbEncoder> = OnceLock::new();
        ENCODER.get_or_init(Self::new)
    }

    fn new() -> Self {
        let mut thresholds = [f32::INFINITY; 256];
        for (level, threshold) in thresholds.iter_mut().take(255).enumerate() {
            // Least bit pattern in [0, 1] that reaches `level + 1`.
            let (mut lo, mut hi) = (0u32, 1f32.to_bits());
            while lo < hi {
                let mid = lo + (hi - lo) / 2;
                if usize::from(linear_to_srgb_u8_reference(f32::from_bits(mid))) > level {
                    hi = mid;
                } else {
                    lo = mid + 1;
                }
            }
            *threshold = f32::from_bits(lo);
        }
        let start = std::array::from_fn(|bucket| {
            let floor = bucket as f32 / BUCKETS as f32;
            thresholds.iter().take_while(|t| **t <= floor).count() as u8
        });
        Self { thresholds, start }
    }

    /// `value` must be in `[0, 1]` (negative zero included), as after the
    /// clamp every caller applies.
    #[inline]
    pub(super) fn encode(&self, value: f32) -> u8 {
        let mut level = usize::from(self.start[(value * BUCKETS as f32) as usize]);
        while value >= self.thresholds[level] {
            level += 1;
        }
        level as u8
    }
}

/// The per-sample form the encoder reproduces.
pub(super) fn linear_to_srgb_u8_reference(value: f32) -> u8 {
    let channel = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// How far through the passes a run goes. Production always runs to
/// [`stop::FULL`]; the timing bench stops earlier to price each stage, and
/// every stage it skips is compiled out of the production path.
#[cfg_attr(
    not(all(test, feature = "codecs")),
    expect(dead_code, reason = "some stops are read only by the stage benches")
)]
pub(super) mod stop {
    /// Target buffers and taps only.
    pub(in super::super) const ALLOCATE: u8 = 0;
    /// Every source byte read.
    pub(in super::super) const READ: u8 = 1;
    /// Each colour level looked up in linear light.
    pub(in super::super) const LOOKUP: u8 = 2;
    /// Colour multiplied by alpha (translucent pictures only).
    pub(in super::super) const PREMULTIPLY: u8 = 3;
    /// Each source row filtered across.
    pub(in super::super) const ACROSS: u8 = 4;
    /// Each output row filtered down.
    pub(in super::super) const DOWN: u8 = 5;
    /// Colour divided by alpha, or clamped for opaque pictures.
    pub(in super::super) const UNPREMULTIPLY: u8 = 6;
    /// Each sample encoded to an sRGB level.
    pub(in super::super) const ENCODE: u8 = 7;
    /// The levels stored in the output.
    pub(in super::super) const FULL: u8 = 8;
}

/// One target size's passes and the rows it still needs.
struct Target<const C: usize> {
    width: usize,
    height: usize,
    across: Option<Vec<Tap>>,
    down: Option<Vec<Tap>>,
    /// Rows filtered across, by source row modulo `ring_rows`.
    ring: Vec<f32>,
    ring_rows: usize,
    /// Where each source row of the current output row sits in `ring`.
    offsets: Vec<usize>,
    row: Vec<f32>,
    next: usize,
    out: Vec<u8>,
}

impl<const C: usize> Target<C> {
    fn new(
        source_width: u32,
        source_height: u32,
        (width, height): (u32, u32),
        taps: fn(u32, u32) -> Vec<Tap>,
    ) -> Self {
        let across = (width != source_width).then(|| taps(source_width, width));
        let down = (height != source_height).then(|| taps(source_height, height));
        let ring_rows = down
            .as_ref()
            .and_then(|taps| taps.iter().map(|t| t.weights.len()).max())
            .unwrap_or(1)
            .max(1);
        let (width, height) = (width as usize, height as usize);
        Self {
            width,
            height,
            across,
            down,
            ring: vec![0.0; ring_rows * width * C],
            ring_rows,
            offsets: Vec::with_capacity(ring_rows),
            row: vec![0.0; width * C],
            next: 0,
            out: vec![0; width * height * 4],
        }
    }

    /// Takes source row `y`, already in linear light, and writes every
    /// output row that row completes.
    fn push<const S: u8>(&mut self, y: usize, source: &[f32], encoder: &SrgbEncoder) {
        let len = self.width * C;
        let slot = (y % self.ring_rows) * len;
        let filtered = &mut self.ring[slot..slot + len];
        match &self.across {
            Some(taps) => across::<C>(taps, source, filtered),
            None => filtered.copy_from_slice(source),
        }
        let Some(taps) = &self.down else {
            let row = &self.ring[slot..slot + len];
            write_row::<C, S>(
                row,
                &mut self.out[y * self.width * 4..][..self.width * 4],
                encoder,
            );
            return;
        };
        if S < stop::DOWN {
            black_box(&self.ring[slot..slot + len]);
            return;
        }
        while self.next < self.height {
            let tap = &taps[self.next];
            if tap.start + tap.weights.len() > y + 1 {
                break;
            }
            self.offsets.clear();
            self.offsets.extend(
                (tap.start..tap.start + tap.weights.len()).map(|y| (y % self.ring_rows) * len),
            );
            down(&self.ring, &self.offsets, &tap.weights, &mut self.row);
            let out = &mut self.out[self.next * self.width * 4..][..self.width * 4];
            write_row::<C, S>(&self.row, out, encoder);
            self.next += 1;
        }
    }
}

/// One source row filtered across into `out`: each output pixel's
/// channels summed in `f64` over its tap, in tap order, and stored as
/// `f32`.
pub(super) fn across<const C: usize>(taps: &[Tap], source: &[f32], out: &mut [f32]) {
    assert_eq!(out.len(), taps.len() * C);
    #[cfg(target_arch = "aarch64")]
    // SAFETY: NEON is part of the aarch64 baseline; every tap lies inside
    // `source` (checked there) and `out` holds `taps.len()` pixels.
    unsafe {
        neon::across::<C>(taps, source, out)
    }
    #[cfg(not(target_arch = "aarch64"))]
    across_scalar::<C>(taps, source, out);
}

/// [`across`] without explicit vector instructions.
#[cfg_attr(target_arch = "aarch64", cfg(test))]
pub(super) fn across_scalar<const C: usize>(taps: &[Tap], source: &[f32], out: &mut [f32]) {
    for (tap, out) in taps.iter().zip(out.chunks_exact_mut(C)) {
        let mut sums = [0f64; C];
        let pixels = source[tap.start * C..].chunks_exact(C);
        for (&k, pixel) in tap.weights.iter().zip(pixels) {
            for c in 0..C {
                sums[c] += f64::from(pixel[c]) * k;
            }
        }
        for c in 0..C {
            out[c] = sums[c] as f32;
        }
    }
}

/// Samples summed down at a time by [`down`]: enough independent sums to
/// keep the adds busy, few enough to stay in registers.
const DOWN_LANES: usize = 8;

/// One output row filtered down from the ring rows at `offsets`: each
/// sample summed in `f64` over the tap's rows, in tap order, and stored as
/// `f32`. The sums for a run of samples stay in registers across the rows.
fn down(ring: &[f32], offsets: &[usize], weights: &[f64], row: &mut [f32]) {
    let len = row.len();
    let mut x = 0;
    while x + DOWN_LANES <= len {
        let mut sums = [0f64; DOWN_LANES];
        for (&at, &k) in offsets.iter().zip(weights) {
            let values: &[f32; DOWN_LANES] = ring[at + x..][..DOWN_LANES].try_into().unwrap();
            for lane in 0..DOWN_LANES {
                sums[lane] += f64::from(values[lane]) * k;
            }
        }
        for lane in 0..DOWN_LANES {
            row[x + lane] = sums[lane] as f32;
        }
        x += DOWN_LANES;
    }
    for (x, value) in row.iter_mut().enumerate().skip(x) {
        let mut sum = 0f64;
        for (&at, &k) in offsets.iter().zip(weights) {
            sum += f64::from(ring[at + x]) * k;
        }
        *value = sum as f32;
    }
}

/// The across pass on NEON: two `f64` lanes per instruction, a multiply
/// then an add for each, never fused, so each lane rounds as the scalar
/// form does.
#[cfg(target_arch = "aarch64")]
mod neon {
    use std::arch::aarch64::*;

    use super::Tap;

    /// # Safety
    ///
    /// `out` must hold `taps.len() * C` samples.
    pub(super) unsafe fn across<const C: usize>(taps: &[Tap], source: &[f32], out: &mut [f32]) {
        let out = out.as_mut_ptr();
        for (i, tap) in taps.iter().enumerate() {
            let pixels = &source[tap.start * C..][..tap.weights.len() * C];
            let mut p = pixels.as_ptr();
            // SAFETY: `pixels` holds `weights.len()` pixels of `C` samples
            // and each step reads one; `out` holds pixel `i`.
            unsafe {
                if C == 4 {
                    let (mut rg, mut ba) = (vdupq_n_f64(0.0), vdupq_n_f64(0.0));
                    for &k in &tap.weights {
                        let k = vdupq_n_f64(k);
                        let pixel = vld1q_f32(p);
                        rg = vaddq_f64(rg, vmulq_f64(vcvt_f64_f32(vget_low_f32(pixel)), k));
                        ba = vaddq_f64(ba, vmulq_f64(vcvt_high_f64_f32(pixel), k));
                        p = p.add(4);
                    }
                    vst1q_f32(out.add(i * 4), vcvt_high_f32_f64(vcvt_f32_f64(rg), ba));
                } else {
                    let (mut rg, mut b) = (vdupq_n_f64(0.0), 0f64);
                    for &k in &tap.weights {
                        rg = vaddq_f64(rg, vmulq_f64(vcvt_f64_f32(vld1_f32(p)), vdupq_n_f64(k)));
                        b += f64::from(*p.add(2)) * k;
                        p = p.add(3);
                    }
                    vst1_f32(out.add(i * 3), vcvt_f32_f64(rg));
                    *out.add(i * 3 + 2) = b as f32;
                }
            }
        }
    }
}

/// Linear-light samples back to straight-alpha sRGB bytes.
fn write_row<const C: usize, const S: u8>(row: &[f32], out: &mut [u8], encoder: &SrgbEncoder) {
    if S < stop::UNPREMULTIPLY {
        black_box(row);
        return;
    }
    for (pixel, out) in row.chunks_exact(C).zip(out.as_chunks_mut::<4>().0) {
        let (colour, alpha) = if C == 3 {
            (
                [
                    pixel[0].clamp(0.0, 1.0),
                    pixel[1].clamp(0.0, 1.0),
                    pixel[2].clamp(0.0, 1.0),
                ],
                255,
            )
        } else {
            let alpha = pixel[3].clamp(0.0, 1.0);
            let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
            (
                [
                    (pixel[0] * scale).clamp(0.0, 1.0),
                    (pixel[1] * scale).clamp(0.0, 1.0),
                    (pixel[2] * scale).clamp(0.0, 1.0),
                ],
                (alpha * 255.0).round() as u8,
            )
        };
        if S < stop::ENCODE {
            black_box((colour, alpha));
            continue;
        }
        let levels = colour.map(|value| encoder.encode(value));
        if S < stop::FULL {
            black_box((levels, alpha));
            continue;
        }
        *out = [levels[0], levels[1], levels[2], alpha];
    }
}

/// Box-resizes `picture` to each of `sizes` (none of them zero) in one
/// pass over its rows.
pub fn resize_many(picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> Vec<Rgba8> {
    if picture.is_opaque() {
        run::<3, { stop::FULL }>(picture, sizes)
    } else {
        run::<4, { stop::FULL }>(picture, sizes)
    }
}

/// [`resize_many`] stopped after stage `S`, with three or four channels.
pub(super) fn run<const C: usize, const S: u8>(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
) -> Vec<Rgba8> {
    run_with_taps::<C, S>(picture, sizes, box_taps)
}

/// [`run`] with `taps` in place of the box coefficients; the timing bench
/// tries other filters through it.
pub(super) fn run_with_taps<const C: usize, const S: u8>(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
    taps: fn(u32, u32) -> Vec<Tap>,
) -> Vec<Rgba8> {
    let (width, height) = (picture.width(), picture.height());
    let lut = to_linear();
    let encoder = SrgbEncoder::get();
    let mut targets: Vec<Target<C>> = sizes
        .iter()
        .map(|&size| Target::new(width, height, size, taps))
        .collect();
    let mut source = vec![0f32; width as usize * C];
    for (y, row) in picture.rows().enumerate() {
        if S == stop::ALLOCATE {
            break;
        }
        if S == stop::READ {
            black_box(row.iter().fold(0u8, |acc, &byte| acc ^ byte));
            continue;
        }
        for (pixel, out) in row
            .as_chunks::<4>()
            .0
            .iter()
            .zip(source.chunks_exact_mut(C))
        {
            if C == 3 {
                out[0] = lut[usize::from(pixel[0])];
                out[1] = lut[usize::from(pixel[1])];
                out[2] = lut[usize::from(pixel[2])];
            } else if S < stop::PREMULTIPLY {
                out[0] = lut[usize::from(pixel[0])];
                out[1] = lut[usize::from(pixel[1])];
                out[2] = lut[usize::from(pixel[2])];
                out[3] = f32::from(pixel[3]);
            } else {
                let alpha = f32::from(pixel[3]) / 255.0;
                out[0] = lut[usize::from(pixel[0])] * alpha;
                out[1] = lut[usize::from(pixel[1])] * alpha;
                out[2] = lut[usize::from(pixel[2])] * alpha;
                out[3] = alpha;
            }
        }
        if S < stop::ACROSS {
            black_box(&source);
            continue;
        }
        for target in &mut targets {
            target.push::<S>(y, &source, encoder);
        }
    }
    targets
        .into_iter()
        .map(|target| Rgba8 {
            width: target.width as u32,
            height: target.height as u32,
            data: target.out,
            opaque: C == 3,
        })
        .collect()
}
