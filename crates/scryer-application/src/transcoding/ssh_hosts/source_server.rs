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
//! The bytes served are counted for the stall watch, how far ffmpeg has read
//! the source is kept as the run's progress, and a read of the source
//! that fails is recorded so the pass ends as a source failure rather than as
//! ffmpeg's own.

use std::io::SeekFrom;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use tokio::io::{AsyncRead, AsyncReadExt, AsyncSeekExt, AsyncWrite, AsyncWriteExt};

use crate::transcoding::jobs::read_progress::SourceReadProgress;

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

/// The source file one pass reads.
#[derive(Clone, Debug)]
pub struct SourceServer {
    path: Arc<PathBuf>,
    size: u64,
    counters: Arc<SourceCounters>,
}

impl SourceServer {
    pub fn new(path: PathBuf, size: u64) -> Self {
        Self {
            path: Arc::new(path),
            size,
            counters: Arc::new(SourceCounters::default()),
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

    /// Write `length` bytes of the source from `start`. A source that reads
    /// short or fails is recorded; a connection that goes is not a failure.
    async fn copy_range<S>(&self, stream: &mut S, start: u64, length: u64) -> Result<(), ()>
    where
        S: AsyncWrite + Unpin,
    {
        let fail = || {
            self.counters.read_failed.store(true, Ordering::Relaxed);
        };
        // Opened off the runtime with no time limit: a share that is slow to
        // answer delays the range instead of failing the pass.
        let path = self.path.clone();
        let opened = tokio::task::spawn_blocking(move || {
            crate::disk::Disk::process().open_blocking(&path, crate::disk::Open::read())
        })
        .await;
        let mut file = match opened {
            Ok(Ok(file)) => tokio::fs::File::from_std(file),
            _ => {
                fail();
                return Err(());
            }
        };
        if file.seek(SeekFrom::Start(start)).await.is_err() {
            fail();
            return Err(());
        }
        let mut left = length;
        let mut at = start;
        let mut buffer = vec![0u8; CHUNK];
        while left > 0 {
            let want = left.min(CHUNK as u64) as usize;
            let read = match file.read(&mut buffer[..want]).await {
                Ok(0) | Err(_) => {
                    fail();
                    return Err(());
                }
                Ok(read) => read,
            };
            stream.write_all(&buffer[..read]).await.map_err(|_| ())?;
            self.counters.note_written(at, read as u64, self.size);
            at += read as u64;
            left -= read as u64;
        }
        stream.flush().await.map_err(|_| ())
    }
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
}
