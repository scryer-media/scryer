//! The packed form of one discovery item's rank components.
//!
//! # Blob
//!
//! `discovery_item_rank_blobs.components` holds one blob per item:
//!
//! ```text
//! blob   = format:u8 payload
//! format = 1  payload is a body
//!          2  payload is one zstd frame whose content is a body
//! body   = count:u8 component{count}
//! component = kind:u8 source:u8 value:f32-le
//! ```
//!
//! `kind` is [`DiscoveryRankComponentKind::code`], `source` is
//! [`DiscoveryRankComponentSource::code`] or 0 for none. Six bytes a
//! component, at most [`MAX_COMPONENTS`] of them.
//!
//! Values are `f32`. They are SMG's diagnostic numbers (scores and lanes on 0
//! to 1, small multipliers, counts in the low millions); `f32` keeps them to
//! about seven significant digits and counts exact up to 16,777,216. The top
//! reason is derived from SMG's `f64` values before they are packed, so the
//! narrower width never changes a decision.
//!
//! The encoder writes format 1 unless the body is at least
//! [`ZSTD_MIN_BODY_BYTES`] long and the zstd frame is smaller. At the sizes
//! SMG sends today (5 to 15 components, 31 to 91 body bytes) a zstd frame's
//! own header and checksum outweigh what it saves, so format 1 is what gets
//! stored; format 2 stays readable for longer lists.
//!
//! Decoding refuses a blob over [`MAX_BLOB_BYTES`] before touching it, and
//! bounds zstd output to [`MAX_BODY_BYTES`].
//!
//! # Run history
//!
//! A later per-run history table reuses the body unchanged. One row per run,
//! keyed by the run id, holds `format payload` where the payload's content is
//! the run's item bodies in item order, each preceded by the item's position
//! in the run as a LEB128 varint. Many bodies in one frame is where zstd pays
//! off, so history rows use format 2. History rows follow the history
//! retention setting and are pruned with it; the live blob table needs no
//! retention of its own because its rows go with their item.

use scryer_application::discovery_rank::{
    DiscoveryRankComponent, DiscoveryRankComponentKind, DiscoveryRankComponentSource,
};
use scryer_infrastructure_sql::compressed_blob::{compress_blob, decompress_blob};

/// The payload is a body.
pub const RANK_BLOB_FORMAT_PACKED: u8 = 1;
/// A body inside one zstd frame.
pub const RANK_BLOB_FORMAT_ZSTD: u8 = 2;

/// Most components one blob holds; the count is one byte.
pub const MAX_COMPONENTS: usize = u8::MAX as usize;
const COMPONENT_BYTES: usize = 6;
/// Largest body a blob can carry.
pub const MAX_BODY_BYTES: usize = 1 + MAX_COMPONENTS * COMPONENT_BYTES;
/// Largest stored blob a read accepts. A zstd frame of an incompressible
/// largest body stays well inside this.
pub const MAX_BLOB_BYTES: usize = 4096;
/// Bodies shorter than this are never compressed.
pub const ZSTD_MIN_BODY_BYTES: usize = 256;
const ZSTD_LEVEL: i32 = 3;

/// Why a stored blob could not be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RankBlobError {
    /// The blob has no bytes.
    Empty,
    /// The blob is larger than [`MAX_BLOB_BYTES`].
    TooLarge,
    /// The format byte is not one this release writes.
    UnknownFormat(u8),
    /// The zstd frame is damaged or decodes past [`MAX_BODY_BYTES`].
    Decompress,
    /// The body is shorter than its count says.
    Truncated,
    /// The body has bytes after its last component.
    TrailingBytes,
    /// zstd refused to compress a body.
    Compress,
}

impl std::fmt::Display for RankBlobError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => formatter.write_str("discovery rank blob is empty"),
            Self::TooLarge => formatter.write_str("discovery rank blob is over its size bound"),
            Self::UnknownFormat(format) => {
                write!(formatter, "discovery rank blob has unknown format {format}")
            }
            Self::Decompress => formatter.write_str("discovery rank blob does not decompress"),
            Self::Truncated => formatter.write_str("discovery rank blob is truncated"),
            Self::TrailingBytes => formatter.write_str("discovery rank blob has trailing bytes"),
            Self::Compress => formatter.write_str("discovery rank blob does not compress"),
        }
    }
}

impl std::error::Error for RankBlobError {}

/// Packs components into a body. Components whose value does not fit a
/// finite `f32` are left out, as are any past [`MAX_COMPONENTS`].
pub fn encode_rank_body(components: &[DiscoveryRankComponent]) -> Vec<u8> {
    let kept = components
        .iter()
        .filter_map(|component| {
            let value = component.value as f32;
            value.is_finite().then_some((component, value))
        })
        .take(MAX_COMPONENTS);
    let mut body = Vec::with_capacity(1 + components.len().min(MAX_COMPONENTS) * COMPONENT_BYTES);
    body.push(0);
    let mut count: u8 = 0;
    for (component, value) in kept {
        body.push(component.kind.code());
        body.push(component.source.map_or(0, DiscoveryRankComponentSource::code));
        body.extend_from_slice(&value.to_le_bytes());
        count = count.saturating_add(1);
    }
    body[0] = count;
    body
}

/// Reads a body written by [`encode_rank_body`].
pub fn decode_rank_body(body: &[u8]) -> Result<Vec<DiscoveryRankComponent>, RankBlobError> {
    let (&count, rest) = body.split_first().ok_or(RankBlobError::Truncated)?;
    let needed = usize::from(count) * COMPONENT_BYTES;
    if rest.len() < needed {
        return Err(RankBlobError::Truncated);
    }
    if rest.len() > needed {
        return Err(RankBlobError::TrailingBytes);
    }
    rest.chunks_exact(COMPONENT_BYTES)
        .map(|chunk| {
            let [kind, source, a, b, c, d] =
                <[u8; COMPONENT_BYTES]>::try_from(chunk).map_err(|_| RankBlobError::Truncated)?;
            Ok(DiscoveryRankComponent {
                kind: DiscoveryRankComponentKind::from_code(kind),
                source: DiscoveryRankComponentSource::from_code(source),
                value: f64::from(f32::from_le_bytes([a, b, c, d])),
            })
        })
        .collect()
}

/// The stored blob for an item's components, or `None` when there is
/// nothing to store.
pub fn encode_rank_blob(
    components: &[DiscoveryRankComponent],
) -> Result<Option<Vec<u8>>, RankBlobError> {
    let body = encode_rank_body(components);
    if body.first().copied().unwrap_or(0) == 0 {
        return Ok(None);
    }
    if body.len() >= ZSTD_MIN_BODY_BYTES {
        let frame = compress_blob(&body, ZSTD_LEVEL).map_err(|_| RankBlobError::Compress)?;
        if frame.len() < body.len() {
            let mut blob = Vec::with_capacity(1 + frame.len());
            blob.push(RANK_BLOB_FORMAT_ZSTD);
            blob.extend_from_slice(&frame);
            return Ok(Some(blob));
        }
    }
    let mut blob = Vec::with_capacity(1 + body.len());
    blob.push(RANK_BLOB_FORMAT_PACKED);
    blob.extend_from_slice(&body);
    Ok(Some(blob))
}

/// Reads a stored blob.
pub fn decode_rank_blob(blob: &[u8]) -> Result<Vec<DiscoveryRankComponent>, RankBlobError> {
    if blob.len() > MAX_BLOB_BYTES {
        return Err(RankBlobError::TooLarge);
    }
    let (&format, payload) = blob.split_first().ok_or(RankBlobError::Empty)?;
    match format {
        RANK_BLOB_FORMAT_PACKED => decode_rank_body(payload),
        RANK_BLOB_FORMAT_ZSTD => {
            let body = decompress_blob(payload, MAX_BODY_BYTES)
                .map_err(|_| RankBlobError::Decompress)?;
            decode_rank_body(&body)
        }
        other => Err(RankBlobError::UnknownFormat(other)),
    }
}

/// The components a read produced, or none when the stored blob could not be
/// read. One damaged item never fails the query that asked for it; it is
/// reported through a throttled warning naming the kind and the item, never
/// the payload.
pub fn components_or_none(
    item_id: &str,
    read: Result<Vec<DiscoveryRankComponent>, RankBlobError>,
) -> Vec<DiscoveryRankComponent> {
    match read {
        Ok(components) => components,
        Err(error) => {
            if let Some(suppressed) = UNREADABLE_BLOB_WARNING.admit(std::time::Instant::now()) {
                tracing::warn!(
                    item_id,
                    kind = ?error,
                    suppressed,
                    "discovery rank components could not be read; the item reads as having none"
                );
            }
            Vec::new()
        }
    }
}

/// Shortest gap between two unreadable-blob warnings.
const UNREADABLE_BLOB_WARNING_INTERVAL: std::time::Duration = std::time::Duration::from_secs(60);

static UNREADABLE_BLOB_WARNING: WarningThrottle =
    WarningThrottle::new(UNREADABLE_BLOB_WARNING_INTERVAL);

/// Lets one warning through per interval and counts the ones it held back.
/// Fixed size: two counters, whatever the number of warnings.
pub(crate) struct WarningThrottle {
    interval: std::time::Duration,
    origin: std::sync::OnceLock<std::time::Instant>,
    /// Milliseconds after `origin` of the last warning let through, plus one;
    /// zero before the first.
    last_admitted: std::sync::atomic::AtomicU64,
    suppressed: std::sync::atomic::AtomicU64,
}

impl WarningThrottle {
    pub(crate) const fn new(interval: std::time::Duration) -> Self {
        Self {
            interval,
            origin: std::sync::OnceLock::new(),
            last_admitted: std::sync::atomic::AtomicU64::new(0),
            suppressed: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// `Some(held back since the last one)` when a warning at `now` should be
    /// written, `None` when it falls inside the interval.
    pub(crate) fn admit(&self, now: std::time::Instant) -> Option<u64> {
        use std::sync::atomic::Ordering;
        let origin = *self.origin.get_or_init(|| now);
        let stamp = u64::try_from(now.saturating_duration_since(origin).as_millis())
            .unwrap_or(u64::MAX)
            .saturating_add(1);
        let interval = u64::try_from(self.interval.as_millis()).unwrap_or(u64::MAX);
        let last = self.last_admitted.load(Ordering::Relaxed);
        let due = last == 0 || stamp.saturating_sub(last) >= interval;
        if due
            && self
                .last_admitted
                .compare_exchange(last, stamp, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok()
        {
            return Some(self.suppressed.swap(0, Ordering::Relaxed));
        }
        self.suppressed.fetch_add(1, Ordering::Relaxed);
        None
    }
}

#[cfg(test)]
#[path = "rank_blob_tests.rs"]
mod tests;
