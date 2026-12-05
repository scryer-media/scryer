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
//! or as RGB. An RGBA row's alpha lane is filtered with the rest and comes
//! out at exactly 255; an RGB row skips that lane, so its ring is a quarter
//! smaller, and alpha is written as 255.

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
}

impl Kernel {
    /// Every kernel, on any host.
    pub const ALL: [Self; 6] = [
        Self::Scalar,
        Self::Neon,
        Self::Sse2,
        Self::Ssse3,
        Self::Avx2,
        Self::AvxVnni,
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
    let len = tap_len(from, to);
    let one = 1i32 << WEIGHT_BITS;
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
        if sum != 0 {
            let largest = (0..len).max_by_key(|&i| fixed[i].abs()).unwrap_or(0);
            fixed[largest] += one - sum;
        }
        let new_start = start.min(from as usize - stride);
        let lead = start - new_start;
        weights.extend(std::iter::repeat_n(0i16, lead));
        weights.extend(fixed.iter().map(|&w| w as i16));
        weights.extend(std::iter::repeat_n(0i16, stride - len - lead));
        moved.push(new_start);
    }
    FixedTaps {
        len: stride,
        starts: moved,
        weights,
    }
}

/// One kernel's passes, resolved once per resize so that no row decides
/// which code to run.
#[derive(Clone, Copy)]
pub(super) struct Passes {
    /// RGBA across: taps, source row, ring row.
    across4: fn(&FixedTaps, &[u8], &mut [i16]),
    /// RGB across: taps, RGB row, the row widened to four bytes a pixel
    /// (read only when `reads_widened`), ring row.
    across3: fn(&FixedTaps, &[u8], &[u8], &mut [i16]),
    /// One output row from the ring rows starting at each of `rows`
    /// (offsets into the ring) and their weights.
    down: fn(&[i16], &[usize], &[i16], &mut [u8]),
    /// RGB bytes spread to RGBA with alpha 255.
    widen: fn(&[u8], &mut [u8]),
    /// Whether `across3` reads the widened row, so a resize makes one.
    reads_widened: bool,
}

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
            _ => Passes {
                across4: across_scalar::<4>,
                across3: |taps, rgb, _, out| across_scalar::<3>(taps, rgb, out),
                down: down_scalar,
                widen: rgb_to_rgba_scalar,
                reads_widened: false,
            },
        }
    }
}

/// One source row of `L`-byte pixels filtered across into ring samples,
/// `L` per output pixel, by `kernel`. `widened` is the row spread to four
/// bytes a pixel, read only when `L` is 3 and the kernel reads it.
#[cfg(test)]
pub(super) fn across<const L: usize>(
    kernel: Kernel,
    taps: &FixedTaps,
    source: &[u8],
    widened: &[u8],
    out: &mut [i16],
) {
    let passes = kernel.passes();
    if L == 4 {
        (passes.across4)(taps, source, out)
    } else {
        (passes.across3)(taps, source, widened, out)
    }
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

#[cfg(target_arch = "aarch64")]
mod neon {
    use std::arch::aarch64::*;

    use super::{FixedTaps, Passes};

    // SAFETY (every wrapper below): NEON is part of every aarch64 target,
    // and each function checks its slice bounds itself.
    pub(super) const PASSES: Passes = Passes {
        across4: |taps, source, out| unsafe { across_wide::<4>(taps, source, out) },
        across3: |taps, _, widened, out| unsafe { across_wide::<3>(taps, widened, out) },
        down: |ring, rows, weights, out| unsafe { down(ring, rows, weights, out) },
        widen: |rgb, rgba| unsafe { rgb_to_rgba(rgb, rgba) },
        reads_widened: true,
    };

    /// Across from four-byte pixels, keeping the first `O` sums of each
    /// (4, or 3 for an RGB row widened to four bytes a pixel).
    ///
    /// # Safety
    ///
    /// Every tap must lie inside `source`, and `out` must hold
    /// `taps.starts.len()` pixels of `O` samples.
    pub(super) unsafe fn across_wide<const O: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        let count = taps.starts.len();
        assert!(out.len() >= count * O);
        let len = taps.len;
        let base = out.as_mut_ptr();
        // The four sums of pixel `i`: whole when `O` is 4 or another pixel
        // follows to overwrite the fourth, else through a copy.
        let store = |i: usize, sums: int16x4_t| {
            // SAFETY: `out` holds `count * O` samples; a four-sample store at
            // `i * O` ends inside it unless `O` is 3 and `i` is the last.
            unsafe {
                if O == 4 || i + 1 < count {
                    vst1_s16(base.add(i * O), sums);
                } else {
                    let mut last = [0i16; 4];
                    vst1_s16(last.as_mut_ptr(), sums);
                    std::ptr::copy_nonoverlapping(last.as_ptr(), base.add(i * O), O);
                }
            }
        };
        if len % 4 == 0 {
            for (i, (&start, weights)) in taps
                .starts
                .iter()
                .zip(taps.weights.chunks_exact(len))
                .enumerate()
            {
                let pixels = &source[start * 4..][..len * 4];
                let (p, w) = (pixels.as_ptr(), weights.as_ptr());
                // SAFETY: `pixels` holds `len` pixels and `weights` `len`
                // weights, `len` a multiple of four, so every 16-byte pixel
                // load and 4-weight load is inside them.
                let sums = unsafe {
                    let mut s = [
                        vdupq_n_s32(-(super::RING_BIAS << 7)),
                        vdupq_n_s32(0),
                        vdupq_n_s32(0),
                        vdupq_n_s32(0),
                    ];
                    let mut t = 0;
                    while t < len {
                        let four = vld1q_u8(p.add(t * 4));
                        let lo = vreinterpretq_s16_u16(vmovl_u8(vget_low_u8(four)));
                        let hi = vreinterpretq_s16_u16(vmovl_high_u8(four));
                        let k = vld1_s16(w.add(t));
                        s[0] = vmlal_lane_s16::<0>(s[0], vget_low_s16(lo), k);
                        s[1] = vmlal_high_lane_s16::<1>(s[1], lo, k);
                        s[2] = vmlal_lane_s16::<2>(s[2], vget_low_s16(hi), k);
                        s[3] = vmlal_high_lane_s16::<3>(s[3], hi, k);
                        t += 4;
                    }
                    let sum = vaddq_s32(vaddq_s32(s[0], s[1]), vaddq_s32(s[2], s[3]));
                    vqrshrn_n_s32::<7>(sum)
                };
                store(i, sums);
            }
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
    lanes: usize,
    width: usize,
    height: usize,
    across: Option<FixedTaps>,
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

impl Target {
    fn new(passes: Passes, lanes: Lanes, source: (u32, u32), (width, height): (u32, u32)) -> Self {
        let across = (width != source.0).then(|| fixed_taps(source.0, width, true));
        let down = (height != source.1).then(|| fixed_taps(source.1, height, false));
        let ring_rows = down.as_ref().map_or(1, |taps| taps.len);
        let (width, height) = (width as usize, height as usize);
        let lanes = lanes.bytes();
        Self {
            passes,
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

    fn push<const S: u8>(&mut self, y: usize, source: &[u8], widened: &[u8]) {
        let len = self.width * self.lanes;
        let slot = (y % self.ring_rows) * len;
        let filtered = &mut self.ring[slot..slot + len];
        match &self.across {
            Some(taps) if S >= stop::ACROSS => {
                if self.lanes == 4 {
                    (self.passes.across4)(taps, source, filtered)
                } else {
                    (self.passes.across3)(taps, source, widened, filtered)
                }
            }
            Some(_) => {
                black_box(source);
                return;
            }
            None => {
                for (out, &byte) in filtered.iter_mut().zip(source) {
                    *out = ((i32::from(byte) << RING_BITS) - RING_BIAS) as i16;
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
/// spread once into one row-sized buffer shared by every target.
pub struct OpaqueResize {
    passes: Passes,
    lanes: Lanes,
    source: (u32, u32),
    pushed: u32,
    targets: Vec<Target>,
    /// The current RGB row at four bytes a pixel; empty when unread.
    widened: Vec<u8>,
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
        if source.0 == 0 || source.1 == 0 {
            return Err(ImageError::DimensionsEmpty);
        }
        if sizes.iter().any(|&(w, h)| w == 0 || h == 0) {
            return Err(ImageError::TargetEmpty);
        }
        let passes = kernel.passes();
        let targets: Vec<Target> = sizes
            .iter()
            .map(|&size| Target::new(passes, lanes, source, size))
            .collect();
        let widen = lanes == Lanes::Rgb
            && passes.reads_widened
            && targets.iter().any(|t| t.across.is_some());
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
            for target in &mut self.targets {
                target.push::<S>(self.pushed as usize, row, &self.widened);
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
