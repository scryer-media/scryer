//! Stages one image subtitle exactly as subtitle generation does and copies
//! the staged files into a directory, for checking a generator plugin against
//! the host's own stream format.
//!
//! ```text
//! stage_image_subtitle embedded <video.mkv> <subtitle-track-ordinal> <out-dir>
//! stage_image_subtitle sup <file.sup> <out-dir>
//! stage_image_subtitle idxsub <file.idx> <file.sub> <stream-index> <out-dir>
//! ```
//!
//! The sources are only read. `<out-dir>` must exist; it receives
//! `track.stream` and, for VobSub, `track.idx`. One JSON line describing the
//! staged input goes to standard output.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use scryer_application::subtitles::image_input::{ImageSubtitleSource, stage_image_input_blocking};

fn usage() -> ExitCode {
    eprintln!("usage: see the example's header comment");
    ExitCode::from(2)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let (source, out) = match args.as_slice() {
        ["embedded", video, ordinal, out] => {
            let Ok(ordinal) = ordinal.parse() else {
                return usage();
            };
            (
                ImageSubtitleSource::Embedded {
                    video: PathBuf::from(video),
                    ordinal,
                    expected_bytes: None,
                },
                *out,
            )
        }
        ["sup", path, out] => (
            ImageSubtitleSource::Sup {
                path: PathBuf::from(path),
            },
            *out,
        ),
        ["idxsub", idx, sub, stream, out] => {
            let Ok(stream) = stream.parse() else {
                return usage();
            };
            (
                ImageSubtitleSource::IdxSub {
                    idx: PathBuf::from(idx),
                    sub: PathBuf::from(sub),
                    stream,
                },
                *out,
            )
        }
        _ => return usage(),
    };

    let staged = match stage_image_input_blocking(&source) {
        Ok(staged) => staged,
        Err(error) => {
            println!(
                "{}",
                serde_json::json!({
                    "ok": false,
                    "reason": error.validation_reason(),
                    "message": error.to_string(),
                })
            );
            return ExitCode::FAILURE;
        }
    };
    let out = Path::new(out);
    // disk-guard: test, example and build-script code may call the filesystem directly.
    #[expect(
        clippy::disallowed_methods,
        reason = "an example copies its staged files out directly"
    )]
    let copy = |from: &Path, name: &str| std::fs::copy(from, out.join(name));
    if let Err(error) = copy(&staged.stream_path, "track.stream") {
        eprintln!("cannot write the staged stream: {error}");
        return ExitCode::FAILURE;
    }
    if let Some(header) = &staged.header_path
        && let Err(error) = copy(header, "track.idx")
    {
        eprintln!("cannot write the staged header: {error}");
        return ExitCode::FAILURE;
    }
    println!(
        "{}",
        serde_json::json!({
            "ok": true,
            "codec": staged.codec.as_str(),
            "stream_bytes": staged.stream_bytes,
            "checksum": staged.checksum,
            "header_bytes": staged.header_bytes,
            "packets": staged.packets,
        })
    );
    ExitCode::SUCCESS
}
