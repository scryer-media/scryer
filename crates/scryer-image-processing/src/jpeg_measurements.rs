//! Time and peak heap of the paths a JPEG takes to stored artwork, on every
//! JPEG in the subfolders `posters` and `backdrops` of the folder
//! `SCRYER_MEASURE_JPEGS` names, on one thread. `SCRYER_MEASURE_RUNS` sets how
//! many timed runs each case has, and `SCRYER_MEASURE_FILES` keeps only the
//! files whose name contains it.

use std::time::Instant;

use image_resize_turbo::RowSink;

use super::{counting, files, pool};
use crate::ImageResult;
use crate::artwork::scaled_height;
use crate::codec::avif::AvifRows;
use crate::jpeg::{ProgressiveRows, jpeg_dimensions, resize_jpeg_rows, resize_jpeg_rows_into};

/// Processor time of the calling thread in milliseconds. Unlike the wall
/// clock it does not count the time other programs have the processor.
fn thread_ms() -> f64 {
    #[repr(C)]
    struct Timespec {
        seconds: i64,
        nanoseconds: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: i32, time: *mut Timespec) -> i32;
    }
    const THREAD_CPUTIME: i32 = if cfg!(target_os = "macos") { 16 } else { 3 };
    let mut time = Timespec {
        seconds: 0,
        nanoseconds: 0,
    };
    // SAFETY: on the 64-bit Unix hosts this is run on, `timespec` is two
    // 64-bit integers, and the call writes only to the one it is given.
    let status = unsafe { clock_gettime(THREAD_CPUTIME, &mut time) };
    assert_eq!(status, 0);
    time.seconds as f64 * 1e3 + time.nanoseconds as f64 / 1e6
}

/// Least and median of the wall time and of the processor time, in
/// milliseconds, and the peak heap of one more run.
pub(super) struct Cost {
    wall: (f64, f64),
    thread: (f64, f64),
    pub(super) peak: usize,
}

impl std::fmt::Display for Cost {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:.3}|{:.3}|{:.3}|{:.3}|{}",
            self.thread.0, self.thread.1, self.wall.0, self.wall.1, self.peak
        )
    }
}

pub(super) fn cost<T>(mut run: impl FnMut() -> T) -> Cost {
    let runs = std::env::var("SCRYER_MEASURE_RUNS")
        .ok()
        .and_then(|runs| runs.parse().ok())
        .unwrap_or(7_usize);
    std::hint::black_box(run());
    let (mut wall, mut thread) = (Vec::new(), Vec::new());
    for _ in 0..runs {
        let (clock, start) = (Instant::now(), thread_ms());
        std::hint::black_box(run());
        thread.push(thread_ms() - start);
        wall.push(clock.elapsed().as_secs_f64() * 1e3);
    }
    let summary = |mut samples: Vec<f64>| {
        samples.sort_by(f64::total_cmp);
        (samples[0], samples[runs / 2])
    };
    let (out, peak) = counting::peak(&mut run);
    std::hint::black_box(out);
    Cost {
        wall: summary(wall),
        thread: summary(thread),
        peak,
    }
}

/// What a source is made into: a name, the widths, and the AVIF settings.
pub(super) type Case = (&'static str, &'static [u32], u8, u8);

/// The stored variants and the overlay master of a poster.
pub(super) const POSTER_CASES: [Case; 2] =
    [("variants", &[250, 70], 4, 85), ("master", &[1000], 6, 85)];
/// The stored variant of a backdrop.
pub(super) const BACKDROP_CASES: [Case; 1] = [("variant", &[1280], 7, 80)];

/// Every measured file, with the cases it is measured in.
pub(super) fn inputs() -> Vec<(String, Vec<u8>, &'static [Case])> {
    let only = std::env::var("SCRYER_MEASURE_FILES").unwrap_or_default();
    [
        ("posters", &POSTER_CASES[..]),
        ("backdrops", &BACKDROP_CASES[..]),
    ]
    .into_iter()
    .flat_map(|(within, cases)| {
        files("SCRYER_MEASURE_JPEGS", within)
            .into_iter()
            .map(move |(name, jpeg)| (format!("{within}/{name}"), jpeg, cases))
    })
    .filter(|(name, ..)| name.contains(&only))
    .collect()
}

/// The first frame header's marker says that the JPEG is progressive.
pub(super) fn is_progressive(jpeg: &[u8]) -> bool {
    let mut at = 2;
    while let Some(&[0xFF, marker, high, low]) = jpeg.get(at..at + 4) {
        match marker {
            0xC2 => return true,
            0xC0 | 0xC1 | 0xDA => return false,
            _ => at += 2 + usize::from(u16::from_be_bytes([high, low])),
        }
    }
    false
}

/// The size of each of `widths`, none wider than the source.
pub(super) fn sizes(source: (u32, u32), widths: &[u32]) -> Vec<(u32, u32)> {
    widths
        .iter()
        .map(|&width| {
            let width = width.min(source.0);
            (width, scaled_height(source.0, source.1, width))
        })
        .collect()
}

/// The AVIF of each of `sizes`, its rows fed by `feed`, on this thread.
pub(super) fn to_avif(
    sizes: &[(u32, u32)],
    speed: u8,
    quality: u8,
    feed: impl FnOnce(Vec<((u32, u32), &mut dyn RowSink)>) -> ImageResult<()>,
) -> Vec<Vec<u8>> {
    let mut encoders: Vec<AvifRows> = sizes
        .iter()
        .map(|&(width, height)| AvifRows::new(width, height, speed, quality, || 1))
        .collect();
    let targets = encoders.iter_mut().map(AvifRows::target).collect();
    feed(targets).unwrap();
    encoders
        .into_iter()
        .map(|encoder| encoder.finish().unwrap())
        .collect()
}

/// The title image path, from a JPEG's bytes to its AVIFs, and the part of it
/// that ends with the resized rows.
#[test]
#[ignore = "timing run, not a check"]
fn jpeg_paths() {
    println!("file|size|kind|case|rows|stage|cpu least|cpu median|wall least|wall median|peak");
    for (name, jpeg, cases) in inputs() {
        let source = jpeg_dimensions(&jpeg, u64::MAX).unwrap();
        let progressive = is_progressive(&jpeg);
        let (kind, modes) = if progressive {
            (
                "progressive",
                &[ProgressiveRows::Banded, ProgressiveRows::WholePlanes][..],
            )
        } else {
            ("baseline", &[ProgressiveRows::Banded][..])
        };
        for &(case, widths, speed, quality) in cases {
            let sizes = sizes(source, widths);
            for &rows in modes {
                let label = format!("{name}|{}x{}|{kind}|{case}|{rows:?}", source.0, source.1);
                pool(1).install(|| {
                    let resized =
                        cost(|| resize_jpeg_rows(&jpeg, u64::MAX, rows, 1, &sizes).unwrap());
                    println!("{label}|decode and resize|{resized}");
                    let whole = cost(|| {
                        to_avif(&sizes, speed, quality, |targets| {
                            resize_jpeg_rows_into(&jpeg, u64::MAX, rows, 1, targets)
                        })
                    });
                    println!("{label}|whole path|{whole}");
                });
            }
        }
    }
}
