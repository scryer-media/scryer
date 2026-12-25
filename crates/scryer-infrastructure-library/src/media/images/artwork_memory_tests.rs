//! Peak heap of every path that turns a source JPEG into stored artwork,
//! one image alone and four at once on a standard host's artwork pool.
//! Ignored: a measurement, not a check. The peaks do not depend on the
//! build profile, and the times are only as steady as the host.

use scryer_application::disk::Disk;
use scryer_application::{AppResult, TitleImageKind, TitleImageProcessor, TitleImageVariantSpec};

use super::artwork_tests::{photo_jpeg, progressive_jpeg, with_orientation};
use super::processor::HttpTitleImageProcessor;
use crate::media::overlays::{encode_episode_master, encode_master};

/// One path from a source's bytes to its encoded artwork.
#[derive(Clone, Copy, Debug)]
enum Path {
    Title(TitleImageKind),
    /// A backdrop encoded on one thread, as beside other images.
    TitleOneThread,
    /// A title variant as wide as its source beside a narrower one.
    TitleFullWidth,
    PosterMaster,
    EpisodeMaster,
    Proxy,
}

fn specs(widths: &[u32]) -> Vec<TitleImageVariantSpec> {
    widths
        .iter()
        .map(|&width| TitleImageVariantSpec {
            variant_key: format!("w{width}"),
            width,
        })
        .collect()
}

async fn run(processor: HttpTitleImageProcessor, path: Path, body: Vec<u8>) -> AppResult<usize> {
    let url = "https://example.com/artwork";
    let title = |kind, widths: &[u32], body: Vec<u8>| {
        let (specs, this) = (specs(widths), processor.clone());
        processor.run_on_artwork_pool("measured title artwork", move || {
            let made = this.process_bytes(kind, url, body, None, None, specs)?;
            Ok(made
                .variants
                .iter()
                .map(|variant| variant.bytes.len())
                .sum())
        })
    };
    match path {
        Path::Title(TitleImageKind::Fanart) => title(TitleImageKind::Fanart, &[1280], body).await,
        Path::TitleOneThread => {
            let _other = processor.pool().await?.job();
            title(TitleImageKind::Fanart, &[1280], body).await
        }
        Path::Title(kind) => title(kind, &[250, 70], body).await,
        Path::TitleFullWidth => title(TitleImageKind::Poster, &[u32::MAX, 70], body).await,
        Path::PosterMaster => {
            processor
                .run_on_artwork_pool("measured poster master", move || {
                    Ok(encode_master(body)?.len())
                })
                .await
        }
        Path::EpisodeMaster => {
            processor
                .run_on_artwork_pool("measured episode master", move || {
                    let made = encode_episode_master(body)?;
                    Ok(made.master.2.len() + made.small.2.len())
                })
                .await
        }
        Path::Proxy => Ok(processor.encode_cached_jpeg(body, 500).await?.len()),
    }
}

/// Peak heap and wall time of each path, the source's own bytes counted:
/// synthetic posters and backdrops, baseline and progressive, a poster its
/// EXIF turns, and the JPEGs listed, colon separated, in
/// `SCRYER_ARTWORK_CORPUS`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "measurement"]
async fn artwork_path_peaks() {
    let mut inputs: Vec<(String, Vec<u8>)> = Vec::new();
    for (width, height, what) in [(2000, 3000, "poster"), (3840, 2160, "backdrop")] {
        let baseline = photo_jpeg(width, height);
        if let Some(progressive) = progressive_jpeg(&baseline) {
            inputs.push((format!("synthetic {what} progressive"), progressive));
        }
        inputs.push((format!("synthetic {what} baseline"), baseline));
    }
    let turned = with_orientation(&photo_jpeg(3000, 2000), 6);
    inputs.push(("synthetic turned poster baseline".into(), turned));
    let mut small = photo_jpeg(1000, 1500);
    inputs.push((
        "synthetic master-size poster baseline".into(),
        small.clone(),
    ));
    if let Some(progressive) = progressive_jpeg(&small) {
        small = progressive;
        inputs.push(("synthetic master-size poster progressive".into(), small));
    }
    for path in std::env::var("SCRYER_ARTWORK_CORPUS")
        .unwrap_or_default()
        .split(':')
        .filter(|path| !path.is_empty())
    {
        let path = std::path::PathBuf::from(path);
        let bytes = Disk::process().read(path.clone()).await.unwrap();
        let name = path.file_stem().unwrap().to_string_lossy().into_owned();
        inputs.push((format!("corpus {name}"), bytes));
    }

    let processor = HttpTitleImageProcessor::with_workers(4);
    processor.start_encoding_workers().await.unwrap();
    println!("| input | body | path | in flight | peak heap | least ms |");
    println!("|---|---|---|---|---|---|");
    for (label, bytes) in inputs {
        let paths: &[Path] = if label.contains("backdrop") || label.contains("corpus") {
            &[
                Path::Title(TitleImageKind::Fanart),
                Path::TitleOneThread,
                Path::EpisodeMaster,
                Path::Proxy,
            ]
        } else if label.contains("master-size") {
            &[Path::PosterMaster, Path::TitleFullWidth]
        } else {
            &[
                Path::Title(TitleImageKind::Poster),
                Path::PosterMaster,
                Path::Proxy,
            ]
        };
        for &path in paths {
            for in_flight in [1, 4] {
                // Tables and pools made on first use are not the image's.
                run(processor.clone(), path, bytes.clone()).await.unwrap();
                let (mut peak, mut least) = (0, f64::INFINITY);
                for _ in 0..4 {
                    let before = crate::test_alloc::reset_peak();
                    let start = std::time::Instant::now();
                    let mut running = tokio::task::JoinSet::new();
                    for _ in 0..in_flight {
                        running.spawn(run(processor.clone(), path, bytes.clone()));
                    }
                    while let Some(made) = running.join_next().await {
                        std::hint::black_box(made.unwrap().unwrap());
                    }
                    least = least.min(start.elapsed().as_secs_f64() * 1000.0);
                    peak = peak.max(crate::test_alloc::peak().saturating_sub(before));
                }
                println!(
                    "| {label} | {:.2} MiB | {path:?} | {in_flight} | {:.2} MiB | {least:.0} |",
                    bytes.len() as f64 / (1024.0 * 1024.0),
                    peak as f64 / (1024.0 * 1024.0),
                );
            }
        }
    }
}
