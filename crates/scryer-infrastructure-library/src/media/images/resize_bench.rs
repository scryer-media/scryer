//! Timings for the application's artwork resize paths against the
//! `scryer-image-processing` engines on this host. Ignored; run one test at
//! a time with `--run-ignored only --no-capture` under the release profile.
//! Nothing here is used by production code.

use std::time::{Duration, Instant};

use fast_image_resize as fir;
use image::RgbaImage;

use scryer_application::{AppError, AppResult};
use scryer_image_processing::artwork::resize as raster_resize;
use scryer_image_processing::{Kernel, Rgba8, Rgba8View, resize_opaque};

use super::processor;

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
                scryer_image_processing::sample::Filter::Lanczos3
            } else {
                scryer_image_processing::sample::Filter::Triangle
            };
            let picture = Rgba8::from_vec(sw, sh, src.as_raw().clone()).unwrap();
            row(
                &format!("{label} raster::sample::resample {exact_filter:?}"),
                time(|| {
                    scryer_image_processing::sample::resample(&picture, tw, th, exact_filter)
                        .unwrap()
                }),
            );
            diffs.push((
                format!("{label} {} vs raster::sample {exact_filter:?}", names.0),
                difference(
                    resize(&src, tw, th, filter).as_raw(),
                    scryer_image_processing::sample::resample(&picture, tw, th, exact_filter)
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
    use scryer_image_processing::artwork::resize_many;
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
    use scryer_image_processing::orient::orient;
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

/// The row-at-a-time box resize against the banded `fast_image_resize`
/// version it replaced and the processor, with peak heap.
#[test]
#[ignore = "timing run, not a check"]
fn linear_box_against_fir_and_processor() {
    use scryer_image_processing::linear_box::resize_many;
    pool(1).install(|| {
        for kind in [Source::Noise, Source::SoftTranslucent] {
            println!("Source {kind:?}");
            println!("| case | path | median ms | x 200,000 (min) | peak heap |");
            println!("|---|---|---|---|---|");
            let mut five = cases().map(|c| (c, vec![c.1])).to_vec();
            five.push((((2000, 3000), 0), vec![70, 185, 250, 342, 500]));
            for (((sw, sh), _), widths) in five {
                let src = source(sw, sh, kind);
                let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
                let sizes: Vec<(u32, u32)> = widths
                    .iter()
                    .map(|&w| (w, processor::scaled_height(sw, sh, w)))
                    .collect();
                let tag = format!("{sw}x{sh}->w{widths:?}");
                let print = |path: &str, (ms, peak): (f64, usize)| {
                    println!(
                        "| {tag} | {path} | {ms:.2} | {:.1} | {} |",
                        per_library(ms),
                        mib(peak)
                    );
                };
                print("linear_box", measured(|| resize_many(view, &sizes)));
                print(
                    "banded fast_image_resize (replaced)",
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
                for (new, &(w, h)) in resize_many(view, &sizes).iter().zip(&sizes) {
                    let old = processor::resize_rgba_linear_box(&src, w, h).unwrap();
                    assert_eq!(new.as_bytes(), old.as_raw().as_slice(), "{tag}");
                }
            }
        }
    });
}

/// Decoding and the proxy re-encode through `pixels` against the `image`
/// paths in `processor`, with peak heap.
#[test]
#[ignore = "timing run, not a check"]
fn load_and_proxy_against_image() {
    let jpeg = |sw: u32, sh: u32| {
        let rgb = image::DynamicImage::ImageRgba8(source(sw, sh, Source::PhotoLike)).to_rgb8();
        let mut out = Vec::new();
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90)
            .encode_image(&rgb)
            .unwrap();
        out
    };
    let png = |kind: Source| {
        let mut out = Vec::new();
        image::DynamicImage::ImageRgba8(source(2000, 3000, kind))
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
                "pixels::load",
                measured(|| super::pixels::load(bytes, max_pixels).unwrap()),
            );
            print(
                "processor::decode_artwork",
                measured(|| processor::decode_artwork(bytes).unwrap()),
            );
        }

        println!("| case | path | median ms | x 200,000 (min) | peak heap |");
        println!("|---|---|---|---|---|");
        for ((sw, sh), tw) in [
            ((2000, 3000), 70),
            ((2000, 3000), 185),
            ((2000, 3000), 300),
            ((3840, 2160), 1280),
        ] {
            let bytes = jpeg(sw, sh);
            let th = processor::scaled_height(sw, sh, tw);
            let tag = format!("{sw}x{sh}->{tw}x{th}");
            let print = |path: &str, (ms, peak): (f64, usize)| {
                println!(
                    "| {tag} | {path} | {ms:.2} | {:.1} | {} |",
                    per_library(ms),
                    mib(peak)
                );
            };
            print(
                "pixels::encode_proxy_avif",
                measured(|| super::pixels::encode_proxy_avif(&bytes, tw).unwrap()),
            );
            print(
                "image decode + imageops Lanczos3 (old resize, before AVIF)",
                measured(|| {
                    let image = processor::decode_artwork(&bytes).unwrap();
                    image::imageops::resize(&image, tw, th, image::imageops::FilterType::Lanczos3)
                }),
            );
            // Not adopted: fast_image_resize's Lanczos3 on U8x4, against
            // the shipped exact Lanczos3.
            let decoded = scryer_image_processing::jpeg::decode_jpeg(&bytes, max_pixels).unwrap();
            let exact = scryer_image_processing::proxy::lanczos3(&decoded, tw, th).unwrap();
            let src = RgbaImage::from_raw(sw, sh, decoded.into_vec()).unwrap();
            let alg = fir::ResizeAlg::Convolution(fir::FilterType::Lanczos3);
            let (max, differing, of) =
                difference(&resize_u8(&src, (tw, th), alg, false, true), exact.as_bytes());
            print(
                &format!(
                    "NOT ADOPTED: fast_image_resize U8x4 Lanczos3, resize alone; max diff {max}, {differing} of {of} pixels"
                ),
                measured(|| resize_u8(&src, (tw, th), alg, false, true)),
            );
        }
    });
}

/// The yardstick for column 4: `fast_image_resize`'s Lanczos3 on U8x4 with
/// its alpha premultiply, its best path here, against the crate's
/// fixed-point Lanczos3 (itself within one level of the `f64` reference).
/// It cannot stream, so its peak is also shown with the decoded source.
#[test]
#[ignore = "timing run, not a check"]
fn column4_yardstick() {
    let pictures = [
        ("PhotoLike poster", source(2000, 3000, Source::PhotoLike)),
        ("PhotoLike still", source(3840, 2160, Source::PhotoLike)),
    ];
    pool(1).install(|| {
        println!("| source | case | path | ms | x 200,000 (min) | peak heap | vs fixed point |");
        println!("|---|---|---|---|---|---|---|");
        for (name, src) in &pictures {
            let (sw, sh) = src.dimensions();
            let view = Rgba8View::new(sw, sh, src.as_raw()).unwrap();
            let widths: &[u32] = if sw == 2000 { &[250, 70] } else { &[1280] };
            for &tw in widths {
                let size = (tw, processor::scaled_height(sw, sh, tw));
                let kernel = Kernel::dispatched();
                let (ms, peak) = measured(|| resize_opaque(kernel, view, &[size]));
                let fixed = resize_opaque(kernel, view, &[size]).pop().unwrap();
                println!(
                    "| {name} | {sw}x{sh}->{}x{} | fixed point ({}) | {ms:.2} | {:.1} | {} | – |",
                    size.0,
                    size.1,
                    kernel.name(),
                    per_library(ms),
                    mib(peak)
                );
                let alg = fir::ResizeAlg::Convolution(fir::FilterType::Lanczos3);
                let (ms, peak) = measured(|| resize_u8(src, size, alg, true, true));
                let (max, off, of) = difference(fixed.as_bytes(), &resize_u8(src, size, alg, true, true));
                println!(
                    "| {name} | {sw}x{sh}->{}x{} | fast_image_resize Lanczos3 U8x4 premultiplied | {ms:.2} | {:.1} | {} working, {} with source | max {max}, {off} of {of} pixels ({:.3}%) |",
                    size.0,
                    size.1,
                    per_library(ms),
                    mib(peak),
                    mib(peak + src.as_raw().len()),
                    100.0 * off as f64 / of as f64
                );
            }
        }
    });
}
