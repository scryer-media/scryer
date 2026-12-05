//! The worker side: runs in the `__image-worker` child process.
//!
//! The worker reads jobs from stdin, runs each on its own thread pool and
//! writes results to stdout. It touches no disk, network or database: every
//! input arrives in a frame and every output leaves in one. When stdin closes
//! the server is gone or has retired the worker, and the worker exits.

use super::frame::{self, FrameLimits};
use super::protocol::{
    self, Done, Hello, JobHeader, JobRef, JobSpec, KIND_CANCEL, KIND_DONE, KIND_DROPPED,
    KIND_HELLO, KIND_JOB, KIND_REFUSED, KIND_STARTED, Refused,
};
use std::collections::HashSet;
use std::io::{BufWriter, Stdout};
use std::sync::{Arc, Mutex};

/// Thread name prefix of the worker's job threads.
const WORKER_THREAD_PREFIX: &str = "scry-iw-";
/// Upper bound on job threads one worker runs.
pub(crate) const MAX_THREADS: usize = 16;

const EXIT_OK: i32 = 0;
const EXIT_USAGE: i32 = 2;
const EXIT_PROTOCOL: i32 = 3;
const EXIT_OUTPUT: i32 = 4;

pub(crate) struct WorkerArgs {
    pub lane: super::Lane,
    pub threads: usize,
    /// Which start of the lane's worker this is, from 1. Fault injection
    /// reads it; release builds carry it only for diagnostics.
    #[cfg_attr(not(debug_assertions), allow(dead_code))]
    pub generation: u64,
}

pub(crate) fn parse_args(mut args: impl Iterator<Item = String>) -> Option<WorkerArgs> {
    let mut lane = None;
    let mut threads = None;
    let mut generation = None;
    while let Some(flag) = args.next() {
        let value = args.next()?;
        match flag.as_str() {
            "--lane" => lane = super::Lane::from_arg(&value),
            "--threads" => threads = value.parse::<usize>().ok(),
            "--generation" => generation = value.parse::<u64>().ok(),
            _ => return None,
        }
    }
    let threads = threads.filter(|count| (1..=MAX_THREADS).contains(count))?;
    Some(WorkerArgs {
        lane: lane?,
        threads,
        generation: generation?,
    })
}

pub(crate) struct Output {
    stdout: Mutex<BufWriter<Stdout>>,
}

impl Output {
    fn send<T: serde::Serialize>(&self, kind: u8, header: &T, blobs: &[&[u8]]) {
        let header = serde_json::to_vec(header).expect("worker headers serialize");
        let mut stdout = self.stdout.lock().unwrap_or_else(|e| e.into_inner());
        if frame::write_frame_sync(&mut *stdout, kind, &header, blobs).is_err() {
            // The server is gone; nothing is left to report to.
            std::process::exit(EXIT_OUTPUT);
        }
    }
}

/// Jobs the server canceled before they started.
#[derive(Default)]
struct Cancellations(Mutex<HashSet<u64>>);

/// Entry point of `scryer __image-worker`. Returns the process exit code.
pub fn run_image_worker() -> i32 {
    let Some(args) = parse_args(std::env::args().skip(2)) else {
        eprintln!("image worker: invalid arguments");
        return EXIT_USAGE;
    };
    #[cfg(debug_assertions)]
    let faults = faults::Faults::from_env(args.generation);
    #[cfg(debug_assertions)]
    if let Some(code) = faults.before_hello() {
        return code;
    }

    let output = Arc::new(Output {
        stdout: Mutex::new(BufWriter::new(std::io::stdout())),
    });
    #[allow(unused_mut)]
    let mut hello = Hello {
        protocol_version: protocol::PROTOCOL_VERSION,
        build_id: protocol::build_id().to_string(),
        pid: std::process::id(),
    };
    #[cfg(debug_assertions)]
    faults.adjust_hello(&mut hello, &output);
    output.send(KIND_HELLO, &hello, &[]);

    let background = args.lane == super::Lane::Background;
    let pool = match rayon::ThreadPoolBuilder::new()
        .num_threads(args.threads)
        .thread_name(|index| format!("{WORKER_THREAD_PREFIX}{index}"))
        .start_handler(move |_| {
            if background {
                let _ = scryer_application::background_worker_priority();
            }
        })
        .build()
    {
        Ok(pool) => pool,
        Err(error) => {
            eprintln!("image worker: thread pool failed: {error}");
            return EXIT_USAGE;
        }
    };
    let cancellations = Arc::new(Cancellations::default());
    #[cfg(debug_assertions)]
    let faults = Arc::new(faults);

    let mut stdin = std::io::stdin().lock();
    loop {
        let frame = match frame::read_frame_sync(&mut stdin, FrameLimits::INBOUND_JOB) {
            Ok(Some(frame)) => frame,
            // The server closed stdin: it retired this worker or it is gone.
            Ok(None) => return EXIT_OK,
            Err(error) => {
                eprintln!("image worker: {error}");
                return EXIT_PROTOCOL;
            }
        };
        match frame.kind {
            KIND_JOB => {
                let Ok(header) = serde_json::from_slice::<JobHeader>(&frame.header) else {
                    eprintln!("image worker: malformed job header");
                    return EXIT_PROTOCOL;
                };
                let output = Arc::clone(&output);
                let cancellations = Arc::clone(&cancellations);
                #[cfg(debug_assertions)]
                let faults = Arc::clone(&faults);
                pool.spawn(move || {
                    let job_id = header.job_id;
                    let canceled = cancellations
                        .0
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .remove(&job_id);
                    if canceled {
                        output.send(KIND_DROPPED, &JobRef { job_id }, &[]);
                        return;
                    }
                    output.send(KIND_STARTED, &JobRef { job_id }, &[]);
                    #[cfg(debug_assertions)]
                    faults.on_job(&frame.blobs, &output);
                    match execute(&header.spec, &frame.blobs) {
                        Ok((meta, blobs)) => {
                            let views: Vec<&[u8]> = blobs.iter().map(Vec::as_slice).collect();
                            output.send(KIND_DONE, &Done { job_id, meta }, &views);
                        }
                        Err(refusal) => output.send(
                            KIND_REFUSED,
                            &Refused {
                                job_id,
                                reason: refusal.reason.map(str::to_string),
                                message: refusal.message,
                            },
                            &[],
                        ),
                    }
                });
            }
            KIND_CANCEL => {
                let Ok(header) = serde_json::from_slice::<JobRef>(&frame.header) else {
                    eprintln!("image worker: malformed cancel header");
                    return EXIT_PROTOCOL;
                };
                // A job that already started finishes; its result is dropped
                // by the server. One that has not started is skipped.
                cancellations
                    .0
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .insert(header.job_id);
            }
            other => {
                eprintln!("image worker: unexpected frame kind {other}");
                return EXIT_PROTOCOL;
            }
        }
    }
}

struct Refusal {
    reason: Option<&'static str>,
    message: String,
}

type Executed = (serde_json::Value, Vec<Vec<u8>>);

fn execute(spec: &JobSpec, inputs: &[Vec<u8>]) -> Result<Executed, Refusal> {
    match spec {
        JobSpec::Digest => {
            let [input] = inputs else {
                return Err(Refusal {
                    reason: None,
                    message: format!("digest takes one input, got {}", inputs.len()),
                });
            };
            let meta = serde_json::json!({
                "len": input.len() as u64,
                "blake3": blake3::hash(input).to_hex().to_string(),
            });
            Ok((meta, Vec::new()))
        }
    }
}

/// Failures a test can provoke in a worker. Debug builds only; a release
/// binary carries none of this.
#[cfg(debug_assertions)]
pub(crate) mod faults {
    use super::Output;
    use std::sync::{Condvar, Mutex};

    /// Environment variable that turns fault injection on in the worker.
    pub const ENV: &str = "SCRYER_IMAGE_WORKER_FAULTS";
    /// An input that starts with this prefix, followed by a fault name and a
    /// newline, triggers that fault when `ENV` is `content`.
    pub const CONTENT_PREFIX: &[u8] = b"scryer-image-worker-fault:";

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Mode {
        Off,
        Content,
        ExitBeforeHello,
        WrongVersion,
        GarbageHello,
    }

    enum ContentFault {
        /// Abort as soon as the job starts.
        Abort,
        /// In the first worker, wait until this many jobs have started and
        /// then abort; in any later worker, abort at once.
        AbortAt(usize),
        /// In the first worker, wait until this many jobs have started and
        /// then never finish; in any later worker, run normally.
        Hold(usize),
        /// Never finish.
        Hang,
        /// Allocate and touch memory until the process is stopped.
        Alloc,
        /// Write bytes that are not a frame.
        Garbage,
        /// Write a frame that claims an output past the server's limit.
        Oversize,
    }

    pub(crate) struct Faults {
        mode: Mode,
        generation: u64,
        started: Mutex<usize>,
        changed: Condvar,
    }

    impl Faults {
        pub(crate) fn from_env(generation: u64) -> Self {
            let mode = match std::env::var(ENV).as_deref() {
                Ok("content") => Mode::Content,
                Ok("exit-before-hello") => Mode::ExitBeforeHello,
                Ok("wrong-version") => Mode::WrongVersion,
                Ok("garbage-hello") => Mode::GarbageHello,
                _ => Mode::Off,
            };
            Self {
                mode,
                generation,
                started: Mutex::new(0),
                changed: Condvar::new(),
            }
        }

        pub(crate) fn before_hello(&self) -> Option<i32> {
            (self.mode == Mode::ExitBeforeHello).then_some(9)
        }

        pub(crate) fn adjust_hello(&self, hello: &mut super::Hello, output: &Output) {
            match self.mode {
                Mode::WrongVersion => hello.protocol_version += 1000,
                Mode::GarbageHello => {
                    let mut stdout = output.stdout.lock().unwrap();
                    let _ = std::io::Write::write_all(&mut *stdout, b"not a frame at all");
                    let _ = std::io::Write::flush(&mut *stdout);
                }
                _ => {}
            }
        }

        fn parse(inputs: &[Vec<u8>]) -> Option<ContentFault> {
            let rest = inputs.first()?.strip_prefix(CONTENT_PREFIX)?;
            let name = rest.split(|byte| *byte == b'\n').next()?;
            let name = std::str::from_utf8(name).ok()?;
            let (name, count) = match name.split_once(':') {
                Some((name, count)) => (name, count.parse::<usize>().ok()),
                None => (name, None),
            };
            Some(match (name, count) {
                ("abort", None) => ContentFault::Abort,
                ("abort-at", Some(count)) => ContentFault::AbortAt(count),
                ("hold", Some(count)) => ContentFault::Hold(count),
                ("hang", None) => ContentFault::Hang,
                ("alloc", None) => ContentFault::Alloc,
                ("garbage", None) => ContentFault::Garbage,
                ("oversize", None) => ContentFault::Oversize,
                _ => return None,
            })
        }

        fn wait_for_started(&self, count: usize) {
            let mut started = self.started.lock().unwrap();
            while *started < count {
                started = self.changed.wait(started).unwrap();
            }
        }

        pub(crate) fn on_job(&self, inputs: &[Vec<u8>], output: &Output) {
            if self.mode != Mode::Content {
                return;
            }
            *self.started.lock().unwrap() += 1;
            self.changed.notify_all();
            let first_worker = self.generation == 1;
            match Self::parse(inputs) {
                None => {}
                Some(ContentFault::Abort) => std::process::abort(),
                Some(ContentFault::AbortAt(count)) => {
                    if first_worker {
                        self.wait_for_started(count);
                    }
                    std::process::abort();
                }
                Some(ContentFault::Hold(count)) => {
                    if first_worker {
                        self.wait_for_started(count);
                        park_forever();
                    }
                }
                Some(ContentFault::Hang) => park_forever(),
                Some(ContentFault::Alloc) => {
                    const CHUNK: usize = 16 * 1024 * 1024;
                    // Stop growing at 4 GiB so a missing limit shows up as a
                    // hang, which the deadline catches, not as host pressure.
                    const CEILING: usize = 4 * 1024 * 1024 * 1024;
                    let mut held: Vec<Vec<u8>> = Vec::new();
                    while held.len() * CHUNK < CEILING {
                        let mut chunk = Vec::<u8>::with_capacity(CHUNK);
                        chunk.resize(CHUNK, 1);
                        held.push(std::hint::black_box(chunk));
                    }
                    park_forever();
                }
                Some(ContentFault::Garbage) => {
                    let mut stdout = output.stdout.lock().unwrap();
                    let _ = std::io::Write::write_all(&mut *stdout, b"garbage, not a frame");
                    let _ = std::io::Write::flush(&mut *stdout);
                    drop(stdout);
                    park_forever();
                }
                Some(ContentFault::Oversize) => {
                    let prefix = super::frame::encode_prefix(
                        super::KIND_DONE,
                        b"{}",
                        &[super::frame::MAX_OUTPUT_BYTES + 1],
                    );
                    let mut stdout = output.stdout.lock().unwrap();
                    let _ = std::io::Write::write_all(&mut *stdout, &prefix);
                    let _ = std::io::Write::flush(&mut *stdout);
                    drop(stdout);
                    park_forever();
                }
            }
        }
    }

    fn park_forever() -> ! {
        loop {
            std::thread::park();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Option<WorkerArgs> {
        parse_args(list.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn parses_lane_threads_and_generation() {
        let parsed = args(&["--lane", "request", "--threads", "3", "--generation", "7"]).unwrap();
        assert!(parsed.lane == super::super::Lane::Request);
        assert_eq!(parsed.threads, 3);
        assert_eq!(parsed.generation, 7);
    }

    #[test]
    fn rejects_missing_unknown_or_out_of_range_arguments() {
        assert!(args(&["--lane", "background", "--threads", "2"]).is_none());
        assert!(args(&["--lane", "elsewhere", "--threads", "2", "--generation", "1"]).is_none());
        assert!(
            args(&[
                "--lane",
                "background",
                "--threads",
                "0",
                "--generation",
                "1"
            ])
            .is_none()
        );
        assert!(
            args(&[
                "--lane",
                "background",
                "--threads",
                "17",
                "--generation",
                "1"
            ])
            .is_none()
        );
        assert!(args(&["--bogus", "1"]).is_none());
        assert!(args(&["--lane"]).is_none());
    }

    #[test]
    fn digest_reports_length_and_blake3() {
        let (meta, blobs) = execute(&JobSpec::Digest, &[b"abc".to_vec()]).ok().unwrap();
        assert!(blobs.is_empty());
        assert_eq!(meta["len"], 3);
        assert_eq!(meta["blake3"], blake3::hash(b"abc").to_hex().to_string());
    }

    #[test]
    fn digest_refuses_the_wrong_number_of_inputs() {
        let refusal = execute(&JobSpec::Digest, &[]).err().unwrap();
        assert_eq!(refusal.reason, None);
    }
}
