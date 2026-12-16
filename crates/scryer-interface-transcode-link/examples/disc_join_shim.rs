//! The shipped join, [`MatroskaJoinAssembler`], as a command, for the
//! application's end-to-end disc test: that test runs in the application
//! crate, which cannot link this crate, and hands each join to this command.
//!
//! ```text
//! disc_join_shim append <job_id> <disc.json> <item> <piece|-> <output> <record>
//! disc_join_shim assemble <job_id> <output> <side|-> <side_tracks> <metadata|-> <attachments 0|1> [segment...]
//! ```
//!
//! One line on stdout says what the join did:
//! `appended <next>`, `finished <size> <blake3>`, `assembled <size> <blake3>`,
//! or `failed <fault> <code|-> <track|-> <detail>`. The exit code is 0 when a
//! line was written.

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

use scryer_application::transcoding::jobs::disc::DiscRemux;
use scryer_application::transcoding::jobs::{
    AssemblyMetadata, AssemblyRequest, AssemblySide, DiscAppendFault, DiscAppendRequest,
    DiscAppended, TranscodeAssembler, decode_link_json,
};
use scryer_interface_transcode_link::MatroskaJoinAssembler;

fn optional_path(arg: &str) -> Option<PathBuf> {
    (arg != "-").then(|| PathBuf::from(arg))
}

fn one_line(text: &str) -> String {
    text.replace(['\n', '\r'], " ")
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let line = runtime.block_on(async {
        match args.first().map(String::as_str) {
            Some("append") if args.len() == 7 => {
                let bytes = std::fs::read(&args[2]).expect("disc description");
                let disc: DiscRemux = decode_link_json(&bytes).expect("disc description parses");
                let request = DiscAppendRequest {
                    job_id: args[1].clone(),
                    disc,
                    item: args[3].parse().expect("item"),
                    piece: optional_path(&args[4]),
                    output: PathBuf::from(&args[5]),
                    record: PathBuf::from(&args[6]),
                };
                match MatroskaJoinAssembler.append_disc(request).await {
                    Ok(DiscAppended::Appended { next }) => format!("appended {next}"),
                    Ok(DiscAppended::Finished(file)) => {
                        format!("finished {} {}", file.size, file.blake3)
                    }
                    Err(failure) => {
                        let fault = match failure.fault {
                            DiscAppendFault::SeamCheck => "seam_check",
                            DiscAppendFault::Tracks => "tracks",
                            DiscAppendFault::DolbyVision => "dolby_vision",
                            DiscAppendFault::Other => "other",
                        };
                        format!(
                            "failed {fault} {} {} {}",
                            failure.code.as_deref().unwrap_or("-"),
                            failure
                                .track
                                .map_or_else(|| "-".to_string(), |track| track.to_string()),
                            one_line(&failure.detail)
                        )
                    }
                }
            }
            Some("assemble") if args.len() >= 7 => {
                let request = AssemblyRequest {
                    check: None,
                    job_id: args[1].clone(),
                    output: PathBuf::from(&args[2]),
                    side: optional_path(&args[3])
                        .map(|path| {
                            AssemblySide::whole(path, args[4].parse().expect("side tracks"))
                        })
                        .into_iter()
                        .collect(),
                    side_tracks: args[4].parse().expect("side tracks"),
                    metadata: optional_path(&args[5]).map(|source| AssemblyMetadata {
                        source,
                        attachments: args[6] == "1",
                    }),
                    video_segments: args[7..].iter().map(PathBuf::from).collect(),
                    video_turn: None,
                };
                match MatroskaJoinAssembler.assemble(request).await {
                    Ok(file) => format!("assembled {} {}", file.size, file.blake3),
                    Err(failure) => format!(
                        "failed other {} - {}",
                        failure.code.as_deref().unwrap_or("-"),
                        one_line(&failure.detail)
                    ),
                }
            }
            _ => {
                eprintln!("usage: see the file's header");
                std::process::exit(2);
            }
        }
    });
    println!("{line}");
}
