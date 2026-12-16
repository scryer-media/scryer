//! Builds a large synthetic transcode (video segments plus a side stream
//! in two pieces, as after one resume) and times the join.
//!
//! ```text
//! join_bench gen  <dir> <minutes> <video frame bytes>
//! join_bench join <dir>
//! join_bench verify <dir>
//! ```

// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use scryer_matroska_join::synth::{self, SynthFile, SynthPacket, SynthTrack};
use scryer_matroska_join::{InputSource, JoinJob, JoinLimits, SidePiece, TrackContinuation, join};

const SEGMENT_FRAMES: u64 = 240; // 10 s at 24000/1001
const GOP: u64 = 48;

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

fn frame_ts(i: u64) -> i64 {
    ((u128::from(i) * 41_708_333 + 500_000) / 1_000_000) as i64
}

fn frames(range: std::ops::Range<u64>, bytes: usize) -> impl Iterator<Item = SynthPacket> {
    range.map(move |f| {
        let mut data = synth::packet_bytes(1, f, 64);
        data.resize(bytes, (f & 0xFF) as u8);
        SynthPacket::simple(1, frame_ts(f), f % GOP == 0, data)
    })
}

fn side_file() -> SynthFile {
    SynthFile {
        scale: 1_000_000,
        title: Some("Synthetic Feature".into()),
        tracks: vec![SynthTrack::opus(1, 0xB1), SynthTrack::truehd(2, 0xB2)],
        ..SynthFile::default()
    }
}

/// Side pieces: run 1 to `cut_ms` (Opus kept to k1, TrueHD to its sync
/// packet t1), run 2 restarted one second before.
struct Plan {
    total_frames: u64,
    opus_total: i64,
    thd_total: i64,
    k1: i64,
    t1: i64,
}

fn plan(minutes: u64) -> Plan {
    let total_frames = minutes * 60 * 24_000 / 1001 / SEGMENT_FRAMES * SEGMENT_FRAMES;
    let dur_ms = frame_ts(total_frames);
    let cut = dur_ms / 2;
    Plan {
        total_frames,
        opus_total: (dur_ms + 7) / 20,
        thd_total: dur_ms / 10,
        k1: (cut + 7) / 20,
        t1: cut / 10 / 10 * 10,
    }
}

/// Opus packet `k` of run `seed`. The first byte is a valid TOC (CELT
/// fullband, 20 ms, one frame) so an external demuxer's parser accepts it.
fn opus_bytes(seed: u64, k: i64) -> Vec<u8> {
    let mut data = synth::packet_bytes(10 + seed, k as u64, 160);
    data[0] = 0xFC;
    data
}

fn write_side(path: &Path, opus: std::ops::Range<i64>, seed: u64, thd: std::ops::Range<i64>) {
    let mut w = BufWriter::with_capacity(1 << 20, File::create(path).unwrap());
    let mut o = opus
        .map(move |k| SynthPacket::simple(1, k * 20 - 7, true, opus_bytes(seed, k)))
        .peekable();
    let mut t = thd
        .map(|k| {
            SynthPacket::simple(
                2,
                k * 10,
                k % 10 == 0,
                synth::packet_bytes(20, k as u64, 1200),
            )
        })
        .peekable();
    // The two tracks merged in time order, generated as they are written.
    let merged = std::iter::from_fn(move || match (o.peek(), t.peek()) {
        (Some(a), Some(b)) if (a.ts, a.track) <= (b.ts, b.track) => o.next(),
        (Some(_), Some(_)) => t.next(),
        (Some(_), None) => o.next(),
        (None, _) => t.next(),
    });
    side_file().write_stream(merged, &mut w).unwrap();
    w.flush().unwrap();
}

fn generate(dir: &Path, minutes: u64, frame_bytes: usize) {
    fs::create_dir_all(dir.join("seg")).unwrap();
    let p = plan(minutes);
    let video = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::video(1, 0xA1)],
        ..SynthFile::default()
    };
    for s in 0..p.total_frames / SEGMENT_FRAMES {
        let mut w = BufWriter::with_capacity(
            1 << 20,
            File::create(dir.join(format!("seg/v{s:05}.mkv"))).unwrap(),
        );
        video
            .write_stream(
                frames(s * SEGMENT_FRAMES..(s + 1) * SEGMENT_FRAMES, frame_bytes),
                &mut w,
            )
            .unwrap();
        w.flush().unwrap();
    }
    // Run 1 delivered a little past the checkpoint; run 2 restarts one
    // second (50 Opus packets) early and at the TrueHD sync packet 100
    // packets before the checkpoint.
    write_side(&dir.join("side1.mkv"), 0..p.k1 + 30, 0, 0..p.t1 + 37);
    write_side(
        &dir.join("side2.mkv"),
        p.k1 - 50..p.opus_total,
        1,
        p.t1 - 100..p.thd_total,
    );
    fs::write(dir.join("plan.txt"), format!("{minutes} {frame_bytes}\n")).unwrap();
}

fn job(dir: &Path) -> (JoinJob<FileInput>, Plan) {
    let s = fs::read_to_string(dir.join("plan.txt")).unwrap();
    let minutes: u64 = s.split_whitespace().next().unwrap().parse().unwrap();
    let p = plan(minutes);
    let mut segments: Vec<PathBuf> = fs::read_dir(dir.join("seg"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    segments.sort();
    let c = |track, skip, keep, resume| TrackContinuation {
        track,
        skip_packets: skip,
        keep_packets: keep,
        resume_timestamp: resume,
        start: None,
        end: None,
    };
    let job = JoinJob {
        segments: segments.into_iter().map(FileInput).collect(),
        side: vec![
            SidePiece {
                source: FileInput(dir.join("side1.mkv")),
                tracks: vec![
                    c(1, 0, Some(p.k1 as u64), None),
                    c(2, 0, Some(p.t1 as u64), None),
                ],
            },
            SidePiece {
                source: FileInput(dir.join("side2.mkv")),
                tracks: vec![
                    c(1, 50, None, Some(p.k1 * 20 - 7)),
                    c(2, 100, None, Some(p.t1 * 10)),
                ],
            },
        ],
        metadata: None,
        video_turn: None,
        limits: JoinLimits::default(),
    };
    (job, p)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = PathBuf::from(&args[2]);
    match args[1].as_str() {
        "gen" => generate(&dir, args[3].parse().unwrap(), args[4].parse().unwrap()),
        "join" => {
            let (job, _) = job(&dir);
            let input: u64 = job
                .segments
                .iter()
                .chain(job.side.iter().map(|s| &s.source))
                .map(|p| fs::metadata(&p.0).unwrap().len())
                .sum();
            let out = File::create(dir.join("out.mkv")).unwrap();
            let t = Instant::now();
            let r = join(&job, out).unwrap();
            let secs = t.elapsed().as_secs_f64();
            println!(
                "inputs {} segments + {} side pieces, {input} bytes in, {} bytes out, {} clusters, {} cues, {secs:.3} s, {:.0} MB/s of output",
                job.segments.len(),
                job.side.len(),
                r.bytes,
                r.clusters,
                r.cue_points,
                r.bytes as f64 / secs / 1e6
            );
            for t in &r.tracks {
                println!(
                    "track {} {} packets {} ts {:?}..{:?} digest {}",
                    t.number,
                    t.codec_id,
                    t.packets,
                    t.first_timestamp,
                    t.last_timestamp,
                    hex(&t.digest.digest)
                );
            }
        }
        "verify" => {
            // Re-reads the output and checks every packet against the plan.
            let (_, p) = job(&dir);
            let out = std::io::BufReader::with_capacity(
                1 << 20,
                File::open(dir.join("out.mkv")).unwrap(),
            );
            let (mut v, mut o, mut h) = (0u64, 0i64, 0i64);
            synth::for_each_packet(out, |g| match g.track {
                1 => {
                    assert_eq!(g.ts, frame_ts(v));
                    v += 1;
                }
                2 => {
                    let seed = if o < p.k1 { 0 } else { 1 };
                    assert_eq!(g.ts, o * 20 - 7);
                    assert_eq!(g.data, opus_bytes(seed, o));
                    o += 1;
                }
                3 => {
                    assert_eq!(g.ts, h * 10);
                    assert_eq!(g.data, synth::packet_bytes(20, h as u64, 1200));
                    h += 1;
                }
                _ => panic!("track {}", g.track),
            })
            .unwrap();
            assert_eq!((v, o, h), (p.total_frames, p.opus_total, p.thd_total));
            println!("verified {v} video, {o} opus, {h} truehd packets");
        }
        "expect" => {
            // Writes what the joined output must hold, per track, from the
            // plan alone: raw packet bytes and one timestamp per line.
            let s = fs::read_to_string(dir.join("plan.txt")).unwrap();
            let mut it = s.split_whitespace().map(|x| x.parse::<u64>().unwrap());
            let (minutes, frame_bytes) = (it.next().unwrap(), it.next().unwrap() as usize);
            let p = plan(minutes);
            let out = dir.join("expect");
            fs::create_dir_all(&out).unwrap();
            let mut bytes: Vec<BufWriter<File>> = (0..3)
                .map(|i| BufWriter::new(File::create(out.join(format!("t{i}.bin"))).unwrap()))
                .collect();
            let mut pts: Vec<String> = vec![String::new(); 3];
            for f in frames(0..p.total_frames, frame_bytes) {
                bytes[0].write_all(&f.data).unwrap();
                pts[0].push_str(&format!("{}\n", f.ts));
            }
            for k in 0..p.opus_total {
                bytes[1]
                    .write_all(&opus_bytes(u64::from(k >= p.k1), k))
                    .unwrap();
                pts[1].push_str(&format!("{}\n", k * 20 - 7));
            }
            for k in 0..p.thd_total {
                bytes[2]
                    .write_all(&synth::packet_bytes(20, k as u64, 1200))
                    .unwrap();
                pts[2].push_str(&format!("{}\n", k * 10));
            }
            for (i, (mut b, t)) in bytes.into_iter().zip(pts).enumerate() {
                b.flush().unwrap();
                fs::write(out.join(format!("t{i}.pts")), t).unwrap();
            }
        }
        _ => panic!("gen | join | verify | expect"),
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
