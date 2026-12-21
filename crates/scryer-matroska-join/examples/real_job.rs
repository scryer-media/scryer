//! Drives the join on files made outside the crate (for example by ffmpeg).
//!
//! ```text
//! real_job packets <file>        one line per complete packet: track ts key size
//! real_job join <spec> <out>     joins what <spec> names, prints the report
//! real_job walk <source>         digests every track of a source with the
//!                                standalone walk (Matroska) or mediaprobe's
//!                                pull reader (MP4)
//! real_job tap <source> <order|shuffle|tailfirst|resume>
//!                                serves the source to a tap in 64 KiB units:
//!                                in order, out of order, the last 1 MiB
//!                                second, or stopped half way, checkpointed
//!                                and resumed (MP4: the last 1 MiB second)
//! real_job verify <source> <spec> <out> <map>
//!                                joins, taps the source in 64 KiB units,
//!                                compares, and names the first differing
//!                                packet of each failed copy
//!
//! A source named `*.mp4`, `*.m4v` or `*.mov` is read as MP4.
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

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::fs::{self, File};
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::time::Instant;

use scryer_matroska_join::synth;
use scryer_matroska_join::{
    InputSource, JoinJob, JoinLimits, SidePiece, SourceDigests, SourceTap, TapOptions, TapStats,
    TrackContinuation, TrackMapping, TrackRole, compare, digest_source, join, locate_difference,
    mp4_walk,
};

const UNIT: u64 = 64 << 10;

/// An input file, opened directly: the join crate reads no files itself.
struct FileInput(PathBuf);

impl InputSource for FileInput {
    fn open(&self) -> io::Result<Box<dyn Read + '_>> {
        Ok(Box::new(BufReader::with_capacity(
            128 * 1024,
            File::open(&self.0)?,
        )))
    }
}

fn is_mp4(path: &Path) -> bool {
    path.extension()
        .and_then(|x| x.to_str())
        .is_some_and(|x| matches!(x, "mp4" | "m4v" | "mov"))
}

fn new_tap(path: &Path, len: u64, tracks: &[u64], options: &TapOptions) -> SourceTap {
    let limits = JoinLimits::default();
    if is_mp4(path) {
        SourceTap::mp4(len, tracks, &limits, options)
    } else {
        SourceTap::matroska(len, tracks, &limits, options)
            .unwrap_or_else(|e| panic!("tap refused {}: {e}", e.reason()))
    }
}

/// Serves `path` to a tap in 64 KiB units, then what the tap asks for
/// again. Returns the digests, the bytes served more than once, and the
/// tap's stats.
fn tap_source(path: &Path, tracks: &[u64], mode: &str) -> (SourceDigests, u64, TapStats) {
    let file = File::open(path).expect("open");
    let len = file.metadata().expect("metadata").len();
    let options = TapOptions {
        checkpoint_every: 16 << 20,
        ..TapOptions::default()
    };
    let mut order: Vec<u64> = (0..len.div_ceil(UNIT)).map(|i| i * UNIT).collect();
    if mode == "tailfirst" || (mode == "resume" && is_mp4(path)) {
        // As a player or ffmpeg reads a file whose movie box is at the end:
        // the first unit, the last 1 MiB, then the rest.
        let tail = order.split_off(order.len().saturating_sub(16).max(1));
        let rest = order.split_off(1);
        order.extend(tail);
        order.extend(rest);
    }
    if mode == "shuffle" {
        // Neighbours swapped, and one unit served 64 units early.
        for pair in order.chunks_mut(2) {
            pair.reverse();
        }
        if order.len() > 80 {
            let late = order.remove(70);
            order.insert(6, late);
        }
    }
    let mut buf = vec![0u8; UNIT as usize];
    let mut refed = 0u64;
    let read = |at: u64, n: u64, buf: &mut Vec<u8>| {
        buf.resize(n as usize, 0);
        let mut handle = &file;
        handle.seek(SeekFrom::Start(at)).expect("seek");
        handle.read_exact(buf).expect("read");
    };
    let answer = |tap: &mut SourceTap, buf: &mut Vec<u8>, refed: &mut u64| {
        while let Some(r) = tap.need() {
            let mut at = r.start;
            while at < r.end {
                let n = UNIT.min(r.end - at);
                read(at, n, buf);
                *refed += n;
                tap.feed(at, buf)
                    .unwrap_or_else(|e| panic!("tap refused {}: {e}", e.reason()));
                at += n;
            }
        }
    };
    let mut tap = new_tap(path, len, tracks, &options);
    let stop = if mode == "resume" { len / 2 } else { u64::MAX };
    let mut served = 0u64;
    let mut next = 0;
    while next < order.len() {
        let at = order[next];
        next += 1;
        let n = UNIT.min(len - at);
        served += n;
        read(at, n, &mut buf);
        tap.feed(at, &buf)
            .unwrap_or_else(|e| panic!("tap refused {}: {e}", e.reason()));
        answer(&mut tap, &mut buf, &mut refed);
        if served >= stop {
            let cp = tap.checkpoint().expect("a checkpoint");
            println!("checkpoint after {served} bytes: {} bytes", cp.len());
            drop(tap);
            tap = SourceTap::resume(&cp, len, &JoinLimits::default(), &options)
                .unwrap_or_else(|e| panic!("resume refused {}: {e}", e.reason()));
            answer(&mut tap, &mut buf, &mut refed);
            break;
        }
    }
    // After a resume the server goes on from where it stopped.
    for &at in &order[next..] {
        let n = UNIT.min(len - at);
        read(at, n, &mut buf);
        tap.feed(at, &buf)
            .unwrap_or_else(|e| panic!("tap refused {}: {e}", e.reason()));
        answer(&mut tap, &mut buf, &mut refed);
    }
    let stats = tap.stats();
    let d = tap
        .finish()
        .unwrap_or_else(|e| panic!("tap refused {}: {e}", e.reason()));
    (d, refed, stats)
}

fn print_digests(label: &str, d: &SourceDigests) {
    for tr in &d.tracks {
        println!(
            "{label} track {} {} {:?} packets {} ({} without timestamp) ts {:?}..{:?} digest {}",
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
            let path = Path::new(&args[2]);
            let d = if is_mp4(path) {
                // A test oracle: the whole file in memory.
                let bytes = fs::read(path).expect("read");
                mp4_walk(&bytes, &[], &JoinLimits::default())
                    .unwrap_or_else(|e| panic!("walk refused {}: {e}", e.reason()))
            } else {
                digest_source(&FileInput(path.into()), &[], &JoinLimits::default())
                    .unwrap_or_else(|e| panic!("walk refused {}: {e}", e.reason()))
            };
            println!("walked in {:.3} s", t.elapsed().as_secs_f64());
            print_digests("source", &d);
        }
        Some("tap") => {
            let t = Instant::now();
            let (d, refed, stats) = tap_source(Path::new(&args[2]), &[], &args[3]);
            println!(
                "tapped ({}) in {:.3} s: fed {} used {} held peak {} dropped {} served again {}",
                args[3],
                t.elapsed().as_secs_f64(),
                stats.fed,
                stats.used,
                stats.held_peak,
                stats.dropped,
                refed
            );
            print_digests("source", &d);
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
            let (src, refed, _) = tap_source(source, &tracks, "order");
            println!(
                "tapped the source in {:.3} s, {refed} bytes served again",
                t.elapsed().as_secs_f64()
            );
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
                        &FileInput(source.into()),
                        source_track,
                        &FileInput(out.into()),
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
            "packets <file> | join <spec> <out> | walk <source> | tap <source> <order|shuffle|tailfirst|resume> | verify <source> <spec> <out> <map>"
        ),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn parse_spec(path: &str) -> JoinJob<FileInput> {
    let spec = fs::read_to_string(path).expect("spec");
    let mut job: JoinJob<FileInput> = JoinJob {
        segments: vec![],
        side: vec![],
        metadata: None,
        video_turn: None,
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
                job.segments = s.into_iter().map(FileInput).collect();
            }
            ["piece", path] => job.side.push(SidePiece {
                source: FileInput(PathBuf::from(path)),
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
                    start: None,
                    end: None,
                }),
            [] => {}
            _ => panic!("bad spec line: {line}"),
        }
    }
    job
}
