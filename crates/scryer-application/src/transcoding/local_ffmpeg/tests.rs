//! The local ffmpeg executor against fake ffmpeg scripts in a temporary
//! folder. Nothing waits for time to pass: each wait is for a condition,
//! bounded so a missed one fails.

use std::path::{Path, PathBuf};
use std::time::Duration;

use super::*;
use crate::host_tier::HostTier;

/// A generous bound on every wait, so a missed condition fails rather than
/// hangs.
const BOUND: Duration = Duration::from_secs(60);

async fn bounded<F: Future>(future: F) -> F::Output {
    tokio::time::timeout(BOUND, future)
        .await
        .expect("the awaited condition did not arrive")
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("read dir")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    names.sort();
    names
}

#[test]
fn a_small_host_has_no_local_ffmpeg() {
    let refused = available_on(HostTier::Small).expect_err("refused");
    assert_eq!(refused.validation_reason(), Some(refusal::HOST_TOO_SMALL));
    assert!(available_on(HostTier::Standard).is_ok());
}

#[test]
fn only_the_local_id_names_the_local_ffmpeg() {
    assert!(is_local(LOCAL_EXECUTOR_ID));
    assert!(!is_local("ssh:local"));
    assert!(!is_local("0b7c2f0e-2a8e-4d0f-9a43-3a1e8f3b8a10"));
    assert_eq!(
        crate::transcoding::executors::ExecutorRef::LocalFfmpeg.id(),
        LOCAL_EXECUTOR_ID
    );
}

#[test]
fn run_folders_an_earlier_run_left_go_by_exact_names_and_neighbours_stay() {
    let dir = tempfile::tempdir().expect("dir");
    let job = dir.path().join("synthetic-job");
    let old = job.join("run-1");
    std::fs::create_dir_all(&old).expect("old run");
    std::fs::write(old.join("v0000.mkv"), b"segment").expect("segment");
    std::fs::write(
        old.join(scryer_transcode_command::translate::SEGMENT_LIST),
        b"csv",
    )
    .expect("list");
    // Not a pass's file: it and its folder stay.
    std::fs::write(old.join("operator-notes.txt"), b"keep").expect("neighbour");
    // A finished run whose folder holds only a pass's files goes whole.
    let older = job.join("run-0");
    std::fs::create_dir_all(&older).expect("older run");
    std::fs::write(older.join("v0003.mkv"), b"segment").expect("segment");
    // Beside the run folders: a recorded piece, a folder that only looks
    // like a run folder, and a file named like one.
    std::fs::write(job.join("r1-v0.mkv"), b"piece").expect("piece");
    let lookalike = job.join("run-1b");
    std::fs::create_dir_all(&lookalike).expect("lookalike");
    std::fs::write(lookalike.join("v0000.mkv"), b"segment").expect("segment");
    std::fs::write(job.join("run-7"), b"a file").expect("file");
    // A neighbour of the job's folder in the scratch.
    std::fs::write(dir.path().join("other.bin"), b"other").expect("other");

    let new = run::run_dir(&job, 2);
    run::prepare_run_dir(&job, &new).expect("prepared");

    assert_eq!(names(&old), vec!["operator-notes.txt"]);
    assert!(!older.exists());
    assert_eq!(names(&lookalike), vec!["v0000.mkv"]);
    assert_eq!(
        names(&job),
        vec!["r1-v0.mkv", "run-1", "run-1b", "run-2", "run-7"]
    );
    assert_eq!(names(&new), Vec::<String>::new());
    assert_eq!(names(dir.path()), vec!["other.bin", "synthetic-job"]);
    // The run's own folder is cleared the same way when it ends.
    std::fs::write(new.join("v0001.mkv"), b"segment").expect("segment");
    run::clear_run_dir(&new);
    assert!(!new.exists());
    assert_eq!(run::run_of("run-12"), Some(12));
    assert_eq!(run::run_of("run-"), None);
    assert_eq!(run::run_of("run-1b"), None);
}

/// An ffmpeg a run stopped that has not ended holds the executor from new
/// jobs, whatever else holds it, until it ends.
#[test]
fn a_lingering_ffmpeg_holds_the_executor_until_it_ends() {
    let runs = LocalRuns::default();
    assert!(!runs.with(|state| state.held()));
    let lingering = LingeringFfmpeg {
        since: Utc::now(),
        pid: Some(4242),
    };
    runs.with(|state| state.lingering = Some(lingering));
    assert!(runs.with(|state| state.held()));
    assert_eq!(runs.lingering(), Some(lingering));
    runs.with(|state| state.lingering = None);
    assert!(!runs.with(|state| state.held()));
}

#[cfg(unix)]
mod scripts {
    use std::os::unix::fs::PermissionsExt;
    use std::sync::Mutex;

    use async_trait::async_trait;
    use tokio::sync::{Notify, watch};

    use super::*;
    use crate::transcoding::jobs::plan::{
        PassRate, PassVideo, PlannedBitDepth, PlannedEncoder, PlannedSourceFormat, PlannedTrack,
    };
    use crate::transcoding::jobs::{TranscodePass, TranscodePassOutcome, TranscodePiece};
    use crate::transcoding::ssh_hosts::run::SshPassSink;
    use run::{LocalPassResult, ScratchSpace};
    use scryer_transcode_link::messages::PassEnd;

    const JOB: &str = "synthetic-job";
    const VERSION: &str = "ffmpeg version 8.1-synthetic Copyright (c) 2000-2026";

    /// A temporary folder holding fake ffmpeg scripts, a source and a
    /// scratch folder.
    struct Bench {
        dir: tempfile::TempDir,
    }

    impl Bench {
        fn new() -> Self {
            let bench = Self {
                dir: tempfile::tempdir().expect("temp dir"),
            };
            let bytes: Vec<u8> = (0..300_000u32).map(|index| (index % 241) as u8).collect();
            std::fs::write(bench.source(), bytes).expect("source");
            std::fs::create_dir_all(bench.scratch()).expect("scratch");
            bench
        }

        fn script(&self, name: &str, body: &str) -> PathBuf {
            let path = self.dir.path().join(name);
            std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).expect("write script");
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755))
                .expect("chmod script");
            path
        }

        /// A fake ffmpeg that reads its input file, notes its argument and
        /// its folder, then runs `body`.
        fn ffmpeg(&self, body: &str) -> PathBuf {
            let seen = self.seen();
            self.script(
                "fake-ffmpeg",
                &format!(
                    "input=\nprev=\n\
                     for a in \"$@\"; do [ \"$prev\" = \"-i\" ] && input=$a; prev=$a; done\n\
                     printf '%s\\n%s\\n' \"$input\" \"$(pwd)\" > \"{}\"\n\
                     cat \"${{input#file:}}\" > /dev/null || exit 3\n\
                     {body}",
                    seen.display()
                ),
            )
        }

        fn source(&self) -> PathBuf {
            self.dir.path().join("source.mkv")
        }

        fn scratch(&self) -> PathBuf {
            self.dir.path().join("scratch")
        }

        fn job_dir(&self) -> PathBuf {
            self.scratch().join(JOB)
        }

        fn seen(&self) -> PathBuf {
            self.dir.path().join("seen")
        }

        /// A file beside the job's folder, and one in it, that no run made.
        fn neighbours(&self) {
            std::fs::create_dir_all(self.job_dir()).expect("job dir");
            std::fs::write(self.scratch().join("other-job.mkv"), b"other").expect("other");
            std::fs::write(self.job_dir().join("operator-notes.txt"), b"keep").expect("notes");
        }

        fn neighbours_stay(&self) {
            assert_eq!(
                std::fs::read(self.scratch().join("other-job.mkv")).expect("other"),
                b"other"
            );
            assert_eq!(
                std::fs::read(self.job_dir().join("operator-notes.txt")).expect("notes"),
                b"keep"
            );
        }

        async fn run(
            &self,
            ffmpeg: &Path,
            limits: LocalPassLimits,
            sink: &Sink,
            cancel: watch::Receiver<bool>,
        ) -> LocalPassResult {
            let spec = pass_spec::pass_spec(&pass());
            let source = self.source();
            let scratch = self.scratch();
            bounded(run_local_pass(
                LocalPass {
                    ffmpeg,
                    job_id: JOB,
                    run: 1,
                    spec: &spec,
                    source: &crate::transcoding::jobs::TranscodeSource::File {
                        path: source.to_path_buf(),
                        size: 0,
                    },
                    scratch: &scratch,
                    ffmpeg_version: Some(VERSION),
                    capabilities: None,
                },
                limits,
                sink,
                &Space(Some(u64::MAX)),
                cancel,
            ))
            .await
        }
    }

    fn pass() -> TranscodePass {
        TranscodePass {
            resume: None,
            opus: Default::default(),
            remux: None,
            source_format: PlannedSourceFormat::Matroska,
            video: Some(PassVideo {
                encoder: PlannedEncoder::SvtAv1,
                rate: PassRate::Crf { value: 30 },
                preset: None,
                film_grain: None,
                key_interval: Some(240),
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
            tracks: vec![PlannedTrack::copy(1)],
            attachments: false,
            covers: false,
            stream_ids: Default::default(),
            threads: None,
            audio_arguments: Vec::new(),
            length_us: None,
        }
    }

    /// Scratch free space as a test sets it.
    struct Space(Option<u64>);

    impl ScratchSpace for Space {
        async fn free_bytes(&self, _: &Path) -> Option<u64> {
            self.0
        }
    }

    /// Takes every piece and keeps a note of what the run reported.
    #[derive(Default)]
    struct Sink {
        pieces: Mutex<Vec<TranscodePiece>>,
        progress: Mutex<Vec<u64>>,
        piece_kept: Notify,
    }

    #[async_trait]
    impl SshPassSink for Sink {
        async fn encoded_progress(&self, encoded_us: u64) {
            self.progress.lock().expect("progress").push(encoded_us);
        }
        async fn record_piece(&self, piece: TranscodePiece) -> bool {
            self.pieces.lock().expect("pieces").push(piece);
            self.piece_kept.notify_one();
            true
        }
        async fn scratch_room(&self) -> bool {
            true
        }
    }

    fn limits() -> LocalPassLimits {
        LocalPassLimits {
            poll: Duration::from_millis(50),
            ..LocalPassLimits::default()
        }
    }

    fn never_cancelled() -> watch::Receiver<bool> {
        let (sender, receiver) = watch::channel(false);
        std::mem::forget(sender);
        receiver
    }

    fn crc64(bytes: &[u8]) -> u64 {
        let mut crc = crc_turbo::Digest::new(crc_turbo::CrcAlgorithm::Crc64Nvme);
        crc.update(bytes);
        crc.finalize()
    }

    /// Two segments, progress and a side stream, then a clean exit.
    const FINISHING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         printf 'segment one!' > v0001.mkv\n\
         printf 'v0001.mkv,6.0,12.0\\n' >> v.csv\n\
         printf 'frame=2\\nout_time_us=2000000\\nprogress=end\\n' >&2\n\
         printf 'side stream bytes'\n\
         exit 0";

    /// One segment, then a wait to be ended.
    const WAITING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         exec sleep 600 </dev/null >/dev/null 2>&1";

    #[tokio::test]
    async fn a_pass_reads_the_source_in_place_and_keeps_every_piece() {
        let bench = Bench::new();
        bench.neighbours();
        let ffmpeg = bench.ffmpeg(FINISHING);
        let sink = Sink::default();

        let result = bench.run(&ffmpeg, limits(), &sink, never_cancelled()).await;

        assert_eq!(result.end.outcome, TranscodePassOutcome::Done, "{result:?}");
        assert_eq!(result.hold, None);
        assert_eq!(result.end.source, None);
        let seen = std::fs::read_to_string(bench.seen()).expect("seen");
        let mut seen = seen.lines();
        assert_eq!(
            seen.next(),
            Some(format!("file:{}", bench.source().display()).as_str())
        );
        // ffmpeg ran in the run's folder inside the job's folder.
        let ran_in = PathBuf::from(seen.next().expect("folder"));
        assert_eq!(
            ran_in.file_name().and_then(|name| name.to_str()),
            Some("run-1")
        );

        let mut pieces = sink.pieces.lock().expect("pieces").clone();
        pieces.sort_by_key(|piece| piece.segment);
        let expected: [(Option<u32>, &[u8]); 3] = [
            (None, b"side stream bytes"),
            (Some(0), b"segment zero"),
            (Some(1), b"segment one!"),
        ];
        assert_eq!(pieces.len(), expected.len());
        for (piece, (segment, bytes)) in pieces.iter().zip(expected) {
            assert_eq!(piece.segment, segment);
            assert_eq!(piece.run, 1);
            assert_eq!(piece.size, bytes.len() as u64);
            // The side stream's CRC is taken as it streams in; a segment
            // ffmpeg wrote into the job's folder is not read again for one.
            let crc = segment.is_none().then(|| crc64(bytes));
            assert_eq!(piece.crc, crc);
            assert_eq!(std::fs::read(&piece.path).expect("piece"), bytes);
            assert_eq!(
                Path::new(&piece.path).parent(),
                Some(bench.job_dir().as_path())
            );
        }
        // The run's folder went; the pieces and the neighbours stay.
        assert_eq!(
            names(&bench.job_dir()),
            vec![
                "operator-notes.txt",
                "r1-side.mkv",
                "r1-v0.mkv",
                "r1-v1.mkv"
            ]
        );
        bench.neighbours_stay();
        assert!(
            sink.progress
                .lock()
                .expect("progress")
                .iter()
                .all(|us| *us <= 2_000_000)
        );
    }

    #[tokio::test]
    async fn a_cancel_ends_ffmpeg_and_keeps_its_pieces_and_side_stream() {
        let bench = Bench::new();
        bench.neighbours();
        let ffmpeg = bench.ffmpeg(&format!("printf 'side stream'\n{WAITING}"));
        let sink = Sink::default();
        let (cancel, cancelled) = watch::channel(false);

        let run = bench.run(&ffmpeg, limits(), &sink, cancelled);
        let stop = async {
            bounded(sink.piece_kept.notified()).await;
            cancel.send_replace(true);
        };
        let (result, ()) = tokio::join!(run, stop);

        assert_eq!(
            result.end.outcome,
            TranscodePassOutcome::Cancelled,
            "{result:?}"
        );
        assert_eq!(result.hold, None);
        assert_eq!(sink.pieces.lock().expect("pieces").len(), 1);
        // The kept segment stays, and so does the side stream written so
        // far, for the job's next run to go on from.
        assert_eq!(
            names(&bench.job_dir()),
            vec!["operator-notes.txt", "r1-side.part", "r1-v0.mkv"]
        );
        assert_eq!(
            std::fs::read(bench.job_dir().join("r1-side.part")).expect("side part"),
            b"side stream"
        );
        bench.neighbours_stay();
    }

    #[tokio::test]
    async fn an_ffmpeg_that_fails_before_any_work_holds_the_executor_until_a_probe() {
        let bench = Bench::new();
        bench.neighbours();
        let ffmpeg = bench.ffmpeg("echo 'Unknown encoder' >&2\nexit 1");
        let sink = Sink::default();

        let result = bench.run(&ffmpeg, limits(), &sink, never_cancelled()).await;

        assert_eq!(
            result.end.outcome,
            TranscodePassOutcome::Failed,
            "{result:?}"
        );
        assert_eq!(result.end.code, PassEnd::PassFfmpegFailed.code());
        assert_eq!(result.end.exit_code, Some(1));
        assert!(result.end.detail.contains("Unknown encoder"), "{result:?}");
        let hold = result.hold.expect("held");
        assert!(hold.until_probe);
        assert_eq!(names(&bench.job_dir()), vec!["operator-notes.txt"]);
        bench.neighbours_stay();
    }

    #[tokio::test]
    async fn a_pass_that_does_no_work_for_the_stall_limit_is_stopped() {
        let bench = Bench::new();
        let ffmpeg = bench.ffmpeg("exec sleep 600 </dev/null >/dev/null 2>&1");
        let sink = Sink::default();

        let result = bench
            .run(
                &ffmpeg,
                LocalPassLimits {
                    stall: Duration::from_secs(1),
                    ..limits()
                },
                &sink,
                never_cancelled(),
            )
            .await;

        assert_eq!(
            result.end.outcome,
            TranscodePassOutcome::Failed,
            "{result:?}"
        );
        assert_eq!(result.end.code, PassEnd::PassStalled.code());
        assert_eq!(result.hold, None);
        assert!(names(&bench.job_dir()).is_empty());
    }

    /// An ffmpeg that does not end when stopped, and keeps its log open: a
    /// process stuck in the kernel on a share that went away, which a kill
    /// cannot reap. The run still ends, names it, and hands it back.
    #[tokio::test]
    async fn a_stopped_ffmpeg_that_does_not_end_is_handed_back_and_the_run_ends() {
        let bench = Bench::new();
        let ffmpeg = bench.ffmpeg(
            "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
             printf 'segment zero' > v0000.mkv\n\
             printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
             exec sleep 600",
        );
        let sink = Sink::default();
        let limits = LocalPassLimits {
            stop_wait: Duration::from_millis(1),
            kill_ignored: true,
            ..limits()
        };
        for cancelled in [true, false] {
            let (cancel, cancel_rx) = watch::channel(false);
            let run = async {
                if cancelled {
                    bench.run(&ffmpeg, limits, &sink, cancel_rx).await
                } else {
                    // A stall stops it: no progress after the first line.
                    bench
                        .run(
                            &ffmpeg,
                            LocalPassLimits {
                                stall: Duration::from_secs(1),
                                ..limits
                            },
                            &sink,
                            cancel_rx,
                        )
                        .await
                }
            };
            let stop = async {
                if cancelled {
                    bounded(sink.piece_kept.notified()).await;
                    cancel.send_replace(true);
                }
            };
            let (mut result, ()) = tokio::join!(run, stop);
            let mut child = result.lingering.take().expect("handed back");
            // It is still there: the run ended without it.
            assert!(child.try_wait().expect("try wait").is_none());
            if cancelled {
                assert_eq!(result.end.outcome, TranscodePassOutcome::Cancelled);
            } else {
                assert_eq!(result.end.outcome, TranscodePassOutcome::Failed);
                assert_eq!(result.end.code, refusal::STOP_TIMED_OUT);
            }
            assert_eq!(result.hold, None);
            child.start_kill().expect("kill");
            bounded(child.wait()).await.expect("ended");
        }
    }

    #[tokio::test]
    async fn a_scratch_below_its_floor_stops_the_pass_and_holds_the_executor() {
        let bench = Bench::new();
        let ffmpeg = bench.ffmpeg(WAITING);
        let sink = Sink::default();
        let spec = pass_spec::pass_spec(&pass());
        let source = bench.source();
        let scratch = bench.scratch();

        let result = bounded(run_local_pass(
            LocalPass {
                ffmpeg: &ffmpeg,
                job_id: JOB,
                run: 1,
                spec: &spec,
                source: &crate::transcoding::jobs::TranscodeSource::File {
                    path: source.to_path_buf(),
                    size: 0,
                },
                scratch: &scratch,
                ffmpeg_version: Some(VERSION),
                capabilities: None,
            },
            LocalPassLimits {
                scratch_floor: 1 << 30,
                space_every: Duration::ZERO,
                ..limits()
            },
            &sink,
            &Space(Some(1 << 20)),
            never_cancelled(),
        ))
        .await;

        assert_eq!(
            result.end.outcome,
            TranscodePassOutcome::Failed,
            "{result:?}"
        );
        assert_eq!(result.end.code, PassEnd::PassScratchLow.code());
        let hold = result.hold.expect("held");
        assert!(!hold.until_probe);
        assert!(!bench.job_dir().join("run-1").exists());
    }

    #[tokio::test]
    async fn a_job_id_that_cannot_name_a_folder_writes_nothing() {
        let bench = Bench::new();
        let ffmpeg = bench.ffmpeg(FINISHING);
        let spec = pass_spec::pass_spec(&pass());
        let source = bench.source();
        let scratch = bench.scratch();

        let result = run_local_pass(
            LocalPass {
                ffmpeg: &ffmpeg,
                job_id: "../escape",
                run: 1,
                spec: &spec,
                source: &crate::transcoding::jobs::TranscodeSource::File {
                    path: source.to_path_buf(),
                    size: 0,
                },
                scratch: &scratch,
                ffmpeg_version: Some(VERSION),
                capabilities: None,
            },
            limits(),
            &Sink::default(),
            &Space(None),
            never_cancelled(),
        )
        .await;

        assert_eq!(result.end.code, refusal::RUN_DIR_UNUSABLE);
        assert!(names(&bench.scratch()).is_empty());
        assert!(!bench.seen().exists());
    }

    #[tokio::test]
    async fn a_probe_reads_the_version_and_names_what_it_cannot_use() {
        let bench = Bench::new();
        let good = bench.script(
            "good-ffmpeg",
            &format!("case \" $* \" in *' -version '*) echo '{VERSION}' ;; esac\nexit 0"),
        );
        let probe = bounded(probe::probe_local_ffmpeg(&good, BOUND)).await;
        assert!(probe.ok(), "{probe:?}");
        assert_eq!(probe.version.as_deref(), Some(VERSION));
        assert!(probe.capabilities.is_some());

        let old = bench.script(
            "old-ffmpeg",
            "case \" $* \" in *' -version '*) echo 'ffmpeg version 6.1 Copyright (c) 2000-2023' ;; esac\nexit 0",
        );
        let probe = bounded(probe::probe_local_ffmpeg(&old, BOUND)).await;
        assert_eq!(probe.refused, Some(refusal::FFMPEG_TOO_OLD));

        let failing = bench.script("failing-ffmpeg", "exit 1");
        let probe = bounded(probe::probe_local_ffmpeg(&failing, BOUND)).await;
        assert_eq!(probe.refused, Some(refusal::PROBE_FAILED));

        let missing = bench.dir.path().join("no-such-ffmpeg");
        let probe = bounded(probe::probe_local_ffmpeg(&missing, BOUND)).await;
        assert_eq!(probe.refused, Some(refusal::PROBE_FAILED));
        assert!(probe.capabilities.is_none());
    }
}

/// A source of extents reaches the local ffmpeg as a link to a server on
/// the loopback address, which serves the extents as one source: a range
/// across the first extent's end goes on at the second's start.
#[tokio::test]
async fn a_source_of_extents_is_served_on_the_loopback_address() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use crate::transcoding::jobs::{SourceExtent, TranscodeSource};
    use run::LocalInput;

    let dir = tempfile::tempdir().expect("dir");
    let first = dir.path().join("00001.m2ts");
    let second = dir.path().join("00002.m2ts");
    let one: Vec<u8> = (0..4096u32).map(|n| (n % 251) as u8).collect();
    let two: Vec<u8> = (0..4096u32).map(|n| (n % 241) as u8 ^ 0x5a).collect();
    std::fs::write(&first, &one).expect("first");
    std::fs::write(&second, &two).expect("second");
    let source = TranscodeSource::Extents(vec![
        SourceExtent {
            path: first,
            offset: 1000,
            length: 2000,
        },
        SourceExtent {
            path: second,
            offset: 100,
            length: 1000,
        },
    ]);
    let input = match LocalInput::open(&source).await {
        Ok(input) => input,
        Err(_) => panic!("the loopback server did not start"),
    };
    let LocalInput::Served { url, .. } = &input else {
        panic!("a source of extents is served");
    };
    let address = url
        .strip_prefix("http://")
        .and_then(|rest| rest.split('/').next())
        .expect("an address")
        .to_string();
    let mut stream = bounded(tokio::net::TcpStream::connect(&address))
        .await
        .expect("connect");
    stream
        .write_all(b"GET /source.mkv HTTP/1.1\r\nHost: x\r\nRange: bytes=1990-2019\r\n\r\n")
        .await
        .expect("request");
    let mut answer = Vec::new();
    bounded(stream.read_to_end(&mut answer))
        .await
        .expect("answer");
    let split = answer
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("a head")
        + 4;
    assert!(answer.starts_with(b"HTTP/1.1 206"));
    let mut expected = one[2990..3000].to_vec();
    expected.extend_from_slice(&two[100..120]);
    assert_eq!(&answer[split..], &expected[..]);
}
