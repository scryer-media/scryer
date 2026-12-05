//! Length-prefixed binary frames between the server and an image worker.
//!
//! A frame is `MAGIC | kind: u8 | header_len: u32 LE | header | blob_count: u8
//! | blob_count × len: u64 LE | blobs`. The header is a small JSON document;
//! blobs carry image bytes without any encoding. Every length is checked
//! against the reader's limits before anything is allocated for it, so a
//! misbehaving peer cannot make the reader buffer more than the limits allow.

use std::io::{self, Read, Write};
use tokio::io::{AsyncRead, AsyncReadExt};

pub(crate) const MAGIC: [u8; 4] = *b"SIW1";
const FIXED_PREFIX: usize = MAGIC.len() + 1 + 4;
/// Largest JSON header either side accepts.
pub(crate) const MAX_HEADER_BYTES: usize = 64 * 1024;
/// Most blobs one frame may carry.
pub(crate) const MAX_BLOBS: usize = 8;
/// Largest total of input blobs the worker accepts in one job.
pub const MAX_INPUT_BYTES: u64 = 24 * 1024 * 1024;
/// Largest total of output blobs the server accepts in one result.
pub const MAX_OUTPUT_BYTES: u64 = 64 * 1024 * 1024;
/// Largest single read buffered ahead of the bytes actually arriving.
const READ_CHUNK: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug)]
pub(crate) struct FrameLimits {
    pub max_blob_total: u64,
}

impl FrameLimits {
    /// What the worker accepts from the server.
    pub(crate) const INBOUND_JOB: Self = Self {
        max_blob_total: MAX_INPUT_BYTES,
    };
    /// What the server accepts from the worker.
    pub(crate) const OUTBOUND_RESULT: Self = Self {
        max_blob_total: MAX_OUTPUT_BYTES,
    };
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Frame {
    pub kind: u8,
    pub header: Vec<u8>,
    pub blobs: Vec<Vec<u8>>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FrameError {
    /// The stream ended part way through a frame.
    Truncated,
    BadMagic,
    HeaderTooLarge(usize),
    TooManyBlobs(usize),
    BlobsTooLarge(u64),
    Io(io::ErrorKind),
}

impl std::fmt::Display for FrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Truncated => f.write_str("frame truncated"),
            Self::BadMagic => f.write_str("frame magic mismatch"),
            Self::HeaderTooLarge(len) => write!(f, "frame header of {len} bytes exceeds the limit"),
            Self::TooManyBlobs(count) => write!(f, "frame carries {count} blobs"),
            Self::BlobsTooLarge(len) => write!(f, "frame blobs of {len} bytes exceed the limit"),
            Self::Io(kind) => write!(f, "frame read failed: {kind}"),
        }
    }
}

fn io_error(error: io::Error) -> FrameError {
    if error.kind() == io::ErrorKind::UnexpectedEof {
        FrameError::Truncated
    } else {
        FrameError::Io(error.kind())
    }
}

/// The bytes that precede the blobs: everything but the blob contents.
pub(crate) fn encode_prefix(kind: u8, header: &[u8], blob_lens: &[u64]) -> Vec<u8> {
    debug_assert!(header.len() <= MAX_HEADER_BYTES && blob_lens.len() <= MAX_BLOBS);
    let mut out = Vec::with_capacity(FIXED_PREFIX + header.len() + 1 + blob_lens.len() * 8);
    out.extend_from_slice(&MAGIC);
    out.push(kind);
    out.extend_from_slice(&(header.len() as u32).to_le_bytes());
    out.extend_from_slice(header);
    out.push(blob_lens.len() as u8);
    for len in blob_lens {
        out.extend_from_slice(&len.to_le_bytes());
    }
    out
}

/// Write a whole frame to a blocking writer and flush it.
pub(crate) fn write_frame_sync<W: Write>(
    writer: &mut W,
    kind: u8,
    header: &[u8],
    blobs: &[&[u8]],
) -> io::Result<()> {
    let lens: Vec<u64> = blobs.iter().map(|blob| blob.len() as u64).collect();
    writer.write_all(&encode_prefix(kind, header, &lens))?;
    for blob in blobs {
        writer.write_all(blob)?;
    }
    writer.flush()
}

struct Shape {
    kind: u8,
    header_len: usize,
}

fn parse_fixed(fixed: &[u8; FIXED_PREFIX]) -> Result<Shape, FrameError> {
    if fixed[..MAGIC.len()] != MAGIC {
        return Err(FrameError::BadMagic);
    }
    let kind = fixed[MAGIC.len()];
    let header_len = u32::from_le_bytes(fixed[MAGIC.len() + 1..].try_into().expect("four bytes"));
    let header_len = header_len as usize;
    if header_len > MAX_HEADER_BYTES {
        return Err(FrameError::HeaderTooLarge(header_len));
    }
    Ok(Shape { kind, header_len })
}

fn check_count(count: u8) -> Result<usize, FrameError> {
    let count = usize::from(count);
    if count > MAX_BLOBS {
        return Err(FrameError::TooManyBlobs(count));
    }
    Ok(count)
}

fn check_lens(raw: &[u8], limits: FrameLimits) -> Result<Vec<u64>, FrameError> {
    let lens: Vec<u64> = raw
        .chunks_exact(8)
        .map(|chunk| u64::from_le_bytes(chunk.try_into().expect("eight bytes")))
        .collect();
    let total = lens
        .iter()
        .try_fold(0u64, |sum, len| sum.checked_add(*len))
        .unwrap_or(u64::MAX);
    if total > limits.max_blob_total {
        return Err(FrameError::BlobsTooLarge(total));
    }
    Ok(lens)
}

/// Read one frame from a blocking reader. `Ok(None)` is a clean end of
/// stream before the first byte of a frame.
pub(crate) fn read_frame_sync<R: Read>(
    reader: &mut R,
    limits: FrameLimits,
) -> Result<Option<Frame>, FrameError> {
    let mut fixed = [0u8; FIXED_PREFIX];
    let mut filled = 0;
    while filled < fixed.len() {
        match reader.read(&mut fixed[filled..]) {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err(FrameError::Truncated),
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(io_error(error)),
        }
    }
    let shape = parse_fixed(&fixed)?;
    let mut header = vec![0u8; shape.header_len];
    reader.read_exact(&mut header).map_err(io_error)?;
    let mut count = [0u8; 1];
    reader.read_exact(&mut count).map_err(io_error)?;
    let count = check_count(count[0])?;
    let mut raw = vec![0u8; count * 8];
    reader.read_exact(&mut raw).map_err(io_error)?;
    let lens = check_lens(&raw, limits)?;
    let mut blobs = Vec::with_capacity(lens.len());
    for len in lens {
        let mut blob = Vec::with_capacity(len.min(READ_CHUNK) as usize);
        reader
            .by_ref()
            .take(len)
            .read_to_end(&mut blob)
            .map_err(io_error)?;
        if blob.len() as u64 != len {
            return Err(FrameError::Truncated);
        }
        blobs.push(blob);
    }
    Ok(Some(Frame {
        kind: shape.kind,
        header,
        blobs,
    }))
}

/// Read one frame from an async reader. `Ok(None)` is a clean end of stream
/// before the first byte of a frame.
pub(crate) async fn read_frame_async<R: AsyncRead + Unpin>(
    reader: &mut R,
    limits: FrameLimits,
) -> Result<Option<Frame>, FrameError> {
    let mut fixed = [0u8; FIXED_PREFIX];
    let mut filled = 0;
    while filled < fixed.len() {
        match reader.read(&mut fixed[filled..]).await {
            Ok(0) if filled == 0 => return Ok(None),
            Ok(0) => return Err(FrameError::Truncated),
            Ok(read) => filled += read,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(io_error(error)),
        }
    }
    let shape = parse_fixed(&fixed)?;
    let mut header = vec![0u8; shape.header_len];
    reader.read_exact(&mut header).await.map_err(io_error)?;
    let count = check_count(reader.read_u8().await.map_err(io_error)?)?;
    let mut raw = vec![0u8; count * 8];
    reader.read_exact(&mut raw).await.map_err(io_error)?;
    let lens = check_lens(&raw, limits)?;
    let mut blobs = Vec::with_capacity(lens.len());
    for len in lens {
        let mut blob = Vec::with_capacity(len.min(READ_CHUNK) as usize);
        (&mut *reader)
            .take(len)
            .read_to_end(&mut blob)
            .await
            .map_err(io_error)?;
        if blob.len() as u64 != len {
            return Err(FrameError::Truncated);
        }
        blobs.push(blob);
    }
    Ok(Some(Frame {
        kind: shape.kind,
        header,
        blobs,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOMY: FrameLimits = FrameLimits {
        max_blob_total: 1024,
    };

    fn encoded(kind: u8, header: &[u8], blobs: &[&[u8]]) -> Vec<u8> {
        let mut out = Vec::new();
        write_frame_sync(&mut out, kind, header, blobs).unwrap();
        out
    }

    #[test]
    fn round_trips_header_and_blobs_through_both_readers() {
        let bytes = encoded(7, br#"{"a":1}"#, &[b"first", b"", b"third"]);
        let expected = Frame {
            kind: 7,
            header: br#"{"a":1}"#.to_vec(),
            blobs: vec![b"first".to_vec(), Vec::new(), b"third".to_vec()],
        };
        let mut sync_reader = bytes.as_slice();
        assert_eq!(
            read_frame_sync(&mut sync_reader, ROOMY).unwrap(),
            Some(expected)
        );
        assert_eq!(read_frame_sync(&mut sync_reader, ROOMY).unwrap(), None);

        let runtime = tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap();
        let mut async_reader = bytes.as_slice();
        let frame = runtime
            .block_on(read_frame_async(&mut async_reader, ROOMY))
            .unwrap()
            .unwrap();
        assert_eq!(frame.kind, 7);
        assert_eq!(frame.blobs.len(), 3);
        assert_eq!(
            runtime
                .block_on(read_frame_async(&mut async_reader, ROOMY))
                .unwrap(),
            None
        );
    }

    #[test]
    fn reads_consecutive_frames() {
        let mut bytes = encoded(1, b"{}", &[]);
        bytes.extend(encoded(2, b"[]", &[b"x"]));
        let mut reader = bytes.as_slice();
        assert_eq!(
            read_frame_sync(&mut reader, ROOMY).unwrap().unwrap().kind,
            1
        );
        assert_eq!(
            read_frame_sync(&mut reader, ROOMY).unwrap().unwrap().kind,
            2
        );
        assert_eq!(read_frame_sync(&mut reader, ROOMY).unwrap(), None);
    }

    #[test]
    fn rejects_bad_magic() {
        let mut bytes = encoded(1, b"{}", &[]);
        bytes[0] = b'X';
        assert_eq!(
            read_frame_sync(&mut bytes.as_slice(), ROOMY),
            Err(FrameError::BadMagic)
        );
    }

    #[test]
    fn rejects_truncation_at_every_point_after_the_first_byte() {
        let bytes = encoded(3, b"{}", &[b"payload"]);
        for cut in 1..bytes.len() {
            assert_eq!(
                read_frame_sync(&mut &bytes[..cut], ROOMY),
                Err(FrameError::Truncated),
                "cut at {cut}"
            );
        }
    }

    #[test]
    fn rejects_oversized_header_before_reading_it() {
        let mut bytes = MAGIC.to_vec();
        bytes.push(1);
        bytes.extend_from_slice(&((MAX_HEADER_BYTES as u32) + 1).to_le_bytes());
        assert_eq!(
            read_frame_sync(&mut bytes.as_slice(), ROOMY),
            Err(FrameError::HeaderTooLarge(MAX_HEADER_BYTES + 1))
        );
    }

    #[test]
    fn rejects_too_many_blobs() {
        let mut bytes = encode_prefix(1, b"{}", &[]);
        *bytes.last_mut().unwrap() = (MAX_BLOBS + 1) as u8;
        assert_eq!(
            read_frame_sync(&mut bytes.as_slice(), ROOMY),
            Err(FrameError::TooManyBlobs(MAX_BLOBS + 1))
        );
    }

    #[test]
    fn rejects_blob_lengths_over_the_limit_without_allocating_them() {
        let bytes = encode_prefix(1, b"{}", &[600, 600]);
        assert_eq!(
            read_frame_sync(&mut bytes.as_slice(), ROOMY),
            Err(FrameError::BlobsTooLarge(1200))
        );
        let huge = encode_prefix(1, b"{}", &[u64::MAX, 2]);
        assert_eq!(
            read_frame_sync(&mut huge.as_slice(), ROOMY),
            Err(FrameError::BlobsTooLarge(u64::MAX))
        );
    }

    #[test]
    fn production_limits_bound_inputs_and_outputs() {
        let within = encode_prefix(1, b"{}", &[MAX_INPUT_BYTES + 1]);
        assert_eq!(
            read_frame_sync(&mut within.as_slice(), FrameLimits::INBOUND_JOB),
            Err(FrameError::BlobsTooLarge(MAX_INPUT_BYTES + 1))
        );
        let outbound = encode_prefix(1, b"{}", &[MAX_OUTPUT_BYTES + 1]);
        assert_eq!(
            read_frame_sync(&mut outbound.as_slice(), FrameLimits::OUTBOUND_RESULT),
            Err(FrameError::BlobsTooLarge(MAX_OUTPUT_BYTES + 1))
        );
    }
}
