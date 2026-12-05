//! Timings for the artwork resize paths on this host. Ignored; run one
//! test at a time with `--run-ignored only --no-capture` under the release
//! profile. Nothing here is used by production code.

use std::time::{Duration, Instant};

use fast_image_resize as fir;
use image::RgbaImage;

use scryer_application::{AppError, AppResult};

use super::artwork::resize as raster_resize;
use super::{Rgba8, Rgba8View};
use crate::media::images::processor;

const WARMUP: usize = 3;
const ITERATIONS: usize = 21;

/// Median and minimum of `ITERATIONS` timed runs after `WARMUP` untimed ones.
fn time<T>(mut run: impl FnMut() -> T) -> (f64, f64) {
    for _ in 0..WARMUP {
        std::hint::black_box(run());
    }
    let mut samples: Vec<Duration> = (0..ITERATIONS)
        .map(|_| {
            let start = Instant::now();
            std::hint::black_box(run());
            start.elapsed()
        })
        .collect();
    samples.sort();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    (ms(samples[ITERATIONS / 2]), ms(samples[0]))
}

fn row(label: &str, (median, min): (f64, f64)) {
    println!("| {label} | {median:.2} | {min:.2} |");
}

fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Source {
    Gradient,
    Noise,
    SoftTranslucent,
    /// Smooth shading, hard-edged shapes and fine grain, opaque.
    PhotoLike,
    /// Noise with fully transparent blocks.
    Holes,
    /// A synthetic poster: photo-like shading and grain, sharp title
    /// lettering, and a thin-line logo with soft translucent edges on a
    /// transparent band.
    Poster,
}

fn source(width: u32, height: u32, kind: Source) -> RgbaImage {
    let mut state = 0x9E37_79B9u32;
    let (cx, cy) = (width as f32 / 2., height as f32 / 2.);
    RgbaImage::from_fn(width, height, |x, y| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let gradient = [
            (x * 255 / width) as u8,
            (y * 255 / height) as u8,
            ((x + y) * 255 / (width + height)) as u8,
        ];
        match kind {
            Source::Gradient => image::Rgba([gradient[0], gradient[1], gradient[2], 255]),
            Source::Noise => {
                let [a, b, c, _] = state.to_le_bytes();
                image::Rgba([a, b, c, 255])
            }
            Source::SoftTranslucent => {
                let d = ((x as f32 - cx) / cx).hypot((y as f32 - cy) / cy);
                let alpha = ((1. - d) * 4. * 255.).clamp(0., 255.) as u8;
                let noise = (state & 0x0f) as u8;
                image::Rgba([
                    gradient[0].saturating_add(noise),
                    gradient[1],
                    gradient[2],
                    alpha,
                ])
            }
            Source::Holes => {
                let [a, b, c, _] = state.to_le_bytes();
                let alpha = if (x / 37 + y / 29) % 3 == 0 { 0 } else { 255 };
                image::Rgba([a, b, c, alpha])
            }
            Source::Poster => poster_pixel(x, y, width, height, state),
            Source::PhotoLike => {
                let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
                let shade = 0.5 + 0.25 * (u * 7.0).sin() * (v * 5.0).cos() + 0.2 * (1.0 - v);
                let grain = ((state & 0x1f) as f32 - 15.5) / 255.0;
                let mut rgb = [shade * 0.9, shade * 0.75, shade * 0.6];
                // A bright disc and a dark bar, both hard-edged.
                if (u - 0.3).hypot(v - 0.35) < 0.12 {
                    rgb = [0.95, 0.9, 0.7];
                }
                if (0.55..0.62).contains(&u) && v > 0.2 {
                    rgb = [0.08, 0.1, 0.15];
                }
                let level = |c: f32| ((c + grain).clamp(0.0, 1.0) * 255.0).round() as u8;
                image::Rgba([level(rgb[0]), level(rgb[1]), level(rgb[2]), 255])
            }
        }
    })
}

/// Five-by-seven glyphs for the poster's title, one row per byte, high
/// bit on the left.
fn glyph(letter: u8) -> [u8; 7] {
    match letter {
        b'S' => [0x0f, 0x10, 0x10, 0x0e, 0x01, 0x01, 0x1e],
        b'A' => [0x0e, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        b'M' => [0x11, 0x1b, 0x15, 0x15, 0x11, 0x11, 0x11],
        b'P' => [0x1e, 0x11, 0x11, 0x1e, 0x10, 0x10, 0x10],
        b'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1f],
        b'E' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x1f],
        b'T' => [0x1f, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        b'I' => [0x0e, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0e],
        b'G' => [0x0e, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0f],
        b'0' => [0x0e, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0e],
        b'1' => [0x04, 0x0c, 0x04, 0x04, 0x04, 0x04, 0x0e],
        b'2' => [0x0e, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1f],
        b'3' => [0x1f, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0e],
        b'4' => [0x02, 0x06, 0x0a, 0x12, 0x1f, 0x02, 0x02],
        b'5' => [0x1f, 0x10, 0x1e, 0x01, 0x01, 0x11, 0x0e],
        b'6' => [0x06, 0x08, 0x10, 0x1e, 0x11, 0x11, 0x0e],
        b'7' => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        b'8' => [0x0e, 0x11, 0x11, 0x0e, 0x11, 0x11, 0x0e],
        b'9' => [0x0e, 0x11, 0x11, 0x0f, 0x01, 0x02, 0x0c],
        _ => [0; 7],
    }
}

fn poster_pixel(x: u32, y: u32, width: u32, height: u32, state: u32) -> image::Rgba<u8> {
    let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
    let level = |c: f32| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    // Transparent band across the top with a thin ring and cross-bar logo.
    if v < 0.2 {
        let (cx, cy, r) = (
            0.5 * width as f32,
            0.1 * height as f32,
            0.07 * height as f32,
        );
        let d = (x as f32 - cx).hypot(y as f32 - cy);
        let line = 0.0025 * height as f32;
        let ring = (d - r).abs();
        let bar = if (x as f32 - cx).abs() < r * 1.6 {
            (y as f32 - cy).abs()
        } else {
            f32::INFINITY
        };
        let edge = ring.min(bar);
        // Solid core, then a soft falloff as wide again.
        let alpha = (1.0 - (edge - line).max(0.0) / line).clamp(0.0, 1.0);
        return image::Rgba([235, 200, 90, level(alpha)]);
    }
    let grain = ((state & 0x1f) as f32 - 15.5) / 255.0;
    let shade = 0.45 + 0.25 * (u * 6.0).sin() * (v * 4.0).cos() + 0.2 * (1.0 - v);
    let mut rgb = [shade * 0.7 + grain, shade * 0.8 + grain, shade + grain];
    // Title lettering, hard-edged.
    let title = b"SAMPLE TITLE";
    let cell = (width as f32 * 0.8 / (title.len() as f32 * 6.0)).max(1.0);
    let (left, top) = (width as f32 * 0.1, height as f32 * 0.78);
    let (gx, gy) = ((x as f32 - left) / cell, (y as f32 - top) / cell);
    if gx >= 0.0 && gy >= 0.0 && gy < 7.0 {
        let (index, column) = ((gx / 6.0) as usize, gx as usize % 6);
        if index < title.len()
            && column < 5
            && glyph(title[index])[gy as usize] >> (4 - column) & 1 == 1
        {
            rgb = [0.98, 0.96, 0.9];
        }
    }
    image::Rgba([level(rgb[0]), level(rgb[1]), level(rgb[2]), 255])
}

// The processor's conversions, verbatim (they are private there).

fn srgb_to_linear(value: u8) -> f32 {
    let channel = value as f32 / 255.0;
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn linear_to_srgb_u8(value: f32) -> u8 {
    let channel = if value <= 0.0031308 {
        value * 12.92
    } else {
        1.055 * value.powf(1.0 / 2.4) - 0.055
    };
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn to_linear_f32(image: &RgbaImage) -> Vec<fir::pixels::F32x4> {
    let mut out = Vec::with_capacity(image.width() as usize * image.height() as usize);
    for pixel in image.as_raw().as_chunks::<4>().0 {
        let alpha = pixel[3] as f32 / 255.0;
        out.push(fir::pixels::F32x4::new([
            srgb_to_linear(pixel[0]) * alpha,
            srgb_to_linear(pixel[1]) * alpha,
            srgb_to_linear(pixel[2]) * alpha,
            alpha,
        ]));
    }
    out
}

fn from_linear_f32(pixels: &[fir::pixels::F32x4]) -> Vec<u8> {
    let mut out = Vec::with_capacity(pixels.len() * 4);
    for pixel in pixels {
        let [r, g, b, a] = pixel.0;
        let alpha = a.clamp(0.0, 1.0);
        let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
        out.push(linear_to_srgb_u8((r * scale).clamp(0.0, 1.0)));
        out.push(linear_to_srgb_u8((g * scale).clamp(0.0, 1.0)));
        out.push(linear_to_srgb_u8((b * scale).clamp(0.0, 1.0)));
        out.push((alpha * 255.0).round() as u8);
    }
    out
}

fn box_options(use_alpha: bool) -> fir::ResizeOptions {
    fir::ResizeOptions::new()
        .resize_alg(fir::ResizeAlg::Convolution(fir::FilterType::Box))
        .use_alpha(use_alpha)
}

fn resizer(simd: bool) -> fir::Resizer {
    let mut resizer = fir::Resizer::new();
    if !simd {
        // SAFETY: `None` is the portable path every CPU supports.
        unsafe { resizer.set_cpu_extensions(fir::CpuExtensions::None) };
    }
    resizer
}

fn convolve_f32(
    src: &[fir::pixels::F32x4],
    (sw, sh): (u32, u32),
    (w, h): (u32, u32),
    simd: bool,
) -> Vec<fir::pixels::F32x4> {
    let src = fir::images::TypedImageRef::new(sw, sh, src).unwrap();
    let mut out = vec![fir::pixels::F32x4::default(); w as usize * h as usize];
    let mut dst = fir::images::TypedImage::from_pixels_slice(w, h, &mut out).unwrap();
    resizer(simd)
        .resize_typed(&src, &mut dst, &box_options(false))
        .unwrap();
    out
}

/// Candidate A: linear light in 16 bits through lookup tables, with fir's
/// own premultiply and divide.
struct U16Tables {
    to_linear: [u16; 256],
    to_srgb: Vec<u8>,
}

impl U16Tables {
    fn new() -> Self {
        Self {
            to_linear: std::array::from_fn(|v| (srgb_to_linear(v as u8) * 65535.0).round() as u16),
            to_srgb: (0..=65535u32)
                .map(|v| linear_to_srgb_u8(v as f32 / 65535.0))
                .collect(),
        }
    }

    fn to_linear(&self, image: &RgbaImage) -> Vec<fir::pixels::U16x4> {
        image
            .as_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|px| {
                fir::pixels::U16x4::new([
                    self.to_linear[usize::from(px[0])],
                    self.to_linear[usize::from(px[1])],
                    self.to_linear[usize::from(px[2])],
                    u16::from(px[3]) * 257,
                ])
            })
            .collect()
    }

    fn from_linear(&self, pixels: &[fir::pixels::U16x4]) -> Vec<u8> {
        let mut out = Vec::with_capacity(pixels.len() * 4);
        for px in pixels {
            let [r, g, b, a] = px.0;
            out.push(self.to_srgb[usize::from(r)]);
            out.push(self.to_srgb[usize::from(g)]);
            out.push(self.to_srgb[usize::from(b)]);
            out.push(((u32::from(a) + 128) / 257) as u8);
        }
        out
    }
}

fn convolve_u16(
    src: &[fir::pixels::U16x4],
    (sw, sh): (u32, u32),
    (w, h): (u32, u32),
    simd: bool,
) -> Vec<fir::pixels::U16x4> {
    let src = fir::images::TypedImageRef::new(sw, sh, src).unwrap();
    let mut out = vec![fir::pixels::U16x4::default(); w as usize * h as usize];
    let mut dst = fir::images::TypedImage::from_pixels_slice(w, h, &mut out).unwrap();
    resizer(simd)
        .resize_typed(&src, &mut dst, &box_options(true))
        .unwrap();
    out
}

fn resize_u8(
    src: &RgbaImage,
    (w, h): (u32, u32),
    alg: fir::ResizeAlg,
    use_alpha: bool,
    simd: bool,
) -> Vec<u8> {
    let src_view = fir::images::ImageRef::new(
        src.width(),
        src.height(),
        src.as_raw(),
        fir::PixelType::U8x4,
    )
    .unwrap();
    let mut dst = fir::images::Image::new(w, h, fir::PixelType::U8x4);
    resizer(simd)
        .resize(
            &src_view,
            &mut dst,
            &fir::ResizeOptions::new()
                .resize_alg(alg)
                .use_alpha(use_alpha),
        )
        .unwrap();
    dst.into_vec()
}

/// Largest per-channel difference, and how many pixels differ at all.
fn difference(a: &[u8], b: &[u8]) -> (u8, usize, usize) {
    assert_eq!(a.len(), b.len());
    let mut max = 0;
    let mut differing = 0;
    for (x, y) in a.as_chunks::<4>().0.iter().zip(b.as_chunks::<4>().0) {
        let d = (0..4).map(|c| x[c].abs_diff(y[c])).max().unwrap();
        max = max.max(d);
        differing += usize::from(d > 0);
    }
    (max, differing, a.len() / 4)
}

/// Posters (2000x3000 to w250 and w70) and backgrounds (3840x2160 to
/// w1280), as `title_image_store` asks for them.
fn cases() -> [((u32, u32), u32); 3] {
    [
        ((2000, 3000), 250),
        ((2000, 3000), 70),
        ((3840, 2160), 1280),
    ]
}

#[test]
#[ignore = "timing run, not a check"]
fn artwork_resize_timings_single_thread() {
    let probe = fir::Resizer::new();
    println!("Resizer::cpu_extensions() = {:?}", probe.cpu_extensions());
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    let tables = U16Tables::new();
    pool(1).install(|| {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, Source::Noise);
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            // 1. Current path, split and whole.
            let linear = to_linear_f32(&src);
            let resized = convolve_f32(&linear, (sw, sh), (tw, th), true);
            row(
                &format!("{tag} current: sRGB->linear f32 (powf)"),
                time(|| to_linear_f32(&src)),
            );
            row(
                &format!("{tag} current: F32x4 box convolution"),
                time(|| convolve_f32(&linear, (sw, sh), (tw, th), true)),
            );
            row(
                &format!("{tag} current: linear->sRGB"),
                time(|| from_linear_f32(&resized)),
            );
            row(
                &format!("{tag} current: processor::resize_rgba_linear_box total"),
                time(|| processor::resize_rgba_linear_box(&src, tw, th).unwrap()),
            );
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            row(
                &format!("{tag} raster::artwork::resize total (LUT in)"),
                time(|| raster_resize(view, tw, th).unwrap()),
            );
            // 2. Forced portable code.
            row(
                &format!("{tag} F32x4 box convolution, CpuExtensions::None"),
                time(|| convolve_f32(&linear, (sw, sh), (tw, th), false)),
            );
            // 3. Candidate A.
            let linear16 = tables.to_linear(&src);
            let resized16 = convolve_u16(&linear16, (sw, sh), (tw, th), true);
            row(
                &format!("{tag} U16x4: sRGB->linear u16 (table)"),
                time(|| tables.to_linear(&src)),
            );
            row(
                &format!("{tag} U16x4: box convolution + premultiply/divide, NEON"),
                time(|| convolve_u16(&linear16, (sw, sh), (tw, th), true)),
            );
            row(
                &format!("{tag} U16x4: box convolution + premultiply/divide, None"),
                time(|| convolve_u16(&linear16, (sw, sh), (tw, th), false)),
            );
            row(
                &format!("{tag} U16x4: linear u16->sRGB (table)"),
                time(|| tables.from_linear(&resized16)),
            );
            row(
                &format!("{tag} U16x4 total"),
                time(|| {
                    let l = tables.to_linear(&src);
                    let r = convolve_u16(&l, (sw, sh), (tw, th), true);
                    tables.from_linear(&r)
                }),
            );
            // 4. Ceiling: sRGB-space U8x4 box.
            let box_alg = fir::ResizeAlg::Convolution(fir::FilterType::Box);
            row(
                &format!("{tag} U8x4 sRGB box (reference), NEON"),
                time(|| resize_u8(&src, (tw, th), box_alg, true, true)),
            );
            row(
                &format!("{tag} U8x4 sRGB box (reference), None"),
                time(|| resize_u8(&src, (tw, th), box_alg, true, false)),
            );
        }
    });
}

#[test]
#[ignore = "timing run, not a check"]
fn artwork_resize_timings_four_concurrent() {
    println!("Four resizes at once on a 4-thread scry-aw pool; time for the batch.");
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    let tables = U16Tables::new();
    let pool = pool(4);
    for ((sw, sh), tw) in cases() {
        let th = processor::scaled_height(sw, sh, tw);
        let src = source(sw, sh, Source::Noise);
        let tag = format!("{sw}x{sh}->{tw}x{th}");
        let batch = |run: &(dyn Fn() + Sync)| time(|| pool.broadcast(|_| run()));
        row(
            &format!("{tag} current total x4"),
            batch(&|| {
                std::hint::black_box(processor::resize_rgba_linear_box(&src, tw, th).unwrap());
            }),
        );
        row(
            &format!("{tag} current, CpuExtensions::None x4"),
            batch(&|| {
                let l = to_linear_f32(&src);
                let r = convolve_f32(&l, (sw, sh), (tw, th), false);
                std::hint::black_box(from_linear_f32(&r));
            }),
        );
        row(
            &format!("{tag} U16x4 total x4"),
            batch(&|| {
                let l = tables.to_linear(&src);
                let r = convolve_u16(&l, (sw, sh), (tw, th), true);
                std::hint::black_box(tables.from_linear(&r));
            }),
        );
        row(
            &format!("{tag} U8x4 sRGB box x4"),
            batch(&|| {
                std::hint::black_box(resize_u8(
                    &src,
                    (tw, th),
                    fir::ResizeAlg::Convolution(fir::FilterType::Box),
                    true,
                    true,
                ));
            }),
        );
    }
}

#[test]
#[ignore = "pixel comparison run, not a check"]
fn u16_candidate_pixel_difference() {
    println!("| source | case | max channel diff | pixels differing |");
    println!("|---|---|---|---|");
    let tables = U16Tables::new();
    for kind in [Source::Gradient, Source::Noise, Source::SoftTranslucent] {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, kind);
            let current = processor::resize_rgba_linear_box(&src, tw, th).unwrap();
            let l = tables.to_linear(&src);
            let candidate = tables.from_linear(&convolve_u16(&l, (sw, sh), (tw, th), true));
            let (max, differing, total) = difference(current.as_raw(), &candidate);
            println!(
                "| {kind:?} | {sw}x{sh}->{tw}x{th} | {max} | {differing} of {total} ({:.2}%) |",
                differing as f64 * 100.0 / total as f64
            );
        }
    }
}

#[test]
#[ignore = "timing run, not a check"]
fn overlay_resize_timings_and_difference() {
    use image::imageops::{FilterType, resize};
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    let mut diffs = Vec::new();
    // Preview: a poster to PREVIEW_WIDTH x PREVIEW_HEIGHT with Triangle.
    // Logos: a translucent logo into LOGO_BOX (700x460) and down to
    // MAX_COLLECTION_LOGO_DIMENSION (1400) with Lanczos3.
    let cases = [
        (
            "preview 2000x3000->500x750",
            (2000, 3000),
            (500, 750),
            Source::Noise,
            false,
        ),
        (
            "logo 1400x600->700x300",
            (1400, 600),
            (700, 300),
            Source::SoftTranslucent,
            true,
        ),
        (
            "logo cap 2800x1200->1400x600",
            (2800, 1200),
            (1400, 600),
            Source::SoftTranslucent,
            true,
        ),
    ];
    pool(1).install(|| {
        for (label, (sw, sh), (tw, th), kind, lanczos) in cases {
            let src = source(sw, sh, kind);
            let (filter, fir_filter, names) = if lanczos {
                (
                    FilterType::Lanczos3,
                    fir::FilterType::Lanczos3,
                    ("Lanczos3", "Lanczos3"),
                )
            } else {
                (
                    FilterType::Triangle,
                    fir::FilterType::Bilinear,
                    ("Triangle", "Bilinear"),
                )
            };
            let alg = fir::ResizeAlg::Convolution(fir_filter);
            row(
                &format!("{label} image::imageops::resize {}", names.0),
                time(|| resize(&src, tw, th, filter)),
            );
            let exact_filter = if lanczos {
                super::sample::Filter::Lanczos3
            } else {
                super::sample::Filter::Triangle
            };
            let picture = super::Rgba8::from_vec(sw, sh, src.as_raw().clone()).unwrap();
            row(
                &format!("{label} raster::sample::resample {exact_filter:?}"),
                time(|| super::sample::resample(&picture, tw, th, exact_filter).unwrap()),
            );
            diffs.push((
                format!("{label} {} vs raster::sample {exact_filter:?}", names.0),
                difference(
                    resize(&src, tw, th, filter).as_raw(),
                    super::sample::resample(&picture, tw, th, exact_filter)
                        .unwrap()
                        .as_bytes(),
                ),
            ));
            for use_alpha in [false, true] {
                row(
                    &format!("{label} fir U8x4 {} use_alpha={use_alpha}", names.1),
                    time(|| resize_u8(&src, (tw, th), alg, use_alpha, true)),
                );
                let old = resize(&src, tw, th, filter);
                let new = resize_u8(&src, (tw, th), alg, use_alpha, true);
                diffs.push((
                    format!(
                        "{label} {} vs fir {} use_alpha={use_alpha}",
                        names.0, names.1
                    ),
                    difference(old.as_raw(), &new),
                ));
            }
        }
    });
    println!("| comparison | max channel diff | pixels differing |");
    println!("|---|---|---|");
    for (label, (max, differing, total)) in diffs {
        println!("| {label} | {max} | {differing} of {total} |");
    }
}

/// The raster path before banding: one LUT-converted linear copy of the
/// whole source, one `fir` call, then the conversion out.
fn lut_whole(src: &RgbaImage, (w, h): (u32, u32)) -> Vec<u8> {
    let linear = lut_linear(src);
    from_linear_f32(&convolve_f32(&linear, src.dimensions(), (w, h), true))
}

fn lut_linear(src: &RgbaImage) -> Vec<fir::pixels::F32x4> {
    let lut: [f32; 256] = std::array::from_fn(|v| srgb_to_linear(v as u8));
    src.as_raw()
        .as_chunks::<4>()
        .0
        .iter()
        .map(|px| {
            let alpha = f32::from(px[3]) / 255.0;
            fir::pixels::F32x4::new([
                lut[usize::from(px[0])] * alpha,
                lut[usize::from(px[1])] * alpha,
                lut[usize::from(px[2])] * alpha,
                alpha,
            ])
        })
        .collect()
}

#[test]
#[ignore = "timing run, not a check"]
fn banded_resize_breakdown() {
    use super::artwork::resize_many;
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    pool(1).install(|| {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, Source::Noise);
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            let linear = lut_linear(&src);
            let resized = convolve_f32(&linear, (sw, sh), (tw, th), true);
            row(&format!("{tag} whole: LUT in, full-size F32x4 copy"), time(|| lut_linear(&src)));
            row(
                &format!("{tag} whole: F32x4 box convolution"),
                time(|| convolve_f32(&linear, (sw, sh), (tw, th), true)),
            );
            row(&format!("{tag} whole: linear->sRGB out"), time(|| from_linear_f32(&resized)));
            row(&format!("{tag} before: whole-copy raster total"), time(|| lut_whole(&src, (tw, th))));
            row(
                &format!("{tag} after: banded raster::artwork::resize total"),
                time(|| raster_resize(view, tw, th).unwrap()),
            );
            println!(
                "| {tag} peak full-size buffers | before {:.1} MiB (RGBA {:.1} + linear {:.1}), after {:.1} MiB (RGBA) + column buffer {:.1} MiB + band {:.2} MiB | |",
                (sw as f64 * sh as f64 * 20.0) / 1048576.0,
                (sw as f64 * sh as f64 * 4.0) / 1048576.0,
                (sw as f64 * sh as f64 * 16.0) / 1048576.0,
                (sw as f64 * sh as f64 * 4.0) / 1048576.0,
                (tw as f64 * sh as f64 * 16.0) / 1048576.0,
                (sw as f64 * 32.0 * 16.0) / 1048576.0,
            );
        }
        // A poster's two variants, as build_width_variants asks for them.
        let src = source(2000, 3000, Source::Noise);
        let view = Rgba8View::new(2000, 3000, src.as_raw()).unwrap();
        let sizes = [(250, 375), (70, 105)];
        row(
            "2000x3000 w250+w70 before: two whole-copy resizes sharing one copy",
            time(|| {
                let linear = lut_linear(&src);
                sizes.map(|size| from_linear_f32(&convolve_f32(&linear, (2000, 3000), size, true)))
            }),
        );
        row(
            "2000x3000 w250+w70 after: one banded pass for both",
            time(|| resize_many(view, &sizes).unwrap()),
        );
    });
    // Byte identity with the processor on every source and case.
    for kind in [
        Source::Gradient,
        Source::Noise,
        Source::SoftTranslucent,
        Source::PhotoLike,
    ] {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, kind);
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            let current = processor::resize_rgba_linear_box(&src, tw, th).unwrap();
            assert_eq!(
                raster_resize(view, tw, th).unwrap().as_bytes(),
                current.as_raw().as_slice(),
                "{kind:?} {sw}x{sh}->{tw}"
            );
        }
    }
    println!("banded output is byte-identical to processor::resize_rgba_linear_box on all sources");
}

// The area shrink from the overlay branch, copied verbatim apart from
// returning bytes; test-only, for the comparison below.

#[derive(Clone, Copy)]
struct AreaSpan {
    first: usize,
    weight: f32,
    next_weight: f32,
}

fn area_spans(source: u32, output: u32) -> Vec<AreaSpan> {
    let scale = f64::from(source) / f64::from(output);
    (0..source)
        .map(|index| {
            let start = f64::from(index);
            let first = ((start / scale) as usize).min(output as usize - 1);
            let boundary = (first as f64 + 1.0) * scale;
            let weight = (start + 1.0).min(boundary) - start;
            let next_weight = if first + 1 < output as usize {
                (start + 1.0 - boundary).max(0.0)
            } else {
                0.0
            };
            AreaSpan {
                first,
                weight: weight as f32,
                next_weight: next_weight as f32,
            }
        })
        .collect()
}

fn shrink_rgba_linear_area(
    rgba: &[u8],
    (width, height): (u32, u32),
    (out_width, out_height): (u32, u32),
) -> Vec<u8> {
    let linear: [f32; 256] = std::array::from_fn(|v| srgb_to_linear(v as u8));
    let columns = area_spans(width, out_width);
    let rows = area_spans(height, out_height);
    let area = (f64::from(width) / f64::from(out_width) * f64::from(height) / f64::from(out_height))
        as f32;
    let out_row_len = out_width as usize;
    let mut source_row = vec![[0f32; 4]; out_row_len];
    let mut current = vec![[0f32; 4]; out_row_len];
    let mut following = vec![[0f32; 4]; out_row_len];
    let mut out = Vec::with_capacity(out_row_len * out_height as usize * 4);
    let mut current_index = 0usize;
    let emit = |row: &[[f32; 4]], out: &mut Vec<u8>| {
        for sums in row {
            let alpha = (sums[3] / area).clamp(0.0, 1.0);
            let scale = if alpha > 0.00001 {
                1.0 / (alpha * area)
            } else {
                0.0
            };
            for &channel in &sums[..3] {
                out.push(linear_to_srgb_u8((channel * scale).clamp(0.0, 1.0)));
            }
            out.push((alpha * 255.0).round() as u8);
        }
    };
    for (pixels, row_span) in rgba.chunks_exact(width as usize * 4).zip(&rows) {
        while row_span.first > current_index {
            emit(&current, &mut out);
            std::mem::swap(&mut current, &mut following);
            following.fill([0.0; 4]);
            current_index += 1;
        }
        source_row.fill([0.0; 4]);
        for (pixel, column) in pixels.as_chunks::<4>().0.iter().zip(&columns) {
            let alpha = f32::from(pixel[3]) / 255.0;
            let value = [
                linear[usize::from(pixel[0])] * alpha,
                linear[usize::from(pixel[1])] * alpha,
                linear[usize::from(pixel[2])] * alpha,
                alpha,
            ];
            let first = &mut source_row[column.first];
            for channel in 0..4 {
                first[channel] += value[channel] * column.weight;
            }
            if column.next_weight > 0.0 {
                let next = &mut source_row[column.first + 1];
                for channel in 0..4 {
                    next[channel] += value[channel] * column.next_weight;
                }
            }
        }
        for (sums, value) in current.iter_mut().zip(&source_row) {
            for channel in 0..4 {
                sums[channel] += value[channel] * row_span.weight;
            }
        }
        if row_span.next_weight > 0.0 {
            for (sums, value) in following.iter_mut().zip(&source_row) {
                for channel in 0..4 {
                    sums[channel] += value[channel] * row_span.next_weight;
                }
            }
        }
    }
    while current_index < out_height as usize {
        emit(&current, &mut out);
        std::mem::swap(&mut current, &mut following);
        following.fill([0.0; 4]);
        current_index += 1;
    }
    out
}

#[test]
#[ignore = "timing and pixel comparison run, not a check"]
fn area_shrink_against_box_resize() {
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    pool(1).install(|| {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, Source::Noise);
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            row(
                &format!("{tag} processor::resize_rgba_linear_box"),
                time(|| processor::resize_rgba_linear_box(&src, tw, th).unwrap()),
            );
            row(
                &format!("{tag} banded raster resize"),
                time(|| raster_resize(view, tw, th).unwrap()),
            );
            row(
                &format!("{tag} shrink_rgba_linear_area"),
                time(|| shrink_rgba_linear_area(src.as_raw(), (sw, sh), (tw, th))),
            );
        }
    });
    println!("| source | case | max channel diff | pixels differing |");
    println!("|---|---|---|---|");
    for kind in [
        Source::Noise,
        Source::Gradient,
        Source::SoftTranslucent,
        Source::PhotoLike,
    ] {
        for ((sw, sh), tw) in cases() {
            let th = processor::scaled_height(sw, sh, tw);
            let src = source(sw, sh, kind);
            let current = processor::resize_rgba_linear_box(&src, tw, th).unwrap();
            let area = shrink_rgba_linear_area(src.as_raw(), (sw, sh), (tw, th));
            let (max, differing, total) = difference(current.as_raw(), &area);
            println!(
                "| {kind:?} | {sw}x{sh}->{tw}x{th} | {max} | {differing} of {total} ({:.2}%) |",
                differing as f64 * 100.0 / total as f64
            );
        }
    }
}

#[test]
#[ignore = "timing run, not a check"]
fn orient_timings() {
    use super::Rgba8;
    use super::orient::orient;
    let src = source(2000, 3000, Source::Noise);
    let picture = Rgba8::from_vec(2000, 3000, src.as_raw().clone()).unwrap();
    let dynamic = image::DynamicImage::ImageRgba8(src.clone());
    println!("2000x3000 RGBA; each run includes cloning the source, timed alone first.");
    println!("| case | median ms | min ms |");
    println!("|---|---|---|");
    pool(1).install(|| {
        row("clone Rgba8", time(|| picture.clone()));
        row("clone DynamicImage", time(|| dynamic.clone()));
        for orientation in 2..=8u16 {
            row(
                &format!("orientation {orientation} raster::orient"),
                time(|| orient(picture.clone(), orientation)),
            );
            row(
                &format!("orientation {orientation} image ops (processor::apply_orientation)"),
                time(|| {
                    let image = dynamic.clone();
                    match orientation {
                        2 => image.fliph(),
                        3 => image.rotate180(),
                        4 => image.flipv(),
                        5 => image.rotate90().fliph(),
                        6 => image.rotate90(),
                        7 => image.rotate270().fliph(),
                        _ => image.rotate270(),
                    }
                }),
            );
            assert_eq!(
                orient(picture.clone(), orientation).as_bytes(),
                {
                    let image = dynamic.clone();
                    match orientation {
                        2 => image.fliph(),
                        3 => image.rotate180(),
                        4 => image.flipv(),
                        5 => image.rotate90().fliph(),
                        6 => image.rotate90(),
                        7 => image.rotate270().fliph(),
                        _ => image.rotate270(),
                    }
                }
                .to_rgba8()
                .as_raw()
                .as_slice(),
                "orientation {orientation}"
            );
        }
    });
}

fn lut() -> [f32; 256] {
    std::array::from_fn(|v| srgb_to_linear(v as u8))
}

/// Per-stage costs of the banded resize, each measured as the difference
/// between two cumulative runs so the stages sum to the last one.
fn stage_table(kind: Source) {
    println!("Source {kind:?}");
    println!("| case | stage | median ms | x 200,000 images (min) |");
    println!("|---|---|---|---|");
    let lut = lut();
    for ((sw, sh), tw) in cases() {
        let th = processor::scaled_height(sw, sh, tw);
        let src = source(sw, sh, kind);
        let raw = src.as_raw();
        let view = Rgba8View::new(sw, sh, raw).unwrap();
        let tag = format!("{sw}x{sh}->{tw}x{th}");
        let options = box_options(false);
        let read = time(|| {
            let mut acc = 0u32;
            for px in raw.as_chunks::<4>().0 {
                acc = acc.wrapping_add(u32::from_le_bytes(*px));
            }
            acc
        })
        .0;
        let lookups = time(|| {
            let mut acc = [0f32; 4];
            for px in raw.as_chunks::<4>().0 {
                acc[0] += lut[usize::from(px[0])];
                acc[1] += lut[usize::from(px[1])];
                acc[2] += lut[usize::from(px[2])];
                acc[3] += f32::from(px[3]);
            }
            acc
        })
        .0;
        let premultiply = time(|| {
            let mut acc = [0f32; 4];
            for px in raw.as_chunks::<4>().0 {
                let alpha = f32::from(px[3]) / 255.0;
                acc[0] += lut[usize::from(px[0])] * alpha;
                acc[1] += lut[usize::from(px[1])] * alpha;
                acc[2] += lut[usize::from(px[2])] * alpha;
                acc[3] += alpha;
            }
            acc
        })
        .0;
        let convert_bands = |horizontal: bool| {
            let mut columns =
                horizontal.then(|| vec![fir::pixels::F32x4::default(); tw as usize * sh as usize]);
            let mut band = Vec::with_capacity(sw as usize * 32);
            let mut resizer = fir::Resizer::new();
            for top in (0..sh).step_by(32) {
                let rows = 32.min(sh - top);
                band.clear();
                for y in top..top + rows {
                    for px in view.row(y).as_chunks::<4>().0 {
                        let alpha = f32::from(px[3]) / 255.0;
                        band.push(fir::pixels::F32x4::new([
                            lut[usize::from(px[0])] * alpha,
                            lut[usize::from(px[1])] * alpha,
                            lut[usize::from(px[2])] * alpha,
                            alpha,
                        ]));
                    }
                }
                std::hint::black_box(&band);
                if let Some(columns) = &mut columns {
                    let src = fir::images::TypedImageRef::new(sw, rows, &band).unwrap();
                    let start = top as usize * tw as usize;
                    let slice = &mut columns[start..start + rows as usize * tw as usize];
                    let mut dst =
                        fir::images::TypedImage::from_pixels_slice(tw, rows, slice).unwrap();
                    resizer.resize_typed(&src, &mut dst, &options).unwrap();
                }
            }
            columns
        };
        let band_write = time(|| convert_bands(false)).0;
        let column_alloc =
            time(|| vec![fir::pixels::F32x4::default(); tw as usize * sh as usize]).0;
        let horizontal = time(|| convert_bands(true)).0;
        let columns = convert_bands(true).unwrap();
        let vertical = time(|| {
            let src = fir::images::TypedImageRef::new(tw, sh, &columns).unwrap();
            let mut out = vec![fir::pixels::F32x4::default(); tw as usize * th as usize];
            let mut dst = fir::images::TypedImage::from_pixels_slice(tw, th, &mut out).unwrap();
            fir::Resizer::new()
                .resize_typed(&src, &mut dst, &options)
                .unwrap();
            out
        })
        .0;
        let resized = convolve_f32(&lut_linear(&src), (sw, sh), (tw, th), true);
        let unpremultiply = time(|| {
            let mut acc = 0f32;
            for px in &resized {
                let [r, g, b, a] = px.0;
                let alpha = a.clamp(0.0, 1.0);
                let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
                acc += (r * scale).clamp(0.0, 1.0)
                    + (g * scale).clamp(0.0, 1.0)
                    + (b * scale).clamp(0.0, 1.0)
                    + (alpha * 255.0).round();
            }
            acc
        })
        .0;
        let encode = time(|| {
            let mut acc = 0u32;
            for px in &resized {
                let [r, g, b, a] = px.0;
                let alpha = a.clamp(0.0, 1.0);
                let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
                acc += u32::from(linear_to_srgb_u8((r * scale).clamp(0.0, 1.0)))
                    + u32::from(linear_to_srgb_u8((g * scale).clamp(0.0, 1.0)))
                    + u32::from(linear_to_srgb_u8((b * scale).clamp(0.0, 1.0)))
                    + u32::from((alpha * 255.0).round() as u8);
            }
            acc
        })
        .0;
        let write = time(|| from_linear_f32(&resized)).0;
        let total = time(|| raster_resize(view, tw, th).unwrap()).0;
        let stages = [
            ("source read", read),
            ("sRGB->linear table lookups", lookups - read),
            ("premultiply", premultiply - lookups),
            ("float band write", band_write - premultiply),
            ("column buffer allocation", column_alloc),
            (
                "horizontal convolution",
                horizontal - band_write - column_alloc,
            ),
            ("vertical convolution (incl. output buffer)", vertical),
            ("un-premultiply", unpremultiply),
            ("linear->sRGB (powf)", encode - unpremultiply),
            ("output write", write - encode),
        ];
        let mut sum = 0.0;
        for (name, ms) in stages {
            sum += ms;
            println!(
                "| {tag} | {name} | {ms:.2} | {:.0} |",
                ms * 200_000.0 / 60_000.0
            );
        }
        println!(
            "| {tag} | sum of stages | {sum:.2} | {:.0} |",
            sum * 200_000.0 / 60_000.0
        );
        println!(
            "| {tag} | measured artwork::resize | {total:.2} | {:.0} |",
            total * 200_000.0 / 60_000.0
        );
    }
}

#[test]
#[ignore = "timing run, not a check"]
fn resize_stage_table() {
    pool(1).install(|| {
        stage_table(Source::Noise);
        stage_table(Source::SoftTranslucent);
    });
}

/// The banded `fast_image_resize` version `linear_box` replaced: one column
/// buffer per size, `width` by the source height.
const FIR_BAND_ROWS: u32 = 32;

fn fir_resize_failed(err: impl std::fmt::Display) -> AppError {
    AppError::Repository(format!("failed to resize image: {err}"))
}

/// Box-resizes `picture` to each of `sizes` in premultiplied linear light.
///
/// The colour is multiplied by alpha on the way in and divided once at the
/// end, so `fir`'s own alpha handling stays off. `fir` filters `f32` pixels
/// across each row first and then down each column; this runs the same two
/// passes as separate calls. Bands of source rows are converted and filtered
/// across into one column buffer per size, `width` by the source height, and
/// each column buffer is then filtered down. The output matches one `fir`
/// call over a whole linear-light copy, without that copy ever existing.
fn banded_fir_resize_many(picture: Rgba8View<'_>, sizes: &[(u32, u32)]) -> AppResult<Vec<Rgba8>> {
    if sizes.is_empty() {
        return Ok(Vec::new());
    }
    let (source_width, source_height) = (picture.width(), picture.height());
    let lut = fir_srgb_to_linear_table();
    let options = fir::ResizeOptions::new()
        .resize_alg(fir::ResizeAlg::Convolution(fir::FilterType::Box))
        .use_alpha(false);
    let mut resizer = fir::Resizer::new();
    let mut columns: Vec<Vec<fir::pixels::F32x4>> = sizes
        .iter()
        .map(|&(width, _)| {
            vec![fir::pixels::F32x4::default(); width as usize * source_height as usize]
        })
        .collect();
    let mut band = Vec::with_capacity(source_width as usize * FIR_BAND_ROWS as usize);
    for top in (0..source_height).step_by(FIR_BAND_ROWS as usize) {
        let rows = FIR_BAND_ROWS.min(source_height - top);
        band.clear();
        for y in top..top + rows {
            for pixel in picture.row(y).as_chunks::<4>().0 {
                let alpha = f32::from(pixel[3]) / 255.0;
                band.push(fir::pixels::F32x4::new([
                    lut[usize::from(pixel[0])] * alpha,
                    lut[usize::from(pixel[1])] * alpha,
                    lut[usize::from(pixel[2])] * alpha,
                    alpha,
                ]));
            }
        }
        let src = fir::images::TypedImageRef::new(source_width, rows, &band)
            .map_err(fir_resize_failed)?;
        for (&(width, _), column) in sizes.iter().zip(&mut columns) {
            let start = top as usize * width as usize;
            let slice = &mut column[start..start + rows as usize * width as usize];
            let mut dst = fir::images::TypedImage::from_pixels_slice(width, rows, slice)
                .map_err(fir_resize_failed)?;
            resizer
                .resize_typed(&src, &mut dst, &options)
                .map_err(fir_resize_failed)?;
        }
    }
    drop(band);
    let mut out = Vec::with_capacity(sizes.len());
    for (&(width, height), column) in sizes.iter().zip(columns) {
        let src = fir::images::TypedImageRef::new(width, source_height, &column)
            .map_err(fir_resize_failed)?;
        let mut pixels = vec![fir::pixels::F32x4::default(); width as usize * height as usize];
        let mut dst = fir::images::TypedImage::from_pixels_slice(width, height, &mut pixels)
            .map_err(fir_resize_failed)?;
        resizer
            .resize_typed(&src, &mut dst, &options)
            .map_err(fir_resize_failed)?;
        drop(column);
        out.push(fir_to_rgba8(width, height, &pixels)?);
    }
    Ok(out)
}

/// Premultiplied linear-light pixels back to straight-alpha sRGB.
fn fir_to_rgba8(width: u32, height: u32, pixels: &[fir::pixels::F32x4]) -> AppResult<Rgba8> {
    let mut rgba = Vec::with_capacity(pixels.len() * 4);
    for pixel in pixels {
        let [r, g, b, a] = pixel.0;
        let alpha = a.clamp(0.0, 1.0);
        let scale = if alpha > 0.00001 { 1.0 / alpha } else { 0.0 };
        rgba.push(linear_to_srgb_u8((r * scale).clamp(0.0, 1.0)));
        rgba.push(linear_to_srgb_u8((g * scale).clamp(0.0, 1.0)));
        rgba.push(linear_to_srgb_u8((b * scale).clamp(0.0, 1.0)));
        rgba.push((alpha * 255.0).round() as u8);
    }
    Rgba8::from_vec(width, height, rgba)
        .ok_or_else(|| AppError::Repository("resize produced no pixels".into()))
}

/// [`srgb_to_linear`] for every 8-bit value; the same `f32`s, computed
/// once per picture instead of once per sample.
fn fir_srgb_to_linear_table() -> [f32; 256] {
    std::array::from_fn(|value| srgb_to_linear(value as u8))
}

/// Live heap bytes on threads that opt in, and their high-water mark.
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;
    use std::sync::atomic::{AtomicIsize, Ordering};

    pub(super) struct Counting;

    thread_local! {
        static TRACKING: Cell<bool> = const { Cell::new(false) };
    }

    static CURRENT: AtomicIsize = AtomicIsize::new(0);
    static PEAK: AtomicIsize = AtomicIsize::new(0);

    fn tracking() -> bool {
        TRACKING.try_with(Cell::get).unwrap_or(false)
    }

    fn add(delta: isize) {
        if tracking() {
            let now = CURRENT.fetch_add(delta, Ordering::Relaxed) + delta;
            PEAK.fetch_max(now, Ordering::Relaxed);
        }
    }

    // SAFETY: every call is forwarded to `System` unchanged; the counters
    // only observe sizes.
    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc(layout) };
            if !ptr.is_null() {
                add(layout.size() as isize);
            }
            ptr
        }

        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            let ptr = unsafe { System.alloc_zeroed(layout) };
            if !ptr.is_null() {
                add(layout.size() as isize);
            }
            ptr
        }

        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            unsafe { System.dealloc(ptr, layout) };
            add(-(layout.size() as isize));
        }

        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
            let new = unsafe { System.realloc(ptr, layout, new_size) };
            if !new.is_null() {
                add(new_size as isize - layout.size() as isize);
            }
            new
        }
    }

    /// `run`'s result and the most heap it held live at once on this
    /// thread, counted from zero at the start (memory freed that was
    /// allocated before the start counts negative).
    pub(super) fn peak<T>(run: impl FnOnce() -> T) -> (T, usize) {
        CURRENT.store(0, Ordering::Relaxed);
        PEAK.store(0, Ordering::Relaxed);
        TRACKING.with(|t| t.set(true));
        let out = run();
        TRACKING.with(|t| t.set(false));
        (out, PEAK.load(Ordering::Relaxed).max(0) as usize)
    }
}

#[global_allocator]
static ALLOCATOR: counting::Counting = counting::Counting;

fn mib(bytes: usize) -> String {
    format!("{:.2} MiB", bytes as f64 / (1024.0 * 1024.0))
}

/// Time and peak heap of `run`, the peak taken from one extra run.
fn measured<T>(mut run: impl FnMut() -> T) -> (f64, usize) {
    let (median, _) = time(&mut run);
    let (out, peak) = counting::peak(&mut run);
    std::hint::black_box(out);
    (median, peak)
}

fn per_library(ms: f64) -> f64 {
    ms * 200_000.0 / 60_000.0
}

/// The row-at-a-time box resize, stage by stage, with peak heap, against
/// the banded `fast_image_resize` version and the processor.
#[test]
#[ignore = "timing run, not a check"]
fn linear_box_stage_table() {
    use super::linear_box::{run, stop};
    let stages: [(&str, u8); 9] = [
        ("target buffers and taps", stop::ALLOCATE),
        ("source read", stop::READ),
        ("sRGB->linear table lookups", stop::LOOKUP),
        ("premultiply", stop::PREMULTIPLY),
        ("horizontal convolution", stop::ACROSS),
        ("vertical convolution", stop::DOWN),
        ("un-premultiply / clamp", stop::UNPREMULTIPLY),
        ("linear->sRGB (threshold table)", stop::ENCODE),
        ("output write", stop::FULL),
    ];
    fn staged<const C: usize>(view: Rgba8View<'_>, sizes: &[(u32, u32)], s: u8) -> Vec<Rgba8> {
        match s {
            stop::ALLOCATE => run::<C, { stop::ALLOCATE }>(view, sizes),
            stop::READ => run::<C, { stop::READ }>(view, sizes),
            stop::LOOKUP => run::<C, { stop::LOOKUP }>(view, sizes),
            stop::PREMULTIPLY => run::<C, { stop::PREMULTIPLY }>(view, sizes),
            stop::ACROSS => run::<C, { stop::ACROSS }>(view, sizes),
            stop::DOWN => run::<C, { stop::DOWN }>(view, sizes),
            stop::UNPREMULTIPLY => run::<C, { stop::UNPREMULTIPLY }>(view, sizes),
            stop::ENCODE => run::<C, { stop::ENCODE }>(view, sizes),
            _ => run::<C, { stop::FULL }>(view, sizes),
        }
    }
    pool(1).install(|| {
        for kind in [Source::Noise, Source::SoftTranslucent] {
            let opaque = matches!(kind, Source::Noise);
            println!("Source {kind:?} ({} channels)", if opaque { 3 } else { 4 });
            println!("| case | stage | median ms | x 200,000 images (min) |");
            println!("|---|---|---|---|");
            let mut totals = Vec::new();
            for ((sw, sh), tw) in cases() {
                let src = source(sw, sh, kind);
                let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
                let size = [(tw, processor::scaled_height(sw, sh, tw))];
                let tag = format!("{sw}x{sh}->{}x{}", size[0].0, size[0].1);
                let mut previous = 0.0;
                for (name, s) in stages {
                    let (ms, _) = if opaque {
                        time(|| staged::<3>(view, &size, s))
                    } else {
                        time(|| staged::<4>(view, &size, s))
                    };
                    let stage = (ms - previous).max(0.0);
                    previous = ms;
                    println!(
                        "| {tag} | {name} | {stage:.2} | {:.1} |",
                        per_library(stage)
                    );
                }
                println!(
                    "| {tag} | total (last cumulative run) | {previous:.2} | {:.1} |",
                    per_library(previous)
                );
                totals.push((tag, src, size));
            }
            println!("| case | path | median ms | x 200,000 (min) | peak heap |");
            println!("|---|---|---|---|---|");
            for (tag, src, size) in &totals {
                let (sw, sh) = src.dimensions();
                let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
                let print = |path: &str, (ms, peak): (f64, usize)| {
                    println!(
                        "| {tag} | {path} | {ms:.2} | {:.1} | {} |",
                        per_library(ms),
                        mib(peak)
                    );
                };
                print(
                    "linear_box (adopted)",
                    measured(|| super::linear_box::resize_many(view, size)),
                );
                if opaque {
                    print(
                        "linear_box forced 4-channel",
                        measured(|| run::<4, { stop::FULL }>(view, size)),
                    );
                }
                print(
                    "banded fast_image_resize (replaced)",
                    measured(|| banded_fir_resize_many(view, size).unwrap()),
                );
                print(
                    "processor::resize_rgba_linear_box",
                    measured(|| processor::resize_rgba_linear_box(src, size[0].0, size[0].1)),
                );
                let new = super::linear_box::resize_many(view, size);
                let old = processor::resize_rgba_linear_box(src, size[0].0, size[0].1).unwrap();
                assert_eq!(new[0].as_bytes(), old.as_raw().as_slice(), "{tag}");
            }
            // Five poster variants from one source.
            let (sw, sh) = (2000, 3000);
            let src = source(sw, sh, kind);
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            let sizes: Vec<(u32, u32)> = [70, 185, 250, 342, 500]
                .map(|w| (w, processor::scaled_height(sw, sh, w)))
                .to_vec();
            let tag = "2000x3000 five variants w70/185/250/342/500";
            let print = |path: &str, (ms, peak): (f64, usize)| {
                println!(
                    "| {tag} | {path} | {ms:.2} | {:.1} | {} |",
                    per_library(ms),
                    mib(peak)
                );
            };
            print(
                "linear_box, one pass",
                measured(|| super::linear_box::resize_many(view, &sizes)),
            );
            print(
                "linear_box, one call per size",
                measured(|| {
                    sizes
                        .iter()
                        .map(|&size| super::linear_box::resize_many(view, &[size]))
                        .collect::<Vec<_>>()
                }),
            );
            print(
                "banded fast_image_resize, one pass",
                measured(|| banded_fir_resize_many(view, &sizes).unwrap()),
            );
            print(
                "processor, one call per size",
                measured(|| {
                    sizes
                        .iter()
                        .map(|&(w, h)| processor::resize_rgba_linear_box(&src, w, h).unwrap())
                        .collect::<Vec<_>>()
                }),
            );
            let outputs: usize = sizes.iter().map(|&(w, h)| (w * h * 4) as usize).sum();
            println!("five-variant outputs alone: {}", mib(outputs));
        }
    });
}

/// Decode (and orient) and the proxy path, stage by stage, with peak heap.
#[test]
#[ignore = "timing run, not a check"]
fn load_and_proxy_tables() {
    use super::sample::{Filter, run, stop};
    let jpeg = |sw: u32, sh: u32| {
        let src = source(sw, sh, Source::PhotoLike);
        let rgb = image::DynamicImage::ImageRgba8(src).to_rgb8();
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
            .encode_image(&rgb)
            .unwrap();
        out
    };
    let png = |kind: Source| {
        let src = source(2000, 3000, kind);
        let mut out = Vec::new();
        image::DynamicImage::ImageRgba8(src)
            .write_to(&mut std::io::Cursor::new(&mut out), image::ImageFormat::Png)
            .unwrap();
        out
    };
    let max_pixels = 100_000_000;
    pool(1).install(|| {
        println!("| input | path | median ms | x 200,000 (min) | peak heap | beyond output |");
        println!("|---|---|---|---|---|---|");
        let inputs = [
            ("JPEG 2000x3000", jpeg(2000, 3000), 2000 * 3000 * 4),
            ("JPEG 3840x2160", jpeg(3840, 2160), 3840 * 2160 * 4),
            ("PNG 2000x3000 RGBA opaque", png(Source::PhotoLike), 2000 * 3000 * 4),
            (
                "PNG 2000x3000 RGBA translucent",
                png(Source::SoftTranslucent),
                2000 * 3000 * 4,
            ),
        ];
        for (name, bytes, output) in &inputs {
            let print = |path: &str, (ms, peak): (f64, usize)| {
                println!(
                    "| {name} | {path} | {ms:.2} | {:.1} | {} | {} |",
                    per_library(ms),
                    mib(peak),
                    mib(peak.saturating_sub(*output))
                );
            };
            print(
                "raster::artwork::load",
                measured(|| crate::media::images::pixels::load(bytes, max_pixels).unwrap()),
            );
            print(
                "processor::decode_artwork",
                measured(|| processor::decode_artwork(bytes).unwrap()),
            );
        }

        println!("Proxy path (opaque JPEG, Lanczos3), stage by stage");
        println!("| case | stage | median ms | x 200,000 (min) |");
        println!("|---|---|---|---|");
        let proxies = [
            ((2000, 3000), 70),
            ((2000, 3000), 185),
            ((2000, 3000), 300),
            ((3840, 2160), 1280),
        ];
        let mut totals = Vec::new();
        for ((sw, sh), tw) in proxies {
            let bytes = jpeg(sw, sh);
            let th = super::artwork::scaled_height(sw, sh, tw);
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            let decoded = super::jpeg::decode_jpeg(&bytes, max_pixels).unwrap();
            let stage = |name: &str, ms: f64| {
                println!("| {tag} | {name} | {ms:.2} | {:.1} |", per_library(ms));
            };
            stage(
                "JPEG decode (incl. RGB->RGBA expand)",
                time(|| super::jpeg::decode_jpeg(&bytes, max_pixels).unwrap()).0,
            );
            let clone = time(|| decoded.clone()).0;
            stage(
                "orient (orientation 1: no work)",
                (time(|| super::orient::orient(decoded.clone(), 1)).0 - clone).max(0.0),
            );
            let opaque = time(|| {
                decoded
                    .as_bytes()
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .all(|p| p[3] == 255)
            })
            .0;
            stage("opaque scan", opaque);
            let cumulative = [
                ("taps and output buffer", stop::ALLOCATE),
                ("vertical pass", stop::DOWN),
                ("horizontal pass", stop::ACROSS),
                ("clamp/round and write", stop::FULL),
            ];
            let mut previous = 0.0;
            for (name, s) in cumulative {
                let ms = match s {
                    stop::ALLOCATE => {
                        time(|| run::<3, { stop::ALLOCATE }>(&decoded, tw, th, Filter::Lanczos3)).0
                    }
                    stop::DOWN => {
                        time(|| run::<3, { stop::DOWN }>(&decoded, tw, th, Filter::Lanczos3)).0
                    }
                    stop::ACROSS => {
                        time(|| run::<3, { stop::ACROSS }>(&decoded, tw, th, Filter::Lanczos3)).0
                    }
                    _ => time(|| run::<3, { stop::FULL }>(&decoded, tw, th, Filter::Lanczos3)).0,
                };
                stage(name, (ms - previous).max(0.0));
                previous = ms;
            }
            let resized = super::proxy::lanczos3(&decoded, tw, th).unwrap();
            stage(
                "AVIF encode (speed 10, quality 60)",
                time(|| super::artwork::encode_avif(resized.view(), 10, 60).unwrap()).0,
            );
            // Not adopted: fast_image_resize's Lanczos3 on U8x4.
            let src = RgbaImage::from_raw(sw, sh, decoded.as_bytes().to_vec()).unwrap();
            let fir_alg = fir::ResizeAlg::Convolution(fir::FilterType::Lanczos3);
            let fir_ms = time(|| resize_u8(&src, (tw, th), fir_alg, false, true)).0;
            let (max, differing, of) = difference(
                &resize_u8(&src, (tw, th), fir_alg, false, true),
                resized.as_bytes(),
            );
            println!(
                "| {tag} | NOT ADOPTED: fast_image_resize U8x4 Lanczos3 (whole resize) | {fir_ms:.2} | {:.1} | max diff {max}, {differing} of {of} pixels |",
                per_library(fir_ms)
            );
            totals.push((tag, bytes, tw));
        }
        println!("| case | path | median ms | x 200,000 (min) | peak heap |");
        println!("|---|---|---|---|---|");
        for (tag, bytes, tw) in &totals {
            let print = |path: &str, (ms, peak): (f64, usize)| {
                println!(
                    "| {tag} | {path} | {ms:.2} | {:.1} | {} |",
                    per_library(ms),
                    mib(peak)
                );
            };
            print(
                "raster::proxy::encode_proxy_avif",
                measured(|| crate::media::images::pixels::encode_proxy_avif(bytes, *tw).unwrap()),
            );
            print(
                "image decode + imageops Lanczos3 (old resize, before AVIF)",
                measured(|| {
                    let image = processor::decode_artwork(bytes).unwrap();
                    let h = processor::scaled_height(image.width(), image.height(), *tw);
                    image::imageops::resize(&image, *tw, h, image::imageops::FilterType::Lanczos3)
                }),
            );
            print(
                "raster decode + exact Lanczos3 (same span)",
                measured(|| {
                    let picture = super::jpeg::decode_jpeg(bytes, max_pixels).unwrap();
                    let h = super::artwork::scaled_height(picture.width(), picture.height(), *tw);
                    super::proxy::lanczos3(&picture, *tw, h).unwrap()
                }),
            );
        }
    });
}

/// Orientation time and peak heap beyond the input, on 2000x3000.
#[test]
#[ignore = "timing run, not a check"]
fn orient_memory() {
    use super::orient::orient;
    let src = source(2000, 3000, Source::Noise);
    let picture = Rgba8::from_vec(2000, 3000, src.as_raw().clone()).unwrap();
    println!("| orientation | median ms (clone subtracted) | peak heap beyond the input |");
    println!("|---|---|---|");
    pool(1).install(|| {
        let clone = time(|| picture.clone()).0;
        for orientation in 2..=8u16 {
            let ms = time(|| orient(picture.clone(), orientation)).0 - clone;
            let input = picture.clone();
            let (_, peak) = counting::peak(move || orient(input, orientation));
            println!("| {orientation} | {ms:.2} | {} |", mib(peak));
        }
    });
}

/// The across pass alone, NEON against its portable form, on one row.
#[cfg(target_arch = "aarch64")]
#[test]
#[ignore = "timing run, not a check"]
fn across_kernels() {
    use super::linear_box::{across, across_scalar, box_taps};
    println!("| row | channels | NEON ms per 1,000 rows | portable ms per 1,000 rows |");
    println!("|---|---|---|---|");
    fn one<const C: usize>(from: u32, to: u32) {
        let source: Vec<f32> = (0..from as usize * C)
            .map(|i| (i % 255) as f32 / 255.0)
            .collect();
        let taps = box_taps(from, to);
        let mut out = vec![0f32; to as usize * C];
        let neon = time(|| {
            for _ in 0..1000 {
                across::<C>(&taps, std::hint::black_box(&source), &mut out);
            }
        })
        .0;
        let plain = time(|| {
            for _ in 0..1000 {
                across_scalar::<C>(&taps, std::hint::black_box(&source), &mut out);
            }
        })
        .0;
        println!("| {from}->{to} | {C} | {neon:.2} | {plain:.2} |");
    }
    pool(1).install(|| {
        for (from, to) in [(2000, 250), (2000, 70), (3840, 1280)] {
            one::<3>(from, to);
            one::<4>(from, to);
        }
    });
}

/// The decoder's opaque mark against scanning for it.
#[test]
#[ignore = "timing run, not a check"]
fn opaque_hint_saving() {
    println!("| case | scan every alpha ms | decoder's mark ms |");
    println!("|---|---|---|");
    pool(1).install(|| {
        for ((sw, sh), tw) in cases() {
            let src = source(sw, sh, Source::Noise);
            let unknown = Rgba8::from_vec(sw, sh, src.as_raw().clone()).unwrap();
            let known = unknown.clone().known_opaque();
            let size = [(tw, processor::scaled_height(sw, sh, tw))];
            let scan = time(|| super::linear_box::resize_many(unknown.view(), &size)).0;
            let mark = time(|| super::linear_box::resize_many(known.view(), &size)).0;
            println!("| {sw}x{sh}->{tw} resize | {scan:.2} | {mark:.2} |");
            let th = size[0].1;
            let scan =
                time(|| super::sample::resample(&unknown, tw, th, super::sample::Filter::Lanczos3))
                    .0;
            let mark =
                time(|| super::sample::resample(&known, tw, th, super::sample::Filter::Lanczos3)).0;
            println!("| {sw}x{sh}->{tw} proxy resample | {scan:.2} | {mark:.2} |");
        }
    });
}

fn photo_jpeg(width: u32, height: u32) -> Vec<u8> {
    let rgb = image::DynamicImage::ImageRgba8(source(width, height, Source::PhotoLike)).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
        .encode_image(&rgb)
        .unwrap();
    out
}

/// `jpeg` rewritten as a progressive JPEG by the local `jpegtran`, in
/// memory, without changing its coefficients.
fn progressive(jpeg: &[u8]) -> Option<Vec<u8>> {
    use std::io::Write;
    let mut child = std::process::Command::new("jpegtran")
        .args(["-progressive", "-copy", "none"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .ok()?;
    let mut stdin = child.stdin.take()?;
    let input = jpeg.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output().ok()?;
    writer.join().ok()?.ok()?;
    (out.status.success() && !out.stdout.is_empty()).then_some(out.stdout)
}

/// `decode_jpeg` with the decoder writing RGBA itself.
fn decode_jpeg_rgba(bytes: &[u8]) -> Rgba8 {
    use zune_core::bytestream::ZCursor;
    use zune_core::colorspace::ColorSpace;
    use zune_core::options::DecoderOptions;
    let options = DecoderOptions::default()
        .jpeg_set_out_colorspace(ColorSpace::RGBA)
        .set_max_width(usize::from(u16::MAX))
        .set_max_height(usize::from(u16::MAX));
    let mut decoder = zune_jpeg::JpegDecoder::new_with_options(ZCursor::new(bytes), options);
    decoder.decode_headers().unwrap();
    let (width, height) = decoder.dimensions().unwrap();
    let mut picture = Rgba8::new(width as u32, height as u32, u64::MAX).unwrap();
    assert_eq!(decoder.output_buffer_size(), Some(picture.as_bytes().len()));
    decoder.decode_into(picture.as_bytes_mut()).unwrap();
    picture
}

/// JPEG decoding: RGB then expanded in place, against RGBA from the
/// decoder; baseline and progressive; against `image`.
#[test]
#[ignore = "timing run, not a check"]
fn jpeg_decode_options() {
    println!("| input | path | median ms | x 200,000 (min) | peak heap | beyond output |");
    println!("|---|---|---|---|---|---|");
    pool(1).install(|| {
        for (sw, sh) in [(2000, 3000), (3840, 2160)] {
            let baseline = photo_jpeg(sw, sh);
            let progressive = progressive(&baseline);
            if progressive.is_none() {
                println!("jpegtran unavailable: progressive rows skipped");
            }
            let output = (sw * sh * 4) as usize;
            for (kind, bytes) in [("baseline", Some(baseline)), ("progressive", progressive)] {
                let Some(bytes) = bytes else { continue };
                let name = format!("{sw}x{sh} {kind} ({} KiB)", bytes.len() / 1024);
                let print = |path: &str, (ms, peak): (f64, usize)| {
                    println!(
                        "| {name} | {path} | {ms:.2} | {:.1} | {} | {} |",
                        per_library(ms),
                        mib(peak),
                        mib(peak.saturating_sub(output))
                    );
                };
                print(
                    "decode_jpeg (decoder writes RGBA)",
                    measured(|| super::jpeg::decode_jpeg(&bytes, u64::MAX).unwrap()),
                );
                print(
                    "bench copy, decoder writes RGBA",
                    measured(|| decode_jpeg_rgba(&bytes)),
                );
                print(
                    "processor::decode_artwork (image)",
                    measured(|| processor::decode_artwork(&bytes).unwrap()),
                );
                assert_eq!(
                    decode_jpeg_rgba(&bytes).as_bytes(),
                    super::jpeg::decode_jpeg(&bytes, u64::MAX)
                        .unwrap()
                        .as_bytes(),
                    "{name}"
                );
            }
        }
        if let Some((file, bytes, picture)) = sheet_poster() {
            let output = picture.as_bytes().len();
            let name = format!(
                "{file} {}x{} progressive ({} KiB)",
                picture.width(),
                picture.height(),
                bytes.len() / 1024
            );
            drop(picture);
            for (path, run) in [
                (
                    "decode_jpeg (decoder writes RGBA)",
                    measured(|| super::jpeg::decode_jpeg(&bytes, u64::MAX).unwrap()),
                ),
                (
                    "processor::decode_artwork (image)",
                    measured(|| processor::decode_artwork(&bytes).unwrap()),
                ),
            ] {
                let (ms, peak) = run;
                println!(
                    "| {name} | {path} | {ms:.2} | {:.1} | {} | {} |",
                    per_library(ms),
                    mib(peak),
                    mib(peak.saturating_sub(output))
                );
            }
        }
    });
}

/// Fractional-coverage box weights: each source sample weighted by the
/// share of it the output sample covers.
fn area_taps(from: u32, to: u32) -> Vec<super::linear_box::Tap> {
    let scale = f64::from(from) / f64::from(to);
    (0..to)
        .map(|out| {
            let lo = f64::from(out) * scale;
            let hi = (f64::from(out) + 1.0) * scale;
            let start = lo.floor() as usize;
            let end = (hi.ceil() as usize).min(from as usize).max(start + 1);
            let mut weights: Vec<f64> = (start..end)
                .map(|i| (hi.min(i as f64 + 1.0) - lo.max(i as f64)).max(0.0))
                .collect();
            let sum: f64 = weights.iter().sum();
            weights.iter_mut().for_each(|w| *w /= sum);
            super::linear_box::Tap { start, weights }
        })
        .collect()
}

/// Not adopted: the row-at-a-time path with fractional-coverage weights,
/// against today's box output and the area shrink.
#[test]
#[ignore = "timing run, not a check"]
fn area_mean_option() {
    use super::linear_box::{run, run_with_taps, stop};
    println!(
        "| source | case | box ms | area ms | area peak | vs box: max, pixels | vs shrink_rgba_linear_area: max, pixels |"
    );
    println!("|---|---|---|---|---|---|---|");
    pool(1).install(|| {
        for kind in [Source::PhotoLike, Source::Poster, Source::Noise, Source::Gradient, Source::SoftTranslucent, Source::Holes] {
            for ((sw, sh), tw) in cases() {
                let src = source(sw, sh, kind);
                let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
                let size = [(tw, processor::scaled_height(sw, sh, tw))];
                let opaque = view.is_opaque();
                let area = |v| {
                    if opaque {
                        run_with_taps::<3, { stop::FULL }>(v, &size, area_taps)
                    } else {
                        run_with_taps::<4, { stop::FULL }>(v, &size, area_taps)
                    }
                };
                let boxed = |v| {
                    if opaque {
                        run::<3, { stop::FULL }>(v, &size)
                    } else {
                        run::<4, { stop::FULL }>(v, &size)
                    }
                };
                let box_ms = time(|| boxed(view)).0;
                let (area_ms, area_peak) = measured(|| area(view));
                let area_out = area(view).pop().unwrap();
                let box_out = boxed(view).pop().unwrap();
                let shrink = shrink_rgba_linear_area(src.as_raw(), (sw, sh), size[0]);
                let (m1, d1, of) = difference(area_out.as_bytes(), box_out.as_bytes());
                let (m2, d2, _) = difference(area_out.as_bytes(), &shrink);
                println!(
                    "| {kind:?} | {sw}x{sh}->{}x{} | {box_ms:.2} | {area_ms:.2} | {} | {m1}, {d1} of {of} ({:.2}%) | {m2}, {d2} of {of} ({:.2}%) |",
                    size[0].0,
                    size[0].1,
                    mib(area_peak),
                    d1 as f64 * 100.0 / of as f64,
                    d2 as f64 * 100.0 / of as f64,
                );
            }
        }
    });
}

/// Not adopted: proxy copies through the box resize instead of Lanczos3.
#[test]
#[ignore = "timing run, not a check"]
fn proxy_through_linear_box_option() {
    println!(
        "| case | path | median ms | x 200,000 (min) | peak heap | pixels vs Lanczos3: max, share |"
    );
    println!("|---|---|---|---|---|---|");
    pool(1).install(|| {
        for ((sw, sh), tw) in [
            ((2000, 3000), 70),
            ((2000, 3000), 185),
            ((2000, 3000), 300),
            ((3840, 2160), 1280),
        ] {
            let bytes = photo_jpeg(sw, sh);
            let th = super::artwork::scaled_height(sw, sh, tw);
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            let lanczos = |bytes: &[u8]| {
                let picture = super::jpeg::decode_jpeg(bytes, u64::MAX).unwrap();
                let resized = super::proxy::lanczos3(&picture, tw, th).unwrap();
                drop(picture);
                super::artwork::encode_avif(resized.view(), 10, 60).unwrap()
            };
            let boxed = |bytes: &[u8]| {
                let picture = super::jpeg::decode_jpeg(bytes, u64::MAX).unwrap();
                let resized = super::linear_box::resize_many(picture.view(), &[(tw, th)])
                    .pop()
                    .unwrap();
                drop(picture);
                super::artwork::encode_avif(resized.view(), 10, 60).unwrap()
            };
            let picture = super::jpeg::decode_jpeg(&bytes, u64::MAX).unwrap();
            let a = super::proxy::lanczos3(&picture, tw, th).unwrap();
            let b = super::linear_box::resize_many(picture.view(), &[(tw, th)]).pop().unwrap();
            let (max, differing, of) = difference(a.as_bytes(), b.as_bytes());
            let resize_a = time(|| super::proxy::lanczos3(&picture, tw, th)).0;
            let resize_b = time(|| super::linear_box::resize_many(picture.view(), &[(tw, th)])).0;
            drop(picture);
            let (ms, peak) = measured(|| lanczos(&bytes));
            println!(
                "| {tag} | Lanczos3 (sample.rs), end to end; resize alone {resize_a:.2} | {ms:.2} | {:.1} | {} | |",
                per_library(ms),
                mib(peak)
            );
            let (ms, peak) = measured(|| boxed(&bytes));
            println!(
                "| {tag} | box in linear light (linear_box), end to end; resize alone {resize_b:.2} | {ms:.2} | {:.1} | {} | {max}, {differing} of {of} ({:.2}%) |",
                per_library(ms),
                mib(peak),
                differing as f64 * 100.0 / of as f64
            );
        }
    });
}

/// Turns `data`, `w` pixels by `h`, into its transpose in place, following
/// each permutation cycle once; `seen` marks the pixels already placed.
fn transpose_in_place(data: &mut [[u8; 4]], w: usize, h: usize) {
    let n = w * h;
    let mut seen = vec![0u64; n.div_ceil(64)];
    for start in 0..n {
        if seen[start / 64] >> (start % 64) & 1 == 1 {
            continue;
        }
        let mut at = start;
        let mut carried = data[start];
        loop {
            seen[at / 64] |= 1 << (at % 64);
            let next = (at % w) * h + at / w;
            if next == start {
                data[start] = carried;
                break;
            }
            std::mem::swap(&mut carried, &mut data[next]);
            at = next;
        }
    }
}

/// Not adopted: orientations 5 to 8 by an in-place transpose and flips.
fn orient_in_place(mut picture: Rgba8, orientation: u16) -> Rgba8 {
    let (w, h) = (picture.width() as usize, picture.height() as usize);
    let pixels = picture.data.as_chunks_mut::<4>().0;
    transpose_in_place(pixels, w, h);
    // Now `h` wide and `w` high.
    match orientation {
        5 => {}
        6 => pixels.chunks_exact_mut(h).for_each(<[_]>::reverse),
        7 => pixels.reverse(),
        _ => {
            for y in 0..w / 2 {
                let (top, bottom) = pixels.split_at_mut((w - 1 - y) * h);
                top[y * h..(y + 1) * h].swap_with_slice(&mut bottom[..h]);
            }
        }
    }
    picture.width = h as u32;
    picture.height = w as u32;
    picture
}

#[test]
#[ignore = "timing run, not a check"]
fn orient_in_place_option() {
    use super::orient::orient;
    let src = source(2000, 3000, Source::Noise);
    let picture = Rgba8::from_vec(2000, 3000, src.as_raw().clone()).unwrap();
    println!(
        "| orientation | tiled copy ms | tiled copy peak beyond input | in place ms | in place peak beyond input |"
    );
    println!("|---|---|---|---|---|");
    pool(1).install(|| {
        let clone = time(|| picture.clone()).0;
        for orientation in 5..=8u16 {
            assert_eq!(
                orient_in_place(picture.clone(), orientation).as_bytes(),
                orient(picture.clone(), orientation).as_bytes(),
                "orientation {orientation}"
            );
            let copy = time(|| orient(picture.clone(), orientation)).0 - clone;
            let input = picture.clone();
            let (_, copy_peak) = counting::peak(move || orient(input, orientation));
            let in_place = time(|| orient_in_place(picture.clone(), orientation)).0 - clone;
            let input = picture.clone();
            let (_, in_place_peak) = counting::peak(move || orient_in_place(input, orientation));
            println!(
                "| {orientation} | {copy:.2} | {} | {in_place:.2} | {} |",
                mib(copy_peak),
                mib(in_place_peak)
            );
        }
    });
}

// The separable engine against today's paths and the reference columns.

use super::lanczos::{Filter, Light};

/// One timed run and one counted run, for the slow reference resamplers.
fn once<T>(mut run: impl FnMut() -> T) -> (f64, usize) {
    let start = Instant::now();
    std::hint::black_box(run());
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let (out, peak) = counting::peak(&mut run);
    std::hint::black_box(out);
    (ms, peak)
}

fn visual_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/visual-check")
}

/// The operator-supplied poster in the sheet folder, decoded, if present.
fn sheet_poster() -> Option<(String, Vec<u8>, Rgba8)> {
    let dir = visual_dir().join("source");
    let mut entries: Vec<_> = std::fs::read_dir(&dir)
        .ok()?
        .flatten()
        .map(|e| e.path())
        .collect();
    entries.sort();
    let path = entries
        .into_iter()
        .find(|p| p.extension().is_some_and(|e| e == "jpg"))?;
    let bytes = std::fs::read(&path).ok()?;
    let picture = super::jpeg::decode_jpeg(&bytes, u64::MAX).ok()?;
    Some((
        path.file_name()?.to_string_lossy().into_owned(),
        bytes,
        picture,
    ))
}

/// Lettering in `glyph`'s font, `cell` pixels per dot.
fn letters(text: &[u8], cell: f32, left: f32, top: f32, x: u32, y: u32) -> bool {
    let (gx, gy) = ((x as f32 - left) / cell, (y as f32 - top) / cell);
    if gx < 0.0 || gy < 0.0 || gy >= 7.0 {
        return false;
    }
    let (index, column) = ((gx / 6.0) as usize, gx as usize % 6);
    index < text.len() && column < 5 && glyph(text[index])[gy as usize] >> (4 - column) & 1 == 1
}

/// A translucent logo: a thin ring, a bar and lettering with soft edges on
/// transparency.
fn logo(width: u32, height: u32) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| {
        let (cx, cy, r) = (
            0.2 * width as f32,
            0.5 * height as f32,
            0.38 * height as f32,
        );
        let d = (x as f32 - cx).hypot(y as f32 - cy);
        let line = 0.02 * height as f32;
        let ring = (d - r).abs();
        let bar = if (x as f32) > cx && (x as f32) < 0.95 * width as f32 {
            (y as f32 - 0.85 * height as f32).abs()
        } else {
            f32::INFINITY
        };
        let edge = ring.min(bar);
        let soft = (1.0 - (edge - line).max(0.0) / line).clamp(0.0, 1.0);
        let text = letters(
            b"SAMPLE",
            0.055 * height as f32,
            0.42 * width as f32,
            0.3 * height as f32,
            x,
            y,
        );
        let alpha = if text { 1.0 } else { soft };
        image::Rgba([250, 214, 60, (alpha * 255.0).round() as u8])
    })
}

/// An episode still: photo-like shading, grain and hard shapes, with a
/// white subtitle line outlined in black.
fn still(width: u32, height: u32) -> RgbaImage {
    let mut picture = source(width, height, Source::PhotoLike);
    let cell = 0.009 * height as f32;
    let (left, top) = (0.3 * width as f32, 0.85 * height as f32);
    for (x, y, pixel) in picture.enumerate_pixels_mut() {
        if letters(b"SAMPLE TITLE", cell, left, top, x, y) {
            *pixel = image::Rgba([250, 250, 250, 255]);
        } else if (0..9).any(|k| {
            let (dx, dy) = ((k % 3) as f32 - 1.0, (k / 3) as f32 - 1.0);
            letters(b"SAMPLE TITLE", cell, left + dx * 3.0, top + dy * 3.0, x, y)
        }) {
            *pixel = image::Rgba([8, 8, 8, 255]);
        }
    }
    picture
}

/// The sheet's columns: a label and how to make the column at a size.
#[derive(Clone, Copy)]
enum Column {
    Box,
    ImageLanczos3,
    Engine(Filter, Light),
    /// The engine with each pass clamped to its main lobe's range.
    Antiring(Filter, Light),
    Ewa(Light),
}

impl Column {
    fn all() -> [(&'static str, &'static str, Column); 11] {
        use Filter::*;
        use Light::*;
        [
            (
                "1",
                "box, linear light, scale-wide support (linear_box, shipped for artwork variants)",
                Column::Box,
            ),
            (
                "2",
                "image crate Lanczos3, gamma, straight alpha, support 3 (proxy and logos today)",
                Column::ImageLanczos3,
            ),
            (
                "3",
                "new Lanczos3, linear light, premultiplied, support 3",
                Column::Engine(Lanczos3, Linear),
            ),
            (
                "3A",
                "new Lanczos3, linear light, premultiplied, support 3, anti-ringing: after each pass every sample clamped to the range of the source samples under the main lobe (|x| < 1 at the filter's scale)",
                Column::Antiring(Lanczos3, Linear),
            ),
            (
                "4",
                "new Lanczos3, gamma, premultiplied, support 3",
                Column::Engine(Lanczos3, Gamma),
            ),
            (
                "5L",
                "Spline36, linear light, premultiplied, support 3",
                Column::Engine(Spline36, Linear),
            ),
            (
                "5G",
                "Spline36, gamma, premultiplied, support 3",
                Column::Engine(Spline36, Gamma),
            ),
            (
                "6L",
                "Lanczos4, linear light, premultiplied, support 4",
                Column::Engine(Lanczos4, Linear),
            ),
            (
                "6G",
                "Lanczos4, gamma, premultiplied, support 4",
                Column::Engine(Lanczos4, Gamma),
            ),
            (
                "7L",
                "EWA Jinc-windowed Jinc, 3 lobes (radius 3.2383), blur 1, linear light, premultiplied",
                Column::Ewa(Linear),
            ),
            (
                "7G",
                "EWA Jinc-windowed Jinc, 3 lobes (radius 3.2383), blur 1, gamma, premultiplied",
                Column::Ewa(Gamma),
            ),
        ]
    }

    fn make(self, picture: &Rgba8, size: (u32, u32)) -> Vec<u8> {
        match self {
            Column::Box => {
                super::linear_box::resize_many(picture.view(), &[size])
                    .pop()
                    .unwrap()
                    .data
            }
            Column::ImageLanczos3 => {
                let image = RgbaImage::from_raw(
                    picture.width(),
                    picture.height(),
                    picture.as_bytes().to_vec(),
                )
                .unwrap();
                image::imageops::resize(
                    &image,
                    size.0,
                    size.1,
                    image::imageops::FilterType::Lanczos3,
                )
                .into_raw()
            }
            Column::Engine(filter, light) => {
                super::lanczos::resize_many(picture.view(), &[size], filter, light)
                    .pop()
                    .unwrap()
                    .data
            }
            Column::Antiring(filter, light) => {
                super::lanczos::resize_many_antiring(picture.view(), &[size], filter, light)
                    .pop()
                    .unwrap()
                    .data
            }
            Column::Ewa(light) => {
                super::resample_reference::ewa_lanczos(picture.view(), size, light)
            }
        }
    }
}

/// `pixels` (`width` wide) cropped to `crop` and magnified `zoom` times by
/// repeating pixels, over a checkerboard where translucent.
fn tile(pixels: &[u8], width: u32, (x0, y0, w, h): (u32, u32, u32, u32), zoom: u32) -> RgbaImage {
    RgbaImage::from_fn(w * zoom, h * zoom, |x, y| {
        let (sx, sy) = (x0 + x / zoom, y0 + y / zoom);
        let at = ((sy * width + sx) * 4) as usize;
        let p = &pixels[at..at + 4];
        let back = if ((x / 8) + (y / 8)) % 2 == 0 {
            200.0
        } else {
            120.0
        };
        let a = f32::from(p[3]) / 255.0;
        let mix = |c: u8| (f32::from(c) * a + back * (1.0 - a)).round() as u8;
        image::Rgba([mix(p[0]), mix(p[1]), mix(p[2]), 255])
    })
}

/// Tiles side by side under their labels, on dark grey.
fn sheet(tiles: &[(&str, RgbaImage)]) -> RgbaImage {
    let (gap, label) = (8u32, 30u32);
    let width: u32 = tiles.iter().map(|(_, t)| t.width() + gap).sum::<u32>() + gap;
    let height = tiles.iter().map(|(_, t)| t.height()).max().unwrap_or(0) + label + gap;
    let mut out = RgbaImage::from_pixel(width, height, image::Rgba([32, 32, 32, 255]));
    let mut left = gap;
    for (name, tile) in tiles {
        for (x, y, pixel) in tile.enumerate_pixels() {
            out.put_pixel(left + x, label + y, *pixel);
        }
        for y in 0..label - 6 {
            for x in 0..tile.width().min(80) {
                if letters(name.as_bytes(), 3.0, 0.0, 2.0, x, y) {
                    out.put_pixel(left + x, y, image::Rgba([240, 240, 240, 255]));
                }
            }
        }
        left += tile.width() + gap;
    }
    out
}

/// Comparison sheets in `target/visual-check/`, every column at 100% and
/// 400%, and `index.txt` beside them.
#[test]
#[ignore = "writes comparison sheets, not a check"]
fn visual_sheets() {
    let dir = visual_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let mut index = String::new();
    let (poster_name, poster) = match sheet_poster() {
        Some((name, _, picture)) => (name, picture),
        None => {
            let synthetic = source(2000, 3000, Source::Poster);
            (
                "synthetic poster".to_string(),
                Rgba8::from_vec(2000, 3000, synthetic.into_raw()).unwrap(),
            )
        }
    };
    let logo_source = logo(1600, 640);
    let logo_picture = Rgba8::from_vec(1600, 640, logo_source.into_raw()).unwrap();
    let still_source = still(3840, 2160);
    let still_picture = Rgba8::from_vec(3840, 2160, still_source.into_raw()).unwrap();
    let pw = poster.width();
    let ph = poster.height();
    // (file stem, picture, size, [(file suffix, zoom, crop)])
    type Crop = (u32, u32, u32, u32);
    type Crops = Vec<(&'static str, u32, Crop)>;
    let p500 = (500, processor::scaled_height(pw, ph, 500));
    let p250 = (250, processor::scaled_height(pw, ph, 250));
    let p70 = (70, processor::scaled_height(pw, ph, 70));
    // Crops are fractions of the poster, so they find the same detail at
    // every width: the "THE" and lower "AVENGERS" lettering, and the small
    // "STARK" sign on the tower (this poster has no billing block; the sign
    // is its smallest lettering).
    let at = |(w, h): (u32, u32), (x, y, cw, ch): (f32, f32, f32, f32)| -> Crop {
        let f = |v: f32, of: u32| ((v * of as f32).round() as u32).min(of - 1);
        let (x, y) = (f(x, w), f(y, h));
        (x, y, f(cw, w).max(1).min(w - x), f(ch, h).max(1).min(h - y))
    };
    let logo_crop = (0.16, 0.707, 0.36, 0.24);
    let stark_crop = (0.355, 0.125, 0.12, 0.05);
    let cases: Vec<(&str, String, &Rgba8, (u32, u32), Crops)> = vec![
        (
            "poster-w500",
            poster_name.clone(),
            &poster,
            p500,
            vec![
                ("100", 1, (0, 0, p500.0, p500.1)),
                ("stark-400", 4, at(p500, stark_crop)),
            ],
        ),
        (
            "poster-w250",
            poster_name.clone(),
            &poster,
            p250,
            vec![
                ("100", 1, (0, 0, p250.0, p250.1)),
                ("400", 4, at(p250, logo_crop)),
                ("stark-400", 4, at(p250, stark_crop)),
            ],
        ),
        (
            "poster-w70",
            poster_name.clone(),
            &poster,
            p70,
            vec![
                ("100", 1, (0, 0, p70.0, p70.1)),
                ("400", 4, (0, 0, p70.0, p70.1)),
            ],
        ),
        (
            "logo-w250",
            "synthetic translucent logo 1600x640".into(),
            &logo_picture,
            (250, 100),
            vec![("100", 1, (0, 0, 250, 100)), ("400", 4, (20, 10, 90, 80))],
        ),
        (
            "still-w1280",
            "synthetic episode still 3840x2160".into(),
            &still_picture,
            (1280, 720),
            vec![
                ("100", 1, (320, 520, 640, 200)),
                ("400", 4, (520, 600, 120, 60)),
            ],
        ),
    ];
    index.push_str("Visual comparison sheets. Columns, left to right, labelled on each sheet:\n");
    for (label, text, _) in Column::all() {
        index.push_str(&format!("  {label}: {text}\n"));
    }
    index.push_str("Translucent pixels are shown over a grey checkerboard. 100% sheets show the output pixel for pixel; 400% sheets repeat each output pixel 4x4 (no smoothing).\nColumns 3 to 7 clamp alpha to [0, 1] and colour to [0, alpha] before un-premultiplying; column 3A also clamps each pass to its main lobe's source range; column 2 clamps each channel to [0, 255]; column 1 cannot overshoot.\nThe TMDB poster has no billing block or credit text; its smallest lettering is the STARK sign on the tower (the stark-400 sheets) and THE in the logo.\n\n");
    for (stem, what, picture, size, crops) in &cases {
        let outputs: Vec<(&str, Vec<u8>)> = Column::all()
            .iter()
            .map(|(label, _, column)| (*label, column.make(picture, *size)))
            .collect();
        for (suffix, zoom, crop) in crops {
            let tiles: Vec<(&str, RgbaImage)> = outputs
                .iter()
                .map(|(label, pixels)| (*label, tile(pixels, size.0, *crop, *zoom)))
                .collect();
            let file = format!("{stem}-{suffix}.png");
            sheet(&tiles).save(dir.join(&file)).unwrap();
            index.push_str(&format!(
                "{file}: {what} -> {}x{}, crop x{} y{} {}x{} at {}%\n",
                size.0,
                size.1,
                crop.0,
                crop.1,
                crop.2,
                crop.3,
                zoom * 100
            ));
        }
    }
    index.push_str(&format!(
        "\nMain poster source: {poster_name}, TMDB poster path /RYMX2wcKCBAr24UyPD7xwmjaTn.jpg, \
         {}x{}, progressive JPEG. Fetched by the coordinator; never staged, never a test fixture.\n",
        pw, ph
    ));
    std::fs::write(dir.join("index.txt"), index).unwrap();
    println!("sheets in {}", dir.display());
}

/// Lanczos3 in both lights, stage by stage, and every column's time, peak
/// and error against its `f64` reference.
#[test]
#[ignore = "timing run, not a check"]
fn lanczos_tables() {
    use super::lanczos::{run, stop};
    use super::resample_reference::separable;
    let stages: [(&str, u8); 5] = [
        ("taps and buffers", stop::ALLOCATE),
        ("convert + premultiply", stop::CONVERT),
        ("across into the ring", stop::ACROSS),
        ("down", stop::DOWN),
        ("clamp, un-premultiply, encode, store", stop::FULL),
    ];
    fn staged(view: Rgba8View<'_>, size: &[(u32, u32)], s: u8, light: Light) -> Vec<Rgba8> {
        let f = Filter::Lanczos3;
        match s {
            stop::ALLOCATE => run::<{ stop::ALLOCATE }>(view, size, f, light),
            stop::CONVERT => run::<{ stop::CONVERT }>(view, size, f, light),
            stop::ACROSS => run::<{ stop::ACROSS }>(view, size, f, light),
            stop::DOWN => run::<{ stop::DOWN }>(view, size, f, light),
            _ => run::<{ stop::FULL }>(view, size, f, light),
        }
    }
    let poster = sheet_poster().map(|(_, _, p)| p);
    pool(1).install(|| {
        println!("| source | case | light | stage | median ms | x 200,000 (min) |");
        println!("|---|---|---|---|---|---|");
        for kind in [Source::Noise, Source::SoftTranslucent] {
            for ((sw, sh), tw) in cases() {
                let src = source(sw, sh, kind);
                let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
                let size = [(tw, processor::scaled_height(sw, sh, tw))];
                for light in [Light::Linear, Light::Gamma] {
                    let mut previous = 0.0;
                    for (name, s) in stages {
                        let ms = time(|| staged(view, &size, s, light)).0;
                        let stage = (ms - previous).max(0.0);
                        previous = ms;
                        println!(
                            "| {kind:?} | {sw}x{sh}->{}x{} | {light:?} | {name} | {stage:.2} | {:.1} |",
                            size[0].0, size[0].1, per_library(stage)
                        );
                    }
                }
            }
        }
        println!();
        println!("| source | case | column | median ms | x 200,000 (min) | peak heap | vs own f64 reference |");
        println!("|---|---|---|---|---|---|---|");
        for kind in [Source::Poster, Source::SoftTranslucent] {
            for ((sw, sh), tw) in cases() {
                let (picture, name) = match (&poster, kind, sw) {
                    (Some(p), Source::Poster, 2000) => (p.clone(), "TMDB poster".to_string()),
                    (_, Source::Poster, 3840) => (Rgba8::from_vec(sw, sh, still(sw, sh).into_raw()).unwrap(), "Still".to_string()),
                    _ => (Rgba8::from_vec(sw, sh, source(sw, sh, kind).into_raw()).unwrap(), format!("{kind:?}")),
                };
                let size = (tw, processor::scaled_height(sw, sh, tw));
                let tag = format!("{sw}x{sh}->{}x{}", size.0, size.1);
                for (label, _, column) in Column::all() {
                    let reference_only = matches!(column, Column::Ewa(_));
                    let (ms, peak) = if reference_only {
                        once(|| column.make(&picture, size))
                    } else if let Column::ImageLanczos3 = column {
                        let image = RgbaImage::from_raw(sw, sh, picture.as_bytes().to_vec()).unwrap();
                        measured(|| image::imageops::resize(&image, size.0, size.1, image::imageops::FilterType::Lanczos3))
                    } else {
                        measured(|| column.make(&picture, size))
                    };
                    let accuracy = match column {
                        Column::Engine(filter, light) => {
                            let reference = separable(picture.view(), size, filter, light);
                            let (max, off, of) = difference(&reference, &column.make(&picture, size));
                            format!("max {max}, {off} of {of} pixels off")
                        }
                        Column::Antiring(filter, light) => {
                            let reference = super::resample_reference::separable_with(
                                picture.view(),
                                size,
                                filter,
                                light,
                                true,
                            );
                            let (max, off, of) = difference(&reference, &column.make(&picture, size));
                            format!("max {max}, {off} of {of} pixels off")
                        }
                        _ => String::from("(is the reference)"),
                    };
                    println!(
                        "| {name} | {tag} | {label} | {ms:.2}{} | {:.1} | {} | {accuracy} |",
                        if reference_only { " (one run, scalar f64)" } else { "" },
                        per_library(ms),
                        mib(peak)
                    );
                }
            }
        }
    });
}

/// Overshoot at hard edges, and fringes on translucent edges.
#[test]
#[ignore = "measurement run, not a check"]
fn ringing_table() {
    // Flat 30 beside flat 220, and white lettering on black.
    let step = RgbaImage::from_fn(2000, 600, |x, _| {
        let v = if x < 1003 { 30 } else { 220 };
        image::Rgba([v, v, v, 255])
    });
    let text = RgbaImage::from_fn(2000, 600, |x, y| {
        let v = if letters(b"SAMPLE TITLE", 26.0, 40.0, 200.0, x, y) {
            255
        } else {
            0
        };
        image::Rgba([v, v, v, 255])
    });
    // A white stroke on transparent black.
    let stroke = RgbaImage::from_fn(2000, 600, |x, _| {
        if (990..1010).contains(&x) {
            image::Rgba([255, 255, 255, 255])
        } else {
            image::Rgba([0, 0, 0, 0])
        }
    });
    println!(
        "| column | step 30/220: min, max out | text 0/255: pixels at 0 or 255 that the source edge did not hold | white stroke on transparency: darkest colour where alpha > 0 |"
    );
    println!("|---|---|---|---|");
    for (label, _, column) in Column::all() {
        let make = |src: &RgbaImage, w: u32| {
            let picture = Rgba8::from_vec(src.width(), src.height(), src.as_raw().clone()).unwrap();
            column.make(
                &picture,
                (w, processor::scaled_height(src.width(), src.height(), w)),
            )
        };
        let out = make(&step, 250);
        let (lo, hi) = out
            .as_chunks::<4>()
            .0
            .iter()
            .fold((255u8, 0u8), |(lo, hi), p| (lo.min(p[0]), hi.max(p[0])));
        let out = make(&text, 250);
        let clipped = out
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] == 0 || p[0] == 255)
            .count();
        let out = make(&stroke, 250);
        let darkest = out
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 0)
            .map(|p| p[0])
            .min()
            .unwrap_or(255);
        println!("| {label} | {lo}, {hi} | {clipped} | {darkest} |");
    }
}

/// Column 4 (Lanczos3, gamma, premultiplied) in each kernel form: stages,
/// total, peak and accuracy against the `f64` reference. Stage splits are
/// differences of cumulative runs and only indicative.
#[test]
#[ignore = "timing run, not a check"]
fn column4_tables() {
    use super::lanczos::{run, stop};
    use super::lanczos_fixed;
    use super::resample_reference::separable;
    type Kernel = fn(Rgba8View<'_>, &[(u32, u32)], u8) -> Vec<Rgba8>;
    fn float(view: Rgba8View<'_>, size: &[(u32, u32)], s: u8) -> Vec<Rgba8> {
        let (f, l) = (Filter::Lanczos3, Light::Gamma);
        match s {
            stop::ALLOCATE => run::<{ stop::ALLOCATE }>(view, size, f, l),
            stop::CONVERT => run::<{ stop::CONVERT }>(view, size, f, l),
            stop::ACROSS => run::<{ stop::ACROSS }>(view, size, f, l),
            stop::DOWN => run::<{ stop::DOWN }>(view, size, f, l),
            _ => run::<{ stop::FULL }>(view, size, f, l),
        }
    }
    fn fixed(view: Rgba8View<'_>, size: &[(u32, u32)], s: u8) -> Vec<Rgba8> {
        match s {
            stop::ALLOCATE => lanczos_fixed::run::<{ stop::ALLOCATE }>(view, size),
            stop::CONVERT => lanczos_fixed::run::<{ stop::CONVERT }>(view, size),
            stop::ACROSS => lanczos_fixed::run::<{ stop::ACROSS }>(view, size),
            stop::DOWN => lanczos_fixed::run::<{ stop::DOWN }>(view, size),
            _ => lanczos_fixed::run::<{ stop::FULL }>(view, size),
        }
    }
    let kernels: [(&str, Kernel); 2] = [("f32", float), ("fixed i16/i32", fixed)];
    let stages: [(&str, u8); 5] = [
        ("taps and buffers", stop::ALLOCATE),
        ("convert", stop::CONVERT),
        ("across", stop::ACROSS),
        ("down + finish", stop::DOWN),
        ("finish", stop::FULL),
    ];
    let poster = sheet_poster().map(|(_, _, p)| p);
    let mut pictures: Vec<(String, Rgba8)> = Vec::new();
    // Opaque cases only: posters and stills come from JPEG.
    match &poster {
        Some(p) => pictures.push(("TMDB poster".into(), p.clone())),
        None => pictures.push((
            "PhotoLike poster".into(),
            Rgba8::from_vec(2000, 3000, source(2000, 3000, Source::PhotoLike).into_raw()).unwrap(),
        )),
    }
    pictures.push((
        "Still".into(),
        Rgba8::from_vec(3840, 2160, still(3840, 2160).into_raw()).unwrap(),
    ));
    pool(1).install(|| {
        println!("| source | case | kernel | stages ms (taps / convert / across / down / finish) | total ms | x 200,000 (min) | peak heap | vs f64 column 4 |");
        println!("|---|---|---|---|---|---|---|---|");
        for (name, picture) in &pictures {
            let (sw, sh) = (picture.width(), picture.height());
            let widths: &[u32] = if sw == 2000 { &[250, 70] } else { &[1280] };
            for &tw in widths {
                let size = [(tw, processor::scaled_height(sw, sh, tw))];
                let reference = separable(picture.view(), size[0], Filter::Lanczos3, Light::Gamma);
                for (kernel, make) in kernels {
                    let mut previous = 0.0;
                    let mut split = Vec::new();
                    for (_, s) in stages {
                        let ms = time(|| make(picture.view(), &size, s)).0;
                        split.push(format!("{:.2}", (ms - previous).max(0.0)));
                        previous = ms;
                    }
                    let (ms, peak) = measured(|| make(picture.view(), &size, stop::FULL));
                    let (max, off, of) =
                        difference(&reference, make(picture.view(), &size, stop::FULL)[0].as_bytes());
                    println!(
                        "| {name} | {sw}x{sh}->{}x{} | {kernel} | {} | {ms:.2} | {:.1} | {} | max {max}, {off} of {of} pixels ({:.3}%) |",
                        size[0].0,
                        size[0].1,
                        split.join(" / "),
                        per_library(ms),
                        mib(peak),
                        100.0 * off as f64 / of as f64
                    );
                }
                // Yardstick: fast_image_resize's Lanczos3 on U8x4 with its
                // alpha premultiply, its best path here (NEON on aarch64).
                // It cannot stream, so its peak is shown with the whole
                // decoded source added.
                let src = RgbaImage::from_raw(sw, sh, picture.as_bytes().to_vec()).unwrap();
                let alg = fir::ResizeAlg::Convolution(fir::FilterType::Lanczos3);
                let (ms, peak) = measured(|| resize_u8(&src, size[0], alg, true, true));
                let (max, off, of) = difference(&reference, &resize_u8(&src, size[0], alg, true, true));
                println!(
                    "| {name} | {sw}x{sh}->{}x{} | fast_image_resize Lanczos3 U8x4 premultiplied | – | {ms:.2} | {:.1} | {} working, {} with source | max {max}, {off} of {of} pixels ({:.3}%) |",
                    size[0].0,
                    size[0].1,
                    per_library(ms),
                    mib(peak),
                    mib(peak + src.as_raw().len()),
                    100.0 * off as f64 / of as f64
                );
            }
        }
    });
}
