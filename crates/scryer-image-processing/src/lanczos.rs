//! Separable windowed-sinc and spline resampling, a source row at a time.
//!
//! Each source row is converted once (to linear light, or kept in sRGB
//! gamma), premultiplied by its alpha, and filtered across into a ring of
//! narrow rows. Each output row is filtered down from the ring as soon as
//! its last source row is in. Besides the source and the output, a size
//! holds one source-width row and `taps` output-width rows. Sums are `f32`,
//! four lanes per pixel, with a fused multiply-add on aarch64.
//!
//! The filters' negative lobes can overshoot at hard edges. Alpha is
//! clamped to `[0, 1]` and each colour to `[0, alpha]` while still
//! premultiplied, so no edge can come out brighter than opaque white or
//! below black, and a translucent edge can never pick up colour its
//! alpha does not carry.
//!
//! Not wired into any product path: the comparison benches drive it.

use std::hint::black_box;

use super::linear_box::{SrgbEncoder, to_linear};
use super::{Rgba8, Rgba8View};

/// A separable resampling kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    Lanczos3,
    Lanczos4,
    Spline36,
}

impl Filter {
    /// How far the kernel reaches, in source samples at scale 1.
    pub(super) fn support(self) -> f64 {
        match self {
            Self::Lanczos3 | Self::Spline36 => 3.0,
            Self::Lanczos4 => 4.0,
        }
    }

    pub(super) fn weight(self, x: f64) -> f64 {
        let x = x.abs();
        match self {
            Self::Lanczos3 => lanczos(x, 3.0),
            Self::Lanczos4 => lanczos(x, 4.0),
            Self::Spline36 => {
                if x < 1.0 {
                    ((13.0 / 11.0 * x - 453.0 / 209.0) * x - 3.0 / 209.0) * x + 1.0
                } else if x < 2.0 {
                    let x = x - 1.0;
                    ((-6.0 / 11.0 * x + 270.0 / 209.0) * x - 156.0 / 209.0) * x
                } else if x < 3.0 {
                    let x = x - 2.0;
                    ((1.0 / 11.0 * x - 45.0 / 209.0) * x + 26.0 / 209.0) * x
                } else {
                    0.0
                }
            }
        }
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        let a = x * std::f64::consts::PI;
        a.sin() / a
    }
}

fn lanczos(x: f64, lobes: f64) -> f64 {
    if x < lobes {
        sinc(x) * sinc(x / lobes)
    } else {
        0.0
    }
}

/// Which values the filter averages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Light {
    /// Linear light: physically correct mixing of colours.
    Linear,
    /// The stored sRGB values, as `image` and most viewers resize.
    Gamma,
}

/// Every output sample's taps along one axis, all `len` long: output `i`
/// reads source samples `starts[i]..starts[i] + len` with weights
/// `weights[i * len..][..len]`, zero past the kernel's reach.
pub(super) struct Taps {
    pub(super) len: usize,
    pub(super) starts: Vec<usize>,
    pub(super) weights: Vec<f32>,
    /// Per output, the slot offsets `lo..hi` of the source samples under
    /// the kernel's main lobe (`|x| < 1` at the filter's scale), never
    /// empty: the range anti-ringing clamps to.
    pub(super) lobes: Vec<(usize, usize)>,
}

/// The taps of `to` outputs sampled from `from` inputs by `filter`,
/// widened by the scale when shrinking, clipped at the picture's edges and
/// normalised to sum to one.
pub(super) fn taps(from: u32, to: u32, filter: Filter) -> Taps {
    let mut taps = taps_with_lobes(from, to, filter);
    let (_, _, real) = taps_f64(from, to, filter);
    taps.weights = real.iter().map(|&w| w as f32).collect();
    taps
}

/// [`taps`] in `f64`: the tap length, each output's first source sample,
/// and `len` weights per output.
pub(super) fn taps_f64(from: u32, to: u32, filter: Filter) -> (usize, Vec<usize>, Vec<f64>) {
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    let support = filter.support() * scale;
    let len = ((2.0 * support).ceil() as usize + 2).min(from as usize);
    let mut starts = Vec::with_capacity(to as usize);
    let mut weights = vec![0f64; to as usize * len];
    for (i, slot) in weights.chunks_exact_mut(len).enumerate() {
        let centre = (i as f64 + 0.5) * ratio;
        let left = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
        let right = ((centre + support).ceil() as usize).clamp(left + 1, from as usize);
        let start = left.min(from as usize - len);
        let raw: Vec<f64> = (left..right)
            .map(|x| filter.weight((x as f64 + 0.5 - centre) / scale))
            .collect();
        let sum: f64 = raw.iter().sum();
        for (x, w) in (left..right).zip(raw) {
            slot[x - start] = if sum != 0.0 { w / sum } else { w };
        }
        starts.push(start);
    }
    (len, starts, weights)
}

fn taps_with_lobes(from: u32, to: u32, filter: Filter) -> Taps {
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    let support = filter.support() * scale;
    let len = ((2.0 * support).ceil() as usize + 2).min(from as usize);
    let mut starts = Vec::with_capacity(to as usize);
    let mut lobes = Vec::with_capacity(to as usize);
    let mut weights = vec![0f32; to as usize * len];
    for (i, slot) in weights.chunks_exact_mut(len).enumerate() {
        let centre = (i as f64 + 0.5) * ratio;
        let left = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
        let right = ((centre + support).ceil() as usize).clamp(left + 1, from as usize);
        let start = left.min(from as usize - len);
        let mut raw: Vec<f64> = (left..right)
            .map(|x| filter.weight((x as f64 + 0.5 - centre) / scale))
            .collect();
        let sum: f64 = raw.iter().sum();
        if sum != 0.0 {
            raw.iter_mut().for_each(|w| *w /= sum);
        }
        for (x, w) in (left..right).zip(raw) {
            slot[x - start] = w as f32;
        }
        let mut lobe = (left..right).filter(|&x| ((x as f64 + 0.5 - centre) / scale).abs() < 1.0);
        let lo = lobe
            .next()
            .unwrap_or_else(|| ((centre.floor() as usize).clamp(left, right - 1)).max(start));
        let hi = lobe.last().unwrap_or(lo) + 1;
        lobes.push((lo - start, hi - start));
        starts.push(start);
    }
    Taps {
        len,
        starts,
        weights,
        lobes,
    }
}

/// How far through the passes a run goes, for the stage bench.
#[cfg_attr(
    not(feature = "codecs"),
    expect(dead_code, reason = "the stage bench needs the codecs")
)]
pub(super) mod stop {
    /// Taps and buffers only.
    pub(in super::super) const ALLOCATE: u8 = 0;
    /// Each source row converted and premultiplied.
    pub(in super::super) const CONVERT: u8 = 1;
    /// Each source row filtered across into the ring.
    pub(in super::super) const ACROSS: u8 = 2;
    /// Each output row filtered down.
    pub(in super::super) const DOWN: u8 = 3;
    /// Clamped, un-premultiplied, encoded and stored.
    pub(in super::super) const FULL: u8 = 4;
}

struct Target {
    width: usize,
    height: usize,
    across: Option<Taps>,
    down: Option<Taps>,
    /// Rows filtered across, by source row modulo `ring_rows`.
    ring: Vec<f32>,
    ring_rows: usize,
    row: Vec<f32>,
    next: usize,
    out: Vec<u8>,
    antiring: bool,
}

impl Target {
    fn new(
        source: (u32, u32),
        (width, height): (u32, u32),
        filter: Filter,
        antiring: bool,
    ) -> Self {
        let across = (width != source.0).then(|| taps(source.0, width, filter));
        let down = (height != source.1).then(|| taps(source.1, height, filter));
        let ring_rows = down.as_ref().map_or(1, |taps| taps.len);
        let (width, height) = (width as usize, height as usize);
        Self {
            width,
            height,
            across,
            down,
            ring: vec![0.0; ring_rows * width * 4],
            ring_rows,
            row: vec![0.0; width * 4],
            next: 0,
            out: vec![0; width * height * 4],
            antiring,
        }
    }

    fn push<const S: u8>(&mut self, y: usize, source: &[f32], light: Light, opaque: bool) {
        let len = self.width * 4;
        let slot = (y % self.ring_rows) * len;
        let filtered = &mut self.ring[slot..slot + len];
        match &self.across {
            Some(taps) if S >= stop::ACROSS => {
                across(taps, source, filtered);
                if self.antiring {
                    clamp_across(taps, source, filtered);
                }
            }
            Some(_) => {
                black_box(source);
                return;
            }
            None => filtered.copy_from_slice(source),
        }
        let Some(taps) = &self.down else {
            let out = &mut self.out[y * len..][..len];
            write_row::<S>(&self.ring[slot..slot + len], out, light, opaque);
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
            let weights = &taps.weights[self.next * taps.len..][..taps.len];
            down(
                &self.ring,
                self.ring_rows,
                len,
                start,
                weights,
                &mut self.row,
            );
            if self.antiring {
                clamp_down(
                    &self.ring,
                    self.ring_rows,
                    len,
                    start,
                    taps.lobes[self.next],
                    &mut self.row,
                );
            }
            let out = &mut self.out[self.next * len..][..len];
            write_row::<S>(&self.row, out, light, opaque);
            self.next += 1;
        }
    }
}

/// One row filtered across: four lanes per pixel.
pub(super) fn across(taps: &Taps, source: &[f32], out: &mut [f32]) {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: NEON is part of the aarch64 baseline; `taps` were made for
    // `source`'s width and `out`'s.
    unsafe {
        neon::across(taps, source, out)
    }
    #[cfg(not(target_arch = "aarch64"))]
    across_portable(taps, source, out);
}

/// [`across`] in plain lane arrays the compiler may vectorise.
#[cfg_attr(target_arch = "aarch64", allow(dead_code))]
pub(super) fn across_portable(taps: &Taps, source: &[f32], out: &mut [f32]) {
    for ((start, weights), out) in taps
        .starts
        .iter()
        .zip(taps.weights.chunks_exact(taps.len))
        .zip(out.as_chunks_mut::<4>().0)
    {
        let pixels = source[start * 4..][..taps.len * 4].as_chunks::<4>().0;
        let mut sum = [0f32; 4];
        for (pixel, &w) in pixels.iter().zip(weights) {
            for c in 0..4 {
                sum[c] += pixel[c] * w;
            }
        }
        *out = sum;
    }
}

/// One output row filtered down from `weights.len()` ring rows from
/// source row `start`.
fn down(
    ring: &[f32],
    ring_rows: usize,
    len: usize,
    start: usize,
    weights: &[f32],
    row: &mut [f32],
) {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: as for `across`; every ring row holds `len` samples.
    unsafe {
        neon::down(ring, ring_rows, len, start, weights, row)
    }
    #[cfg(not(target_arch = "aarch64"))]
    down_portable(ring, ring_rows, len, start, weights, row);
}

#[cfg_attr(target_arch = "aarch64", allow(dead_code))]
pub(super) fn down_portable(
    ring: &[f32],
    ring_rows: usize,
    len: usize,
    start: usize,
    weights: &[f32],
    row: &mut [f32],
) {
    const LANES: usize = 16;
    let rows: Vec<&[f32]> = (start..start + weights.len())
        .map(|y| &ring[(y % ring_rows) * len..][..len])
        .collect();
    let mut x = 0;
    while x + LANES <= len {
        let mut sums = [0f32; LANES];
        for (source, &w) in rows.iter().zip(weights) {
            let values: &[f32; LANES] = source[x..][..LANES].try_into().unwrap();
            for lane in 0..LANES {
                sums[lane] += values[lane] * w;
            }
        }
        row[x..x + LANES].copy_from_slice(&sums);
        x += LANES;
    }
    for x in x..len {
        row[x] = rows.iter().zip(weights).map(|(r, &w)| r[x] * w).sum();
    }
}

/// Anti-ringing across: each output pixel clamped, lane by lane, to the
/// range of the source pixels under the kernel's main lobe.
pub(super) fn clamp_across(taps: &Taps, source: &[f32], out: &mut [f32]) {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: as for `across`; every lobe lies inside its taps.
    unsafe {
        neon::clamp_across(taps, source, out)
    }
    #[cfg(not(target_arch = "aarch64"))]
    clamp_across_portable(taps, source, out);
}

#[cfg_attr(target_arch = "aarch64", allow(dead_code))]
pub(super) fn clamp_across_portable(taps: &Taps, source: &[f32], out: &mut [f32]) {
    for ((&start, &(lo, hi)), out) in taps
        .starts
        .iter()
        .zip(&taps.lobes)
        .zip(out.as_chunks_mut::<4>().0)
    {
        let pixels = source[(start + lo) * 4..(start + hi) * 4]
            .as_chunks::<4>()
            .0;
        let (mut low, mut high) = (pixels[0], pixels[0]);
        for pixel in &pixels[1..] {
            for c in 0..4 {
                low[c] = low[c].min(pixel[c]);
                high[c] = high[c].max(pixel[c]);
            }
        }
        for c in 0..4 {
            out[c] = out[c].clamp(low[c], high[c]);
        }
    }
}

/// Anti-ringing down: each sample of `row` clamped to the range of the
/// ring rows under the main lobe, `lobe` being offsets from `start`.
fn clamp_down(
    ring: &[f32],
    ring_rows: usize,
    len: usize,
    start: usize,
    (lo, hi): (usize, usize),
    row: &mut [f32],
) {
    let rows: Vec<&[f32]> = (start + lo..start + hi)
        .map(|y| &ring[(y % ring_rows) * len..][..len])
        .collect();
    #[cfg(target_arch = "aarch64")]
    // SAFETY: every ring row and `row` hold `len` samples.
    unsafe {
        neon::clamp_down(&rows, len, row)
    }
    #[cfg(not(target_arch = "aarch64"))]
    clamp_down_portable(&rows, len, row);
}

#[cfg_attr(target_arch = "aarch64", allow(dead_code))]
pub(super) fn clamp_down_portable(rows: &[&[f32]], len: usize, row: &mut [f32]) {
    for x in 0..len {
        let (mut low, mut high) = (rows[0][x], rows[0][x]);
        for r in &rows[1..] {
            low = low.min(r[x]);
            high = high.max(r[x]);
        }
        row[x] = row[x].clamp(low, high);
    }
}

#[cfg(target_arch = "aarch64")]
mod neon {
    use std::arch::aarch64::*;

    use super::Taps;

    /// # Safety
    ///
    /// Every tap must lie inside `source` and `out` must hold
    /// `taps.starts.len()` pixels of four samples.
    pub(super) unsafe fn across(taps: &Taps, source: &[f32], out: &mut [f32]) {
        assert!(out.len() >= taps.starts.len() * 4);
        let out = out.as_mut_ptr();
        for (i, (&start, weights)) in taps
            .starts
            .iter()
            .zip(taps.weights.chunks_exact(taps.len))
            .enumerate()
        {
            let pixels = &source[start * 4..][..taps.len * 4];
            let p = pixels.as_ptr();
            // SAFETY: `pixels` holds `taps.len` pixels; `out` holds pixel `i`.
            unsafe {
                let (mut a, mut b) = (vdupq_n_f32(0.0), vdupq_n_f32(0.0));
                let mut t = 0;
                while t + 2 <= weights.len() {
                    a = vfmaq_n_f32(a, vld1q_f32(p.add(t * 4)), weights[t]);
                    b = vfmaq_n_f32(b, vld1q_f32(p.add(t * 4 + 4)), weights[t + 1]);
                    t += 2;
                }
                if t < weights.len() {
                    a = vfmaq_n_f32(a, vld1q_f32(p.add(t * 4)), weights[t]);
                }
                vst1q_f32(out.add(i * 4), vaddq_f32(a, b));
            }
        }
    }

    /// # Safety
    ///
    /// Every ring row holds `len` samples and `row` holds `len`.
    pub(super) unsafe fn down(
        ring: &[f32],
        ring_rows: usize,
        len: usize,
        start: usize,
        weights: &[f32],
        row: &mut [f32],
    ) {
        assert!(row.len() >= len && ring.len() >= ring_rows * len);
        let base = ring.as_ptr();
        let rows: Vec<*const f32> = (start..start + weights.len())
            // SAFETY: each offset is a ring row inside `ring`.
            .map(|y| unsafe { base.add((y % ring_rows) * len) })
            .collect();
        let out = row.as_mut_ptr();
        let mut x = 0;
        // SAFETY: every read and write is below `len` in its row.
        unsafe {
            while x + 16 <= len {
                let mut s = [vdupq_n_f32(0.0); 4];
                for (&r, &w) in rows.iter().zip(weights) {
                    for (k, s) in s.iter_mut().enumerate() {
                        *s = vfmaq_n_f32(*s, vld1q_f32(r.add(x + k * 4)), w);
                    }
                }
                for (k, s) in s.iter().enumerate() {
                    vst1q_f32(out.add(x + k * 4), *s);
                }
                x += 16;
            }
            while x + 4 <= len {
                let mut s = vdupq_n_f32(0.0);
                for (&r, &w) in rows.iter().zip(weights) {
                    s = vfmaq_n_f32(s, vld1q_f32(r.add(x)), w);
                }
                vst1q_f32(out.add(x), s);
                x += 4;
            }
        }
    }

    /// # Safety
    ///
    /// As for [`across`]; every lobe lies inside its taps.
    pub(super) unsafe fn clamp_across(taps: &Taps, source: &[f32], out: &mut [f32]) {
        assert!(out.len() >= taps.starts.len() * 4);
        let out = out.as_mut_ptr();
        for (i, (&start, &(lo, hi))) in taps.starts.iter().zip(&taps.lobes).enumerate() {
            let pixels = &source[(start + lo) * 4..(start + hi) * 4];
            let p = pixels.as_ptr();
            // SAFETY: `pixels` holds `hi - lo >= 1` pixels; `out` holds pixel `i`.
            unsafe {
                let first = vld1q_f32(p);
                let (mut low, mut high) = (first, first);
                for t in 1..hi - lo {
                    let v = vld1q_f32(p.add(t * 4));
                    low = vminq_f32(low, v);
                    high = vmaxq_f32(high, v);
                }
                let o = out.add(i * 4);
                vst1q_f32(o, vminq_f32(vmaxq_f32(vld1q_f32(o), low), high));
            }
        }
    }

    /// # Safety
    ///
    /// `rows` is not empty and every row and `row` hold `len` samples.
    pub(super) unsafe fn clamp_down(rows: &[&[f32]], len: usize, row: &mut [f32]) {
        assert!(!rows.is_empty() && row.len() >= len && rows.iter().all(|r| r.len() >= len));
        let out = row.as_mut_ptr();
        let mut x = 0;
        // SAFETY: every read and write is below `len` in its row.
        unsafe {
            while x + 4 <= len {
                let first = vld1q_f32(rows[0].as_ptr().add(x));
                let (mut low, mut high) = (first, first);
                for r in &rows[1..] {
                    let v = vld1q_f32(r.as_ptr().add(x));
                    low = vminq_f32(low, v);
                    high = vmaxq_f32(high, v);
                }
                let o = out.add(x);
                vst1q_f32(o, vminq_f32(vmaxq_f32(vld1q_f32(o), low), high));
                x += 4;
            }
        }
    }
}

/// Premultiplied sums back to straight-alpha sRGB bytes. Alpha is clamped
/// to `[0, 1]` and colour to `[0, alpha]` first.
fn write_row<const S: u8>(row: &[f32], out: &mut [u8], light: Light, opaque: bool) {
    if S < stop::FULL {
        black_box(row);
        return;
    }
    let encoder = SrgbEncoder::get();
    for (pixel, out) in row
        .as_chunks::<4>()
        .0
        .iter()
        .zip(out.as_chunks_mut::<4>().0)
    {
        let (alpha, divide) = if opaque {
            (1.0, 1.0)
        } else {
            let alpha = pixel[3].clamp(0.0, 1.0);
            (alpha, if alpha > 0.0 { 1.0 / alpha } else { 0.0 })
        };
        let colour = [0, 1, 2].map(|c| pixel[c].clamp(0.0, alpha) * divide);
        let levels = match light {
            Light::Linear => colour.map(|value| encoder.encode(value.min(1.0))),
            Light::Gamma => colour.map(|value| (value.min(1.0) * 255.0).round() as u8),
        };
        *out = [
            levels[0],
            levels[1],
            levels[2],
            (alpha * 255.0).round() as u8,
        ];
    }
}

/// `picture` resampled to each of `sizes` by `filter` in `light`, in one
/// pass over its rows.
pub(super) fn resize_many(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
    filter: Filter,
    light: Light,
) -> Vec<Rgba8> {
    run::<{ stop::FULL }>(picture, sizes, filter, light)
}

/// [`resize_many`] with anti-ringing: after each pass, every sample is
/// clamped to the range of the source samples under the main lobe.
pub(super) fn resize_many_antiring(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
    filter: Filter,
    light: Light,
) -> Vec<Rgba8> {
    run_with::<{ stop::FULL }>(picture, sizes, filter, light, true)
}

pub(super) fn run<const S: u8>(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
    filter: Filter,
    light: Light,
) -> Vec<Rgba8> {
    run_with::<S>(picture, sizes, filter, light, false)
}

pub(super) fn run_with<const S: u8>(
    picture: Rgba8View<'_>,
    sizes: &[(u32, u32)],
    filter: Filter,
    light: Light,
    antiring: bool,
) -> Vec<Rgba8> {
    let (width, height) = (picture.width(), picture.height());
    let opaque = picture.is_opaque();
    // One table lookup per sample in either light, so both lights run the
    // same conversion loop (the values equal `level / 255`).
    let levels: [f32; 256] = std::array::from_fn(|level| level as f32 / 255.0);
    let colours = match light {
        Light::Linear => to_linear(),
        Light::Gamma => &levels,
    };
    let mut targets: Vec<Target> = sizes
        .iter()
        .map(|&size| Target::new((width, height), size, filter, antiring))
        .collect();
    let mut source = vec![0f32; width as usize * 4];
    for (y, row) in picture.rows().enumerate() {
        if S == stop::ALLOCATE {
            break;
        }
        for (pixel, out) in row
            .as_chunks::<4>()
            .0
            .iter()
            .zip(source.as_chunks_mut::<4>().0)
        {
            let alpha = if opaque {
                1.0
            } else {
                levels[usize::from(pixel[3])]
            };
            let colour = [0, 1, 2].map(|c| colours[usize::from(pixel[c])]);
            *out = [
                colour[0] * alpha,
                colour[1] * alpha,
                colour[2] * alpha,
                alpha,
            ];
        }
        if S < stop::ACROSS {
            black_box(&source);
            continue;
        }
        for target in &mut targets {
            target.push::<S>(y, &source, light, opaque);
        }
    }
    targets
        .into_iter()
        .map(|target| Rgba8 {
            width: target.width as u32,
            height: target.height as u32,
            data: target.out,
            opaque,
        })
        .collect()
}
