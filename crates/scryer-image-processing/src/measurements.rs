//! Peak heap and time of the real image paths on this host: orientation,
//! whole JPEG decodes, proxy downscales and the AVIF encoder on artwork
//! pools. Ignored; run one test at a time with
//! `--run-ignored only --no-capture` under the release profile. Nothing
//! here is used by production code.

use std::time::{Duration, Instant};

use image::RgbaImage;

use super::Rgba8;
use super::codec::avif::pool_threads;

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

fn pool(threads: usize) -> rayon::ThreadPool {
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .thread_name(|index| format!("scry-aw-{index}"))
        .build()
        .unwrap()
}

#[derive(Clone, Copy, Debug)]
enum Source {
    Noise,
    /// Smooth shading, hard-edged shapes and fine grain, opaque.
    PhotoLike,
    /// A synthetic poster: photo-like shading and grain, sharp title
    /// lettering, and a thin-line logo with soft translucent edges on a
    /// transparent band.
    Poster,
}

fn source(width: u32, height: u32, kind: Source) -> RgbaImage {
    let mut state = 0x9E37_79B9u32;
    RgbaImage::from_fn(width, height, |x, y| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        match kind {
            Source::Noise => {
                let [a, b, c, _] = state.to_le_bytes();
                image::Rgba([a, b, c, 255])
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
    if gx >= 0.0 && (0.0..7.0).contains(&gy) {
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

#[path = "counting.rs"]
mod counting;

#[path = "jpeg_measurements.rs"]
mod jpeg_paths;
#[path = "jpeg_trials.rs"]
mod jpeg_trials;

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

/// Whole-image JPEG decodes, RGBA and RGB: peak heap of one decode,
/// baseline and progressive.
#[test]
#[ignore = "timing run, not a check"]
fn jpeg_whole_decode_memory() {
    println!("| input | path | peak heap | beyond output |");
    println!("|---|---|---|---|");
    pool(1).install(|| {
        for (sw, sh) in [(2000, 3000), (3840, 2160)] {
            let baseline = photo_jpeg(sw, sh);
            let progressive = progressive(&baseline);
            if progressive.is_none() {
                println!("jpegtran unavailable: progressive rows skipped");
            }
            for (kind, bytes) in [("baseline", Some(baseline)), ("progressive", progressive)] {
                let Some(bytes) = bytes else { continue };
                let rgba = (sw * sh * 4) as usize;
                let (_, peak) =
                    counting::peak(|| super::jpeg::decode_jpeg(&bytes, u64::MAX).unwrap());
                println!(
                    "| {sw}x{sh} {kind} | decode_jpeg | {} | {} |",
                    mib(peak),
                    mib(peak.saturating_sub(rgba))
                );
                let rgb = (sw * sh * 3) as usize;
                let (_, peak) =
                    counting::peak(|| super::jpeg::decode_jpeg_rgb(&bytes, u64::MAX).unwrap());
                println!(
                    "| {sw}x{sh} {kind} | decode_jpeg_rgb | {} | {} |",
                    mib(peak),
                    mib(peak.saturating_sub(rgb))
                );
            }
        }
    });
}

/// Proxy downscales of cached JPEGs: time and peak heap of `upright_jpeg`,
/// baseline and progressive, upright and mirrored (EXIF 2) and turned
/// (EXIF 6).
#[test]
#[ignore = "timing run, not a check"]
fn proxy_downscale_memory() {
    println!("| input | orientation | width | median ms | peak heap |");
    println!("|---|---|---|---|---|");
    pool(1).install(|| {
        for ((sw, sh), width) in [((2000, 3000), 300), ((3840, 2160), 1280)] {
            let baseline = photo_jpeg(sw, sh);
            let progressive = progressive(&baseline);
            if progressive.is_none() {
                println!("jpegtran unavailable: progressive rows skipped");
            }
            for (kind, bytes) in [("baseline", Some(baseline)), ("progressive", progressive)] {
                let Some(bytes) = bytes else { continue };
                for orientation in [1u16, 2, 6] {
                    let bytes = with_exif_orientation(&bytes, orientation);
                    let (ms, peak) = measured(|| {
                        super::proxy::upright_jpeg(
                            &bytes,
                            width,
                            crate::jpeg::ProgressiveRows::Banded,
                        )
                        .unwrap()
                    });
                    println!(
                        "| {sw}x{sh} {kind} | {orientation} | {width} | {ms:.2} | {} |",
                        mib(peak)
                    );
                }
            }
        }
    });
}

/// `jpeg` with an Exif APP1 segment stating `orientation` after its SOI.
fn with_exif_orientation(jpeg: &[u8], orientation: u16) -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0".to_vec();
    tiff.extend_from_slice(&orientation.to_le_bytes());
    tiff.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
    let mut app1 = b"Exif\0\0".to_vec();
    app1.extend_from_slice(&tiff);
    let mut out = jpeg[..2].to_vec();
    out.extend_from_slice(&[0xFF, 0xE1]);
    out.extend_from_slice(&(app1.len() as u16 + 2).to_be_bytes());
    out.extend_from_slice(&app1);
    out.extend_from_slice(&jpeg[2..]);
    out
}

/// The canonical AVIF encoder at Scryer's real artwork sizes and settings,
/// on a pool of one, two and four threads (the encode takes one tile per
/// pool thread, so one thread is the single-threaded encode), and four
/// encodes at once either sharing a four-thread pool or each on its own
/// one-thread pool. Peak is every thread's heap together. Times are the
/// median of five runs after one untimed run; per-200,000 figures are
/// hours of that one encode, serial, at the median.
#[test]
#[ignore = "measurement"]
fn avif_encode_threads() {
    use crate::codec::avif::encode_rgba8;
    const RUNS: usize = 5;
    let median = |mut run: Box<dyn FnMut() + '_>| {
        run();
        let mut samples: Vec<f64> = (0..RUNS)
            .map(|_| {
                let start = Instant::now();
                run();
                start.elapsed().as_secs_f64() * 1000.0
            })
            .collect();
        samples.sort_by(f64::total_cmp);
        samples[RUNS / 2]
    };
    let hours = |ms: f64| ms * 200_000.0 / 3_600_000.0;
    let cases: [(&str, (u32, u32), u8, u8); 8] = [
        ("poster original", (2000, 3000), 4, 85),
        ("poster w500", (500, 750), 4, 85),
        ("poster w250", (250, 375), 4, 85),
        ("poster w70", (70, 105), 4, 85),
        ("overlay master", (1000, 1500), 6, 85),
        ("background original", (3840, 2160), 7, 80),
        ("background w1280", (1280, 720), 7, 80),
        ("proxy 1280", (1280, 720), 10, 60),
    ];
    let pools = [pool(1), pool(2), pool(4)];
    let singles: Vec<_> = (0..4).map(|_| pool(1)).collect();
    println!(
        "| case | size | speed q | layout | median ms | peak bytes | bytes out | h per 200,000 |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for (name, (w, h), speed, quality) in cases {
        let picture = source(w, h, Source::Poster);
        let opaque: Vec<u8> = picture
            .as_raw()
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|px| [px[0], px[1], px[2], 255])
            .collect();
        let encode = || encode_rgba8(&opaque, w, h, speed, quality, None).unwrap();
        for pool in &pools {
            let threads = pool.current_num_threads();
            let ms = median(Box::new(|| {
                std::hint::black_box(pool.install(encode));
            }));
            let (out, peak) = counting::peak_every_thread(|| pool.install(encode));
            println!(
                "| {name} | {w}x{h} | {speed} q{quality} | one encode, {threads}-thread pool | {ms:.1} | {peak} | {} | {:.2} |",
                out.len(),
                hours(ms)
            );
        }
        let together = |shared: bool| {
            std::thread::scope(|scope| {
                for single in singles.iter().take(4) {
                    let pool = if shared { &pools[2] } else { single };
                    scope.spawn(move || std::hint::black_box(pool.install(encode)));
                }
            });
        };
        for (shared, label) in [
            (true, "four encodes, one 4-thread pool"),
            (false, "four encodes, four 1-thread pools"),
        ] {
            let ms = median(Box::new(|| together(shared)));
            let ((), peak) = counting::peak_every_thread(|| together(shared));
            println!(
                "| {name} | {w}x{h} | {speed} q{quality} | {label} | {ms:.1} for 4 | {peak} | | {:.2} |",
                hours(ms / 4.0)
            );
        }
    }
}

/// The files of the folder that the environment variable `name` gives, in
/// name order, from its subfolder `within`.
fn files(name: &str, within: &str) -> Vec<(String, Vec<u8>)> {
    let folder = std::env::var_os(name).unwrap_or_else(|| panic!("set {name} to a folder"));
    let mut paths: Vec<_> = std::fs::read_dir(std::path::Path::new(&folder).join(within))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
            (stem, std::fs::read(path).unwrap())
        })
        .collect()
}

/// Every AVIF in the folder `SCRYER_MEASURE_AVIFS` names, decoded to
/// premultiplied RGBA on one thread as an overlay render does, beside the
/// same decode with the planes held whole before they are converted.
#[test]
#[ignore = "timing run, not a check"]
fn avif_decode_of_files() {
    use crate::codec::avif_decode::{AlphaOutput, read_avif};
    println!(
        "| file | size | rows median ms | rows min ms | rows peak heap | planes median ms | planes min ms | planes peak heap |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for (name, avif) in files("SCRYER_MEASURE_AVIFS", "") {
        let by_rows = || {
            let picture = read_avif(&avif, u64::MAX).unwrap();
            let mut rgba = vec![0; picture.rgba_len()];
            picture
                .write_rgba(&mut rgba, AlphaOutput::Premultiplied)
                .unwrap();
            rgba
        };
        let by_planes = || {
            let picture = avif_turbo::decode(&avif, u64::MAX).unwrap();
            let mut rgba = vec![0; picture.rgba_len()];
            picture
                .write_rgba8(&mut rgba, AlphaOutput::Premultiplied)
                .unwrap();
            rgba
        };
        let (width, height) = {
            let picture = read_avif(&avif, u64::MAX).unwrap();
            (picture.width(), picture.height())
        };
        assert!(by_rows() == by_planes(), "{name}");
        let (rows, rows_min) = time(by_rows);
        let (_, rows_peak) = counting::peak_every_thread(by_rows);
        let (planes, planes_min) = time(by_planes);
        let (_, planes_peak) = counting::peak_every_thread(by_planes);
        println!(
            "| {name} | {width}x{height} | {rows:.2} | {rows_min:.2} | {} | {planes:.2} | {planes_min:.2} | {} |",
            mib(rows_peak),
            mib(planes_peak)
        );
    }
}

/// Every PNG in the subfolders `w250`, `w70` and `w1280` of the folder
/// `SCRYER_MEASURE_ARTWORK` names, encoded at the settings that size is
/// stored with, on artwork pools of one and of four threads.
#[test]
#[ignore = "timing run, not a check"]
fn avif_encode_of_files() {
    println!(
        "| file | size | speed q | threads | median ms | min ms | peak heap beyond the input | bytes out |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    let pools = [pool(1), pool(4)];
    for (within, speed, quality) in [("w250", 4, 85), ("w70", 4, 85), ("w1280", 7, 80)] {
        for (name, png) in files("SCRYER_MEASURE_ARTWORK", within) {
            let picture = crate::png::decode_png(&png, u64::MAX).unwrap();
            let encode = || {
                crate::artwork::encode_avif(picture.view(), speed, quality, pool_threads()).unwrap()
            };
            for pool in &pools {
                let (median, least) = time(|| pool.install(encode));
                let (out, peak) = counting::peak_every_thread(|| pool.install(encode));
                println!(
                    "| {name} | {}x{} | {speed} q{quality} | {} | {median:.2} | {least:.2} | {} | {} |",
                    picture.width(),
                    picture.height(),
                    pool.current_num_threads(),
                    mib(peak),
                    out.len()
                );
            }
        }
    }
}

/// The least of `ITERATIONS` timed runs of `run`, after `WARMUP` untimed
/// ones, in milliseconds; what `prepare` makes for each is not timed.
fn least_of<I, T>(mut prepare: impl FnMut() -> I, mut run: impl FnMut(I) -> T) -> f64 {
    let mut least = f64::INFINITY;
    for at in 0..WARMUP + ITERATIONS {
        let input = prepare();
        let start = Instant::now();
        std::hint::black_box(run(input));
        let took = start.elapsed().as_secs_f64() * 1000.0;
        if at >= WARMUP {
            least = least.min(took);
        }
    }
    least
}

/// What a JPEG is decoded to on its own.
#[derive(Clone, Copy, Debug)]
enum Colours {
    Rgb,
    /// The components as the file stores them, neither upsampled nor
    /// converted.
    Stored,
}

/// A JPEG decoded to rows of `colours` that go nowhere.
fn decode_to(jpeg: &[u8], colours: Colours, progressive: crate::jpeg::ProgressiveRows) {
    let still = jpeg_turbo::read(jpeg, u64::MAX)
        .unwrap()
        .with_progressive_bands(progressive == crate::jpeg::ProgressiveRows::Banded);
    match colours {
        Colours::Rgb => still.decode_rgb_rows(|rows| {
            std::hint::black_box(rows.pixels());
            Ok::<_, jpeg_turbo::DecodeError>(())
        }),
        Colours::Stored => still.decode_coded_rows(|rows| {
            std::hint::black_box(rows.planes());
            Ok(())
        }),
    }
    .unwrap();
}

/// What the encoder's conversion of an opaque RGBA picture costs, its scan
/// for alpha included: a grey picture encoded from RGBA and from the planes
/// it converts to, which are the same file.
fn conversion_ms((width, height): (u32, u32)) -> (f64, f64) {
    use avif_turbo::{Cicp, EncodeOptions, InputPlane, Layout, PlanarImage, Samples};
    let grey = [128, 128, 128, 255].repeat(width as usize * height as usize);
    let plane = vec![128; width as usize * height as usize];
    let planes = [InputPlane::new(Samples::U8(&plane), width as usize); 3];
    let cicp = Cicp::new(1, 13, 6, true);
    let options = EncodeOptions::new(10, 80);
    let from_rgba = least_of(
        || grey.clone(),
        |rgba| avif_turbo::encode_rgba8(rgba, width, height, &options).unwrap(),
    );
    let from_planes = least_of(
        || (),
        |()| {
            let image = PlanarImage::new(width, height, Layout::I444, 8, cicp, &planes);
            avif_turbo::encode_planes(&image, &options).unwrap()
        },
    );
    (from_rgba, from_planes)
}

/// Title artwork stage by stage: every JPEG in the subfolders `posters` and
/// `backdrops` of the folder `SCRYER_MEASURE_JPEGS` names, through the calls
/// the title image path makes for its variants, on an artwork pool of one
/// thread. Each figure is the least of its runs. Peak heaps count what the
/// stage's own inputs hold, except the JPEG's bytes, listed beside them.
#[test]
#[ignore = "timing run, not a check"]
fn title_artwork_stages() {
    use crate::artwork::{encode_avif_owned, scaled_height};
    use crate::jpeg::{ProgressiveRows, decode_jpeg_rows, jpeg_dimensions, resize_jpeg_rows};
    use image_resize_turbo::{OpaqueResize, PixelLayout, ResizeOptions};

    let pools = [pool(1), pool(4)];
    let ms = |from: Instant| from.elapsed().as_secs_f64() * 1000.0;
    for (within, widths, speed, quality) in [
        ("posters", &[250, 70][..], 4, 85),
        ("backdrops", &[1280][..], 7, 80),
    ] {
        for (name, jpeg) in files("SCRYER_MEASURE_JPEGS", within) {
            let source = jpeg_dimensions(&jpeg, u64::MAX).unwrap();
            let sizes: Vec<(u32, u32)> = widths
                .iter()
                .map(|&width| (width, scaled_height(source.0, source.1, width)))
                .collect();
            println!(
                "{within} {name}: {}x{}, {} bytes, to {sizes:?}",
                source.0,
                source.1,
                jpeg.len()
            );
            let new_resize = |sizes: &[(u32, u32)]| {
                OpaqueResize::new(PixelLayout::Rgb, source, sizes, &ResizeOptions::new()).unwrap()
            };

            for progressive in [ProgressiveRows::WholePlanes, ProgressiveRows::Banded] {
                let whole = || {
                    jpeg_dimensions(&jpeg, u64::MAX).unwrap();
                    resize_jpeg_rows(&jpeg, u64::MAX, progressive, 1, &sizes)
                        .unwrap()
                        .into_iter()
                        .map(|variant| {
                            encode_avif_owned(variant, speed, quality, pool_threads()).unwrap()
                        })
                        .collect::<Vec<_>>()
                };
                for pool in &pools {
                    let least = pool.install(|| least_of(|| (), |()| whole()));
                    let (_, peak) = counting::peak_every_thread(|| pool.install(whole));
                    println!(
                        "  {progressive:?} whole path, {} threads: {least:.2} ms, {}",
                        pool.current_num_threads(),
                        mib(peak)
                    );
                }
                pools[0].install(|| {
                    // Dimensions, decode, resize, then each encode.
                    let mut stages = vec![f64::INFINITY; 3 + sizes.len()];
                    for at in 0..WARMUP + ITERATIONS {
                        let mut took = Vec::with_capacity(stages.len());
                        let start = Instant::now();
                        jpeg_dimensions(&jpeg, u64::MAX).unwrap();
                        took.push(ms(start));
                        let start = Instant::now();
                        let mut resize = new_resize(&sizes);
                        let mut resizing = start.elapsed();
                        decode_jpeg_rows(&jpeg, u64::MAX, progressive, |row| {
                            let start = Instant::now();
                            let pushed = resize.push(row);
                            resizing += start.elapsed();
                            Ok(pushed?)
                        })
                        .unwrap();
                        let finishing = Instant::now();
                        let resized = crate::pictures(resize.finish()).unwrap();
                        resizing += finishing.elapsed();
                        let resizing = resizing.as_secs_f64() * 1000.0;
                        took.extend([ms(start) - resizing, resizing]);
                        for variant in resized {
                            let start = Instant::now();
                            std::hint::black_box(
                                encode_avif_owned(variant, speed, quality, pool_threads()).unwrap(),
                            );
                            took.push(ms(start));
                        }
                        if at >= WARMUP {
                            for (least, took) in stages.iter_mut().zip(took) {
                                *least = least.min(took);
                            }
                        }
                    }
                    println!(
                        "  {progressive:?} dimensions, decode, resize, encodes: {stages:.2?} ms"
                    );
                    for colours in [Colours::Rgb, Colours::Stored] {
                        let least = least_of(|| (), |()| decode_to(&jpeg, colours, progressive));
                        let (_, peak) = counting::peak(|| decode_to(&jpeg, colours, progressive));
                        println!(
                            "  {progressive:?} decode alone to {colours:?}: {least:.2} ms, {}",
                            mib(peak)
                        );
                    }
                    let (_, peak) = counting::peak(|| {
                        resize_jpeg_rows(&jpeg, u64::MAX, progressive, 1, &sizes).unwrap()
                    });
                    println!("  {progressive:?} decode into resize: {}", mib(peak));
                });
            }

            pools[0].install(|| {
                let mut rgb = Vec::new();
                decode_jpeg_rows(&jpeg, u64::MAX, ProgressiveRows::WholePlanes, |row| {
                    rgb.extend_from_slice(row);
                    Ok(())
                })
                .unwrap();
                let resize = |sizes: &[(u32, u32)]| {
                    let mut resize = new_resize(sizes);
                    for row in rgb.chunks_exact(source.0 as usize * 3) {
                        resize.push(row).unwrap();
                    }
                    crate::pictures(resize.finish()).unwrap()
                };
                for only in sizes.iter().map(std::slice::from_ref).chain([&sizes[..]]) {
                    let least = least_of(|| (), |()| resize(only));
                    let (_, peak) = counting::peak(|| resize(only));
                    println!("  resize alone to {only:?}: {least:.2} ms, {}", mib(peak));
                }
                for variant in resize(&sizes) {
                    let size = (variant.width(), variant.height());
                    let (avif, peak) = counting::peak_every_thread(|| {
                        encode_avif_owned(variant.clone(), speed, quality, pool_threads()).unwrap()
                    });
                    // The container alone: a tiny file with and without a
                    // payload as long as this one's.
                    let grey = [128, 128, 128, 255].repeat(16 * 16);
                    let tiny = |xmp: &[u8]| {
                        let options = avif_turbo::EncodeOptions::new(10, 80).with_xmp(xmp);
                        least_of(
                            || (),
                            |()| avif_turbo::encode_rgba8(&grey, 16, 16, &options).unwrap(),
                        )
                    };
                    println!(
                        "  encode {size:?} s{speed} q{quality}: {} with its input, {} bytes; tiny file {:.3} ms, with that payload {:.3} ms",
                        mib(peak),
                        avif.len(),
                        tiny(&[0]),
                        tiny(&avif)
                    );
                }
            });
        }
    }
    pools[0].install(|| {
        for size in [(250, 375), (70, 105), (1280, 720)] {
            let (rgba, planes) = conversion_ms(size);
            println!(
                "conversion {size:?}: grey from RGBA {rgba:.3} ms, from planes {planes:.3} ms"
            );
        }
    });
}
