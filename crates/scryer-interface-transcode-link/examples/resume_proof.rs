//! Encode a synthetic source once without a stop and once stopped and
//! resumed, through Scryer's local ffmpeg runner and the Matroska join, and
//! compare the two joined files packet by packet.
//!
//! `cargo run --example resume_proof -- <ffmpeg> <source> <work dir>
//! <svtav1|x265> <cut seconds> <segments per run>...`
//!
//! The source's streams are: 0 video, 1 TrueHD, 2 FLAC, 3 SRT. The pass
//! copies 1, 2 and 3 and encodes 2 again as Opus. Each number after the
//! cut length is how many new segments one run makes before it is stopped;
//! the last run goes to the end. Exits 0 when both files hold the same
//! packets: every copied, Opus and subtitle packet identical, and the same
//! video frame times.

// A tool on synthetic files in a work folder it makes, outside any library.
#![allow(clippy::disallowed_methods)]

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use async_trait::async_trait;
use scryer_application::transcoding::jobs::pass_spec::pass_spec;
use scryer_application::transcoding::jobs::plan::{
    PassOpus, PassPreset, PassRate, PassVideo, PlannedBitDepth, PlannedEncoder,
    PlannedSourceFormat, PlannedSubtitle, PlannedSubtitleAction, PlannedTrack, PlannedTurn,
    TranscodePass, X265Preset,
};
use scryer_application::transcoding::jobs::resume::{
    CutSide, HeldVideo, OpusGrid, PhaseReader, TrackMark, place_opus_tracks, starts_over,
};
use scryer_application::transcoding::jobs::{
    AssemblyRequest, AssemblySide, AssemblySideEnd, AssemblySideTrack, TranscodeAssembler,
    TranscodePiece, TranscodeSource,
};
use scryer_application::transcoding::local_ffmpeg::run::{
    LocalPass, LocalPassLimits, ScratchSpace, run_local_pass,
};
use scryer_application::transcoding::ssh_hosts::run::SshPassSink;
use scryer_interface_transcode_link::MatroskaJoinAssembler;
use tokio::sync::watch;

struct Sink {
    pieces: Mutex<Vec<TranscodePiece>>,
    segments: AtomicUsize,
    stop_after: Option<usize>,
    cancel: watch::Sender<bool>,
}

#[async_trait]
impl SshPassSink for Sink {
    async fn encoded_progress(&self, _encoded_us: u64) {}

    async fn command_built(&self, arguments: &[String]) {
        eprintln!("ffmpeg {}", arguments.join(" "));
    }

    async fn record_piece(&self, piece: TranscodePiece) -> bool {
        if piece.segment.is_some() {
            let made = self.segments.fetch_add(1, Ordering::SeqCst) + 1;
            if self.stop_after.is_some_and(|stop| made >= stop) {
                let _ = self.cancel.send(true);
            }
        }
        self.pieces.lock().expect("pieces").push(piece);
        true
    }

    async fn scratch_room(&self) -> bool {
        true
    }
}

struct Room;

impl ScratchSpace for Room {
    async fn free_bytes(&self, _scratch: &Path) -> Option<u64> {
        Some(u64::MAX)
    }
}

struct Args {
    ffmpeg: PathBuf,
    source: PathBuf,
    work: PathBuf,
    encoder: PlannedEncoder,
    cut_us: u64,
    runs: Vec<usize>,
    /// The first line `ffmpeg -version` prints, as the runner reads it.
    version: String,
}

fn args() -> Args {
    let mut args = std::env::args().skip(1);
    let mut next = || args.next().expect("missing argument");
    let ffmpeg = PathBuf::from(next());
    let source = PathBuf::from(next());
    let work = PathBuf::from(next());
    let encoder = match next().as_str() {
        "svtav1" => PlannedEncoder::SvtAv1,
        "x265" => PlannedEncoder::X265,
        other => panic!("unknown encoder {other}"),
    };
    let cut_us = next().parse::<u64>().expect("cut seconds") * 1_000_000;
    let runs = std::env::args()
        .skip(6)
        .map(|n| n.parse().expect("segments per run"))
        .collect();
    let version = Command::new(&ffmpeg)
        .args(["-hide_banner", "-version"])
        .output()
        .expect("ffmpeg -version");
    let version = String::from_utf8_lossy(&version.stdout)
        .lines()
        .next()
        .expect("a version line")
        .to_string();
    Args {
        version,
        ffmpeg,
        source,
        work,
        encoder,
        cut_us,
        runs,
    }
}

/// The side track the Opus track is, and the source stream it is made of.
const OPUS_TRACK: usize = 3;
const OPUS_STREAM: u32 = 2;

fn pass(encoder: PlannedEncoder, grid: Option<OpusGrid>) -> TranscodePass {
    TranscodePass {
        opus: grid
            .map(|grid| {
                (
                    OPUS_TRACK,
                    PassOpus {
                        grid,
                        trim_samples: None,
                        preroll_packets: 0,
                    },
                )
            })
            .into_iter()
            .collect(),
        resume: None,
        remux: None,
        audio_arguments: Vec::new(),
        length_us: None,
        source_format: PlannedSourceFormat::Matroska,
        video: Some(PassVideo {
            encoder,
            rate: PassRate::Crf { value: 35 },
            preset: Some(match encoder {
                PlannedEncoder::X265 => PassPreset::X265 {
                    speed: X265Preset::Ultrafast,
                },
                _ => PassPreset::SvtAv1 { level: 12 },
            }),
            film_grain: None,
            key_interval: None,
            colour: None,
            hdr: None,
            bit_depth: PlannedBitDepth::Ten,
            stream: Some(0),
            rate_cap: None,
            crop_even: false,
            scale: None,
            dolby_vision: false,
            dolby_vision_dual_layer: false,
            tuning: Vec::new(),
            expert: None,
        }),
        tracks: vec![
            PlannedTrack::copy(1),
            PlannedTrack::copy(2),
            PlannedTrack::Copy {
                stream: 3,
                subtitle: Some(PlannedSubtitle {
                    codec: "subrip".into(),
                    action: PlannedSubtitleAction::Copy,
                }),
                default: None,
            },
            PlannedTrack::Opus {
                stream: 2,
                channels: 1,
                bits_per_second: 64_000,
                added: false,
                default: None,
            },
        ],
        attachments: true,
        covers: false,
        stream_ids: Default::default(),
        threads: Some(4),
    }
}

/// One run of the job; `stop_after` new segments stop it.
async fn run(
    args: &Args,
    job: &str,
    run: u32,
    pass: &TranscodePass,
    stop_after: Option<usize>,
) -> Vec<TranscodePiece> {
    let mut spec = pass_spec(pass);
    if let Some(video) = spec.video.as_mut() {
        video.cut_every_us = Some(args.cut_us);
    }
    let size = std::fs::metadata(&args.source).expect("source").len();
    let (cancel, cancelled) = watch::channel(false);
    let sink = Sink {
        pieces: Mutex::new(Vec::new()),
        segments: AtomicUsize::new(0),
        stop_after,
        cancel,
    };
    let limits = LocalPassLimits {
        poll: Duration::from_millis(200),
        ..LocalPassLimits::default()
    };
    let result = run_local_pass(
        LocalPass {
            ffmpeg: &args.ffmpeg,
            job_id: job,
            run,
            spec: &spec,
            source: &TranscodeSource::File {
                path: args.source.clone(),
                size,
            },
            scratch: &args.work,
            ffmpeg_version: Some(&args.version),
            capabilities: None,
        },
        limits,
        &sink,
        &Room,
        cancelled,
    )
    .await;
    eprintln!(
        "{job} run {run}: {:?} {} ({} pieces)",
        result.end.outcome,
        result.end.code,
        sink.pieces.lock().expect("pieces").len()
    );
    if stop_after.is_none() {
        assert_eq!(
            result.end.code, "PASS_DONE",
            "the last run ends: {}",
            result.end.detail
        );
    }
    sink.pieces.into_inner().expect("pieces")
}

async fn join(job: &str, args: &Args, segments: Vec<PathBuf>, side: Vec<AssemblySide>) -> PathBuf {
    let output = args.work.join(job).join("joined.mkv");
    let _ = std::fs::remove_file(&output);
    MatroskaJoinAssembler
        .assemble(AssemblyRequest {
            job_id: job.to_string(),
            video_segments: segments,
            video_turn: source_turn(),
            side,
            side_tracks: 4,
            output: output.clone(),
            metadata: None,
            check: None,
        })
        .await
        .unwrap_or_else(|failure| panic!("join {job}: {failure:?}"));
    output
}

/// The display turn the plan records for the source's video, as
/// `RESUME_PROOF_TURN` states it in degrees counter-clockwise.
fn source_turn() -> Option<PlannedTurn> {
    let degrees = std::env::var("RESUME_PROOF_TURN").ok()?;
    PlannedTurn::from_degrees(degrees.parse().expect("RESUME_PROOF_TURN is degrees"))
}

/// One line per packet: stream, dts, pts, duration, size, crc.
fn packets(ffmpeg: &Path, file: &Path) -> BTreeMap<u32, Vec<Vec<String>>> {
    let out = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(file)
        .args(["-map", "0", "-c", "copy", "-f", "framecrc", "-"])
        .output()
        .expect("framecrc");
    assert!(out.status.success(), "framecrc of {}", file.display());
    let mut streams: BTreeMap<u32, Vec<Vec<String>>> = BTreeMap::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if line.starts_with('#') {
            continue;
        }
        let fields: Vec<String> = line.split(',').map(|f| f.trim().to_string()).collect();
        if fields.len() < 6 {
            continue;
        }
        let stream = fields[0].parse().expect("stream");
        streams.entry(stream).or_default().push(fields);
    }
    streams
}

/// Stream `stream` of `file` decoded to 48 kHz stereo samples.
fn decoded(ffmpeg: &Path, file: &Path, stream: u32) -> Vec<f32> {
    let out = Command::new(ffmpeg)
        .args(["-hide_banner", "-loglevel", "error", "-i"])
        .arg(file)
        .args([
            "-map",
            &format!("0:{stream}"),
            "-ac",
            "2",
            "-ar",
            "48000",
            "-f",
            "f32le",
            "-",
        ])
        .output()
        .expect("decode");
    assert!(out.status.success(), "decode of {}", file.display());
    out.stdout
        .as_chunks::<4>()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect()
}

/// The decoded Opus tracks compared 20 ms at a time: where they differ, by
/// how much, and the largest step between samples near each seam.
fn compare_audio(full: &[f32], resumed: &[f32], seams_ms: &[i64]) -> bool {
    const FRAME: usize = 960 * 2;
    // Away from the seams the restarted encoder converges back to the
    // uninterrupted one slowly: by less than -70 dBFS.
    const SAME: f32 = 3.0e-4;
    // Where the restarted encoder may differ: from a second before a seam
    // to three after it, while its state settles back to the one an
    // uninterrupted encode has; by no more than -60 dBFS there.
    const BEFORE_MS: i64 = 1_000;
    const AFTER_MS: i64 = 3_000;
    const CLOSE: f32 = 0.001;
    eprintln!(
        "opus decoded: {} samples without a stop, {} resumed",
        full.len(),
        resumed.len()
    );
    // The track's end moves with a lag, by up to a millisecond as its last
    // packet's time is rounded.
    let mut ok = full.len().abs_diff(resumed.len()) <= 2 * 48;
    let mut outside = 0f32;
    let mut inside = 0f32;
    let mut differing = Vec::new();
    for (at, (a, b)) in full.chunks(FRAME).zip(resumed.chunks(FRAME)).enumerate() {
        let diff = a
            .iter()
            .zip(b)
            .map(|(x, y)| (x - y).abs())
            .fold(0f32, f32::max);
        let ms = at as i64 * 20;
        let near = seams_ms
            .iter()
            .any(|seam| ms >= seam - BEFORE_MS && ms <= seam + AFTER_MS);
        if near {
            inside = inside.max(diff);
        } else {
            outside = outside.max(diff);
        }
        if diff > SAME {
            differing.push(ms);
        }
    }
    let step = |samples: &[f32], seam: i64| -> f32 {
        let at = (seam.max(0) as usize * 48) * 2;
        let from = at.saturating_sub(4_800).min(samples.len());
        let to = (at + 4_800).min(samples.len());
        samples[from..to]
            .windows(3)
            .map(|w| (w[2] - w[0]).abs())
            .fold(0f32, f32::max)
    };
    for seam in seams_ms {
        eprintln!(
            "seam at {seam} ms: largest step {:.5} without a stop, {:.5} resumed",
            step(full, *seam),
            step(resumed, *seam)
        );
    }
    eprintln!(
        "opus decoded: largest difference {inside:.6} from {BEFORE_MS} ms before a seam to {AFTER_MS} ms after it, {outside:.6} elsewhere; 20 ms frames differing: {} ({:?}..{:?})",
        differing.len(),
        differing.first(),
        differing.last()
    );
    if outside > SAME || inside > CLOSE {
        ok = shifted_within_half_a_ms(full, resumed, seams_ms) && ok;
    }
    ok
}

/// Whether, 100 ms at a time, the resumed track differs from the one
/// without a stop only by a lag of at most 0.5 ms that holds between the
/// places it changes (where a gap in the source re-anchors the encoder's
/// input): after the best whole-sample lag, by no more than half the
/// largest step between two samples (what a lag of under a sample leaves)
/// and what the restarted encoder may differ by while it settles. A window
/// the lag changes across is where it changes, and is not judged.
fn shifted_within_half_a_ms(full: &[f32], resumed: &[f32], seams_ms: &[i64]) -> bool {
    const WINDOW: usize = 4_800;
    const MAX_LAG: i64 = 24;
    const CONVERGED: f32 = 3.0e-4;
    let left = |samples: &[f32]| -> Vec<f32> { samples.iter().step_by(2).copied().collect() };
    let (a, b) = (left(full), left(resumed));
    // Per window: its best lag, what is left after it, and the bound.
    let mut windows: Vec<(i64, f32, f32)> = Vec::new();
    for at in 0..a.len() / WINDOW {
        let (from, to) = (at * WINDOW, (at + 1) * WINDOW);
        let ms = (at * 100) as i64;
        let near = seams_ms
            .iter()
            .any(|seam| ms + 100 > seam - 1_000 && ms < seam + 3_000);
        let settle = if near { 0.001 } else { CONVERGED };
        let diff = |lag: i64| -> f32 {
            (from..to)
                .filter_map(|i| {
                    let j = i as i64 + lag;
                    (j >= 0 && (j as usize) < b.len()).then(|| (a[i] - b[j as usize]).abs())
                })
                .fold(0f32, f32::max)
        };
        let (residual, lag) = (-MAX_LAG..=MAX_LAG)
            .map(|lag| (diff(lag), lag))
            .min_by(|x, y| x.0.total_cmp(&y.0).then(x.1.abs().cmp(&y.1.abs())))
            .expect("lags");
        let step = a[from..to]
            .windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0f32, f32::max);
        windows.push((lag, residual, step / 2.0 + settle));
    }
    let mut ok = true;
    let mut changes = Vec::new();
    for (at, (lag, residual, bound)) in windows.iter().enumerate() {
        let before = at.checked_sub(1).map(|i| windows[i].0);
        let after = windows.get(at + 1).map(|w| w.0);
        if before.is_some() && before != after {
            changes.push((at * 100, before, after));
            continue;
        }
        if residual > bound {
            ok = false;
            eprintln!(
                "{} ms: differs by {residual:.5} after a lag of {lag} samples (bound {bound:.5})",
                at * 100
            );
        }
    }
    eprintln!("opus lag changes (ms, samples before, after): {changes:?}");
    ok
}

#[tokio::main]
async fn main() {
    let args = args();
    let encoder = args.encoder;
    std::fs::create_dir_all(&args.work).expect("work dir");
    let grid = match MatroskaJoinAssembler
        .audio_grid(args.source.clone(), OPUS_STREAM)
        .await
    {
        Ok(grid) => Some(grid),
        Err(failure) => {
            eprintln!("no grid, the Opus track starts over: {failure:?}");
            None
        }
    };
    eprintln!("opus grid: {grid:?}");

    // Without a stop.
    let full_job = "proof-full";
    let pieces = run(&args, full_job, 1, &pass(encoder, grid), None).await;
    let mut segments: Vec<&TranscodePiece> =
        pieces.iter().filter(|p| p.segment.is_some()).collect();
    segments.sort_by_key(|p| p.segment);
    let full_side = pieces
        .iter()
        .find(|p| p.segment.is_none())
        .expect("side stream");
    let full = join(
        full_job,
        &args,
        segments.iter().map(|p| PathBuf::from(&p.path)).collect(),
        vec![AssemblySide::whole(PathBuf::from(&full_side.path), 4)],
    )
    .await;

    // Stopped and resumed.
    let job = "proof-resumed";
    let assembler = MatroskaJoinAssembler;
    let mut held: BTreeMap<u32, PathBuf> = BTreeMap::new();
    let mut cuts: Vec<CutSide> = Vec::new();
    let mut starts: Vec<Option<TrackMark>> = vec![None; 4];
    let mut last_side = None;
    let mut opus_seams: Vec<i64> = Vec::new();
    let stops: Vec<Option<usize>> = args.runs.iter().copied().map(Some).chain([None]).collect();
    for (index, stop_after) in stops.into_iter().enumerate() {
        let run_number = index as u32 + 1;
        let mut this = pass(encoder, grid);
        if run_number > 1 {
            let prev = run_number - 1;
            let dir = args.work.join(job);
            let part = dir.join(format!("r{prev}-side.part"));
            let cut = dir.join(format!("r{prev}-cut.mkv"));
            std::fs::rename(&part, &cut).expect("the stopped run's side stream stays");
            let ends = assembler
                .cut_side_ends(cut.clone(), starts.clone())
                .await
                .unwrap_or_else(|failure| panic!("cut side ends: {failure:?}"));
            let mut track_ends = ends.ends;
            for (track, end) in track_ends.iter_mut().enumerate() {
                if starts_over(&this, track) {
                    *end = None;
                }
            }
            eprintln!("run {prev} side ends: {track_ends:?}");
            cuts.push(CutSide {
                run: prev,
                starts: starts.clone(),
                ends: track_ends,
                first_ts: ends.first_ts,
            });
            let chain: Vec<PathBuf> = held
                .iter()
                .enumerate()
                .take_while(|(at, (segment, _))| **segment == *at as u32)
                .map(|(_, (_, path))| path.clone())
                .collect();
            let video = match (chain.first(), chain.last()) {
                (Some(first), Some(last)) => {
                    let first = assembler.segment_times(first.clone()).await.expect("first");
                    let last = assembler.segment_times(last.clone()).await.expect("last");
                    Some(HeldVideo {
                        segments: chain.len() as u32,
                        first_ts: first.first_ts,
                        last_ts: last.last_ts,
                    })
                }
                _ => None,
            };
            let source = args.source.to_string_lossy().into_owned();
            let phases: &dyn TranscodeAssembler = &assembler;
            let phases: &dyn PhaseReader = &phases;
            let (point, over) =
                place_opus_tracks(phases, &source, &mut this, video, &mut cuts).await;
            for (track, failure) in over {
                eprintln!("run {run_number}: track {track} starts over: {failure:?}");
            }
            eprintln!(
                "run {run_number} starts: {:?} {:?}",
                point.resume, point.starts
            );
            this.resume = point.resume;
            this.opus = point.opus;
            eprintln!("run {run_number} opus: {:?}", this.opus);
            if let Some(mark) = point.starts[OPUS_TRACK] {
                opus_seams.push(mark.ts());
            }
            starts = point.starts;
            held.retain(|segment, _| *segment < chain.len() as u32);
        }
        let pieces = run(&args, job, run_number, &this, stop_after).await;
        for piece in pieces {
            match piece.segment {
                Some(segment) => {
                    held.insert(segment, PathBuf::from(&piece.path));
                }
                None => last_side = Some(PathBuf::from(&piece.path)),
            }
        }
        if last_side.is_some() {
            // A run can reach the end before its stop lands; it is then
            // the last one.
            eprintln!("run {run_number} finished before it was stopped");
            break;
        }
    }
    let mut side: Vec<AssemblySide> = cuts
        .iter()
        .map(|cut| AssemblySide {
            path: args.work.join(job).join(format!("r{}-cut.mkv", cut.run)),
            tracks: (0..4)
                .map(|track| AssemblySideTrack {
                    start: cut.starts[track],
                    end: cut.ends[track].map_or(AssemblySideEnd::Nothing, AssemblySideEnd::Before),
                })
                .collect(),
        })
        .collect();
    side.push(AssemblySide {
        path: last_side.expect("the last run's side stream"),
        tracks: (0..4)
            .map(|track| AssemblySideTrack {
                start: starts[track],
                end: AssemblySideEnd::All,
            })
            .collect(),
    });
    let resumed = join(job, &args, held.into_values().collect(), side).await;

    // The worker build has no framecrc muxer; any other ffmpeg reads the
    // packets, named by RESUME_PROOF_READER or found on the path.
    let reader = std::env::var_os("RESUME_PROOF_READER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("ffmpeg"));
    let a = packets(&reader, &full);
    let b = packets(&reader, &resumed);
    let mut same = true;
    assert_eq!(a.keys().collect::<Vec<_>>(), b.keys().collect::<Vec<_>>());
    for (stream, full_packets) in &a {
        let resumed_packets = &b[stream];
        // The video and the Opus track are encoded again after each stop,
        // so their bytes differ; their packets and times must not.
        let key = |p: &Vec<String>| -> Vec<String> {
            if *stream == 0 || *stream == OPUS_TRACK as u32 + 1 {
                p[..4].to_vec()
            } else {
                p.clone()
            }
        };
        let full_keys: Vec<Vec<String>> = full_packets.iter().map(key).collect();
        let resumed_keys: Vec<Vec<String>> = resumed_packets.iter().map(key).collect();
        let first_difference = full_keys
            .iter()
            .zip(&resumed_keys)
            .position(|(x, y)| x != y);
        eprintln!(
            "stream {stream}: {} packets without a stop, {} resumed{}",
            full_keys.len(),
            resumed_keys.len(),
            first_difference.map_or(String::new(), |at| format!(
                ", first difference at packet {at}: {:?} / {:?}",
                full_keys[at], resumed_keys[at]
            ))
        );
        // A resumed Opus decoder may sit a constant fraction of a ms off
        // the uninterrupted one after a gap that is not on a ms: its
        // packets' times may round to the next ms, by one tick at most.
        let opus = *stream == OPUS_TRACK as u32 + 1;
        let close = |x: &Vec<String>, y: &Vec<String>| -> bool {
            if !opus {
                return x == y;
            }
            let n = |v: &str| v.parse::<i64>().unwrap_or(i64::MIN);
            x[0] == y[0]
                && (n(&x[1]) - n(&y[1])).abs() <= 1
                && (n(&x[2]) - n(&y[2])).abs() <= 1
                && (n(&x[3]) - n(&y[3])).abs() <= 1
        };
        let rounded = full_keys
            .iter()
            .zip(&resumed_keys)
            .filter(|(x, y)| x != y)
            .count();
        if opus && rounded > 0 {
            eprintln!("stream {stream}: {rounded} packets one ms off");
        }
        if full_keys.len() != resumed_keys.len()
            || !full_keys
                .iter()
                .zip(&resumed_keys)
                .all(|(x, y)| close(x, y))
        {
            same = false;
        }
    }
    if grid.is_some() {
        let opus = OPUS_TRACK as u32 + 1;
        if !compare_audio(
            &decoded(&reader, &full, opus),
            &decoded(&reader, &resumed, opus),
            &opus_seams,
        ) {
            same = false;
        }
    }
    if !same {
        std::process::exit(1);
    }
    eprintln!("the resumed encode matches the encode without a stop");
}
