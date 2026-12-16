//! The source of a pass, served to the host's ffmpeg over a remote forward.
//!
//! ffmpeg on the host opens `http://127.0.0.1:<port>/source.mkv`; the port is
//! a remote forward whose connections come back to Scryer, and each one is
//! answered here from the source file on Scryer's side. Only what ffmpeg's
//! HTTP reader asks for is served: `GET` and `HEAD` of the one path, with an
//! optional single `Range: bytes=<start>-[<end>]`, one request per
//! connection. The file is read in pieces and written as the connection
//! takes them; it is never held whole.
//!
//! The source is one file, or an ordered list of extents (a byte range of a
//! file each) served as their concatenation, as a disc title is played from
//! several clip files. A single file is the one extent that covers it.
//!
//! The bytes served are counted for the stall watch, how far ffmpeg has read
//! the source is kept as the run's progress, and a read of the source
//! that fails is recorded so the pass ends as a source failure rather than as
//! ffmpeg's own.

use std::io::SeekFrom;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWrite, AsyncWriteExt};

use crate::transcoding::jobs::TranscodeSource;
use crate::transcoding::jobs::read_progress::SourceReadProgress;
use crate::transcoding::jobs::served_taps::ServedTaps;

/// The path ffmpeg asks for.
pub const SOURCE_PATH: &str = "/source.mkv";
/// The most a request head may hold.
pub const MAX_HEAD_BYTES: usize = 16 * 1024;
/// How long a connection has to send its request head.
pub const HEAD_DEADLINE: Duration = Duration::from_secs(30);
const CHUNK: usize = 64 * 1024;

/// What the source server has done, shared with the pass's watch.
#[derive(Debug, Default)]
pub struct SourceCounters {
    /// Source bytes written to ffmpeg, bytes written again counted again:
    /// what the stall watch sees move.
    pub served: AtomicU64,
    /// How far ffmpeg has read the source, as every executor measures a
    /// run's progress.
    progress: std::sync::Mutex<SourceReadProgress>,
    /// The progress last due to be reported; 0 until one is.
    pub progress_due: AtomicU64,
    /// A read of the source file failed, or its size changed under a read.
    pub read_failed: AtomicBool,
}

impl SourceCounters {
    /// Note `length` source bytes written to ffmpeg from `offset`.
    fn note_written(&self, offset: u64, length: u64, size: u64) {
        self.served.fetch_add(length, Ordering::Relaxed);
        let due = self
            .progress
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .note(offset, length, size);
        if let Some(done) = due {
            self.progress_due.store(done, Ordering::Relaxed);
        }
    }
}

/// The most extents one source may list.
pub(crate) const MAX_EXTENTS: usize = 65_536;

pub(crate) use crate::transcoding::jobs::SourceExtent;

/// Why a list of extents cannot be served as one source.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum SourceExtentsError {
    /// More extents than [`MAX_EXTENTS`].
    #[error("a source lists {count} extents, more than {MAX_EXTENTS}")]
    TooMany { count: usize },
    /// The extents' lengths, or an extent's end in its file, do not fit in
    /// 64 bits.
    #[error("a source's extents are longer than can be addressed")]
    TooLong,
}

/// The extents a source is served from, with where each one ends in the
/// served bytes.
#[derive(Debug)]
struct Layout {
    extents: Vec<SourceExtent>,
    /// One past the last served byte of each extent, so the extent a byte
    /// falls in is a binary search.
    ends: Vec<u64>,
}

/// The source file one pass reads.
#[derive(Clone, Debug)]
pub struct SourceServer {
    layout: Arc<Layout>,
    size: u64,
    counters: Arc<SourceCounters>,
    /// The job whose run's tap is handed the bytes served.
    tap: Option<Arc<str>>,
}

impl SourceServer {
    /// The server, handing each range it serves to the tap of `job_id`'s
    /// run ([`ServedTaps`]).
    pub(crate) fn tapped(mut self, job_id: &str) -> Self {
        self.tap = Some(Arc::from(job_id));
        self
    }

    /// The server for a pass's source.
    pub(crate) fn for_source(source: &TranscodeSource) -> Result<Self, SourceExtentsError> {
        match source {
            TranscodeSource::File { path, size } => Ok(Self::new(path.clone(), *size)),
            TranscodeSource::Extents(extents) => Self::from_extents(extents.clone()),
        }
    }

    pub fn new(path: PathBuf, size: u64) -> Self {
        Self::from_layout(Layout {
            extents: vec![SourceExtent {
                path,
                offset: 0,
                length: size,
            }],
            ends: vec![size],
        })
    }

    /// A source served as the concatenation of `extents`, in order. Each
    /// extent is taken as given: a file shorter than its extent ends the
    /// response that reaches past it, recorded as a read failure.
    pub(crate) fn from_extents(extents: Vec<SourceExtent>) -> Result<Self, SourceExtentsError> {
        if extents.len() > MAX_EXTENTS {
            return Err(SourceExtentsError::TooMany {
                count: extents.len(),
            });
        }
        let mut ends = Vec::with_capacity(extents.len());
        let mut size = 0u64;
        for extent in &extents {
            extent
                .offset
                .checked_add(extent.length)
                .ok_or(SourceExtentsError::TooLong)?;
            size = size
                .checked_add(extent.length)
                .ok_or(SourceExtentsError::TooLong)?;
            ends.push(size);
        }
        Ok(Self::from_layout(Layout { extents, ends }))
    }

    fn from_layout(layout: Layout) -> Self {
        let size = layout.ends.last().copied().unwrap_or(0);
        Self {
            layout: Arc::new(layout),
            size,
            counters: Arc::new(SourceCounters::default()),
            tap: None,
        }
    }

    pub fn counters(&self) -> Arc<SourceCounters> {
        Arc::clone(&self.counters)
    }

    /// The address ffmpeg is given for a forward on `port`.
    pub fn url(port: u16) -> String {
        format!("http://127.0.0.1:{port}{SOURCE_PATH}")
    }

    /// Answer one connection: read its request, answer it, close it.
    pub async fn serve<S>(&self, mut stream: S)
    where
        S: AsyncRead + AsyncWrite + Unpin,
    {
        let request = match tokio::time::timeout(HEAD_DEADLINE, read_head(&mut stream)).await {
            Ok(Some(head)) => parse_request(&head),
            _ => return,
        };
        let answer = match request {
            Some(request) => self.answer(&request),
            None => Answer::Status(400, "Bad Request"),
        };
        match answer {
            Answer::Status(code, text) => {
                let head = format!(
                    "HTTP/1.1 {code} {text}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
                );
                let _ = stream.write_all(head.as_bytes()).await;
            }
            Answer::Unsatisfiable => {
                let head = format!(
                    "HTTP/1.1 416 Range Not Satisfiable\r\nContent-Range: bytes */{}\r\n\
                     Content-Length: 0\r\nConnection: close\r\n\r\n",
                    self.size
                );
                let _ = stream.write_all(head.as_bytes()).await;
            }
            Answer::Body {
                start,
                end,
                partial,
                head_only,
            } => {
                let length = end - start;
                let mut head = if partial {
                    format!(
                        "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{}/{}\r\n",
                        end.saturating_sub(1),
                        self.size
                    )
                } else {
                    "HTTP/1.1 200 OK\r\n".to_string()
                };
                head.push_str(&format!(
                    "Content-Type: application/octet-stream\r\nAccept-Ranges: bytes\r\n\
                     Content-Length: {length}\r\nConnection: close\r\n\r\n"
                ));
                if stream.write_all(head.as_bytes()).await.is_err() || head_only {
                    let _ = stream.shutdown().await;
                    return;
                }
                if self.copy_range(&mut stream, start, length).await.is_err() {
                    return;
                }
            }
        }
        let _ = stream.shutdown().await;
    }

    fn answer(&self, request: &Request) -> Answer {
        let head_only = match request.method.as_str() {
            "GET" => false,
            "HEAD" => true,
            _ => return Answer::Status(405, "Method Not Allowed"),
        };
        let path = request.target.split('?').next().unwrap_or_default();
        if path != SOURCE_PATH {
            return Answer::Status(404, "Not Found");
        }
        let Some(range) = &request.range else {
            return Answer::Body {
                start: 0,
                end: self.size,
                partial: false,
                head_only,
            };
        };
        let Some((start, last)) = parse_range(range) else {
            return Answer::Status(400, "Bad Request");
        };
        if start >= self.size {
            return Answer::Unsatisfiable;
        }
        let end = last
            .map_or(self.size, |last| last.saturating_add(1))
            .min(self.size);
        if end <= start {
            return Answer::Unsatisfiable;
        }
        Answer::Body {
            start,
            end,
            partial: true,
            head_only,
        }
    }

    /// Write `length` bytes of the source from `start`, each extent's bytes
    /// read from its own file, one file open at a time. A source that reads
    /// short or fails is recorded; a connection that goes is not a failure.
    async fn copy_range<S>(&self, stream: &mut S, start: u64, length: u64) -> Result<(), ()>
    where
        S: AsyncWrite + Unpin,
    {
        let fail = || {
            self.counters.read_failed.store(true, Ordering::Relaxed);
        };
        let layout = &self.layout;
        // The first extent that ends past `start`: zero-length extents are
        // passed over.
        let mut index = layout.ends.partition_point(|&end| end <= start);
        let mut file: Option<tokio::fs::File> = None;
        let mut left = length;
        let mut at = start;
        let mut buffer = vec![0u8; CHUNK];
        while left > 0 {
            while layout.ends.get(index).is_some_and(|&end| end <= at) {
                index += 1;
                file = None;
            }
            let (Some(extent), Some(&extent_end)) =
                (layout.extents.get(index), layout.ends.get(index))
            else {
                // Asked past the end: the answer was sized from the same
                // layout, so this does not happen.
                fail();
                return Err(());
            };
            let reading = match file.as_mut() {
                Some(reading) => reading,
                None => {
                    let within = extent.offset + (at - (extent_end - extent.length));
                    let opened = open_at(&extent.path, within)
                        .await
                        .inspect_err(|_| fail())?;
                    file.insert(opened)
                }
            };
            let want = left.min(extent_end - at).min(CHUNK as u64) as usize;
            let read = match reading.read(&mut buffer[..want]).await {
                Ok(0) | Err(_) => {
                    fail();
                    return Err(());
                }
                Ok(read) => read,
            };
            stream.write_all(&buffer[..read]).await.map_err(|_| ())?;
            if let Some(job) = &self.tap {
                ServedTaps::process().feed(job, at, buffer[..read].to_vec());
            }
            self.counters.note_written(at, read as u64, self.size);
            at += read as u64;
            left -= read as u64;
        }
        stream.flush().await.map_err(|_| ())
    }
}

/// Open `path` and place it at `offset`. Opened off the runtime with no time
/// limit: a share that is slow to answer delays the range instead of failing
/// the pass.
async fn open_at(path: &Path, offset: u64) -> Result<tokio::fs::File, ()> {
    let path = path.to_path_buf();
    let opened = tokio::task::spawn_blocking(move || {
        crate::disk::Disk::process().open_blocking(&path, crate::disk::Open::read())
    })
    .await;
    let mut file = match opened {
        Ok(Ok(file)) => tokio::fs::File::from_std(file),
        _ => return Err(()),
    };
    file.seek(SeekFrom::Start(offset)).await.map_err(|_| ())?;
    Ok(file)
}

enum Answer {
    Status(u16, &'static str),
    Unsatisfiable,
    Body {
        start: u64,
        /// One past the last byte.
        end: u64,
        partial: bool,
        head_only: bool,
    },
}

#[derive(Debug, PartialEq, Eq)]
struct Request {
    method: String,
    target: String,
    range: Option<String>,
}

/// Read up to the blank line that ends the head, at most
/// [`MAX_HEAD_BYTES`]. Bytes after it are a body ffmpeg never sends and are
/// ignored.
async fn read_head<S: AsyncRead + Unpin>(stream: &mut S) -> Option<Vec<u8>> {
    let mut head = Vec::with_capacity(1024);
    let mut buffer = [0u8; 1024];
    loop {
        let read = stream.read(&mut buffer).await.ok()?;
        if read == 0 {
            return None;
        }
        let searched_from = head.len().saturating_sub(3);
        head.extend_from_slice(&buffer[..read]);
        if let Some(at) = head[searched_from..]
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
        {
            head.truncate(searched_from + at);
            return (head.len() <= MAX_HEAD_BYTES).then_some(head);
        }
        if head.len() > MAX_HEAD_BYTES {
            return None;
        }
    }
}

fn parse_request(head: &[u8]) -> Option<Request> {
    let text = std::str::from_utf8(head).ok()?;
    let mut lines = text.split("\r\n");
    let mut first = lines.next()?.split(' ');
    let method = first.next()?.to_string();
    let target = first.next()?.to_string();
    let version = first.next()?;
    if first.next().is_some() || !version.starts_with("HTTP/1.") {
        return None;
    }
    let mut range = None;
    for line in lines {
        let (name, value) = line.split_once(':')?;
        if name.trim().eq_ignore_ascii_case("range") {
            if range.is_some() {
                return None;
            }
            range = Some(value.trim().to_string());
        }
    }
    Some(Request {
        method,
        target,
        range,
    })
}

/// `bytes=<start>-` or `bytes=<start>-<last>`; one range only.
fn parse_range(range: &str) -> Option<(u64, Option<u64>)> {
    let spec = range.strip_prefix("bytes=")?;
    let (start, last) = spec.split_once('-')?;
    let digits = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if !digits(start) {
        return None;
    }
    let start = start.parse().ok()?;
    if last.is_empty() {
        return Some((start, None));
    }
    if !digits(last) {
        return None;
    }
    let last: u64 = last.parse().ok()?;
    (last >= start).then_some((start, Some(last)))
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn ask(server: &SourceServer, request: &str) -> Vec<u8> {
        let (mut client, served) = tokio::io::duplex(256 * 1024);
        let server = server.clone();
        let task = tokio::spawn(async move { server.serve(served).await });
        client.write_all(request.as_bytes()).await.expect("send");
        let mut answer = Vec::new();
        tokio::time::timeout(Duration::from_secs(60), client.read_to_end(&mut answer))
            .await
            .expect("bounded")
            .expect("read");
        task.await.expect("served");
        answer
    }

    fn split(answer: &[u8]) -> (String, Vec<u8>) {
        let at = answer
            .windows(4)
            .position(|window| window == b"\r\n\r\n")
            .expect("head");
        (
            String::from_utf8(answer[..at].to_vec()).expect("utf8"),
            answer[at + 4..].to_vec(),
        )
    }

    fn bench() -> (tempfile::TempDir, SourceServer, Vec<u8>) {
        let dir = tempfile::tempdir().expect("temp dir");
        let bytes: Vec<u8> = (0..150_000u32).map(|index| (index % 241) as u8).collect();
        let path = dir.path().join("source.mkv");
        std::fs::write(&path, &bytes).expect("source");
        let server = SourceServer::new(path, bytes.len() as u64);
        (dir, server, bytes)
    }

    #[tokio::test]
    async fn the_whole_source_and_any_open_range_are_served() {
        let (_dir, server, bytes) = bench();

        let (head, body) =
            split(&ask(&server, "GET /source.mkv HTTP/1.1\r\nHost: x\r\n\r\n").await);
        assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
        assert!(head.contains(&format!("Content-Length: {}", bytes.len())));
        assert_eq!(body, bytes);

        let (head, body) = split(
            &ask(
                &server,
                "GET /source.mkv HTTP/1.1\r\nRange: bytes=100000-\r\n\r\n",
            )
            .await,
        );
        assert!(head.starts_with("HTTP/1.1 206"), "{head}");
        assert!(
            head.contains(&format!(
                "Content-Range: bytes 100000-{}/{}",
                bytes.len() - 1,
                bytes.len()
            )),
            "{head}"
        );
        assert_eq!(body, bytes[100_000..]);

        let (_, body) = split(
            &ask(
                &server,
                "GET /source.mkv HTTP/1.1\r\nrange: bytes=10-19\r\n\r\n",
            )
            .await,
        );
        assert_eq!(body, bytes[10..20]);

        let (head, body) = split(&ask(&server, "HEAD /source.mkv HTTP/1.1\r\n\r\n").await);
        assert!(head.contains(&format!("Content-Length: {}", bytes.len())));
        assert!(body.is_empty());
        let counters = server.counters();
        assert_eq!(
            counters.served.load(Ordering::Relaxed),
            (bytes.len() + (bytes.len() - 100_000) + 10) as u64
        );
        assert!(!counters.read_failed.load(Ordering::Relaxed));
    }

    /// Progress is the furthest byte read, as the worker route measures it:
    /// bytes read again move the stall watch, not the progress.
    #[tokio::test]
    async fn progress_is_the_furthest_byte_read_not_the_bytes_written() {
        let (_dir, server, bytes) = bench();
        let counters = server.counters();
        // The tail first, as ffmpeg reads an index at the end: the source's
        // end is reached, so progress is due at its size.
        let tail = format!(
            "GET /source.mkv HTTP/1.1\r\nRange: bytes={}-\r\n\r\n",
            bytes.len() - 10
        );
        split(&ask(&server, &tail).await);
        assert_eq!(
            counters.progress_due.load(Ordering::Relaxed),
            bytes.len() as u64
        );
        let mut expected = SourceReadProgress::default();
        expected.note((bytes.len() - 10) as u64, 10, bytes.len() as u64);
        assert_eq!(
            *counters.progress.lock().expect("progress"),
            expected,
            "the one measure every executor uses"
        );
        split(&ask(&server, "GET /source.mkv HTTP/1.1\r\n\r\n").await);
        assert_eq!(
            counters.progress_due.load(Ordering::Relaxed),
            bytes.len() as u64,
            "a read again does not move it"
        );
        assert_eq!(
            counters.served.load(Ordering::Relaxed),
            (bytes.len() + 10) as u64
        );
    }

    #[tokio::test]
    async fn a_source_read_from_the_start_reports_its_end_once_reached() {
        let (_dir, server, bytes) = bench();
        let counters = server.counters();
        split(
            &ask(
                &server,
                "GET /source.mkv HTTP/1.1\r\nRange: bytes=0-99999\r\n\r\n",
            )
            .await,
        );
        // Short of a step and of the end: nothing is due yet.
        assert_eq!(counters.progress_due.load(Ordering::Relaxed), 0);
        split(
            &ask(
                &server,
                "GET /source.mkv HTTP/1.1\r\nRange: bytes=100000-\r\n\r\n",
            )
            .await,
        );
        assert_eq!(
            counters.progress_due.load(Ordering::Relaxed),
            bytes.len() as u64
        );
    }

    #[tokio::test]
    async fn anything_else_is_refused() {
        let (_dir, server, bytes) = bench();
        let past = format!(
            "GET /source.mkv HTTP/1.1\r\nRange: bytes={}-\r\n\r\n",
            bytes.len()
        );
        let (head, _) = split(&ask(&server, &past).await);
        assert!(head.starts_with("HTTP/1.1 416"), "{head}");
        for (request, status) in [
            ("GET /other HTTP/1.1\r\n\r\n", "404"),
            ("POST /source.mkv HTTP/1.1\r\n\r\n", "405"),
            ("GET /source.mkv HTTP/1.1\r\nRange: bytes=-5\r\n\r\n", "400"),
            (
                "GET /source.mkv HTTP/1.1\r\nRange: bytes=0-1,4-5\r\n\r\n",
                "400",
            ),
            ("GET /source.mkv SPDY/3\r\n\r\n", "400"),
            ("garbage\r\n\r\n", "400"),
        ] {
            let (head, body) = split(&ask(&server, request).await);
            assert!(
                head.starts_with(&format!("HTTP/1.1 {status}")),
                "{request:?}: {head}"
            );
            assert!(body.is_empty());
        }
        assert_eq!(server.counters().served.load(Ordering::Relaxed), 0);
    }

    #[tokio::test]
    async fn a_source_that_reads_short_is_recorded() {
        let (dir, _, bytes) = bench();
        // Told a larger size than the file holds.
        let server = SourceServer::new(dir.path().join("source.mkv"), bytes.len() as u64 + 10);
        let answer = ask(&server, "GET /source.mkv HTTP/1.1\r\n\r\n").await;
        let (_, body) = split(&answer);
        assert_eq!(body, bytes);
        assert!(server.counters().read_failed.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn an_oversized_head_is_dropped_unanswered() {
        let (_dir, server, _) = bench();
        let request = format!(
            "GET /source.mkv HTTP/1.1\r\nX: {}\r\n\r\n",
            "a".repeat(MAX_HEAD_BYTES)
        );
        assert!(ask(&server, &request).await.is_empty());
    }

    /// One file per `(file length, extent offset, extent length)`, each with
    /// its own byte pattern, served as extents; with the concatenation the
    /// server should produce.
    fn extent_bench(
        specs: &[(usize, u64, u64)],
    ) -> (tempfile::TempDir, SourceServer, Vec<u8>, Vec<SourceExtent>) {
        let dir = tempfile::tempdir().expect("temp dir");
        let mut extents = Vec::new();
        let mut expected = Vec::new();
        for (index, &(file_length, offset, length)) in specs.iter().enumerate() {
            let bytes: Vec<u8> = (0..file_length)
                .map(|at| ((at * 7 + index * 101 + 13) % 251) as u8)
                .collect();
            let path = dir.path().join(format!("clip-{index:05}.m2ts"));
            std::fs::write(&path, &bytes).expect("clip");
            let from = offset as usize;
            expected.extend_from_slice(&bytes[from..from + length as usize]);
            extents.push(SourceExtent {
                path,
                offset,
                length,
            });
        }
        let server = SourceServer::from_extents(extents.clone()).expect("extents");
        (dir, server, expected, extents)
    }

    fn range_request(range: &str) -> String {
        format!("GET /source.mkv HTTP/1.1\r\nRange: bytes={range}\r\n\r\n")
    }

    /// Every closed range, and every open-ended one, equals the same slice
    /// of the concatenation, with the head a single file would carry.
    async fn every_range_matches(server: &SourceServer, expected: &[u8]) {
        let size = expected.len();
        for start in 0..size {
            let (head, body) = split(&ask(server, &range_request(&format!("{start}-"))).await);
            assert!(
                head.contains(&format!("Content-Range: bytes {start}-{}/{size}", size - 1)),
                "{start}-: {head}"
            );
            assert_eq!(body, expected[start..], "{start}-");
            // Past the end is clamped, as for a single file.
            for last in (start..size).chain([size + 5]) {
                let (head, body) =
                    split(&ask(server, &range_request(&format!("{start}-{last}"))).await);
                let end = (last + 1).min(size);
                assert!(
                    head.contains(&format!("Content-Length: {}", end - start)),
                    "{start}-{last}: {head}"
                );
                assert_eq!(body, expected[start..end], "{start}-{last}");
            }
        }
        assert!(!server.counters().read_failed.load(Ordering::Relaxed));
    }

    #[tokio::test]
    async fn one_extent_serves_every_range_of_its_slice() {
        let (_dir, server, expected, _) = extent_bench(&[(60, 9, 41)]);
        every_range_matches(&server, &expected).await;
    }

    #[tokio::test]
    async fn two_extents_serve_every_range_across_their_boundary() {
        let (_dir, server, expected, _) = extent_bench(&[(40, 0, 33), (50, 17, 29)]);
        every_range_matches(&server, &expected).await;
    }

    #[tokio::test]
    async fn many_extents_serve_every_range_including_zero_length_ones() {
        let (_dir, server, expected, _) = extent_bench(&[
            (10, 0, 0),
            (30, 3, 11),
            (25, 0, 1),
            (40, 40, 0),
            (40, 5, 23),
            (20, 0, 20),
            (12, 7, 0),
            (64, 31, 29),
            (9, 2, 7),
            (15, 15, 0),
        ]);
        assert_eq!(expected.len(), 91);
        every_range_matches(&server, &expected).await;
    }

    #[tokio::test]
    async fn extents_report_their_summed_size_and_refuse_what_a_file_refuses() {
        let (_dir, server, expected, _) = extent_bench(&[(30, 3, 11), (25, 0, 0), (40, 5, 23)]);
        let size = expected.len();

        let (head, body) = split(&ask(&server, "HEAD /source.mkv HTTP/1.1\r\n\r\n").await);
        assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
        assert!(head.contains(&format!("Content-Length: {size}")), "{head}");
        assert!(body.is_empty());

        let (head, body) = split(&ask(&server, "GET /source.mkv HTTP/1.1\r\n\r\n").await);
        assert!(head.starts_with("HTTP/1.1 200 OK"), "{head}");
        assert!(head.contains(&format!("Content-Length: {size}")), "{head}");
        assert_eq!(body, expected);

        let (head, body) = split(&ask(&server, &range_request(&format!("{size}-"))).await);
        assert!(head.starts_with("HTTP/1.1 416"), "{head}");
        assert!(
            head.contains(&format!("Content-Range: bytes */{size}")),
            "{head}"
        );
        assert!(body.is_empty());

        // A suffix range is refused as it is for a single file.
        let (head, body) = split(&ask(&server, &range_request("-5")).await);
        assert!(head.starts_with("HTTP/1.1 400"), "{head}");
        assert!(body.is_empty());

        assert_eq!(
            server.counters().served.load(Ordering::Relaxed),
            size as u64
        );
    }

    #[tokio::test]
    async fn extents_cross_chunks_with_a_boundary_inside_one() {
        // The first extent ends 70,000 bytes in, inside the second 64 KiB
        // chunk; the last starts past a zero-length extent.
        let (_dir, server, expected, _) = extent_bench(&[
            (100_000, 1_000, 70_000),
            (90_000, 5, 80_000),
            (10, 4, 0),
            (30_000, 0, 30_000),
        ]);
        let size = expected.len();
        assert_eq!(size, 180_000);

        let (_, body) = split(&ask(&server, "GET /source.mkv HTTP/1.1\r\n\r\n").await);
        assert_eq!(body, expected);
        for (start, last) in [
            (60_000, 150_000),
            (69_990, 70_009),
            (65_530, 65_545),
            (0, 69_999),
            (70_000, 149_999),
            (149_999, 150_000),
            (131_000, 179_999),
        ] {
            let (_, body) = split(&ask(&server, &range_request(&format!("{start}-{last}"))).await);
            assert_eq!(body, expected[start..=last], "{start}-{last}");
        }
        let (_, body) = split(&ask(&server, &range_request("100000-")).await);
        assert_eq!(body, expected[100_000..]);
        let counters = server.counters();
        assert!(!counters.read_failed.load(Ordering::Relaxed));
        assert_eq!(counters.progress_due.load(Ordering::Relaxed), size as u64);
    }

    #[tokio::test]
    async fn a_file_shorter_than_its_extent_ends_the_response_short() {
        let (dir, _, expected, extents) = extent_bench(&[(30, 3, 20), (50, 10, 40), (20, 0, 20)]);
        // The second file now holds 30 bytes past the extent's offset, not 40.
        let truncated = &extents[1].path;
        let bytes = std::fs::read(truncated).expect("clip");
        std::fs::write(truncated, &bytes[..40]).expect("truncate");
        let server = SourceServer::from_extents(extents).expect("extents");

        let (head, body) = split(&ask(&server, "GET /source.mkv HTTP/1.1\r\n\r\n").await);
        assert!(head.contains("Content-Length: 80"), "{head}");
        assert_eq!(
            body,
            expected[..50],
            "the bytes there are, and nothing after"
        );
        assert!(server.counters().read_failed.load(Ordering::Relaxed));

        // A range that starts past the short end is no better.
        let (_, body) = split(&ask(&server, &range_request("55-")).await);
        assert!(body.is_empty());
        drop(dir);
    }

    #[test]
    fn extents_are_bounded_at_construction() {
        let extent = |offset, length| SourceExtent {
            path: PathBuf::from("clip.m2ts"),
            offset,
            length,
        };
        let too_many = vec![extent(0, 0); MAX_EXTENTS + 1];
        assert_eq!(
            SourceServer::from_extents(too_many).map(|_| ()),
            Err(SourceExtentsError::TooMany {
                count: MAX_EXTENTS + 1
            })
        );
        assert!(SourceServer::from_extents(vec![extent(0, 0); MAX_EXTENTS]).is_ok());
        assert_eq!(
            SourceServer::from_extents(vec![
                extent(0, u64::MAX / 2 + 1),
                extent(0, u64::MAX / 2 + 1)
            ])
            .map(|_| ()),
            Err(SourceExtentsError::TooLong)
        );
        assert_eq!(
            SourceServer::from_extents(vec![extent(2, u64::MAX - 1)]).map(|_| ()),
            Err(SourceExtentsError::TooLong)
        );
        let server = SourceServer::from_extents(vec![extent(0, 7), extent(9, 0), extent(4, 5)])
            .expect("extents");
        assert_eq!(server.size, 12);
        assert_eq!(server.layout.ends, [7, 7, 12]);
    }
}
