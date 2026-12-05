//! Lanczos3 in sRGB gamma for opaque pictures, in fixed point.
//!
//! Weights are signed 14-bit fractions (`i16`, one is 16384) whose integer
//! sum per output is exactly 16384, so a flat picture stays flat to the
//! level. The across pass reads the source bytes directly and keeps its
//! sums in an `i16` ring with seven fractional bits (one level is 128),
//! stored less 128 levels, which holds the lobes' overshoot from -128 to
//! 383 levels without clipping. The down pass sums those in `i32` and
//! rounds once to a byte. Opaque pictures need no premultiply.
//!
//! Source rows arrive one at a time through [`OpaqueResize::push`], as RGBA
//! or as RGB. Alpha is always 255, so the across pass keeps only the three
//! colour sums, the ring holds three lanes a pixel and the down pass makes
//! three bytes a pixel, spread to RGBA with alpha 255. Only the scalar
//! kernel, which reads RGB rows as three bytes a pixel, filters an RGBA
//! row's alpha with the rest, which comes out at exactly 255.

use std::hint::black_box;

use super::{ImageError, ImageResult, Rgba8, Rgba8View};

/// The layout of each source row pushed into an [`OpaqueResize`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lanes {
    /// Three bytes per pixel: red, green, blue.
    Rgb,
    /// Four bytes per pixel, the last alpha, every alpha 255.
    Rgba,
}

impl Lanes {
    /// Bytes per pixel.
    pub fn bytes(self) -> usize {
        match self {
            Self::Rgb => 3,
            Self::Rgba => 4,
        }
    }
}

/// Which code runs the passes. Every kernel gives the same bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// Portable Rust, on every target.
    Scalar,
    /// Arm NEON, on aarch64.
    Neon,
    /// SSE2, on every x86-64 host.
    Sse2,
    /// SSSE3, on x86-64 hosts that have it.
    Ssse3,
    /// AVX2, on x86-64 hosts that have it and SSSE3.
    Avx2,
    /// AVX2 with AVX-VNNI's fused multiply-add, on x86-64 hosts that have
    /// both.
    AvxVnni,
    /// AVX-512F, BW and VL, on x86-64 hosts that have them and AVX2.
    Avx512,
}

impl Kernel {
    /// Every kernel, on any host.
    pub const ALL: [Self; 7] = [
        Self::Scalar,
        Self::Neon,
        Self::Sse2,
        Self::Ssse3,
        Self::Avx2,
        Self::AvxVnni,
        Self::Avx512,
    ];

    /// The kernels this host can run, fastest last.
    pub fn available() -> Vec<Self> {
        let mut kernels = vec![Self::Scalar];
        if cfg!(target_arch = "aarch64") {
            kernels.push(Self::Neon);
        }
        #[cfg(target_arch = "x86_64")]
        {
            kernels.push(Self::Sse2);
            if x86::has_ssse3() {
                kernels.push(Self::Ssse3);
            }
            if x86::has_avx2() {
                kernels.push(Self::Avx2);
            }
            if x86::has_avx_vnni() {
                kernels.push(Self::AvxVnni);
            }
            if x86::has_avx512() {
                kernels.push(Self::Avx512);
            }
        }
        kernels
    }

    /// The kernel [`resize_opaque`] picks on this host: never the scalar
    /// one on x86-64 or aarch64, which always have SSE2 or NEON.
    pub fn dispatched() -> Self {
        *Self::available().last().unwrap_or(&Self::Scalar)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Scalar => "scalar",
            Self::Neon => "neon",
            Self::Sse2 => "sse2",
            Self::Ssse3 => "ssse3",
            Self::Avx2 => "avx2",
            Self::AvxVnni => "avx-vnni",
            Self::Avx512 => "avx512",
        }
    }

    /// The kernel named `name`, whether or not this host can run it.
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.name() == name)
    }

    /// Whether this host can run this kernel.
    pub fn is_available(self) -> bool {
        Self::available().contains(&self)
    }
}

/// How far through the passes a run goes, for the stage bench.
pub(crate) mod stop {
    /// Taps and buffers only.
    pub(crate) const ALLOCATE: u8 = 0;
    /// Each source row filtered across into the ring. Stop 1 is the float
    /// engine's conversion, which this one does not need.
    pub(crate) const ACROSS: u8 = 2;
    /// Each output row filtered down.
    pub(crate) const DOWN: u8 = 3;
    /// Every output row stored.
    pub(crate) const FULL: u8 = 4;
}

/// The tap length of Lanczos3 from `from` to `to` samples.
fn tap_len(from: u32, to: u32) -> usize {
    let support = 3.0 * (f64::from(from) / f64::from(to)).max(1.0);
    ((2.0 * support).ceil() as usize + 2).min(from as usize)
}

/// Output `i`'s Lanczos3 weights in `f64`, normalised to sum to one,
/// written over `slot` (the tap length long); returns its first source
/// sample.
fn taps_f64_one(from: u32, to: u32, i: usize, slot: &mut [f64]) -> usize {
    fn sinc(x: f64) -> f64 {
        if x == 0.0 {
            1.0
        } else {
            let a = x * std::f64::consts::PI;
            a.sin() / a
        }
    }
    let weight = |x: f64| {
        let x = x.abs();
        if x < 3.0 {
            sinc(x) * sinc(x / 3.0)
        } else {
            0.0
        }
    };
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    let support = 3.0 * scale;
    let len = slot.len();
    let centre = (i as f64 + 0.5) * ratio;
    let left = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
    let right = ((centre + support).ceil() as usize).clamp(left + 1, from as usize);
    let start = left.min(from as usize - len);
    slot.fill(0.0);
    let mut sum = 0.0;
    for x in left..right {
        let w = weight((x as f64 + 0.5 - centre) / scale);
        slot[x - start] = w;
        sum += w;
    }
    if sum != 0.0 {
        for w in &mut slot[left - start..right - start] {
            *w /= sum;
        }
    }
    start
}

/// One weight, as a fraction of `1 << WEIGHT_BITS`.
const WEIGHT_BITS: i32 = 14;
/// Fractional bits of a ring sample: one level is `1 << RING_BITS`.
const RING_BITS: i32 = 7;
/// Ring samples are stored less 128 levels, so overshoot from -128 to 383
/// levels fits an `i16` at seven fractional bits.
const RING_BIAS: i32 = 128 << RING_BITS;

/// Every output sample's taps along one axis, `len` long, in fixed point.
pub(super) struct FixedTaps {
    pub(super) len: usize,
    pub(super) starts: Vec<usize>,
    pub(super) weights: Vec<i16>,
}

/// Lanczos3 taps from `from` to `to` samples, each output's weights
/// rounded to 14 bits and corrected on its largest weight to sum exactly.
///
/// With `pad`, each output's window is widened with zero weights to a
/// multiple of four taps when the source is that wide, moving its start
/// back where the window would run past the source's end, so the across
/// pass can take four pixels per load with no tail.
pub(super) fn fixed_taps(from: u32, to: u32, pad: bool) -> FixedTaps {
    fixed_taps_at(from, to, pad, WEIGHT_BITS, false, None).expect("14-bit weights fit an i16")
}

/// [`fixed_taps`] with weights of `bits` fractional bits, stored negated
/// when `negate` (so that a 15-bit one, -32768, fits an `i16`); `None` when
/// a weight does not fit an `i16`. With `whole`, each output's largest
/// weight is stored less one, and its tap's place in the window pushed to
/// `whole`, for a pass that adds that tap once more at a weight of one.
pub(super) fn fixed_taps_at(
    from: u32,
    to: u32,
    pad: bool,
    bits: i32,
    negate: bool,
    mut whole: Option<&mut Vec<u16>>,
) -> Option<FixedTaps> {
    let len = tap_len(from, to);
    let one = 1i32 << bits;
    let sign = if negate { -1 } else { 1 };
    let padded = len.next_multiple_of(4);
    let stride = if pad && padded <= from as usize {
        padded
    } else {
        len
    };
    let count = to as usize;
    let mut weights = Vec::with_capacity(count * stride);
    let mut moved = Vec::with_capacity(count);
    // One output's weights at a time: no `f64` copy of the whole table.
    let (mut slot, mut fixed) = (vec![0f64; len], vec![0i32; len]);
    for i in 0..count {
        let start = taps_f64_one(from, to, i, &mut slot);
        for (fixed, w) in fixed.iter_mut().zip(&slot) {
            *fixed = (w * f64::from(one)).round() as i32;
        }
        let sum: i32 = fixed.iter().sum();
        let largest = (0..len).max_by_key(|&i| fixed[i].abs()).unwrap_or(0);
        if sum != 0 {
            fixed[largest] += one - sum;
        }
        let new_start = start.min(from as usize - stride);
        let lead = start - new_start;
        if let Some(whole) = whole.as_deref_mut() {
            fixed[largest] -= one;
            whole.push(u16::try_from(lead + largest).ok()?);
        }
        weights.extend(std::iter::repeat_n(0i16, lead));
        for &w in &fixed {
            weights.push(i16::try_from(sign * w).ok()?);
        }
        weights.extend(std::iter::repeat_n(0i16, stride - len - lead));
        moved.push(new_start);
    }
    Some(FixedTaps {
        len: stride,
        starts: moved,
        weights,
    })
}

/// Taps for an across pass that reads a paired row (see [`Paired`]): each
/// window starts on an even pixel and is a multiple of [`PAIRED_STEP`] taps,
/// a zero weight leading a window that would start on an odd one, and each
/// pair of weights is one 32-bit lane, the first in the low half, which a
/// kernel broadcasts to the pair's four channels.
// Only the x86-64 kernels read the pairs.
#[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
pub(super) struct PairedTaps {
    len: usize,
    starts: Vec<usize>,
    /// Per output, `len / 2` pairs.
    weights: Vec<i32>,
    /// Pixels the paired row must hold: windows may run past the source's
    /// last pixel onto zeros.
    pixels: usize,
}

/// Paired windows are a multiple of this many taps.
const PAIRED_STEP: usize = 4;

/// Two weights as one 32-bit lane, the first in the low half, as
/// `pmaddwd` takes them.
pub(super) fn weight_pair(first: i16, second: i16) -> i32 {
    i32::from(first as u16) | (i32::from(second) << 16)
}

/// The same 14-bit Lanczos3 weights as [`fixed_taps`], laid out for the
/// paired across.
pub(super) fn paired_taps(from: u32, to: u32) -> PairedTaps {
    let taps = fixed_taps(from, to, false);
    let len = (taps.len + 1).next_multiple_of(PAIRED_STEP);
    let mut weights = Vec::with_capacity(taps.starts.len() * len / 2);
    let mut starts = Vec::with_capacity(taps.starts.len());
    let mut pixels = from as usize;
    let mut window = vec![0i16; len];
    for (&start, fixed) in taps.starts.iter().zip(taps.weights.chunks_exact(taps.len)) {
        let even = start & !1;
        window.fill(0);
        window[start - even..][..taps.len].copy_from_slice(fixed);
        for pair in window.as_chunks::<2>().0 {
            weights.push(weight_pair(pair[0], pair[1]));
        }
        starts.push(even);
        pixels = pixels.max(even + len);
    }
    PairedTaps {
        len,
        starts,
        weights,
        pixels,
    }
}

/// An across pass that first widens each source row once to 16 bits with
/// its pixels paired, pair `j` (pixels `2j` and `2j + 1`) as eight values,
/// channel by channel: `[r0 r1 g0 g1 b0 b1 a0 a1]`. A window then needs no
/// shuffles, only loads and `pmaddwd` against [`PairedTaps`]' weights.
#[derive(Clone, Copy)]
pub(super) struct Paired {
    /// An RGBA row to its pairs.
    pair4: fn(&[u8], &mut [i16]),
    /// An RGB row to its pairs, the fourth channel left as it is (zero).
    pair3: fn(&[u8], &mut [i16]),
    /// Across from the pairs, keeping four sums per output pixel.
    across4: fn(&PairedTaps, &[i16], &mut [i16]),
    /// Across from the pairs, keeping the first three sums.
    across3: fn(&PairedTaps, &[i16], &mut [i16]),
}

/// A row of `L`-byte pixels to its pairs; channels past `L` are left.
#[cfg_attr(not(any(test, target_arch = "x86_64")), allow(dead_code))]
pub(super) fn pair_row_scalar<const L: usize>(row: &[u8], out: &mut [i16]) {
    for (x, pixel) in row.as_chunks::<L>().0.iter().enumerate() {
        let base = x / 2 * 8 + (x & 1);
        for (c, &byte) in pixel.iter().enumerate() {
            out[base + 2 * c] = i16::from(byte);
        }
    }
}

/// How a kernel's across pass reads a source row.
#[derive(Clone, Copy)]
pub(super) enum Across {
    /// Straight from the source bytes.
    Bytes {
        /// RGBA: taps, source row, ring row.
        four: fn(&FixedTaps, &[u8], &mut [i16]),
        /// RGB: taps, RGB row, the row widened to four bytes a pixel (read
        /// only when `reads_widened`), ring row.
        three: fn(&FixedTaps, &[u8], &[u8], &mut [i16]),
        /// Whether `three` reads the widened row, so a resize makes one.
        reads_widened: bool,
    },
    /// From the row paired once.
    #[cfg_attr(not(target_arch = "x86_64"), allow(dead_code))]
    Paired(Paired),
    /// Straight from the source bytes, keeping only the three colour sums
    /// of each output pixel whether the row is RGBA or RGB.
    #[cfg_attr(
        not(any(target_arch = "aarch64", target_arch = "x86_64")),
        allow(dead_code)
    )]
    Colour {
        /// RGBA: taps, source row, ring row.
        four: fn(&FixedTaps, &[u8], &mut [i16]),
        /// RGB: taps, source row, ring row.
        three: fn(&FixedTaps, &[u8], &mut [i16]),
    },
}

/// One kernel's passes, resolved once per resize so that no row decides
/// which code to run.
#[derive(Clone, Copy)]
pub(super) struct Passes {
    across: Across,
    /// One output row from the ring rows starting at each of `rows`
    /// (offsets into the ring) and their weights.
    down: fn(&[i16], &[usize], &[i16], &mut [u8]),
    /// RGB bytes spread to RGBA with alpha 255.
    widen: fn(&[u8], &mut [u8]),
}

const SCALAR_PASSES: Passes = Passes {
    across: Across::Bytes {
        four: across_scalar::<4>,
        three: |taps, rgb, _, out| across_scalar::<3>(taps, rgb, out),
        reads_widened: false,
    },
    down: down_scalar,
    widen: rgb_to_rgba_scalar,
};

impl Kernel {
    /// This kernel's passes; the scalar ones for a kernel this host
    /// cannot run.
    pub(super) fn passes(self) -> Passes {
        match self {
            #[cfg(target_arch = "aarch64")]
            Self::Neon => neon::PASSES,
            #[cfg(target_arch = "x86_64")]
            Self::Sse2 => x86::SSE2,
            #[cfg(target_arch = "x86_64")]
            Self::Ssse3 if x86::has_ssse3() => x86::SSSE3,
            #[cfg(target_arch = "x86_64")]
            Self::Avx2 if x86::has_avx2() => x86::AVX2,
            #[cfg(target_arch = "x86_64")]
            Self::AvxVnni if x86::has_avx_vnni() => x86::AVX_VNNI,
            #[cfg(target_arch = "x86_64")]
            Self::Avx512 if x86::has_avx512() => x86::AVX512,
            _ => SCALAR_PASSES,
        }
    }
}

/// One source row of `L`-byte pixels from `from` pixels to `to`, filtered
/// across into ring samples, `L` per output pixel, by `kernel`, through the
/// same taps and buffers a resize would use. A kernel that keeps only the
/// colour sums of an RGBA row takes the fourth from the scalar kernel.
#[cfg(test)]
pub(super) fn across<const L: usize>(
    kernel: Kernel,
    from: u32,
    to: u32,
    source: &[u8],
) -> Vec<i16> {
    let mut out = vec![0i16; to as usize * L];
    match kernel.passes().across {
        Across::Bytes { four, three, .. } => {
            let taps = fixed_taps(from, to, true);
            if L == 4 {
                four(&taps, source, &mut out);
            } else {
                let mut widened = vec![0u8; from as usize * 4];
                (kernel.passes().widen)(source, &mut widened);
                three(&taps, source, &widened, &mut out);
            }
        }
        Across::Paired(paired) => {
            let taps = paired_taps(from, to);
            let mut row = vec![0i16; taps.pixels * 4];
            if L == 4 {
                (paired.pair4)(source, &mut row);
                (paired.across4)(&taps, &row, &mut out);
            } else {
                (paired.pair3)(source, &mut row);
                (paired.across3)(&taps, &row, &mut out);
            }
        }
        Across::Colour { four, three } => {
            let taps = fixed_taps(from, to, true);
            let mut sums = vec![0i16; to as usize * 3];
            if L == 4 {
                four(&taps, source, &mut sums);
                out = across::<4>(Kernel::Scalar, from, to, source);
                for (out, sums) in out
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(sums.as_chunks::<3>().0)
                {
                    out[..3].copy_from_slice(sums);
                }
            } else {
                three(&taps, source, &mut sums);
                out = sums;
            }
        }
    }
    out
}

/// A row of `L`-byte pixels to its pairs by `kernel`, or `None` for a
/// kernel that reads the source bytes.
#[cfg(test)]
pub(super) fn pair_row<const L: usize>(kernel: Kernel, row: &[u8], out: &mut [i16]) -> Option<()> {
    let Across::Paired(paired) = kernel.passes().across else {
        return None;
    };
    if L == 4 {
        (paired.pair4)(row, out);
    } else {
        (paired.pair3)(row, out);
    }
    Some(())
}

pub(super) fn across_scalar<const L: usize>(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
    for ((&start, weights), out) in taps
        .starts
        .iter()
        .zip(taps.weights.chunks_exact(taps.len))
        .zip(out.as_chunks_mut::<L>().0)
    {
        *out = across_one::<L>(&source[start * L..][..taps.len * L], weights);
    }
}

/// One output pixel's across sum from its window of `L`-byte pixels.
fn across_one<const L: usize>(pixels: &[u8], weights: &[i16]) -> [i16; L] {
    let mut sum = [0i32; L];
    for (pixel, &w) in pixels.as_chunks::<L>().0.iter().zip(weights) {
        for c in 0..L {
            sum[c] += i32::from(pixel[c]) * i32::from(w);
        }
    }
    sum.map(narrow_ring)
}

/// A 14-bit-weighted sum of bytes to a ring sample, rounded and saturated
/// as NEON's `vqrshrn_n_s32::<7>` does.
fn narrow_ring(sum: i32) -> i16 {
    let shift = WEIGHT_BITS - RING_BITS;
    ((i64::from(sum) - (i64::from(RING_BIAS) << shift) + (1 << (shift - 1))) >> shift)
        .clamp(-32768, 32767) as i16
}

/// One output row of bytes filtered down from `weights.len()` ring rows,
/// by `kernel`.
#[cfg(test)]
pub(super) fn down(kernel: Kernel, ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
    (kernel.passes().down)(ring, rows, weights, out)
}

/// RGB bytes spread to RGBA with alpha 255, by `kernel`.
#[cfg(test)]
pub(super) fn widen(kernel: Kernel, rgb: &[u8], rgba: &mut [u8]) {
    (kernel.passes().widen)(rgb, rgba)
}

pub(super) fn down_scalar(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
    for (x, out) in out.iter_mut().enumerate() {
        *out = down_one(ring, rows, weights, x);
    }
}

fn down_one(ring: &[i16], rows: &[usize], weights: &[i16], x: usize) -> u8 {
    let sum: i32 = rows
        .iter()
        .zip(weights)
        .map(|(&r, &w)| i32::from(ring[r + x]) * i32::from(w))
        .sum();
    narrow_byte(sum)
}

/// A down-pass sum (14 + 7 fractional bits) rounded to a byte.
fn narrow_byte(sum: i32) -> u8 {
    let shift = WEIGHT_BITS + RING_BITS;
    ((i64::from(sum) + (i64::from(RING_BIAS) << WEIGHT_BITS) + (1 << (shift - 1))) >> shift)
        .clamp(0, 255) as u8
}

/// A ring sample straight to a byte, for an axis left at its size.
fn ring_to_byte(sample: i16) -> u8 {
    ((i32::from(sample) + RING_BIAS + (1 << (RING_BITS - 1))) >> RING_BITS).clamp(0, 255) as u8
}

/// RGB bytes spread to RGBA with alpha 255.
pub(super) fn rgb_to_rgba_scalar(rgb: &[u8], rgba: &mut [u8]) {
    for (from, to) in rgb
        .as_chunks::<3>()
        .0
        .iter()
        .zip(rgba.as_chunks_mut::<4>().0)
    {
        *to = [from[0], from[1], from[2], 255];
    }
}

#[cfg(target_arch = "x86_64")]
#[path = "lanczos_fixed_x86.rs"]
mod x86;

#[path = "lanczos_fixed_alpha.rs"]
pub(super) mod alpha;
pub use alpha::{TranslucentResize, resize_translucent};

#[cfg(target_arch = "aarch64")]
mod neon {
    use std::arch::aarch64::*;

    use super::{Across, FixedTaps, Passes};

    // SAFETY (every wrapper below): NEON is part of every aarch64 target,
    // and each function checks its slice bounds itself.
    pub(super) const PASSES: Passes = Passes {
        across: Across::Colour {
            four: |taps, source, out| unsafe { across_colour::<4>(taps, source, out) },
            three: |taps, source, out| unsafe { across_colour::<3>(taps, source, out) },
        },
        down: |ring, rows, weights, out| unsafe { down(ring, rows, weights, out) },
        widen: |rgb, rgba| unsafe { rgb_to_rgba(rgb, rgba) },
    };

    /// [`PASSES`] with each RGB row first spread to RGBA, which the RGBA
    /// across then reads: the path the harness times the direct RGB read
    /// against.
    #[cfg(feature = "harness")]
    pub(super) const WIDENED: Passes = Passes {
        across: Across::Bytes {
            four: super::across_scalar::<4>,
            three: |taps, _, widened, out| unsafe { across_colour::<4>(taps, widened, out) },
            reads_widened: true,
        },
        ..PASSES
    };

    /// The three colour sums of pixel `i` into `out`, which holds `count`
    /// pixels of three samples: one four-sample store when another pixel
    /// follows to overwrite the fourth, else through a copy.
    ///
    /// # Safety
    ///
    /// `i < count` and `out` holds `count * 3` samples.
    #[inline(always)]
    unsafe fn store_three(out: *mut i16, count: usize, i: usize, sums: int16x4_t) {
        // SAFETY: a four-sample store at `i * 3` ends inside `out` unless
        // `i` is the last pixel.
        unsafe {
            if i + 1 < count {
                vst1_s16(out.add(i * 3), sums);
            } else {
                let mut last = [0i16; 4];
                vst1_s16(last.as_mut_ptr(), sums);
                std::ptr::copy_nonoverlapping(last.as_ptr(), out.add(i * 3), 3);
            }
        }
    }

    /// Across from `B`-byte pixels, RGBA (4) or RGB (3), keeping the three
    /// colour sums of each output pixel. Each step takes four taps' pixels
    /// as two vectors of two pixels at four 16-bit lanes: an RGBA load
    /// widened as it is, an RGB load spread by one table lookup a vector,
    /// its fourth lane zero. Either way the multiplies are the same, and an
    /// RGB row is never spread to four bytes first.
    ///
    /// # Safety
    ///
    /// Every tap must lie inside `source`, and `out` must hold
    /// `taps.starts.len()` pixels of three samples.
    pub(super) unsafe fn across_colour<const B: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        let count = taps.starts.len();
        assert!(out.len() >= count * 3);
        let len = taps.len;
        let base = out.as_mut_ptr();
        // SAFETY: `i < count` and `out` holds `count * 3` samples.
        let store = |i: usize, sums: int16x4_t| unsafe { store_three(base, count, i, sums) };
        if len % 4 == 0 {
            // Bytes of RGB pixels 0 and 1, then 2 and 3, of a 16-byte load,
            // each to four 16-bit lanes; index 255 gives zero.
            const LOW: [u8; 16] = [
                0, 255, 1, 255, 2, 255, 255, 255, 3, 255, 4, 255, 5, 255, 255, 255,
            ];
            const HIGH: [u8; 16] = [
                6, 255, 7, 255, 8, 255, 255, 255, 9, 255, 10, 255, 11, 255, 255, 255,
            ];
            // SAFETY: each table is 16 bytes.
            let (low, high) = unsafe { (vld1q_u8(LOW.as_ptr()), vld1q_u8(HIGH.as_ptr())) };
            let end = source.len();
            for (i, (&start, weights)) in taps
                .starts
                .iter()
                .zip(taps.weights.chunks_exact(len))
                .enumerate()
            {
                let pixels = &source[start * B..][..len * B];
                let (p, w) = (pixels.as_ptr(), weights.as_ptr());
                // SAFETY: `pixels` holds `len` pixels and `weights` `len`
                // weights, `len` a multiple of four. An RGBA step loads its
                // four pixels' 16 bytes. An RGB step loads 16 bytes for its
                // 12: straight from `source` for every step of a window
                // whose last step's 16 bytes lie inside it, decided once per
                // window, else from a copy of the 12 for each step. Every
                // 4-weight load is inside `weights`.
                let sums = unsafe {
                    let step = |s: [int32x4_t; 4], four: uint8x16_t, t: usize| {
                        let (lo, hi) = if B == 4 {
                            (
                                vreinterpretq_s16_u16(vmovl_u8(vget_low_u8(four))),
                                vreinterpretq_s16_u16(vmovl_high_u8(four)),
                            )
                        } else {
                            (
                                vreinterpretq_s16_u8(vqtbl1q_u8(four, low)),
                                vreinterpretq_s16_u8(vqtbl1q_u8(four, high)),
                            )
                        };
                        let k = vld1_s16(w.add(t));
                        [
                            vmlal_lane_s16::<0>(s[0], vget_low_s16(lo), k),
                            vmlal_high_lane_s16::<1>(s[1], lo, k),
                            vmlal_lane_s16::<2>(s[2], vget_low_s16(hi), k),
                            vmlal_high_lane_s16::<3>(s[3], hi, k),
                        ]
                    };
                    let mut s = [
                        vdupq_n_s32(-(super::RING_BIAS << 7)),
                        vdupq_n_s32(0),
                        vdupq_n_s32(0),
                        vdupq_n_s32(0),
                    ];
                    let mut t = 0;
                    if B == 4 {
                        while t < len {
                            s = step(s, vld1q_u8(p.add(t * 4)), t);
                            t += 4;
                        }
                    } else if start * 3 + len * 3 + 4 <= end {
                        while t < len {
                            let four = vld1q_u8(p.add(t * 3));
                            s = step(s, four, t);
                            t += 4;
                        }
                    } else {
                        while t < len {
                            let at = t * 3;
                            let four = if start * 3 + at + 16 <= end {
                                vld1q_u8(p.add(at))
                            } else {
                                let mut copy = [0u8; 16];
                                copy[..12].copy_from_slice(&pixels[at..at + 12]);
                                vld1q_u8(copy.as_ptr())
                            };
                            s = step(s, four, t);
                            t += 4;
                        }
                    }
                    let sum = vaddq_s32(vaddq_s32(s[0], s[1]), vaddq_s32(s[2], s[3]));
                    vqrshrn_n_s32::<7>(sum)
                };
                store(i, sums);
            }
            return;
        }
        if B == 3 {
            // Windows are padded to whole steps unless the source is
            // narrower than one: a few pixels a row.
            super::across_scalar::<3>(taps, source, out);
            return;
        }
        for (i, (&start, weights)) in taps
            .starts
            .iter()
            .zip(taps.weights.chunks_exact(len))
            .enumerate()
        {
            let pixels = &source[start * 4..][..len * 4];
            let p = pixels.as_ptr();
            // SAFETY: every load is inside `pixels`.
            let sums = unsafe {
                let (mut a, mut b) = (vdupq_n_s32(-(super::RING_BIAS << 7)), vdupq_n_s32(0));
                let mut t = 0;
                while t + 2 <= len {
                    let two = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p.add(t * 4))));
                    a = vmlal_n_s16(a, vget_low_s16(two), weights[t]);
                    b = vmlal_n_s16(b, vget_high_s16(two), weights[t + 1]);
                    t += 2;
                }
                if t < len {
                    let mut last = [0u8; 8];
                    last[..4].copy_from_slice(&pixels[t * 4..t * 4 + 4]);
                    let one = vreinterpretq_s16_u16(vmovl_u8(vld1_u8(last.as_ptr())));
                    a = vmlal_n_s16(a, vget_low_s16(one), weights[t]);
                }
                vqrshrn_n_s32::<7>(vaddq_s32(a, b))
            };
            store(i, sums);
        }
    }

    /// # Safety
    ///
    /// None beyond NEON: every row is checked to hold `out.len()` samples
    /// inside `ring`.
    pub(super) unsafe fn down(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
        let len = out.len();
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        let (base, o) = (ring.as_ptr(), out.as_mut_ptr());
        let mut x = 0;
        // SAFETY: every read is below `len` past a row's start, inside
        // `ring` by the check above; every write is below `len` in `out`.
        unsafe {
            while x + 16 <= len {
                let mut s = [vdupq_n_s32(super::RING_BIAS << 14); 4];
                for (&r, &w) in rows.iter().zip(weights) {
                    let p = base.add(r + x);
                    let (v0, v1) = (vld1q_s16(p), vld1q_s16(p.add(8)));
                    s[0] = vmlal_n_s16(s[0], vget_low_s16(v0), w);
                    s[1] = vmlal_high_n_s16(s[1], v0, w);
                    s[2] = vmlal_n_s16(s[2], vget_low_s16(v1), w);
                    s[3] = vmlal_high_n_s16(s[3], v1, w);
                }
                let n = s.map(|s| vqmovun_s32(vrshrq_n_s32::<21>(s)));
                let lo = vqmovn_u16(vcombine_u16(n[0], n[1]));
                let hi = vqmovn_u16(vcombine_u16(n[2], n[3]));
                vst1q_u8(o.add(x), vcombine_u8(lo, hi));
                x += 16;
            }
            while x + 4 <= len {
                let mut s = vdupq_n_s32(super::RING_BIAS << 14);
                for (&r, &w) in rows.iter().zip(weights) {
                    s = vmlal_n_s16(s, vld1_s16(base.add(r + x)), w);
                }
                let n = vqmovun_s32(vrshrq_n_s32::<21>(s));
                let b = vqmovn_u16(vcombine_u16(n, n));
                let bytes: [u8; 8] = std::mem::transmute(b);
                std::ptr::copy_nonoverlapping(bytes.as_ptr(), o.add(x), 4);
                x += 4;
            }
        }
        for (x, out) in out.iter_mut().enumerate().skip(x) {
            *out = super::down_one(ring, rows, weights, x);
        }
    }

    /// # Safety
    ///
    /// `rgba` holds at least four bytes for every three of `rgb`.
    pub(super) unsafe fn rgb_to_rgba(rgb: &[u8], rgba: &mut [u8]) {
        let pixels = rgb.len() / 3;
        assert!(rgba.len() >= pixels * 4);
        let mut i = 0;
        // SAFETY: each step reads 48 bytes and writes 64 inside the slices.
        unsafe {
            let alpha = vdupq_n_u8(255);
            while i + 16 <= pixels {
                let v = vld3q_u8(rgb.as_ptr().add(i * 3));
                vst4q_u8(
                    rgba.as_mut_ptr().add(i * 4),
                    uint8x16x4_t(v.0, v.1, v.2, alpha),
                );
                i += 16;
            }
        }
        super::rgb_to_rgba_scalar(&rgb[i * 3..], &mut rgba[i * 4..]);
    }
}

struct Target {
    passes: Passes,
    /// Bytes per source pixel.
    source_lanes: usize,
    /// Ring samples per output pixel: three, or four for an RGBA row the
    /// kernel cannot read three lanes from.
    lanes: usize,
    width: usize,
    height: usize,
    across: Option<AcrossTaps>,
    down: Option<FixedTaps>,
    /// Rows filtered across, `width * lanes` samples each, by source row
    /// modulo `ring_rows`.
    ring: Vec<i16>,
    ring_rows: usize,
    /// Each ring row's offset for the output row being made, reused.
    rows: Vec<usize>,
    next: usize,
    /// One RGB output row before it is spread to RGBA; empty for RGBA.
    rgb: Vec<u8>,
    out: Vec<u8>,
}

/// A target's across taps, in the layout its kernel reads.
enum AcrossTaps {
    Bytes(FixedTaps),
    Paired(PairedTaps),
}

impl Target {
    fn new(passes: Passes, lanes: Lanes, source: (u32, u32), (width, height): (u32, u32)) -> Self {
        let across = (width != source.0).then(|| match passes.across {
            Across::Bytes { .. } | Across::Colour { .. } => {
                AcrossTaps::Bytes(fixed_taps(source.0, width, true))
            }
            Across::Paired(_) => AcrossTaps::Paired(paired_taps(source.0, width)),
        });
        let down = (height != source.1).then(|| fixed_taps(source.1, height, false));
        let ring_rows = down.as_ref().map_or(1, |taps| taps.len);
        let (width, height) = (width as usize, height as usize);
        let source_lanes = lanes.bytes();
        let lanes = match (lanes, passes.across) {
            (Lanes::Rgba, Across::Bytes { reads_widened: false, .. }) => 4,
            _ => 3,
        };
        Self {
            passes,
            source_lanes,
            lanes,
            width,
            height,
            across,
            down,
            ring: vec![0; ring_rows * width * lanes],
            ring_rows,
            rows: Vec::with_capacity(ring_rows),
            next: 0,
            rgb: if lanes == 3 {
                vec![0; width * 3]
            } else {
                Vec::new()
            },
            out: vec![0; width * height * 4],
        }
    }

    /// Source row `y`: its bytes, the row widened to four bytes a pixel
    /// (when the kernel reads that) and its pairs (when the kernel reads
    /// those).
    fn push<const S: u8>(&mut self, y: usize, source: &[u8], widened: &[u8], pairs: &[i16]) {
        let len = self.width * self.lanes;
        let slot = (y % self.ring_rows) * len;
        let filtered = &mut self.ring[slot..slot + len];
        match (&self.across, self.passes.across) {
            (Some(AcrossTaps::Bytes(taps)), Across::Bytes { four, three, .. })
                if S >= stop::ACROSS =>
            {
                if self.lanes == 4 {
                    four(taps, source, filtered)
                } else if self.source_lanes == 4 {
                    // `three` reads only the four-byte row here.
                    three(taps, source, source, filtered)
                } else {
                    three(taps, source, widened, filtered)
                }
            }
            (Some(AcrossTaps::Bytes(taps)), Across::Colour { four, three })
                if S >= stop::ACROSS =>
            {
                if self.source_lanes == 4 {
                    four(taps, source, filtered)
                } else {
                    three(taps, source, filtered)
                }
            }
            (Some(AcrossTaps::Paired(taps)), Across::Paired(paired)) if S >= stop::ACROSS => {
                if self.lanes == 4 {
                    (paired.across4)(taps, pairs, filtered)
                } else {
                    (paired.across3)(taps, pairs, filtered)
                }
            }
            (Some(_), _) => {
                black_box(source);
                return;
            }
            (None, _) => {
                for (out, pixel) in filtered
                    .chunks_exact_mut(self.lanes)
                    .zip(source.chunks_exact(self.source_lanes))
                {
                    for (out, &byte) in out.iter_mut().zip(pixel) {
                        *out = ((i32::from(byte) << RING_BITS) - RING_BIAS) as i16;
                    }
                }
            }
        }
        let Some(taps) = &self.down else {
            let row = &self.ring[slot..slot + len];
            if self.lanes == 4 {
                let out = &mut self.out[y * len..][..len];
                for (out, &sample) in out.iter_mut().zip(row) {
                    *out = ring_to_byte(sample);
                }
            } else {
                for (out, &sample) in self.rgb.iter_mut().zip(row) {
                    *out = ring_to_byte(sample);
                }
                let out = &mut self.out[y * self.width * 4..][..self.width * 4];
                (self.passes.widen)(&self.rgb, out);
            }
            return;
        };
        if S < stop::DOWN {
            return;
        }
        while self.next < self.height {
            let start = taps.starts[self.next];
            if start + taps.len > y + 1 {
                break;
            }
            self.rows.clear();
            self.rows
                .extend((start..start + taps.len).map(|r| (r % self.ring_rows) * len));
            let rows = &self.rows;
            let weights = &taps.weights[self.next * taps.len..][..taps.len];
            let row = self.width * 4;
            if self.lanes == 4 {
                (self.passes.down)(
                    &self.ring,
                    rows,
                    weights,
                    &mut self.out[self.next * row..][..row],
                );
            } else {
                (self.passes.down)(&self.ring, rows, weights, &mut self.rgb);
                (self.passes.widen)(&self.rgb, &mut self.out[self.next * row..][..row]);
            }
            self.next += 1;
        }
    }

    fn finish(self) -> Rgba8 {
        Rgba8 {
            width: self.width as u32,
            height: self.height as u32,
            data: self.out,
            opaque: true,
        }
    }
}

/// An opaque picture resampled by Lanczos3 in sRGB gamma, in fixed point,
/// to one or more sizes in one pass, fed a source row at a time.
///
/// Each target holds its taps, `taps` rows of its own width in the ring
/// (`i16` per lane) and its output; no source row is kept after
/// [`push`](Self::push) returns, so a decoder can hand rows over as it
/// produces them. RGB rows that a kernel reads four bytes a pixel are
/// spread once into one row-sized buffer shared by every target, and so
/// are the pairs of a kernel that reads those.
pub struct OpaqueResize {
    passes: Passes,
    lanes: Lanes,
    source: (u32, u32),
    pushed: u32,
    targets: Vec<Target>,
    /// The current RGB row at four bytes a pixel; empty when unread.
    widened: Vec<u8>,
    /// The current row's pairs, long enough for every target's windows;
    /// empty when unread.
    pairs: Vec<i16>,
}

impl OpaqueResize {
    /// A resize of a `source`-sized picture whose rows will arrive as
    /// `lanes`, to each of `sizes`, by `kernel`. Refused when a side of the
    /// source or of a size is zero.
    pub fn new(
        kernel: Kernel,
        lanes: Lanes,
        source: (u32, u32),
        sizes: &[(u32, u32)],
    ) -> ImageResult<Self> {
        Self::with_passes(kernel.passes(), lanes, source, sizes)
    }

    /// [`new`](Self::new) for RGB rows, by `kernel` with each row spread to
    /// RGBA before the across reads it, so the harness can time that
    /// against the direct RGB read of NEON, AVX2 and AVX-VNNI on one host.
    /// Any other kernel is [`new`](Self::new) as it is.
    #[cfg(feature = "harness")]
    #[doc(hidden)]
    pub fn new_rgb_widened(
        kernel: Kernel,
        source: (u32, u32),
        sizes: &[(u32, u32)],
    ) -> ImageResult<Self> {
        let passes = match kernel {
            #[cfg(target_arch = "aarch64")]
            Kernel::Neon => neon::WIDENED,
            #[cfg(target_arch = "x86_64")]
            Kernel::Avx2 if x86::has_avx2() => x86::AVX2_WIDENED,
            #[cfg(target_arch = "x86_64")]
            Kernel::AvxVnni if x86::has_avx_vnni() => x86::AVX_VNNI_WIDENED,
            kernel => kernel.passes(),
        };
        Self::with_passes(passes, Lanes::Rgb, source, sizes)
    }

    fn with_passes(
        passes: Passes,
        lanes: Lanes,
        source: (u32, u32),
        sizes: &[(u32, u32)],
    ) -> ImageResult<Self> {
        if source.0 == 0 || source.1 == 0 {
            return Err(ImageError::DimensionsEmpty);
        }
        if sizes.iter().any(|&(w, h)| w == 0 || h == 0) {
            return Err(ImageError::TargetEmpty);
        }
        let targets: Vec<Target> = sizes
            .iter()
            .map(|&size| Target::new(passes, lanes, source, size))
            .collect();
        let widen = lanes == Lanes::Rgb
            && matches!(
                passes.across,
                Across::Bytes {
                    reads_widened: true,
                    ..
                }
            )
            && targets.iter().any(|t| t.across.is_some());
        let pixels = targets
            .iter()
            .filter_map(|t| match &t.across {
                Some(AcrossTaps::Paired(taps)) => Some(taps.pixels),
                _ => None,
            })
            .max()
            .unwrap_or(0);
        Ok(Self {
            passes,
            lanes,
            source,
            pushed: 0,
            targets,
            widened: if widen {
                vec![0; source.0 as usize * 4]
            } else {
                Vec::new()
            },
            pairs: vec![0; pixels * 4],
        })
    }

    /// The next source row, top first: `width * lanes` bytes.
    pub fn push(&mut self, row: &[u8]) -> ImageResult<()> {
        self.push_to::<{ stop::FULL }>(row)
    }

    fn push_to<const S: u8>(&mut self, row: &[u8]) -> ImageResult<()> {
        let expected = self.source.0 as usize * self.lanes.bytes();
        if row.len() != expected {
            return Err(ImageError::RowLength {
                expected,
                actual: row.len(),
            });
        }
        if self.pushed == self.source.1 {
            return Err(ImageError::RowCount {
                expected: self.source.1,
                pushed: self.pushed + 1,
            });
        }
        if S > stop::ALLOCATE {
            if !self.widened.is_empty() {
                (self.passes.widen)(row, &mut self.widened);
            }
            if let (false, Across::Paired(paired)) = (self.pairs.is_empty(), self.passes.across) {
                match self.lanes {
                    Lanes::Rgba => (paired.pair4)(row, &mut self.pairs),
                    Lanes::Rgb => (paired.pair3)(row, &mut self.pairs),
                }
            }
            for target in &mut self.targets {
                target.push::<S>(self.pushed as usize, row, &self.widened, &self.pairs);
            }
        }
        self.pushed += 1;
        Ok(())
    }

    /// The resized pictures, in the order of the sizes; refused unless
    /// every source row was pushed.
    pub fn finish(self) -> ImageResult<Vec<Rgba8>> {
        if self.pushed != self.source.1 {
            return Err(ImageError::RowCount {
                expected: self.source.1,
                pushed: self.pushed,
            });
        }
        Ok(self.targets.into_iter().map(Target::finish).collect())
    }
}

/// An opaque RGBA `picture` through [`OpaqueResize`] up to stage `S`.
pub(crate) fn run<const S: u8>(
    kernel: Kernel,
    lanes: Lanes,
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
) -> Vec<Rgba8> {
    let (width, height) = (picture.width(), picture.height());
    let mut resize =
        OpaqueResize::new(kernel, lanes, (width, height), sizes).expect("non-empty sizes");
    let mut rgb = Vec::new();
    for row in picture.rows() {
        let row = match lanes {
            Lanes::Rgba => row,
            Lanes::Rgb => {
                rgb.clear();
                rgb.extend(
                    row.as_chunks::<4>()
                        .0
                        .iter()
                        .flat_map(|p| [p[0], p[1], p[2]]),
                );
                &rgb[..]
            }
        };
        if S > stop::ALLOCATE {
            resize.push_to::<S>(row).expect("rows of the picture");
        } else {
            resize.pushed += 1;
        }
    }
    resize.finish().expect("every row")
}

/// An opaque `picture` resampled to each of `sizes` (every side non-zero)
/// by Lanczos3 in sRGB gamma, in fixed point, in one pass over its rows,
/// by `kernel`. Alpha is filtered with the colour and the outputs are
/// marked opaque, so the picture must be opaque.
pub fn resize_opaque(kernel: Kernel, picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> Vec<Rgba8> {
    run::<{ stop::FULL }>(kernel, Lanes::Rgba, picture, sizes)
}

#[cfg(all(test, feature = "codecs"))]
pub(super) fn resize_many(picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> Vec<Rgba8> {
    resize_opaque(Kernel::dispatched(), picture, sizes)
}
