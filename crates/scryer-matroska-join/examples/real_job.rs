//! Drives the join on files made outside the crate (for example by ffmpeg).
//!
//! ```text
//! real_job packets <file>        one line per complete packet: track ts key size
//! real_job join <spec> <out>     joins what <spec> names, prints the report
//! real_job walk <source>         digests every track of a Matroska source
//! real_job verify <source> <spec> <out> <map>
//!                                joins, walks the source, compares, and names
//!                                the first differing packet of each failed copy
//! ```
//!
//! A map is comma separated `<output track>=<role>`: `c<n>` a copy of source
//! track n, `v<n>` an encode of source video track n, `e` another encode.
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
use std::path::{Path, PathBuf};
use std::time::Instant;

use scryer_matroska_join::synth;
use scryer_matroska_join::{
    JoinJob, JoinLimits, SidePiece, TrackContinuation, TrackMapping, TrackRole, compare,
    digest_source, join, locate_difference,
};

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
            let job = parse_spec(&args[2]);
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
                        println!(
                            "track {} {} packets {} ts {:?}..{:?} digest {}",
                            tr.number,
                            tr.codec_id,
                            tr.packets,
                            tr.first_timestamp,
                            tr.last_timestamp,
                            hex(&tr.digest.digest)
                        );
                    }
                }
                Err(e) => {
                    println!("refused {}: {e}", e.reason());
                    std::process::exit(2);
                }
            }
        }
        Some("walk") => {
            let t = Instant::now();
            let d = digest_source(Path::new(&args[2]), &[], &JoinLimits::default())
                .unwrap_or_else(|e| panic!("walk refused {}: {e}", e.reason()));
            println!("walked in {:.3} s", t.elapsed().as_secs_f64());
            for tr in &d.tracks {
                println!(
                    "source track {} {} {:?} packets {} ({} without timestamp) ts {:?}..{:?} digest {}",
                    tr.number,
                    tr.codec_id,
                    tr.digest.encoding,
                    tr.digest.packets,
                    tr.digest.packets_without_timestamp,
                    tr.digest.first_timestamp,
                    tr.digest.last_timestamp,
                    hex(&tr.digest.digest)
                );
            }
        }
        Some("verify") => {
            let (source, job, out) = (Path::new(&args[2]), parse_spec(&args[3]), &args[4]);
            let map: Vec<TrackMapping> = args[5]
                .split(',')
                .map(|m| {
                    let (o, r) = m.split_once('=').expect("map entry");
                    let role = match (&r[..1], &r[1..]) {
                        ("c", n) => TrackRole::Copy {
                            source_track: n.parse().expect("source track"),
                        },
                        ("v", n) => TrackRole::EncodedVideo {
                            source_track: n.parse().expect("source track"),
                        },
                        _ => TrackRole::Encoded,
                    };
                    TrackMapping {
                        output_track: o.parse().expect("output track"),
                        role,
                    }
                })
                .collect();
            let limits = JoinLimits::default();
            let t = Instant::now();
            let report = join(&job, File::create(out).expect("out"))
                .unwrap_or_else(|e| panic!("join refused {}: {e}", e.reason()));
            println!("joined in {:.3} s", t.elapsed().as_secs_f64());
            let t = Instant::now();
            let tracks: Vec<u64> =
                map.iter()
                    .filter_map(|m| match m.role {
                        TrackRole::Copy { source_track }
                        | TrackRole::EncodedVideo { source_track } => Some(source_track),
                        TrackRole::Encoded => None,
                    })
                    .collect();
            let src = digest_source(source, &tracks, &limits)
                .unwrap_or_else(|e| panic!("walk refused {}: {e}", e.reason()));
            println!("walked the source in {:.3} s", t.elapsed().as_secs_f64());
            let t = Instant::now();
            let verdicts = compare(&src, &map, &report);
            println!("compared in {:.6} s", t.elapsed().as_secs_f64());
            for (v, m) in verdicts.iter().zip(&map) {
                println!(
                    "output track {} {} {:?}",
                    v.output_track,
                    v.outcome.reason(),
                    v.outcome
                );
                let ranges = v.outcome.ranges();
                if let (false, TrackRole::Copy { source_track }) = (ranges.is_empty(), m.role) {
                    let t = Instant::now();
                    let d = locate_difference(
                        source,
                        source_track,
                        Path::new(out),
                        v.output_track,
                        &ranges,
                        &limits,
                    )
                    .unwrap_or_else(|e| panic!("locate refused {}: {e}", e.reason()));
                    match d {
                        Some(d) => println!(
                            "  first difference: packet {} {} source {:?} output {:?} ({:.3} s)",
                            d.packet,
                            d.what.reason(),
                            d.source,
                            d.output,
                            t.elapsed().as_secs_f64()
                        ),
                        None => println!("  no difference located"),
                    }
                }
            }
        }
        _ => panic!(
            "packets <file> | join <spec> <out> | walk <source> | verify <source> <spec> <out> <map>"
        ),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn parse_spec(path: &str) -> JoinJob<PathBuf> {
    let spec = fs::read_to_string(path).expect("spec");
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
    job
}
