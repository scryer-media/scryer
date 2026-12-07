//! Test-only reference resampler: whole-picture, scalar, every step in
//! `f64`. The fixed-point resize in [`lanczos_fixed`](super::lanczos_fixed)
//! is checked against it.

use super::Rgba8View;

/// Lanczos3 at `x` source samples from the centre, at scale 1.
fn lanczos3(x: f64) -> f64 {
    fn sinc(x: f64) -> f64 {
        if x == 0.0 {
            1.0
        } else {
            let a = x * std::f64::consts::PI;
            a.sin() / a
        }
    }
    let x = x.abs();
    if x < 3.0 {
        sinc(x) * sinc(x / 3.0)
    } else {
        0.0
    }
}

/// How far Lanczos3 reaches, in source samples at scale 1.
const SUPPORT: f64 = 3.0;

/// The picture premultiplied, in the stored sRGB values, one `[f64; 4]`
/// per pixel.
fn premultiplied(picture: Rgba8View<'_>) -> Vec<[f64; 4]> {
    picture
        .rows()
        .flat_map(|row| row.as_chunks::<4>().0.to_vec())
        .map(|pixel| {
            let alpha = f64::from(pixel[3]) / 255.0;
            let colour = |c: usize| f64::from(pixel[c]) / 255.0;
            [
                colour(0) * alpha,
                colour(1) * alpha,
                colour(2) * alpha,
                alpha,
            ]
        })
        .collect()
}

/// Premultiplied sums back to bytes, clamped as the engine clamps: alpha
/// to `[0, 1]`, colour to `[0, alpha]`.
fn to_bytes(pixels: &[[f64; 4]]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for pixel in pixels {
        let alpha = pixel[3].clamp(0.0, 1.0);
        let level = |c: usize| {
            let value = if alpha > 0.0 {
                pixel[c].clamp(0.0, alpha) / alpha
            } else {
                0.0
            };
            (value.clamp(0.0, 1.0) * 255.0).round() as u8
        };
        out.extend([level(0), level(1), level(2), (alpha * 255.0).round() as u8]);
    }
    out
}

/// Each output sample's source samples and normalised weights.
fn weights(from: u32, to: u32) -> Vec<Vec<(usize, f64)>> {
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    let support = SUPPORT * scale;
    (0..to)
        .map(|i| {
            let centre = (f64::from(i) + 0.5) * ratio;
            let lo = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
            let hi = ((centre + support).ceil() as usize).clamp(lo + 1, from as usize);
            let raw: Vec<(usize, f64)> = (lo..hi)
                .map(|x| (x, lanczos3((x as f64 + 0.5 - centre) / scale)))
                .collect();
            let sum: f64 = raw.iter().map(|(_, w)| w).sum();
            raw.into_iter().map(|(x, w)| (x, w / sum)).collect()
        })
        .collect()
}

/// `picture` resampled by Lanczos3 in sRGB gamma, premultiplied, across
/// then down, through whole-picture buffers.
pub(super) fn lanczos3_gamma(picture: Rgba8View<'_>, (width, height): (u32, u32)) -> Vec<u8> {
    let (sw, sh) = (picture.width() as usize, picture.height() as usize);
    let source = premultiplied(picture);
    let across = weights(picture.width(), width);
    let down = weights(picture.height(), height);
    let (width, height) = (width as usize, height as usize);
    let mut wide = vec![[0f64; 4]; width * sh];
    for y in 0..sh {
        for (x, taps) in across.iter().enumerate() {
            let mut sum = [0f64; 4];
            for &(sx, w) in taps {
                for c in 0..4 {
                    sum[c] += source[y * sw + sx][c] * w;
                }
            }
            wide[y * width + x] = sum;
        }
    }
    let mut out = vec![[0f64; 4]; width * height];
    for (y, taps) in down.iter().enumerate() {
        for x in 0..width {
            let mut sum = [0f64; 4];
            for &(sy, w) in taps {
                for c in 0..4 {
                    sum[c] += wide[sy * width + x][c] * w;
                }
            }
            out[y * width + x] = sum;
        }
    }
    to_bytes(&out)
}
