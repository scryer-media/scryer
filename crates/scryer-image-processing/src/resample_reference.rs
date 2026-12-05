//! Test-only reference resamplers: whole-picture, scalar, every step in
//! `f64`. The separable one is what the fixed-point resize in
//! [`lanczos_fixed`](super::lanczos_fixed) is checked against; the EWA one
//! is a comparison column only.

use super::Rgba8View;

/// A separable resampling kernel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Filter {
    Lanczos3,
}

impl Filter {
    /// How far the kernel reaches, in source samples at scale 1.
    fn support(self) -> f64 {
        match self {
            Self::Lanczos3 => 3.0,
        }
    }

    fn weight(self, x: f64) -> f64 {
        fn sinc(x: f64) -> f64 {
            if x == 0.0 {
                1.0
            } else {
                let a = x * std::f64::consts::PI;
                a.sin() / a
            }
        }
        let x = x.abs();
        match self {
            Self::Lanczos3 if x < 3.0 => sinc(x) * sinc(x / 3.0),
            Self::Lanczos3 => 0.0,
        }
    }
}

/// Which values the filter averages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Light {
    /// Linear light: physically correct mixing of colours.
    Linear,
    /// The stored sRGB values, as the crate's resize and most viewers do.
    Gamma,
}

fn srgb_to_linear(level: u8) -> f64 {
    let channel = f64::from(level) / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb(value: f64) -> u8 {
    let channel = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// The picture premultiplied, in `light`, one `[f64; 4]` per pixel.
fn premultiplied(picture: Rgba8View<'_>, light: Light) -> Vec<[f64; 4]> {
    let linear: [f64; 256] = std::array::from_fn(|level| srgb_to_linear(level as u8));
    picture
        .rows()
        .flat_map(|row| row.as_chunks::<4>().0.to_vec())
        .map(|pixel| {
            let alpha = f64::from(pixel[3]) / 255.0;
            let colour = |c: usize| match light {
                Light::Linear => linear[usize::from(pixel[c])],
                Light::Gamma => f64::from(pixel[c]) / 255.0,
            };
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
fn to_bytes(pixels: &[[f64; 4]], light: Light) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for pixel in pixels {
        let alpha = pixel[3].clamp(0.0, 1.0);
        let level = |c: usize| {
            let value = if alpha > 0.0 {
                pixel[c].clamp(0.0, alpha) / alpha
            } else {
                0.0
            };
            match light {
                Light::Linear => linear_to_srgb(value),
                Light::Gamma => (value.clamp(0.0, 1.0) * 255.0).round() as u8,
            }
        };
        out.extend([level(0), level(1), level(2), (alpha * 255.0).round() as u8]);
    }
    out
}

/// Each output sample's source samples and normalised weights.
fn weights(from: u32, to: u32, filter: Filter) -> Vec<Vec<(usize, f64)>> {
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    let support = filter.support() * scale;
    (0..to)
        .map(|i| {
            let centre = (f64::from(i) + 0.5) * ratio;
            let lo = ((centre - support).floor().max(0.0) as usize).min(from as usize - 1);
            let hi = ((centre + support).ceil() as usize).clamp(lo + 1, from as usize);
            let raw: Vec<(usize, f64)> = (lo..hi)
                .map(|x| (x, filter.weight((x as f64 + 0.5 - centre) / scale)))
                .collect();
            let sum: f64 = raw.iter().map(|(_, w)| w).sum();
            raw.into_iter().map(|(x, w)| (x, w / sum)).collect()
        })
        .collect()
}

/// `picture` resampled by a separable `filter` in `light`, across then
/// down, through whole-picture buffers.
pub(super) fn separable(
    picture: Rgba8View<'_>,
    size: (u32, u32),
    filter: Filter,
    light: Light,
) -> Vec<u8> {
    separable_with(picture, size, filter, light, false)
}

/// The source samples under each output's main lobe (`|x| < 1` at the
/// filter's scale), or the nearest sample when none is.
fn lobes(from: u32, to: u32) -> Vec<Vec<usize>> {
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.max(1.0);
    (0..to)
        .map(|i| {
            let centre = (f64::from(i) + 0.5) * ratio;
            let lobe: Vec<usize> = (0..from as usize)
                .filter(|&x| ((x as f64 + 0.5 - centre) / scale).abs() < 1.0)
                .collect();
            if lobe.is_empty() {
                vec![(centre.floor() as usize).min(from as usize - 1)]
            } else {
                lobe
            }
        })
        .collect()
}

fn clamp_to(sum: &mut [f64; 4], samples: impl Iterator<Item = [f64; 4]>) {
    let mut low = [f64::INFINITY; 4];
    let mut high = [f64::NEG_INFINITY; 4];
    for sample in samples {
        for c in 0..4 {
            low[c] = low[c].min(sample[c]);
            high[c] = high[c].max(sample[c]);
        }
    }
    for c in 0..4 {
        sum[c] = sum[c].clamp(low[c], high[c]);
    }
}

/// [`separable`], optionally clamping each pass's output to the range of
/// the samples under the main lobe (anti-ringing).
pub(super) fn separable_with(
    picture: Rgba8View<'_>,
    (width, height): (u32, u32),
    filter: Filter,
    light: Light,
    antiring: bool,
) -> Vec<u8> {
    let (sw, sh) = (picture.width() as usize, picture.height() as usize);
    let source = premultiplied(picture, light);
    let across = weights(picture.width(), width, filter);
    let down = weights(picture.height(), height, filter);
    let across_lobes = lobes(picture.width(), width);
    let down_lobes = lobes(picture.height(), height);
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
            if antiring {
                clamp_to(
                    &mut sum,
                    across_lobes[x].iter().map(|&sx| source[y * sw + sx]),
                );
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
            if antiring {
                clamp_to(
                    &mut sum,
                    down_lobes[y].iter().map(|&sy| wide[sy * width + x]),
                );
            }
            out[y * width + x] = sum;
        }
    }
    to_bytes(&out, light)
}

/// Bessel function of the first kind, order one (the rational
/// approximation from Numerical Recipes, about 1e-8 absolute).
fn bessel_j1(x: f64) -> f64 {
    let ax = x.abs();
    if ax < 8.0 {
        let y = x * x;
        let a = x
            * (72362614232.0
                + y * (-7895059235.0
                    + y * (242396853.1
                        + y * (-2972611.439 + y * (15704.48260 + y * (-30.16036606))))));
        let b = 144725228442.0
            + y * (2300535178.0 + y * (18583304.74 + y * (99447.43394 + y * (376.9991397 + y))));
        a / b
    } else {
        let z = 8.0 / ax;
        let y = z * z;
        let xx = ax - 2.356194491;
        let a = 1.0
            + y * (0.183105e-2
                + y * (-0.3516396496e-4 + y * (0.2457520174e-5 + y * (-0.240337019e-6))));
        let b = 0.04687499995
            + y * (-0.2002690873e-3
                + y * (0.8449199096e-5 + y * (-0.88228987e-6 + y * 0.105787412e-6)));
        let value = (0.636619772 / ax).sqrt() * (xx.cos() * a - z * xx.sin() * b);
        if x < 0.0 { -value } else { value }
    }
}

/// `2 J1(pi r) / (pi r)`, one at zero.
fn jinc(r: f64) -> f64 {
    if r == 0.0 {
        1.0
    } else {
        let a = std::f64::consts::PI * r;
        2.0 * bessel_j1(a) / a
    }
}

/// First and third zeros of `jinc`.
const JINC_ZERO_1: f64 = 1.219_669_891_266_504_5;
const JINC_ZERO_3: f64 = 3.238_315_484_166_236_2;

/// The EWA weight table: Jinc windowed by Jinc, three lobes (radius at the
/// third zero), blur 1, sampled on the squared radius.
struct EwaTable {
    step: f64,
    values: Vec<f64>,
}

impl EwaTable {
    const SAMPLES: usize = 4096;

    fn new() -> Self {
        let r2 = JINC_ZERO_3 * JINC_ZERO_3;
        let step = r2 / Self::SAMPLES as f64;
        let values = (0..=Self::SAMPLES + 1)
            .map(|i| {
                let r = (i as f64 * step).sqrt();
                if r >= JINC_ZERO_3 {
                    0.0
                } else {
                    jinc(r) * jinc(r * JINC_ZERO_1 / JINC_ZERO_3)
                }
            })
            .collect();
        Self { step, values }
    }

    /// Linearly interpolated weight at squared radius `q`.
    fn weight(&self, q: f64) -> f64 {
        let at = q / self.step;
        let i = at as usize;
        let t = at - i as f64;
        self.values[i] * (1.0 - t) + self.values[i + 1] * t
    }
}

/// `picture` resampled by elliptical weighted averaging with the
/// Jinc-windowed Jinc kernel in `light`: each output pixel weighs every
/// source pixel inside an ellipse whose axes are the kernel radius times
/// the scale on each axis (at least one). Not separable.
pub(super) fn ewa_lanczos(
    picture: Rgba8View<'_>,
    (width, height): (u32, u32),
    light: Light,
) -> Vec<u8> {
    let (sw, sh) = (picture.width() as usize, picture.height() as usize);
    let source = premultiplied(picture, light);
    let table = EwaTable::new();
    let (rx, ry) = (
        f64::from(picture.width()) / f64::from(width),
        f64::from(picture.height()) / f64::from(height),
    );
    let (sx, sy) = (rx.max(1.0), ry.max(1.0));
    let (reach_x, reach_y) = (JINC_ZERO_3 * sx, JINC_ZERO_3 * sy);
    let r2 = JINC_ZERO_3 * JINC_ZERO_3;
    let mut out = Vec::with_capacity(width as usize * height as usize);
    for j in 0..height as usize {
        let cy = (j as f64 + 0.5) * ry;
        let y0 = (cy - reach_y).floor().max(0.0) as usize;
        let y1 = ((cy + reach_y).ceil() as usize).min(sh);
        for i in 0..width as usize {
            let cx = (i as f64 + 0.5) * rx;
            let x0 = (cx - reach_x).floor().max(0.0) as usize;
            let x1 = ((cx + reach_x).ceil() as usize).min(sw);
            let mut sum = [0f64; 4];
            let mut total = 0.0;
            for y in y0..y1 {
                let dy = (y as f64 + 0.5 - cy) / sy;
                for x in x0..x1 {
                    let dx = (x as f64 + 0.5 - cx) / sx;
                    let q = dx * dx + dy * dy;
                    if q >= r2 {
                        continue;
                    }
                    let w = table.weight(q);
                    total += w;
                    let pixel = &source[y * sw + x];
                    for c in 0..4 {
                        sum[c] += pixel[c] * w;
                    }
                }
            }
            out.push(sum.map(|s| if total != 0.0 { s / total } else { 0.0 }));
        }
    }
    to_bytes(&out, light)
}
