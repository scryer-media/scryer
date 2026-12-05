//! Drives the join on files made outside the crate (for example by ffmpeg).
//!
//! ```text
//! real_job packets <file>        one line per complete packet: track ts key size
//! real_job join <spec> <out>     joins what <spec> names, prints the report
//! ```
//!
//! A spec is line based:
//!
//! ```text
//! segments <dir>                 every *.mkv in <dir>, in name order
//! piece <path>                   a side piece; the track lines that follow belong to it
//! track <n> <skip> <keep|-> <resume|->
//! ```

use std::fs::{self, File};
use std::io::BufReader;
use std::path::PathBuf;
use std::time::Instant;

use scryer_matroska_join::synth;
use scryer_matroska_join::{JoinJob, JoinLimits, SidePiece, TrackContinuation, join};

fn opt<T: std::str::FromStr>(s: &str) -> Option<T> {
    if s == "-" {
        None
    } else {
        Some(s.parse().ok().expect("number"))
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("packets") => {
            let r = BufReader::with_capacity(1 << 20, File::open(&args[2]).expect("open"));
            let res = synth::for_each_packet(r, |p| {
                println!("{} {} {} {}", p.track, p.ts, u8::from(p.key), p.data.len());
            });
            match res {
                Ok(()) => println!("end ok"),
                Err(e) => println!("end err {}", e.reason()),
            }
        }
        Some("join") => {
            let spec = fs::read_to_string(&args[2]).expect("spec");
            let mut job: JoinJob<PathBuf> = JoinJob {
                segments: vec![],
                side: vec![],
                limits: JoinLimits::default(),
            };
            for line in spec.lines() {
                let w: Vec<&str> = line.split_whitespace().collect();
                match w.as_slice() {
                    ["segments", dir] => {
                        let mut s: Vec<PathBuf> = fs::read_dir(dir)
                            .expect("segments")
                            .map(|e| e.expect("entry").path())
                            .filter(|p| p.extension().is_some_and(|x| x == "mkv"))
                            .collect();
                        s.sort();
                        job.segments = s;
                    }
                    ["piece", path] => job.side.push(SidePiece {
                        source: PathBuf::from(path),
                        tracks: vec![],
                    }),
                    ["track", n, skip, keep, resume] => job
                        .side
                        .last_mut()
                        .expect("piece first")
                        .tracks
                        .push(TrackContinuation {
                            track: n.parse().expect("track"),
                            skip_packets: skip.parse().expect("skip"),
                            keep_packets: opt(keep),
                            resume_timestamp: opt(resume),
                        }),
                    [] => {}
                    _ => panic!("bad spec line: {line}"),
                }
            }
            let out = File::create(&args[3]).expect("out");
            let t = Instant::now();
            match join(&job, out) {
                Ok(r) => {
                    println!(
                        "ok {} segments, {} pieces, {} bytes, {} clusters, {} cues, {:.3} s",
                        job.segments.len(),
                        job.side.len(),
                        r.bytes,
                        r.clusters,
                        r.cue_points,
                        t.elapsed().as_secs_f64()
                    );
                    for tr in &r.tracks {
                        println!("{tr:?}");
                    }
                }
                Err(e) => {
                    println!("refused {}: {e}", e.reason());
                    std::process::exit(2);
                }
            }
        }
        _ => panic!("packets <file> | join <spec> <out>"),
    }
}
