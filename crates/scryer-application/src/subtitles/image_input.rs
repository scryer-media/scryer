//! Staging an image subtitle for a subtitle generator.
//!
//! The generator never sees the library: the host copies the chosen image
//! subtitle into a private scratch directory Scryer creates, in the stream
//! format the plugin SDK names for the codec, and only that directory is
//! opened to the plugin. The scratch directory, and everything in it, is
//! removed when the staged input is dropped.
//!
//! Three sources are read, never written:
//!
//! - a PGS or VobSub track of a Matroska file, copied by
//!   [`scryer_transcode_link::join::image_track_stage`];
//! - a `.sup` file beside the video, already a PGS stream, copied as is
//!   after its first segment header is checked;
//! - an `.idx` and `.sub` pair beside the video. The `.sub` file is an MPEG
//!   program stream; it is depacketised here, in the host, into the VobSub
//!   record stream (an 8-byte big-endian time in milliseconds, a 4-byte
//!   big-endian length, one complete SPU packet). Times come from the
//!   `.idx` entries of the chosen stream, matched by file position, and
//!   from the packet's PTS where the index has none. The `.idx` header
//!   lines (everything but `timestamp:` lines) are staged beside it.

use std::collections::HashMap;
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};

use crate::disk::{Disk, DiskFile, Open, ScratchDir};
use crate::{AppError, AppResult};

/// The largest staged stream: 512 MiB, the most a generator reads.
pub const MAX_STAGED_IMAGE_BYTES: u64 = 512 * 1024 * 1024;

/// The largest `.idx` file read: 16 MiB.
pub const MAX_IDX_BYTES: u64 = 16 * 1024 * 1024;

/// The largest staged VobSub header: the plugin SDK's own bound.
pub const MAX_VOBSUB_HEADER_BYTES: usize = scryer_transcode_link::join::MAX_VOBSUB_HEADER_BYTES;

/// The most `.idx` timestamp entries kept for one stream.
const MAX_IDX_ENTRIES: usize = 500_000;

/// What reading an embedded track may take from the video: element headers
/// and the track's own blocks count as bytes, other blocks are passed over
/// with a seek. Both bounds are far above any real file and stop only a
/// hostile one.
const EMBEDDED_BUDGET: scryer_transcode_link::join::TextTrackBudget =
    scryer_transcode_link::join::TextTrackBudget {
        bytes: 4 << 30,
        elements: 1 << 30,
    };

/// What reading a `.sub` file may take, headers and passed over packets
/// included: as much as an embedded track may take from its video.
const SUB_LIMITS: DepacketiseLimits = DepacketiseLimits {
    input: EMBEDDED_BUDGET.bytes,
    output: MAX_STAGED_IMAGE_BYTES,
};

/// Staged file names inside the scratch directory. The generator is told
/// the codec, so one stream name serves both.
const STREAM: &str = "track.stream";
const HEADER_VOBSUB: &str = "track.idx";

/// An image subtitle codec the host stages.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageSubtitleCodec {
    Pgs,
    Vobsub,
}

impl ImageSubtitleCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pgs => "pgs",
            Self::Vobsub => "vobsub",
        }
    }
}

/// Where an image subtitle is read from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageSubtitleSource {
    /// Subtitle track number `ordinal` of a Matroska video (counting only
    /// subtitle tracks, from 0). `expected_bytes` is the video's size when
    /// its tracks were catalogued: a video of another size is refused before
    /// it is read, because the ordinal names a track of the catalogued file.
    Embedded {
        video: PathBuf,
        ordinal: usize,
        expected_bytes: Option<u64>,
    },
    /// A `.sup` file.
    Sup { path: PathBuf },
    /// An `.idx` and `.sub` pair, and the VobSub stream index in it.
    IdxSub {
        idx: PathBuf,
        sub: PathBuf,
        stream: u8,
    },
}

/// An image subtitle staged in a private scratch directory.
#[derive(Debug)]
pub struct StagedImageInput {
    /// Removed with everything in it when this is dropped.
    pub dir: ScratchDir,
    pub codec: ImageSubtitleCodec,
    pub stream_path: PathBuf,
    pub stream_bytes: u64,
    /// BLAKE3 of the staged stream.
    pub checksum: String,
    pub header_path: Option<PathBuf>,
    pub header_bytes: Option<u64>,
    /// Pictures staged: blocks, segments' display sets or SPU packets.
    pub packets: u64,
}

/// Stages `source`. Blocking: call it off the async runtime.
pub fn stage_image_input_blocking(source: &ImageSubtitleSource) -> AppResult<StagedImageInput> {
    let disk = Disk::process();
    let dir = disk.scratch_dir_blocking("scry-ocr-").map_err(|error| {
        AppError::Repository(format!(
            "cannot create the subtitle generation scratch directory: {error}"
        ))
    })?;
    match source {
        ImageSubtitleSource::Embedded {
            video,
            ordinal,
            expected_bytes,
        } => stage_embedded(dir, video, *ordinal, *expected_bytes),
        ImageSubtitleSource::Sup { path } => stage_sup(dir, path),
        ImageSubtitleSource::IdxSub { idx, sub, stream } => stage_idx_sub(dir, idx, sub, *stream),
    }
}

fn unreadable(what: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::GenerateInputUnreadable,
        format!("the image subtitle could not be read: {what}"),
    )
}

fn too_large() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::GenerateInputTooLarge,
        format!("the image subtitle is larger than {MAX_STAGED_IMAGE_BYTES} bytes"),
    )
}

fn read_limit(message: &str) -> AppError {
    AppError::validation_refused(crate::SubtitleReason::GenerateReadLimit, message)
}

fn empty() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::GenerateInputEmpty,
        "the image subtitle holds no pictures",
    )
}

fn open_read(path: &Path) -> AppResult<DiskFile> {
    Disk::process()
        .open_blocking(path, Open::read())
        .map_err(unreadable)
}

/// A new file in the scratch directory, written through a hasher.
struct StagedWriter {
    out: BufWriter<DiskFile>,
    hasher: blake3::Hasher,
    written: u64,
}

impl StagedWriter {
    fn create(path: &Path) -> AppResult<Self> {
        let file = Disk::process()
            .open_blocking(path, Open::create_new())
            .map_err(|error| {
                AppError::Repository(format!("cannot create staged subtitle input: {error}"))
            })?;
        Ok(Self {
            out: BufWriter::with_capacity(256 << 10, file),
            hasher: blake3::Hasher::new(),
            written: 0,
        })
    }

    fn finish(mut self) -> AppResult<(u64, String)> {
        self.out.flush().map_err(write_failed)?;
        Ok((self.written, self.hasher.finalize().to_hex().to_string()))
    }
}

impl Write for StagedWriter {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.out.write(buf)?;
        self.hasher.update(&buf[..n]);
        self.written += n as u64;
        Ok(n)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.out.flush()
    }
}

fn write_failed(error: io::Error) -> AppError {
    AppError::Repository(format!("cannot write staged subtitle input: {error}"))
}

fn write_header(dir: &ScratchDir, header: &[u8]) -> AppResult<(PathBuf, u64)> {
    let path = dir.path().join(HEADER_VOBSUB);
    let mut writer = StagedWriter::create(&path)?;
    writer.write_all(header).map_err(write_failed)?;
    let (bytes, _) = writer.finish()?;
    Ok((path, bytes))
}

fn changed_since_scan() -> AppError {
    AppError::validation_refused(
        crate::SubtitleReason::GenerateSourceInvalid,
        "the video is not the file that was last scanned; scan it again, then choose the track",
    )
}

fn stage_embedded(
    dir: ScratchDir,
    video: &Path,
    ordinal: usize,
    expected_bytes: Option<u64>,
) -> AppResult<StagedImageInput> {
    use scryer_transcode_link::join::{ImageCodec, ImageTrackError};
    let file = open_read(video)?;
    // Asked of the open file, so it costs no second look at the path.
    if let Some(expected) = expected_bytes {
        let actual = file.len().map_err(unreadable)?;
        if actual != expected {
            return Err(changed_since_scan());
        }
    }
    let stream_path = dir.path().join(STREAM);
    let mut writer = StagedWriter::create(&stream_path)?;
    let read = scryer_transcode_link::join::image_track_stage(
        file,
        &scryer_transcode_link::join::JoinLimits::default(),
        ordinal,
        MAX_STAGED_IMAGE_BYTES,
        EMBEDDED_BUDGET,
        &mut writer,
    )
    .map_err(|error| match error {
        ImageTrackError::NoSuchTrack | ImageTrackError::NotImageTrack => {
            AppError::validation_refused(
                crate::SubtitleReason::GenerateSourceInvalid,
                "the chosen track is not a PGS or VobSub track of this video",
            )
        }
        ImageTrackError::Unsupported => AppError::validation_refused(
            crate::SubtitleReason::GenerateTrackUnsupported,
            "the image track is stored in a way that is not read",
        ),
        ImageTrackError::Undecodable => unreadable("a stored picture does not decode"),
        ImageTrackError::ReadLimit { .. } | ImageTrackError::ElementLimit { .. } => {
            read_limit("reading the track needs more of the video than generation reads")
        }
        ImageTrackError::OutputLimit { .. } => too_large(),
        ImageTrackError::Write(kind) => write_failed(kind.into()),
        ImageTrackError::Join(error) => unreadable(error),
    })?;
    let (stream_bytes, checksum) = writer.finish()?;
    if read.packets == 0 || stream_bytes == 0 {
        return Err(empty());
    }
    let codec = match read.codec {
        ImageCodec::Pgs => ImageSubtitleCodec::Pgs,
        ImageCodec::Vobsub => ImageSubtitleCodec::Vobsub,
    };
    let (header_path, header_bytes) = match read.header {
        Some(header) => {
            let header = idx_header_lines(&header);
            let (path, bytes) = write_header(&dir, &header)?;
            (Some(path), Some(bytes))
        }
        None => (None, None),
    };
    Ok(StagedImageInput {
        dir,
        codec,
        stream_path,
        stream_bytes,
        checksum,
        header_path,
        header_bytes,
        packets: read.packets,
    })
}

fn stage_sup(dir: ScratchDir, path: &Path) -> AppResult<StagedImageInput> {
    let mut reader = BufReader::with_capacity(256 << 10, open_read(path)?);
    let stream_path = dir.path().join(STREAM);
    let mut writer = StagedWriter::create(&stream_path)?;
    let mut first = [0u8; 13];
    reader
        .read_exact(&mut first)
        .map_err(|_| unreadable("the file is shorter than one segment"))?;
    if &first[..2] != b"PG" {
        return Err(unreadable("the file is not a PGS stream"));
    }
    writer.write_all(&first).map_err(write_failed)?;
    let copied = io::copy(
        &mut reader
            .by_ref()
            .take(MAX_STAGED_IMAGE_BYTES - first.len() as u64 + 1),
        &mut writer,
    )
    .map_err(unreadable)?;
    if copied + first.len() as u64 > MAX_STAGED_IMAGE_BYTES {
        return Err(too_large());
    }
    let (stream_bytes, checksum) = writer.finish()?;
    Ok(StagedImageInput {
        dir,
        codec: ImageSubtitleCodec::Pgs,
        stream_path,
        stream_bytes,
        checksum,
        header_path: None,
        header_bytes: None,
        packets: 0,
    })
}

fn read_idx(idx: &Path) -> AppResult<IdxFile> {
    let mut text = Vec::new();
    open_read(idx)?
        .take(MAX_IDX_BYTES + 1)
        .read_to_end(&mut text)
        .map_err(unreadable)?;
    if text.len() as u64 > MAX_IDX_BYTES {
        return Err(unreadable("the .idx file is too large"));
    }
    Ok(parse_idx(&text))
}

/// The VobSub streams an `.idx` file names: index and language. Blocking.
pub fn idx_streams_blocking(idx: &Path) -> AppResult<Vec<(u8, Option<String>)>> {
    Ok(read_idx(idx)?
        .streams
        .into_iter()
        .map(|stream| (stream.index, stream.language))
        .collect())
}

fn stage_idx_sub(
    dir: ScratchDir,
    idx: &Path,
    sub: &Path,
    stream: u8,
) -> AppResult<StagedImageInput> {
    let index = read_idx(idx)?;
    let times = index
        .streams
        .iter()
        .find(|entry| entry.index == stream)
        .map(|entry| &entry.times);
    let stream_path = dir.path().join(STREAM);
    let mut writer = StagedWriter::create(&stream_path)?;
    let packets = depacketise_sub(
        BufReader::with_capacity(256 << 10, open_read(sub)?),
        stream,
        times,
        SUB_LIMITS,
        &mut writer,
    )
    .map_err(|error| match error {
        DepacketiseError::InputLimit => read_limit("the .sub file is larger than generation reads"),
        DepacketiseError::OutputLimit => too_large(),
        DepacketiseError::Read(error) => unreadable(error),
        DepacketiseError::Write(error) => write_failed(error),
    })?;
    let (stream_bytes, checksum) = writer.finish()?;
    if packets == 0 {
        return Err(empty());
    }
    let (header_path, header_bytes) = write_header(&dir, &index.header)?;
    Ok(StagedImageInput {
        dir,
        codec: ImageSubtitleCodec::Vobsub,
        stream_path,
        stream_bytes,
        checksum,
        header_path: Some(header_path),
        header_bytes: Some(header_bytes),
        packets,
    })
}

/// The lines of an `.idx` text other than `timestamp:` lines, cut to
/// [`MAX_VOBSUB_HEADER_BYTES`] at a line end.
pub fn idx_header_lines(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    for line in text.split_inclusive(|b| *b == b'\n') {
        let trimmed = line.trim_ascii_start();
        if trimmed.len() >= 10 && trimmed[..10].eq_ignore_ascii_case(b"timestamp:") {
            continue;
        }
        if out.len() + line.len() > MAX_VOBSUB_HEADER_BYTES {
            break;
        }
        out.extend_from_slice(line);
    }
    out
}

/// One stream of an `.idx` file.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct IdxStream {
    pub index: u8,
    pub language: Option<String>,
    /// Start time in milliseconds of the subtitle whose first pack is at
    /// each file position, with the stream's `delay:` lines applied.
    pub times: HashMap<u64, u64>,
}

/// An `.idx` file as staging reads it.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct IdxFile {
    pub header: Vec<u8>,
    pub streams: Vec<IdxStream>,
}

/// Reads an `.idx` file: the header lines, and per `id:` line the stream's
/// `timestamp:`/`filepos:` entries.
pub fn parse_idx(text: &[u8]) -> IdxFile {
    let header = idx_header_lines(text);
    let text = String::from_utf8_lossy(text);
    let mut streams: Vec<IdxStream> = Vec::new();
    let mut delay: i64 = 0;
    let mut entries = 0usize;
    for line in text.lines() {
        let line = line.trim();
        let lower = line.to_ascii_lowercase();
        if let Some(rest) = lower.strip_prefix("id:") {
            // "id: en, index: 0"
            let language = rest
                .split(',')
                .next()
                .map(str::trim)
                .filter(|language| !language.is_empty() && *language != "--")
                .map(str::to_string);
            let index = rest
                .split("index:")
                .nth(1)
                .and_then(|value| value.trim().parse::<u8>().ok())
                .unwrap_or(u8::try_from(streams.len()).unwrap_or(u8::MAX));
            streams.push(IdxStream {
                index,
                language,
                times: HashMap::new(),
            });
            delay = 0;
        } else if let Some(rest) = lower.strip_prefix("delay:") {
            if let Some(ms) = parse_idx_time(rest.trim()) {
                delay = delay.saturating_add(ms);
            }
        } else if let Some(rest) = lower.strip_prefix("timestamp:") {
            let Some(stream) = streams.last_mut() else {
                continue;
            };
            if entries >= MAX_IDX_ENTRIES {
                continue;
            }
            let mut parts = rest.split(',');
            let time = parts.next().map(str::trim).and_then(parse_idx_time);
            let pos = parts
                .next()
                .and_then(|part| part.trim().strip_prefix("filepos:"))
                .and_then(|value| u64::from_str_radix(value.trim(), 16).ok());
            if let (Some(time), Some(pos)) = (time, pos) {
                let ms = u64::try_from(time.saturating_add(delay).max(0)).unwrap_or(0);
                stream.times.insert(pos, ms);
                entries += 1;
            }
        }
    }
    IdxFile { header, streams }
}

/// `[-]HH:MM:SS:mmm` in milliseconds.
fn parse_idx_time(text: &str) -> Option<i64> {
    let (negative, text) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let mut parts = text.split(':').map(|part| part.trim().parse::<i64>().ok());
    let h = parts.next()??;
    let m = parts.next()??;
    let s = parts.next()??;
    let ms = parts.next()??;
    if parts.next().is_some() {
        return None;
    }
    let total = ((h * 60 + m) * 60 + s) * 1000 + ms;
    Some(if negative { -total } else { total })
}

/// Why a `.sub` file could not be depacketised.
#[derive(Debug)]
pub enum DepacketiseError {
    /// The file goes on past the bytes that may be read.
    InputLimit,
    /// The records would pass the bytes that may be written.
    OutputLimit,
    Read(io::Error),
    Write(io::Error),
}

/// The bytes depacketising one `.sub` file may read and write.
#[derive(Debug, Clone, Copy)]
pub struct DepacketiseLimits {
    /// Every byte read counts, whatever becomes of it.
    pub input: u64,
    pub output: u64,
}

/// A reader that knows its position and never goes past `limit`.
struct Positioned<R> {
    inner: R,
    pos: u64,
    limit: u64,
}

impl<R: Read> Positioned<R> {
    /// Refuses a read of `n` more bytes that would go past the limit.
    fn admit(&self, n: u64) -> Result<(), DepacketiseError> {
        if self.pos.saturating_add(n) > self.limit {
            return Err(DepacketiseError::InputLimit);
        }
        Ok(())
    }

    /// Fills `buf`; `Ok(false)` when the file ends first. A file cut off
    /// part way through a pack ends there: what came before it is kept.
    fn fill(&mut self, buf: &mut [u8]) -> Result<bool, DepacketiseError> {
        self.admit(buf.len() as u64)?;
        let mut got = 0;
        while got < buf.len() {
            match self.inner.read(&mut buf[got..]) {
                Ok(0) => return Ok(false),
                Ok(n) => got += n,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(DepacketiseError::Read(error)),
            }
        }
        self.pos += buf.len() as u64;
        Ok(true)
    }

    /// Passes over `n` bytes; `Ok(false)` when the file ends first.
    fn skip(&mut self, n: u64) -> Result<bool, DepacketiseError> {
        self.admit(n)?;
        let skipped = io::copy(&mut self.inner.by_ref().take(n), &mut io::sink())
            .map_err(DepacketiseError::Read)?;
        self.pos += skipped;
        Ok(skipped == n)
    }
}

/// The SPU packet being assembled.
struct Assembling {
    ms: u64,
    need: usize,
    bytes: Vec<u8>,
}

/// Turns the MPEG program stream of a `.sub` file into VobSub records for
/// subpicture stream `stream` (0 to 31). `times` maps the file position of
/// a subtitle's first pack to its start time; a subtitle without an entry
/// takes its PTS. Reads and writes no more than `limits`. Returns the packets
/// written. A packet cut short by the
/// next one, or by the end of the file, is dropped; a file that ends part
/// way through a pack keeps the packets before it.
pub fn depacketise_sub<R: Read, W: Write>(
    reader: R,
    stream: u8,
    times: Option<&HashMap<u64, u64>>,
    limits: DepacketiseLimits,
    out: &mut W,
) -> Result<u64, DepacketiseError> {
    let mut r = Positioned {
        inner: reader,
        pos: 0,
        limit: limits.input,
    };
    // A DVD carries subpicture streams 0 to 31; no other index names one.
    if stream > 0x1F {
        return Ok(0);
    }
    let substream = 0x20 + stream;
    let mut pack_at = 0u64;
    let mut current: Option<Assembling> = None;
    let mut written = 0u64;
    let mut packets = 0u64;
    let mut code = [0u8; 4];
    loop {
        if !r.fill(&mut code)? {
            break;
        }
        if code[..3] != [0, 0, 1] {
            // Not on a start code: look for the next one a byte later.
            let mut window = [code[1], code[2], code[3]];
            let mut byte = [0u8; 1];
            loop {
                if window == [0, 0, 1] {
                    if !r.fill(&mut byte)? {
                        return finish(packets);
                    }
                    code = [0, 0, 1, byte[0]];
                    break;
                }
                if !r.fill(&mut byte)? {
                    return finish(packets);
                }
                window = [window[1], window[2], byte[0]];
            }
        }
        match code[3] {
            0xBA => {
                pack_at = r.pos - 4;
                // MPEG-1 packs are 8 bytes after the code; MPEG-2 packs are
                // 10, then stuffing.
                let mut head = [0u8; 8];
                if !r.fill(&mut head)? {
                    break;
                }
                if head[0] & 0xC0 == 0x40 {
                    let mut tail = [0u8; 2];
                    if !r.fill(&mut tail)? {
                        break;
                    }
                    if !r.skip(u64::from(tail[1] & 0x07))? {
                        break;
                    }
                }
            }
            0xB9 => {}
            0xBD => {
                let mut len = [0u8; 2];
                if !r.fill(&mut len)? {
                    break;
                }
                let len = usize::from(u16::from_be_bytes(len));
                let mut payload = vec![0u8; len];
                if !r.fill(&mut payload)? {
                    break;
                }
                let Some((pts, data)) = pes_payload(&payload) else {
                    continue;
                };
                let Some((&id, fragment)) = data.split_first() else {
                    continue;
                };
                if id != substream {
                    continue;
                }
                if let Some(pts) = pts {
                    // A new subtitle starts here; one still short is dropped.
                    current = None;
                    if fragment.len() < 2 {
                        continue;
                    }
                    let need = usize::from(u16::from_be_bytes([fragment[0], fragment[1]]));
                    if need < 4 {
                        continue;
                    }
                    let ms = times
                        .and_then(|times| times.get(&pack_at).copied())
                        .unwrap_or(pts / 90);
                    current = Some(Assembling {
                        ms,
                        need,
                        bytes: Vec::with_capacity(need),
                    });
                }
                let Some(packet) = current.as_mut() else {
                    continue;
                };
                let take = fragment.len().min(packet.need - packet.bytes.len());
                packet.bytes.extend_from_slice(&fragment[..take]);
                if packet.bytes.len() == packet.need
                    && let Some(packet) = current.take()
                {
                    let record = 12 + packet.bytes.len() as u64;
                    if written + record > limits.output {
                        return Err(DepacketiseError::OutputLimit);
                    }
                    out.write_all(&packet.ms.to_be_bytes())
                        .and_then(|()| out.write_all(&(packet.need as u32).to_be_bytes()))
                        .and_then(|()| out.write_all(&packet.bytes))
                        .map_err(DepacketiseError::Write)?;
                    written += record;
                    packets += 1;
                }
            }
            0xBB..=0xFF => {
                let mut len = [0u8; 2];
                if !r.fill(&mut len)? {
                    break;
                }
                if !r.skip(u64::from(u16::from_be_bytes(len)))? {
                    break;
                }
            }
            _ => {}
        }
    }
    finish(packets)
}

fn finish(packets: u64) -> Result<u64, DepacketiseError> {
    Ok(packets)
}

/// The PTS (90 kHz) and data of a private stream 1 PES payload, MPEG-2 or
/// MPEG-1 header.
fn pes_payload(payload: &[u8]) -> Option<(Option<u64>, &[u8])> {
    if payload.first()? & 0xC0 == 0x80 {
        // MPEG-2
        let flags = *payload.get(1)?;
        let header_len = usize::from(*payload.get(2)?);
        let data = payload.get(3 + header_len..)?;
        let pts = (flags & 0x80 != 0)
            .then(|| payload.get(3..8).map(read_pts))
            .flatten();
        return Some((pts, data));
    }
    // MPEG-1: stuffing, optional STD buffer, then a PTS/DTS marker.
    let mut at = 0;
    while *payload.get(at)? == 0xFF {
        at += 1;
    }
    if payload[at] & 0xC0 == 0x40 {
        at += 2;
    }
    let marker = *payload.get(at)?;
    match marker >> 4 {
        0x2 => Some((
            Some(read_pts(payload.get(at..at + 5)?)),
            payload.get(at + 5..)?,
        )),
        0x3 => Some((
            Some(read_pts(payload.get(at..at + 5)?)),
            payload.get(at + 10..)?,
        )),
        _ => Some((None, payload.get(at + 1..)?)),
    }
}

fn read_pts(b: &[u8]) -> u64 {
    (u64::from(b[0] & 0x0E) << 29)
        | (u64::from(b[1]) << 22)
        | (u64::from(b[2] & 0xFE) << 14)
        | (u64::from(b[3]) << 7)
        | (u64::from(b[4]) >> 1)
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;

    const UNBOUNDED: DepacketiseLimits = DepacketiseLimits {
        input: u64::MAX,
        output: u64::MAX,
    };

    fn pts_bytes(pts: u64, marker: u8) -> [u8; 5] {
        [
            (marker << 4) | (((pts >> 29) as u8) & 0x0E) | 1,
            (pts >> 22) as u8,
            (((pts >> 14) as u8) & 0xFE) | 1,
            (pts >> 7) as u8,
            ((pts << 1) as u8) | 1,
        ]
    }

    /// One 2048-byte MPEG-2 pack holding one private stream 1 PES packet.
    fn pack(substream: u8, pts: Option<u64>, fragment: &[u8]) -> Vec<u8> {
        let mut out = vec![0, 0, 1, 0xBA, 0x44, 0, 4, 0, 4, 1, 0x01, 0x89, 0xC3, 0xF8];
        let mut pes = vec![0x81];
        match pts {
            Some(pts) => {
                pes.extend_from_slice(&[0x80, 5]);
                pes.extend_from_slice(&pts_bytes(pts, 0x2));
            }
            None => pes.extend_from_slice(&[0x00, 0]),
        }
        pes.push(substream);
        pes.extend_from_slice(fragment);
        out.extend_from_slice(&[0, 0, 1, 0xBD]);
        out.extend_from_slice(&(pes.len() as u16).to_be_bytes());
        out.extend_from_slice(&pes);
        // Padding to the sector size.
        let pad = 2048 - out.len() - 6;
        out.extend_from_slice(&[0, 0, 1, 0xBE]);
        out.extend_from_slice(&(pad as u16).to_be_bytes());
        out.extend(std::iter::repeat_n(0xFF, pad));
        assert_eq!(out.len(), 2048);
        out
    }

    fn spu(len: usize, fill: u8) -> Vec<u8> {
        let mut out = (len as u16).to_be_bytes().to_vec();
        out.extend_from_slice(&[0, 4]);
        out.extend(std::iter::repeat_n(fill, len - 4));
        out
    }

    fn records(bytes: &[u8]) -> Vec<(u64, Vec<u8>)> {
        let mut out = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let ms = u64::from_be_bytes(bytes[at..at + 8].try_into().unwrap());
            let len = u32::from_be_bytes(bytes[at + 8..at + 12].try_into().unwrap()) as usize;
            out.push((ms, bytes[at + 12..at + 12 + len].to_vec()));
            at += 12 + len;
        }
        out
    }

    #[test]
    fn a_split_spu_packet_is_reassembled_and_other_streams_are_skipped() {
        let first = spu(3000, 0xAB);
        let second = spu(40, 0xCD);
        let mut sub = Vec::new();
        sub.extend(pack(0x20, Some(90_000), &first[..1500]));
        sub.extend(pack(0x21, Some(90_000), &spu(20, 0x11)));
        sub.extend(pack(0x20, None, &first[1500..]));
        sub.extend(pack(0x20, Some(450_000), &second));

        let mut out = Vec::new();
        let n = depacketise_sub(&sub[..], 0, None, UNBOUNDED, &mut out).unwrap();
        assert_eq!(n, 2);
        assert_eq!(records(&out), vec![(1_000, first), (5_000, second)]);

        let mut other = Vec::new();
        assert_eq!(
            depacketise_sub(&sub[..], 1, None, UNBOUNDED, &mut other).unwrap(),
            1
        );
    }

    #[test]
    fn idx_times_win_over_pts_by_file_position() {
        let mut sub = Vec::new();
        sub.extend(pack(0x20, Some(90_000), &spu(30, 1)));
        sub.extend(pack(0x20, Some(180_000), &spu(30, 2)));
        let idx = b"# VobSub index file, v7\nsize: 720x480\npalette: 000000, ffffff\n\
id: en, index: 0\ndelay: 00:00:00:500\ntimestamp: 00:01:00:000, filepos: 000000000\n\
timestamp: 00:02:00:000, filepos: 000000800\n";
        let parsed = parse_idx(idx);
        assert_eq!(parsed.streams.len(), 1);
        assert_eq!(parsed.streams[0].language.as_deref(), Some("en"));
        assert!(!String::from_utf8_lossy(&parsed.header).contains("timestamp"));
        assert!(String::from_utf8_lossy(&parsed.header).contains("palette:"));

        let mut out = Vec::new();
        depacketise_sub(
            &sub[..],
            0,
            Some(&parsed.streams[0].times),
            UNBOUNDED,
            &mut out,
        )
        .unwrap();
        let times: Vec<_> = records(&out).into_iter().map(|(ms, _)| ms).collect();
        assert_eq!(times, vec![60_500, 120_500]);
    }

    #[test]
    fn a_packet_cut_short_is_dropped_and_output_is_bounded() {
        let long = spu(3000, 7);
        let mut sub = Vec::new();
        sub.extend(pack(0x20, Some(0), &long[..1500]));
        sub.extend(pack(0x20, Some(90_000), &spu(30, 1)));
        let mut out = Vec::new();
        assert_eq!(
            depacketise_sub(&sub[..], 0, None, UNBOUNDED, &mut out).unwrap(),
            1
        );
        assert_eq!(records(&out)[0].0, 1_000);

        let mut small = Vec::new();
        assert!(matches!(
            depacketise_sub(
                &sub[..],
                0,
                None,
                DepacketiseLimits {
                    output: 41,
                    ..UNBOUNDED
                },
                &mut small
            ),
            Err(DepacketiseError::OutputLimit)
        ));
    }

    /// A file of nothing but packets of other streams writes no record, so
    /// only the bytes read can stop it.
    #[test]
    fn discarded_packets_count_against_the_bytes_that_may_be_read() {
        let sub = pack(0x21, Some(90_000), &spu(30, 1)).repeat(64);
        let limit = 10 * 2048;
        let mut left = &sub[..];
        let mut out = Vec::new();
        assert!(matches!(
            depacketise_sub(
                &mut left,
                0,
                None,
                DepacketiseLimits {
                    input: limit,
                    ..UNBOUNDED
                },
                &mut out
            ),
            Err(DepacketiseError::InputLimit)
        ));
        assert!(out.is_empty());
        assert!((sub.len() - left.len()) as u64 <= limit);

        // Bytes that are no packet at all count the same way.
        let mut garbage = io::repeat(0x47).take(limit * 4);
        assert!(matches!(
            depacketise_sub(
                &mut garbage,
                0,
                None,
                DepacketiseLimits {
                    input: limit,
                    ..UNBOUNDED
                },
                &mut out
            ),
            Err(DepacketiseError::InputLimit)
        ));
        assert!(garbage.limit() >= limit * 3);
    }

    #[test]
    fn a_file_cut_off_anywhere_keeps_the_packets_before_the_cut() {
        let first = spu(40, 0xAA);
        let second = spu(40, 0xBB);
        let mut sub = pack(0x20, Some(90_000), &first);
        let second_at = sub.len();
        sub.extend(pack(0x20, Some(180_000), &second));
        let mut whole = Vec::new();
        assert_eq!(
            depacketise_sub(&sub[..], 0, None, UNBOUNDED, &mut whole).unwrap(),
            2
        );
        let mut last = 0;
        for cut in 0..=sub.len() {
            let mut out = Vec::new();
            let n = depacketise_sub(&sub[..cut], 0, None, UNBOUNDED, &mut out)
                .unwrap_or_else(|error| panic!("cut at {cut}: {error:?}"));
            // Never fewer than a shorter file gave, and always a prefix of
            // what the whole file gives.
            assert!(n >= last, "cut at {cut}");
            assert!(whole.starts_with(&out), "cut at {cut}");
            assert_eq!(records(&out).len() as u64, n, "cut at {cut}");
            if cut >= second_at {
                assert!(n >= 1, "cut at {cut}");
            }
            last = n;
        }
        assert_eq!(last, 2);
    }

    #[test]
    fn a_stream_index_no_dvd_carries_matches_nothing() {
        let sub = pack(0x20, Some(90_000), &spu(40, 0xAA));
        for stream in [32u8, 64, 255] {
            let mut out = Vec::new();
            assert_eq!(
                depacketise_sub(&sub[..], stream, None, UNBOUNDED, &mut out).unwrap(),
                0
            );
            assert!(out.is_empty());
        }
    }

    #[test]
    fn garbage_between_packs_is_skipped() {
        let mut sub = vec![0x47; 100];
        sub.extend(pack(0x20, Some(90_000), &spu(30, 1)));
        let mut out = Vec::new();
        assert_eq!(
            depacketise_sub(&sub[..], 0, None, UNBOUNDED, &mut out).unwrap(),
            1
        );
    }

    #[test]
    fn an_embedded_track_is_read_only_from_the_video_that_was_catalogued() {
        use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack};
        let mut pgs = SynthTrack::subtitles(1, 10);
        pgs.codec_id = "S_HDMV/PGS".into();
        let synth = SynthFile {
            scale: 1_000_000,
            tracks: vec![pgs],
            ..SynthFile::default()
        };
        let segment = [0x80u8, 0, 0];
        let bytes = synth.to_bytes(&[SynthPacket::simple(1, 1_000, true, segment.to_vec())]);
        let fixtures = tempfile::tempdir().unwrap();
        let video = fixtures.path().join("Synthetic Film.mkv");
        std::fs::write(&video, &bytes).unwrap();
        let source = |expected_bytes| ImageSubtitleSource::Embedded {
            video: video.clone(),
            ordinal: 0,
            expected_bytes,
        };

        for expected in [None, Some(bytes.len() as u64)] {
            let staged = stage_image_input_blocking(&source(expected)).unwrap();
            assert_eq!(staged.codec, ImageSubtitleCodec::Pgs);
            assert_eq!(staged.packets, 1);
            let mut want = b"PG".to_vec();
            want.extend_from_slice(&90_000u32.to_be_bytes());
            want.extend_from_slice(&0u32.to_be_bytes());
            want.extend_from_slice(&segment);
            assert_eq!(std::fs::read(&staged.stream_path).unwrap(), want);
        }

        let error = stage_image_input_blocking(&source(Some(bytes.len() as u64 + 1))).unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::GenerateSourceInvalid)
        );
        assert_eq!(std::fs::read(&video).unwrap(), bytes);
    }

    #[test]
    fn staged_inputs_live_in_their_own_scratch_directory() {
        let fixtures = tempfile::tempdir().unwrap();
        let sub = fixtures.path().join("Synthetic Film.sub");
        let idx = fixtures.path().join("Synthetic Film.idx");
        std::fs::write(&sub, pack(0x20, Some(90_000), &spu(30, 1))).unwrap();
        std::fs::write(
            &idx,
            b"size: 720x480\nid: en, index: 0\ntimestamp: 00:00:01:000, filepos: 000000000\n",
        )
        .unwrap();
        let sup = fixtures.path().join("Synthetic Film.sup");
        let mut sup_bytes = b"PG".to_vec();
        sup_bytes.extend_from_slice(&[0; 8]);
        sup_bytes.extend_from_slice(&[0x80, 0, 0]);
        std::fs::write(&sup, &sup_bytes).unwrap();

        let staged = stage_image_input_blocking(&ImageSubtitleSource::IdxSub {
            idx: idx.clone(),
            sub: sub.clone(),
            stream: 0,
        })
        .unwrap();
        let dir = staged.dir.path().to_path_buf();
        assert!(staged.stream_path.starts_with(&dir));
        assert_eq!(staged.codec, ImageSubtitleCodec::Vobsub);
        assert_eq!(staged.packets, 1);
        let header = std::fs::read(staged.header_path.as_ref().unwrap()).unwrap();
        assert_eq!(header, b"size: 720x480\nid: en, index: 0\n");
        drop(staged);
        assert!(!dir.exists());

        let staged =
            stage_image_input_blocking(&ImageSubtitleSource::Sup { path: sup.clone() }).unwrap();
        assert_eq!(std::fs::read(&staged.stream_path).unwrap(), sup_bytes);
        assert_eq!(
            staged.checksum,
            blake3::hash(&sup_bytes).to_hex().to_string()
        );
        drop(staged);

        // The sources are read, never changed.
        assert!(sub.exists() && idx.exists() && sup.exists());
        assert_eq!(std::fs::read(&sup).unwrap(), sup_bytes);

        let not_pgs = fixtures.path().join("Other.sup");
        std::fs::write(&not_pgs, [0u8; 32]).unwrap();
        let error =
            stage_image_input_blocking(&ImageSubtitleSource::Sup { path: not_pgs }).unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::SubtitleReason::parse),
            Some(crate::SubtitleReason::GenerateInputUnreadable)
        );
    }
}
