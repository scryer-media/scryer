//! Cost and quality of a resize from each size of
//! [`jpeg_reduced`](crate::jpeg_reduced), and of the trial of
//! [`jpeg_planes`](crate::jpeg_planes), beside a full decode through RGB, on
//! the JPEGs and with the settings of [`jpeg_paths`](super::jpeg_paths). With
//! `SCRYER_MEASURE_IMAGES` every compared picture is also written there as
//! PNG, for other measures of quality.

use super::jpeg_paths::{
    BACKDROP_CASES, POSTER_CASES, cost, inputs, is_progressive, sizes, to_avif,
};
use super::pool;
use crate::Rgba8;
use crate::codec::avif_decode::{AlphaOutput, read_avif};
use crate::jpeg::{ProgressiveRows, jpeg_dimensions};
use crate::jpeg_planes::{Chroma, Handover, resize_jpeg_planes};
use crate::jpeg_reduced::{resize_jpeg_keeping, resize_jpeg_keeping_into, scale};

/// How `other` differs from `reference`: PSNR over RGB in dB, the mean SSIM of
/// the luma over every window of 8 by 8 and the least of any window, and the
/// largest difference of a level.
fn quality(reference: &Rgba8, other: &Rgba8) -> String {
    assert_eq!(
        (reference.width(), reference.height()),
        (other.width(), other.height())
    );
    let (mut squares, mut most) = (0_u64, 0);
    for (a, b) in reference.as_bytes().iter().zip(other.as_bytes()) {
        let off = a.abs_diff(*b);
        squares += u64::from(off).pow(2);
        most = most.max(off);
    }
    let samples = f64::from(reference.width()) * f64::from(reference.height()) * 3.0;
    let psnr = 10.0 * (255.0_f64.powi(2) * samples / squares as f64).log10();
    let luma = |picture: &Rgba8| -> Vec<f64> {
        let pixels = picture.as_bytes().as_chunks::<4>().0.iter();
        pixels
            .map(|&[r, g, b, _]| 0.299 * f64::from(r) + 0.587 * f64::from(g) + 0.114 * f64::from(b))
            .collect()
    };
    let (a, b) = (luma(reference), luma(other));
    let (width, height) = (reference.width() as usize, reference.height() as usize);
    let (mut sum, mut least, mut windows) = (0.0, 1.0_f64, 0);
    for top in 0..=height - 8 {
        for left in 0..=width - 8 {
            let [mut sa, mut sb, mut saa, mut sbb, mut sab] = [0.0; 5];
            for y in top..top + 8 {
                let row = y * width + left..y * width + left + 8;
                for (a, b) in a[row.clone()].iter().zip(&b[row]) {
                    sa += a;
                    sb += b;
                    saa += a * a;
                    sbb += b * b;
                    sab += a * b;
                }
            }
            let (ma, mb) = (sa / 64.0, sb / 64.0);
            let (va, vb, cov) = (
                saa / 64.0 - ma * ma,
                sbb / 64.0 - mb * mb,
                sab / 64.0 - ma * mb,
            );
            let (c1, c2) = ((0.01_f64 * 255.0).powi(2), (0.03_f64 * 255.0).powi(2));
            let ssim = (2.0 * ma * mb + c1) * (2.0 * cov + c2)
                / ((ma * ma + mb * mb + c1) * (va + vb + c2));
            sum += ssim;
            least = least.min(ssim);
            windows += 1;
        }
    }
    format!(
        "{psnr:.2}|{:.5}|{least:.4}|{most}",
        sum / f64::from(windows)
    )
}

/// Keeps `picture` as a PNG when asked to.
fn keep(name: &str, picture: &Rgba8) {
    let Ok(folder) = std::env::var("SCRYER_MEASURE_IMAGES") else {
        return;
    };
    let name = name.replace(['/', '|'], "~");
    let rgba = image::RgbaImage::from_raw(
        picture.width(),
        picture.height(),
        picture.as_bytes().to_vec(),
    )
    .unwrap();
    image::DynamicImage::ImageRgba8(rgba)
        .to_rgb8()
        .save(std::path::Path::new(&folder).join(format!("{name}.png")))
        .unwrap();
}

const KEEPS: [f32; 3] = [2.0, 3.0, 4.0];

/// Lines of `Q` give the quality of each resized picture beside the one of a
/// full decode; lines of `A` the bytes of each AVIF and the quality of what it
/// shows beside that same picture; lines of `T` the cost of each decode.
#[test]
#[ignore = "timing run, not a check"]
fn reduced_decodes() {
    println!("Q|file|size|kind|case|width|keep|scale|psnr|ssim|least ssim|most");
    println!("A|file|size|kind|case|width|keep|scale|bytes|psnr|ssim|least ssim|most");
    println!(
        "T|file|size|kind|case|rows|keep|scale|stage|cpu least|cpu median|wall least|wall median|peak"
    );
    let alone: [(&str, &[u32], u8, u8); 2] =
        [("250 alone", &[250], 4, 85), ("70 alone", &[70], 4, 85)];
    for (name, jpeg, cases) in inputs() {
        let source = jpeg_dimensions(&jpeg, u64::MAX).unwrap();
        let progressive = is_progressive(&jpeg);
        let kind = if progressive {
            "progressive"
        } else {
            "baseline"
        };
        let poster = cases == POSTER_CASES;
        for &(case, widths, speed, avif_quality) in
            cases.iter().chain(if poster { &alone[..] } else { &[] })
        {
            let sizes = sizes(source, widths);
            let label = format!("{name}|{}x{}|{kind}|{case}", source.0, source.1);
            let banded = ProgressiveRows::Banded;
            let full = resize_jpeg_keeping(&jpeg, u64::MAX, banded, 1, None, &sizes).unwrap();
            for picture in &full {
                keep(&format!("{label}|{}|full", picture.width()), picture);
            }
            pool(1).install(|| {
                let modes = [banded, ProgressiveRows::WholePlanes];
                for &rows in if progressive { &modes[..] } else { &modes[..1] } {
                    let resize = cost(|| {
                        resize_jpeg_keeping(&jpeg, u64::MAX, rows, 1, None, &sizes).unwrap()
                    });
                    println!("T|{label}|{rows:?}|-|Full|decode and resize|{resize}");
                    let whole = cost(|| {
                        to_avif(&sizes, speed, avif_quality, |targets| {
                            resize_jpeg_keeping_into(&jpeg, u64::MAX, rows, 1, None, targets)
                        })
                    });
                    println!("T|{label}|{rows:?}|-|Full|whole path|{whole}");
                }
                let shown = |keeping: &str, scale: jpeg_turbo::Scale, files: Vec<Vec<u8>>| {
                    for (avif, full) in files.iter().zip(&full) {
                        let shown = read_avif(avif, u64::MAX).unwrap();
                        let shown = shown.to_rgba(AlphaOutput::Straight).unwrap();
                        let (width, bytes) = (shown.width(), avif.len());
                        let measured = quality(full, &shown);
                        println!("A|{label}|{width}|{keeping}|{scale:?}|{bytes}|{measured}");
                        keep(&format!("{label}|{width}|{keeping} avif"), &shown);
                    }
                };
                let files = to_avif(&sizes, speed, avif_quality, |targets| {
                    resize_jpeg_keeping_into(&jpeg, u64::MAX, banded, 1, None, targets)
                });
                shown("-", jpeg_turbo::Scale::Full, files);
                let mut before = None;
                for ratio in KEEPS {
                    let still = jpeg_turbo::read(&jpeg, u64::MAX).unwrap();
                    let scale = scale(&still, 1, Some(ratio), sizes.iter().copied());
                    let small =
                        resize_jpeg_keeping(&jpeg, u64::MAX, banded, 1, Some(ratio), &sizes)
                            .unwrap();
                    for (full, small) in full.iter().zip(&small) {
                        let width = small.width();
                        println!(
                            "Q|{label}|{width}|{ratio}|{scale:?}|{}",
                            quality(full, small)
                        );
                        keep(&format!("{label}|{width}|{ratio}"), small);
                    }
                    if scale == jpeg_turbo::Scale::Full || before == Some(scale) {
                        println!("T|{label}|-|{ratio}|{scale:?}|as above|");
                        continue;
                    }
                    before = Some(scale);
                    let files = to_avif(&sizes, speed, avif_quality, |targets| {
                        resize_jpeg_keeping_into(&jpeg, u64::MAX, banded, 1, Some(ratio), targets)
                    });
                    shown(&ratio.to_string(), scale, files);
                    let resize = cost(|| {
                        resize_jpeg_keeping(&jpeg, u64::MAX, banded, 1, Some(ratio), &sizes)
                            .unwrap()
                    });
                    println!("T|{label}|-|{ratio}|{scale:?}|decode and resize|{resize}");
                    let whole = cost(|| {
                        to_avif(&sizes, speed, avif_quality, |targets| {
                            resize_jpeg_keeping_into(
                                &jpeg,
                                u64::MAX,
                                banded,
                                1,
                                Some(ratio),
                                targets,
                            )
                        })
                    });
                    println!("T|{label}|-|{ratio}|{scale:?}|whole path|{whole}");
                }
            });
        }
    }
}

/// Lines of `Q` give each AVIF's bytes and the quality of its picture beside
/// the resized RGB of the path in use, before any encode; lines of `T` the
/// cost of each path.
#[test]
#[ignore = "timing run, not a check"]
fn planar_encodes() {
    println!("Q|file|size|kind|layout|case|width|path|bytes|psnr|ssim|least ssim|most");
    println!(
        "T|file|size|kind|layout|case|path|stage|cpu least|cpu median|wall least|wall median|peak"
    );
    for (name, jpeg, _) in inputs() {
        let source = jpeg_dimensions(&jpeg, u64::MAX).unwrap();
        let still = jpeg_turbo::read(&jpeg, u64::MAX).unwrap();
        let kind = if is_progressive(&jpeg) {
            "progressive"
        } else {
            "baseline"
        };
        let layout = still.layout();
        let cases = if name.starts_with("posters") {
            &POSTER_CASES[..]
        } else {
            &BACKDROP_CASES[..]
        };
        for &(case, widths, speed, avif_quality) in cases {
            let sizes = sizes(source, widths);
            let label = format!("{name}|{}x{}|{kind}|{layout:?}|{case}", source.0, source.1);
            let rows = ProgressiveRows::Banded;
            let planes = |chroma, handover| {
                resize_jpeg_planes(&jpeg, u64::MAX, rows, chroma, handover, &sizes).unwrap()
            };
            let encode = |chroma, handover| -> Vec<Vec<u8>> {
                let planes = planes(chroma, handover).unwrap().into_iter();
                planes
                    .map(|planes| planes.encode(speed, avif_quality, 1).unwrap())
                    .collect()
            };
            let today = || {
                to_avif(&sizes, speed, avif_quality, |targets| {
                    resize_jpeg_keeping_into(&jpeg, u64::MAX, rows, 1, None, targets)
                })
            };
            pool(1).install(|| {
                let has_planes = planes(Chroma::Full, Handover::Rows).is_some();
                let reference =
                    resize_jpeg_keeping(&jpeg, u64::MAX, rows, 1, None, &sizes).unwrap();
                let mut made = vec![("rgb", today())];
                if has_planes {
                    made.push(("444", encode(Chroma::Full, Handover::Rows)));
                    made.push(("420", encode(Chroma::Quarter, Handover::Rows)));
                }
                for picture in &reference {
                    keep(&format!("{label}|{}|reference", picture.width()), picture);
                }
                for (path, files) in &made {
                    for (avif, reference) in files.iter().zip(&reference) {
                        let shown = read_avif(avif, u64::MAX).unwrap();
                        let shown = shown.to_rgba(AlphaOutput::Straight).unwrap();
                        let width = shown.width();
                        let measured = quality(reference, &shown);
                        println!("Q|{label}|{width}|{path}|{}|{measured}", avif.len());
                        keep(&format!("{label}|{width}|{path}"), &shown);
                    }
                }
                let resize =
                    cost(|| resize_jpeg_keeping(&jpeg, u64::MAX, rows, 1, None, &sizes).unwrap());
                println!("T|{label}|rgb|decode and resize|{resize}");
                println!("T|{label}|rgb|whole path|{}", cost(today));
                if !has_planes {
                    return;
                }
                for (path, chroma) in [("444", Chroma::Full), ("420", Chroma::Quarter)] {
                    let resize = cost(|| planes(chroma, Handover::Rows));
                    println!("T|{label}|{path}|decode and resize|{resize}");
                    for handover in [Handover::Rows, Handover::Lent] {
                        let whole = cost(|| encode(chroma, handover));
                        println!("T|{label}|{path} {handover:?}|whole path|{whole}");
                    }
                }
            });
        }
    }
}
