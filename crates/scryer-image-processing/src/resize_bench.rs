//! Timings and measurements for the resize engines on this host. Ignored;
//! run one test at a time with `--run-ignored only --no-capture` under the
//! release profile. Nothing here is used by production code. The rows that
//! compare against the application's older paths live with that code.

use std::time::{Duration, Instant};

use image::RgbaImage;

use super::{Rgba8, Rgba8View};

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
    Gradient,
    Noise,
    SoftTranslucent,
    /// Smooth shading, hard-edged shapes and fine grain, opaque.
    PhotoLike,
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
        // The rest of the alphabet and some punctuation, for sheet labels.
        b'B' => [0x1e, 0x11, 0x11, 0x1e, 0x11, 0x11, 0x1e],
        b'C' => [0x0e, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0e],
        b'D' => [0x1c, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1c],
        b'F' => [0x1f, 0x10, 0x10, 0x1e, 0x10, 0x10, 0x10],
        b'H' => [0x11, 0x11, 0x11, 0x1f, 0x11, 0x11, 0x11],
        b'J' => [0x07, 0x02, 0x02, 0x02, 0x02, 0x12, 0x0c],
        b'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        b'N' => [0x11, 0x11, 0x19, 0x15, 0x13, 0x11, 0x11],
        b'O' => [0x0e, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        b'Q' => [0x0e, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0d],
        b'R' => [0x1e, 0x11, 0x11, 0x1e, 0x14, 0x12, 0x11],
        b'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0e],
        b'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0a, 0x04],
        b'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x15, 0x0a],
        b'X' => [0x11, 0x11, 0x0a, 0x04, 0x0a, 0x11, 0x11],
        b'Y' => [0x11, 0x11, 0x0a, 0x04, 0x04, 0x04, 0x04],
        b'Z' => [0x1f, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1f],
        b'.' => [0, 0, 0, 0, 0, 0x0c, 0x0c],
        b',' => [0, 0, 0, 0, 0x0c, 0x04, 0x08],
        b':' => [0, 0x0c, 0x0c, 0, 0x0c, 0x0c, 0],
        b'=' => [0, 0, 0x1f, 0, 0x1f, 0, 0],
        b'-' => [0, 0, 0, 0x1f, 0, 0, 0],
        b'/' => [0, 0x01, 0x02, 0x04, 0x08, 0x10, 0],
        b'%' => [0x18, 0x19, 0x02, 0x04, 0x08, 0x13, 0x03],
        b'(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        b')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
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

#[path = "counting.rs"]
mod counting;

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
                    "image crate load_from_memory + to_rgba8",
                    measured(|| image::load_from_memory(&bytes).unwrap().to_rgba8()),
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
                    "image crate load_from_memory + to_rgba8",
                    measured(|| image::load_from_memory(&bytes).unwrap().to_rgba8()),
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
                    let (ms, peak) =
                        measured(|| super::proxy::upright_jpeg(&bytes, width, crate::jpeg::ProgressiveRows::Banded).unwrap());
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

use super::resample_reference::{Filter, Light};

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
    ImageLanczos3,
    /// The crate's one resize, as `artwork::resize` runs it.
    Fixed,
    Ewa(Light),
}

impl Column {
    fn all() -> [(&'static str, &'static str, Column); 4] {
        use Light::*;
        [
            (
                "2",
                "image crate Lanczos3, gamma, straight alpha, support 3 (the former proxy resize)",
                Column::ImageLanczos3,
            ),
            (
                "4",
                "Lanczos3, gamma, premultiplied, support 3, fixed point (the crate's one resize)",
                Column::Fixed,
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
            Column::Fixed => super::artwork::resize(picture.view(), size.0, size.1)
                .unwrap()
                .into_vec(),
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
    let p500 = (500, super::artwork::scaled_height(pw, ph, 500));
    let p250 = (250, super::artwork::scaled_height(pw, ph, 250));
    let p70 = (70, super::artwork::scaled_height(pw, ph, 70));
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
    index.push_str("Translucent pixels are shown over a grey checkerboard. 100% sheets show the output pixel for pixel; 400% sheets repeat each output pixel 4x4 (no smoothing).\nColumns 4 and 7 clamp alpha to [0, 1] and colour to [0, alpha] before un-premultiplying; column 2 clamps each channel to [0, 255]; column 1 cannot overshoot.\nThe TMDB poster has no billing block or credit text; its smallest lettering is the STARK sign on the tower (the stark-400 sheets) and THE in the logo.\n\n");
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

/// Every column's time, peak and error against the `f64` reference of the
/// shipped resize.
#[test]
#[ignore = "timing run, not a check"]
fn lanczos_tables() {
    use super::resample_reference::separable;
    let poster = sheet_poster().map(|(_, _, p)| p);
    pool(1).install(|| {
        println!("| source | case | column | median ms | x 200,000 (min) | peak heap | vs own f64 reference |");
        println!("|---|---|---|---|---|---|---|");
        for kind in [Source::Poster, Source::SoftTranslucent] {
            for ((sw, sh), tw) in cases() {
                let (picture, name) = match (&poster, kind, sw) {
                    (Some(p), Source::Poster, 2000) => (p.clone(), "TMDB poster".to_string()),
                    (_, Source::Poster, 3840) => (Rgba8::from_vec(sw, sh, still(sw, sh).into_raw()).unwrap(), "Still".to_string()),
                    _ => (Rgba8::from_vec(sw, sh, source(sw, sh, kind).into_raw()).unwrap(), format!("{kind:?}")),
                };
                let size = (tw, super::artwork::scaled_height(sw, sh, tw));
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
                        Column::Fixed => {
                            let reference =
                                separable(picture.view(), size, Filter::Lanczos3, Light::Gamma);
                            let (max, off, of) = difference(&reference, &column.make(&picture, size));
                            format!("max {max}, {off} of {of} pixels off")
                        }
                        Column::Ewa(_) => String::from("(is a reference)"),
                        _ => String::from("(another algorithm)"),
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
                (
                    w,
                    super::artwork::scaled_height(src.width(), src.height(), w),
                ),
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

/// Column 4 (Lanczos3, gamma, fixed point) as shipped: stages, total,
/// peak and accuracy against the `f64` reference. Stage splits are
/// differences of cumulative runs and only indicative.
#[test]
#[ignore = "timing run, not a check"]
fn column4_tables() {
    use super::lanczos_fixed::{self, stop};
    use super::resample_reference::separable;
    type Kernel = fn(Rgba8View<'_>, &[(u32, u32)], u8) -> Vec<Rgba8>;
    fn fixed(view: Rgba8View<'_>, size: &[(u32, u32)], s: u8) -> Vec<Rgba8> {
        let (kernel, lanes) = (super::Kernel::dispatched(), lanczos_fixed::Lanes::Rgba);
        match s {
            stop::ALLOCATE => lanczos_fixed::run::<{ stop::ALLOCATE }>(kernel, lanes, view, size),
            stop::ACROSS => lanczos_fixed::run::<{ stop::ACROSS }>(kernel, lanes, view, size),
            stop::DOWN => lanczos_fixed::run::<{ stop::DOWN }>(kernel, lanes, view, size),
            _ => lanczos_fixed::run::<{ stop::FULL }>(kernel, lanes, view, size),
        }
    }
    let kernels: [(&str, Kernel); 1] = [("fixed i16/i32", fixed)];
    let stages: [(&str, u8); 4] = [
        ("taps and buffers", stop::ALLOCATE),
        ("across", stop::ACROSS),
        ("down", stop::DOWN),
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
        println!("| source | case | kernel | stages ms (taps / across / down / finish) | total ms | x 200,000 (min) | peak heap | vs f64 column 4 |");
        println!("|---|---|---|---|---|---|---|---|");
        for (name, picture) in &pictures {
            let (sw, sh) = (picture.width(), picture.height());
            let widths: &[u32] = if sw == 2000 { &[250, 70] } else { &[1280] };
            for &tw in widths {
                let size = [(tw, super::artwork::scaled_height(sw, sh, tw))];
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
            }
        }
    });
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
            .chunks_exact(4)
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
                for index in 0..4 {
                    let pool = if shared { &pools[2] } else { &singles[index] };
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

/// Peak, time, size and fidelity of one AVIF encode at each tile count,
/// at the artwork sizes and settings, on noise and on smooth shading.
#[test]
#[ignore = "measurement"]
fn avif_tile_counts() {
    use crate::codec::avif::{area_tiles, encode_with_tiles, picture_tiles, rav1e_tiles};
    use crate::codec::avif_decode::{AlphaOutput, decode_avif};
    const RUNS: usize = 3;
    let median = |run: &dyn Fn()| {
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
    let cases: [(&str, (u32, u32), u8, u8); 6] = [
        ("poster original", (2000, 3000), 4, 85),
        ("poster w500", (500, 750), 4, 85),
        ("poster w250", (250, 375), 4, 85),
        ("poster w70", (70, 105), 4, 85),
        ("overlay master", (1000, 1500), 6, 85),
        ("background original", (3840, 2160), 7, 80),
    ];
    let (one, four) = (pool(1), pool(4));
    println!(
        "| case | content | requested | actual tiles | peak 1t | ms 1t | h/200k 1t | peak 4t | ms 4t | h/200k 4t | bytes | PSNR dB |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|");
    // `AVIF_TILES_CHOSEN=1` measures only one tile against the production
    // tile count, at the three full sizes. rav1e encodes a request it cannot
    // lay out as its next layout up, shown as the actual tile count.
    let chosen_only = std::env::var_os("AVIF_TILES_CHOSEN").is_some();
    for (name, (w, h), speed, quality) in cases {
        if chosen_only && w < 1000 {
            continue;
        }
        let cap = area_tiles(w, h, speed, quality).max(1);
        let picked = picture_tiles(w, h, speed, quality);
        for (label, kind) in [("noise", Source::Noise), ("smooth", Source::Gradient)] {
            let rgba = source(w, h, kind).into_raw();
            let mut requests = vec![1usize, 2, 4, 8, 16, 32, 64, picked];
            requests.sort_unstable();
            requests.dedup();
            for tiles in requests
                .into_iter()
                .filter(|t| *t <= cap && (!chosen_only || *t == 1 || *t == picked))
            {
                let actual = rav1e_tiles(w, h, tiles);
                let encode = || encode_with_tiles(&rgba, w, h, speed, quality, None, tiles).unwrap();
                let (out, peak1) = counting::peak_every_thread(|| one.install(encode));
                let ms1 = median(&|| {
                    std::hint::black_box(one.install(encode));
                });
                let (out4, peak4) = counting::peak_every_thread(|| four.install(encode));
                assert_eq!(out, out4, "{name} {label} {tiles}: the pool changed the bytes");
                let ms4 = median(&|| {
                    std::hint::black_box(four.install(encode));
                });
                let picture = decode_avif(&out, u64::MAX).unwrap();
                let mut back = vec![0; picture.rgba_len()];
                picture.write_rgba(&mut back, AlphaOutput::Straight).unwrap();
                let (mut sum, mut n) = (0f64, 0f64);
                for (a, b) in rgba.chunks_exact(4).zip(back.chunks_exact(4)) {
                    for c in 0..3 {
                        let d = f64::from(a[c]) - f64::from(b[c]);
                        sum += d * d;
                        n += 1.0;
                    }
                }
                let psnr = 10.0 * (255.0f64 * 255.0 / (sum / n)).log10();
                println!(
                    "| {name} {w}x{h} s{speed} q{quality} | {label} | {tiles} | {actual} | {peak1} | {ms1:.0} | {:.1} | {peak4} | {ms4:.0} | {:.1} | {} | {psnr:.3} |",
                    hours(ms1),
                    hours(ms4),
                    out.len()
                );
            }
        }
    }
}

/// 4:2:0 chroma brought back to full size from the nearest sample, as the
/// AVIF decoder does for subsampled posters, against a filtered (triangle,
/// sample-centred) upsample. The chroma is the 2x2 mean of BT.601 full-range
/// YCbCr, without compression, so the two columns differ only by the
/// upsample. Writes `target/visual-check/chroma-420.png`.
#[test]
#[ignore = "writes a comparison sheet, not a check"]
fn chroma_420_sheet() {
    fn to_ycc(p: &[u8]) -> [f32; 3] {
        let [r, g, b] = [f32::from(p[0]), f32::from(p[1]), f32::from(p[2])];
        let y = 0.299 * r + 0.587 * g + 0.114 * b;
        [y, (b - y) / 1.772 + 128.0, (r - y) / 1.402 + 128.0]
    }
    fn to_rgb([y, cb, cr]: [f32; 3]) -> [u8; 3] {
        let r = y + 1.402 * (cr - 128.0);
        let b = y + 1.772 * (cb - 128.0);
        let g = (y - 0.299 * r - 0.114 * b) / 0.587;
        [r, g, b].map(|c| c.round().clamp(0.0, 255.0) as u8)
    }
    let pattern = |w: u32, h: u32| {
        RgbaImage::from_fn(w, h, |x, y| {
            let (fx, fy) = (x as f32, y as f32);
            let mut rgb = if fx * 0.7 + fy < 140.0 { [220, 20, 30] } else { [20, 40, 200] };
            if (fx - 180.0).hypot(fy - 70.0) < 40.0 && (fx - 180.0).hypot(fy - 70.0) > 34.0 {
                rgb = [30, 200, 60];
            }
            if y > 150 && (x % 5 == 0 || x % 5 == 1) {
                rgb = [250, 220, 0];
            }
            if letters(b"SAMPLE", 5.0, 40.0, 200.0, x, y) {
                rgb = [235, 10, 10];
            }
            image::Rgba([rgb[0], rgb[1], rgb[2], 255])
        })
    };
    let poster = source(2000, 3000, Source::Poster);
    let crops = [
        ("pattern", pattern(256, 256)),
        ("poster title", image::imageops::crop_imm(&poster, 700, 2200, 256, 256).to_image()),
    ];
    let dir = visual_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let mut tiles = Vec::new();
    let mut index = String::new();
    for (name, img) in &crops {
        let (w, h) = img.dimensions();
        let ycc: Vec<[f32; 3]> = img.as_raw().chunks_exact(4).map(to_ycc).collect();
        let (cw, ch) = (w.div_ceil(2), h.div_ceil(2));
        let mut chroma = vec![[0f32; 2]; (cw * ch) as usize];
        for cy in 0..ch {
            for cx in 0..cw {
                let mut sum = [0f32; 2];
                let mut n = 0.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (x, y) = (cx * 2 + dx, cy * 2 + dy);
                    if x < w && y < h {
                        let p = ycc[(y * w + x) as usize];
                        sum[0] += p[1];
                        sum[1] += p[2];
                        n += 1.0;
                    }
                }
                chroma[(cy * cw + cx) as usize] = [sum[0] / n, sum[1] / n];
            }
        }
        let at = |cx: i64, cy: i64| chroma[(cy.clamp(0, i64::from(ch) - 1) * i64::from(cw) + cx.clamp(0, i64::from(cw) - 1)) as usize];
        let rebuild = |filtered: bool| {
            RgbaImage::from_fn(w, h, |x, y| {
                let l = ycc[(y * w + x) as usize][0];
                let c = if filtered {
                    // Chroma samples sit between luma pairs: weights 3/4 and 1/4.
                    let (nx, ny) = (i64::from(x / 2) + if x % 2 == 0 { -1 } else { 1 }, i64::from(y / 2) + if y % 2 == 0 { -1 } else { 1 });
                    let (ox, oy) = (i64::from(x / 2), i64::from(y / 2));
                    let mut out = [0f32; 2];
                    for (px, py, weight) in [(ox, oy, 9.0), (nx, oy, 3.0), (ox, ny, 3.0), (nx, ny, 1.0)] {
                        let s = at(px, py);
                        out[0] += s[0] * weight / 16.0;
                        out[1] += s[1] * weight / 16.0;
                    }
                    out
                } else {
                    at(i64::from(x / 2), i64::from(y / 2))
                };
                let [r, g, b] = to_rgb([l, c[0], c[1]]);
                image::Rgba([r, g, b, 255])
            })
        };
        let (nearest, filtered) = (rebuild(false), rebuild(true));
        let psnr = |out: &RgbaImage| {
            let (mut sum, mut n) = (0f64, 0f64);
            for (a, b) in img.as_raw().chunks_exact(4).zip(out.as_raw().chunks_exact(4)) {
                for c in 0..3 {
                    sum += (f64::from(a[c]) - f64::from(b[c])).powi(2);
                    n += 1.0;
                }
            }
            10.0 * (255.0f64.powi(2) / (sum / n)).log10()
        };
        let errors = |out: &RgbaImage| {
            RgbaImage::from_fn(w, h, |x, y| {
                let (p, q) = (img.get_pixel(x, y).0, out.get_pixel(x, y).0);
                let d = |i: usize| p[i].abs_diff(q[i]).saturating_mul(4);
                image::Rgba([d(0), d(1), d(2), 255])
            })
        };
        index.push_str(&format!(
            "{name}: PSNR against 4:4:4, nearest {:.2} dB, filtered {:.2} dB\n",
            psnr(&nearest),
            psnr(&filtered)
        ));
        let zoom = |i: &RgbaImage| tile(i.as_raw(), w, (64, 64, 96, 96), 4);
        tiles.push(("444", zoom(img)));
        tiles.push(("NEAR", zoom(&nearest)));
        tiles.push(("FILT", zoom(&filtered)));
        tiles.push(("ERRN", zoom(&errors(&nearest))));
        tiles.push(("ERRF", zoom(&errors(&filtered))));
    }
    let refs: Vec<(&str, RgbaImage)> = tiles.into_iter().collect();
    sheet(&refs).save(dir.join("chroma-420.png")).unwrap();
    std::fs::write(dir.join("chroma-420.txt"), &index).unwrap();
    println!("{index}");
}
