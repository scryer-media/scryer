//! Separable resampling of stored RGBA8 values, every channel alike, with
//! the arithmetic of `image::imageops::resize`: down the columns first into
//! `f32`, then across, each sum taken in the same order, clamped and
//! rounded once at the end. The output matches it byte for byte.
//!
//! No path of this crate resizes with it any more; it stays only as the
//! former proxy resize that comparison tests and benches measure against.

use std::f32::consts::PI;
use std::hint::black_box;

use super::Rgba8;

/// A resampling kernel and the source distance it reaches at scale 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Filter {
    /// `image`'s `Triangle`.
    Triangle,
    /// `image`'s `Lanczos3`.
    Lanczos3,
}

impl Filter {
    fn support(self) -> f32 {
        match self {
            Self::Triangle => 1.0,
            Self::Lanczos3 => 3.0,
        }
    }

    fn weight(self, x: f32) -> f32 {
        match self {
            Self::Triangle if x.abs() < 1.0 => 1.0 - x.abs(),
            Self::Triangle => 0.0,
            Self::Lanczos3 if x.abs() < 3.0 => sinc(x) * sinc(x / 3.0),
            Self::Lanczos3 => 0.0,
        }
    }
}

fn sinc(t: f32) -> f32 {
    let a = t * PI;
    if t == 0.0 { 1.0 } else { a.sin() / a }
}

/// The first source index and normalised weights of each of `to` outputs
/// sampled from `from` inputs.
fn taps(from: u32, to: u32, filter: Filter) -> Vec<(usize, Vec<f32>)> {
    let ratio = from as f32 / to as f32;
    let scale = if ratio < 1.0 { 1.0 } else { ratio };
    let support = filter.support() * scale;
    (0..to)
        .map(|out| {
            let centre = (out as f32 + 0.5) * ratio;
            let left = ((centre - support).floor() as i64).clamp(0, i64::from(from) - 1);
            let right = ((centre + support).ceil() as i64).clamp(left + 1, i64::from(from));
            let centre = centre - 0.5;
            let mut weights: Vec<f32> = (left..right)
                .map(|i| filter.weight((i as f32 - centre) / scale))
                .collect();
            let mut sum = 0.0;
            for w in &weights {
                sum += w;
            }
            for w in &mut weights {
                *w /= sum;
            }
            (left as usize, weights)
        })
        .collect()
}

/// `picture` resampled to `width` by `height` with `filter`. Each output
/// row is filtered down into one source-width row of `f32` and then
/// across, so no buffer larger than a row exists besides the output. An
/// opaque picture skips the alpha channel: it would come out as 255.
pub fn resample(picture: &Rgba8, width: u32, height: u32, filter: Filter) -> Option<Rgba8> {
    if width == 0 || height == 0 {
        return None;
    }
    if (width, height) == (picture.width(), picture.height()) {
        return Some(picture.clone());
    }
    let opaque = picture.is_opaque();
    let data = if opaque {
        run::<3, { stop::FULL }>(picture, width, height, filter)
    } else {
        run::<4, { stop::FULL }>(picture, width, height, filter)
    };
    Rgba8::from_vec(width, height, data).map(|out| Rgba8 { opaque, ..out })
}

/// How far through the passes a run goes. Production always runs to
/// [`stop::FULL`]; the timing bench stops earlier to price each stage, and
/// every stage it skips is compiled out of the production path.
#[cfg_attr(
    not(all(test, feature = "codecs")),
    expect(dead_code, reason = "some stops are read only by the stage benches")
)]
pub(super) mod stop {
    /// Taps and buffers only.
    pub(in super::super) const ALLOCATE: u8 = 0;
    /// Each output row filtered down the columns.
    pub(in super::super) const DOWN: u8 = 1;
    /// Each output row filtered across.
    pub(in super::super) const ACROSS: u8 = 2;
    /// Each sample clamped, rounded and stored.
    pub(in super::super) const FULL: u8 = 3;
}

/// [`resample`]'s passes stopped after stage `S`, with three or four
/// channels.
pub(super) fn run<const C: usize, const S: u8>(
    picture: &Rgba8,
    width: u32,
    height: u32,
    filter: Filter,
) -> Vec<u8> {
    let source_width = picture.width() as usize;
    let row_len = source_width * 4;
    let src = picture.as_bytes();
    let across = taps(picture.width(), width, filter);
    let mut column = vec![0f32; source_width * C];
    let mut out = vec![0u8; width as usize * height as usize * 4];
    for ((left, weights), out_row) in taps(picture.height(), height, filter)
        .iter()
        .zip(out.chunks_exact_mut(width as usize * 4))
    {
        if S == stop::ALLOCATE {
            break;
        }
        column.fill(0.0);
        for (i, w) in weights.iter().enumerate() {
            let row = &src[(left + i) * row_len..][..row_len];
            for (acc, pixel) in column.chunks_exact_mut(C).zip(row.as_chunks::<4>().0) {
                for c in 0..C {
                    acc[c] += f32::from(pixel[c]) * w;
                }
            }
        }
        if S < stop::ACROSS {
            black_box(&column);
            continue;
        }
        for ((left, weights), pixel) in across.iter().zip(out_row.as_chunks_mut::<4>().0) {
            let mut t = [0f32; C];
            for (i, w) in weights.iter().enumerate() {
                let value = &column[(left + i) * C..][..C];
                for c in 0..C {
                    t[c] += value[c] * w;
                }
            }
            if S < stop::FULL {
                black_box(t);
                continue;
            }
            for c in 0..C {
                pixel[c] = t[c].clamp(0.0, 255.0).round() as u8;
            }
            if C == 3 {
                pixel[3] = 255;
            }
        }
    }
    out
}
