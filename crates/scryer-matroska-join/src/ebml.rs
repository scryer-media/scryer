//! EBML primitives: element ids, variable-size integers, bounded slice
//! parsing and element writing.
//!
//! Every parse returns `None` on malformed or short input instead of
//! panicking; callers map that to a typed refusal.

/// Element ids the join reads or writes, and those the synthetic inputs
/// write; the latter are unused in a build without them.
#[cfg_attr(not(any(test, feature = "test-support")), allow(dead_code))]
pub(crate) mod id {
    pub const EBML: u32 = 0x1A45_DFA3;
    pub const EBML_VERSION: u32 = 0x4286;
    pub const EBML_READ_VERSION: u32 = 0x42F7;
    pub const EBML_MAX_ID_LENGTH: u32 = 0x42F2;
    pub const EBML_MAX_SIZE_LENGTH: u32 = 0x42F3;
    pub const DOC_TYPE: u32 = 0x4282;
    pub const DOC_TYPE_VERSION: u32 = 0x4287;
    pub const DOC_TYPE_READ_VERSION: u32 = 0x4285;

    pub const SEGMENT: u32 = 0x1853_8067;
    pub const SEEK_HEAD: u32 = 0x114D_9B74;
    pub const SEEK: u32 = 0x4DBB;
    pub const SEEK_ID: u32 = 0x53AB;
    pub const SEEK_POSITION: u32 = 0x53AC;
    pub const INFO: u32 = 0x1549_A966;
    pub const TIMESTAMP_SCALE: u32 = 0x2A_D7B1;
    pub const DURATION: u32 = 0x4489;
    pub const TITLE: u32 = 0x7BA9;
    pub const MUXING_APP: u32 = 0x4D80;
    pub const WRITING_APP: u32 = 0x5741;
    pub const TRACKS: u32 = 0x1654_AE6B;
    pub const TRACK_ENTRY: u32 = 0xAE;
    pub const TRACK_NUMBER: u32 = 0xD7;
    pub const TRACK_UID: u32 = 0x73C5;
    pub const TRACK_TYPE: u32 = 0x83;
    pub const FLAG_DEFAULT: u32 = 0x88;
    pub const FLAG_FORCED: u32 = 0x55AA;
    pub const NAME: u32 = 0x536E;
    pub const LANGUAGE: u32 = 0x22_B59C;
    pub const CODEC_ID: u32 = 0x86;
    pub const CODEC_PRIVATE: u32 = 0x63A2;
    pub const CODEC_DELAY: u32 = 0x56AA;
    pub const SEEK_PRE_ROLL: u32 = 0x56BB;
    pub const DEFAULT_DURATION: u32 = 0x23_E383;
    pub const CONTENT_ENCODINGS: u32 = 0x6D80;
    pub const CONTENT_ENCODING: u32 = 0x6240;
    pub const CONTENT_ENCODING_SCOPE: u32 = 0x5032;
    pub const CONTENT_ENCODING_TYPE: u32 = 0x5033;
    pub const CONTENT_COMPRESSION: u32 = 0x5034;
    pub const CONTENT_COMP_ALGO: u32 = 0x4254;
    pub const CONTENT_COMP_SETTINGS: u32 = 0x4255;
    pub const VIDEO: u32 = 0xE0;
    pub const PIXEL_WIDTH: u32 = 0xB0;
    pub const PIXEL_HEIGHT: u32 = 0xBA;
    pub const PROJECTION: u32 = 0x7670;
    pub const PROJECTION_TYPE: u32 = 0x7671;
    pub const PROJECTION_PRIVATE: u32 = 0x7672;
    pub const PROJECTION_POSE_YAW: u32 = 0x7673;
    pub const PROJECTION_POSE_PITCH: u32 = 0x7674;
    pub const PROJECTION_POSE_ROLL: u32 = 0x7675;
    pub const BLOCK_ADDITION_MAPPING: u32 = 0x41E4;
    pub const BLOCK_ADD_ID_NAME: u32 = 0x41A4;
    pub const BLOCK_ADD_ID_TYPE: u32 = 0x41E7;
    pub const BLOCK_ADD_ID_EXTRA_DATA: u32 = 0x41ED;
    pub const AUDIO: u32 = 0xE1;
    pub const SAMPLING_FREQUENCY: u32 = 0xB5;
    pub const CHANNELS: u32 = 0x9F;
    pub const CLUSTER: u32 = 0x1F43_B675;
    pub const CLUSTER_TIMESTAMP: u32 = 0xE7;
    pub const SIMPLE_BLOCK: u32 = 0xA3;
    pub const BLOCK_GROUP: u32 = 0xA0;
    pub const BLOCK: u32 = 0xA1;
    pub const BLOCK_DURATION: u32 = 0x9B;
    pub const REFERENCE_BLOCK: u32 = 0xFB;
    pub const CUES: u32 = 0x1C53_BB6B;
    pub const CUE_POINT: u32 = 0xBB;
    pub const CUE_TIME: u32 = 0xB3;
    pub const CUE_TRACK_POSITIONS: u32 = 0xB7;
    pub const CUE_TRACK: u32 = 0xF7;
    pub const CUE_CLUSTER_POSITION: u32 = 0xF1;
    pub const CUE_RELATIVE_POSITION: u32 = 0xF0;
    pub const CUE_DURATION: u32 = 0xB2;
    pub const CHAPTERS: u32 = 0x1043_A770;
    pub const EDITION_ENTRY: u32 = 0x45B9;
    pub const CHAPTER_ATOM: u32 = 0xB6;
    pub const CHAPTER_UID: u32 = 0x73C4;
    pub const CHAPTER_TIME_START: u32 = 0x91;
    pub const CHAPTER_DISPLAY: u32 = 0x80;
    pub const CHAP_STRING: u32 = 0x85;
    pub const LANGUAGE_BCP47: u32 = 0x22_B59D;
    pub const TAGS: u32 = 0x1254_C367;
    pub const TAG: u32 = 0x7373;
    pub const TARGETS: u32 = 0x63C0;
    pub const TARGET_TYPE_VALUE: u32 = 0x68CA;
    pub const TAG_TRACK_UID: u32 = 0x63C5;
    pub const SIMPLE_TAG: u32 = 0x67C8;
    pub const TAG_NAME: u32 = 0x45A3;
    pub const TAG_STRING: u32 = 0x4487;
    pub const ATTACHMENTS: u32 = 0x1941_A469;
    pub const ATTACHED_FILE: u32 = 0x61A7;
    pub const FILE_NAME: u32 = 0x466E;
    pub const FILE_MEDIA_TYPE: u32 = 0x4660;
    pub const FILE_DATA: u32 = 0x465C;
    pub const FILE_UID: u32 = 0x46AE;
    pub const VOID: u32 = 0xEC;
    pub const CRC32: u32 = 0xBF;
}

/// A size field with every value bit set: the element's size is unknown.
pub(crate) const UNKNOWN_SIZE: u64 = u64::MAX;

/// The largest size an 8-byte size field can carry (all ones is reserved).
#[cfg(test)]
pub(crate) const MAX_SIZE: u64 = (1 << 56) - 2;

/// Length in bytes of a vint from its first byte, 1..=8; `None` for 0x00.
pub(crate) fn vint_len(first: u8) -> Option<usize> {
    if first == 0 {
        None
    } else {
        Some(first.leading_zeros() as usize + 1)
    }
}

/// Whether `id` names a level-1 (Segment child) element. Seeing one ends an
/// unknown-size cluster.
pub(crate) fn is_level1(id: u32) -> bool {
    matches!(
        id,
        id::SEEK_HEAD
            | id::INFO
            | id::TRACKS
            | id::CLUSTER
            | id::CUES
            | id::CHAPTERS
            | id::TAGS
            | id::ATTACHMENTS
    )
}

/// An element id from the start of `b`: (id, length). Ids are 1 to 4 bytes.
pub(crate) fn parse_id(b: &[u8]) -> Option<(u32, usize)> {
    let len = vint_len(*b.first()?)?;
    if len > 4 || len > b.len() {
        return None;
    }
    let mut v = 0u32;
    for &x in &b[..len] {
        v = (v << 8) | u32::from(x);
    }
    Some((v, len))
}

/// A size vint from the start of `b`: (value, length). All value bits set
/// reads as [`UNKNOWN_SIZE`].
pub(crate) fn parse_size(b: &[u8]) -> Option<(u64, usize)> {
    let len = vint_len(*b.first()?)?;
    if len > 8 || len > b.len() {
        return None;
    }
    Some((size_value(&b[..len]), len))
}

/// The value of a complete size vint whose length is `b.len()` (1..=8).
pub(crate) fn size_value(b: &[u8]) -> u64 {
    let len = b.len();
    let marker_mask: u64 = if len >= 8 { 0 } else { 0xFF >> len };
    let mut v = u64::from(b[0]) & marker_mask;
    for &x in &b[1..] {
        v = (v << 8) | u64::from(x);
    }
    let all_ones = (1u64 << (7 * len)) - 1;
    if v == all_ones { UNKNOWN_SIZE } else { v }
}

/// A big-endian unsigned integer payload of 0 to 8 bytes.
pub(crate) fn parse_uint(b: &[u8]) -> Option<u64> {
    if b.len() > 8 {
        return None;
    }
    Some(b.iter().fold(0u64, |v, &x| (v << 8) | u64::from(x)))
}

/// A big-endian float payload of 0, 4 or 8 bytes.
pub(crate) fn parse_float(b: &[u8]) -> Option<f64> {
    match b.len() {
        0 => Some(0.0),
        4 => Some(f64::from(f32::from_be_bytes(b.try_into().ok()?))),
        8 => Some(f64::from_be_bytes(b.try_into().ok()?)),
        _ => None,
    }
}

/// The direct children of a master element held in memory. Yields
/// `Err(())` once, on the first child that is malformed, overruns its
/// parent or has an unknown size, then stops.
pub(crate) struct Children<'a> {
    rest: &'a [u8],
    failed: bool,
}

pub(crate) fn children(b: &[u8]) -> Children<'_> {
    Children {
        rest: b,
        failed: false,
    }
}

impl<'a> Iterator for Children<'a> {
    type Item = Result<(u32, &'a [u8]), ()>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.rest.is_empty() || self.failed {
            return None;
        }
        let parsed = (|| {
            let (eid, il) = parse_id(self.rest)?;
            let (size, sl) = parse_size(&self.rest[il..])?;
            if size == UNKNOWN_SIZE {
                return None;
            }
            let start = il + sl;
            let end = start.checked_add(usize::try_from(size).ok()?)?;
            let payload = self.rest.get(start..end)?;
            Some((eid, payload, end))
        })();
        match parsed {
            Some((eid, payload, end)) => {
                self.rest = &self.rest[end..];
                Some(Ok((eid, payload)))
            }
            None => {
                self.failed = true;
                Some(Err(()))
            }
        }
    }
}

/// The first direct child with `want`, or `Err(())` when the parent is
/// malformed before it is found.
pub(crate) fn child(b: &[u8], want: u32) -> Result<Option<&[u8]>, ()> {
    for c in children(b) {
        let (eid, p) = c?;
        if eid == want {
            return Ok(Some(p));
        }
    }
    Ok(None)
}

/// Whether `b` is a complete run of well-formed elements at one level.
pub(crate) fn well_formed(b: &[u8]) -> bool {
    children(b).all(|c| c.is_ok())
}

// ---------------------------------------------------------------- writing

/// Appends the bytes of element id `eid` (its natural 1 to 4 byte form).
pub(crate) fn put_id(out: &mut Vec<u8>, eid: u32) {
    let bytes = eid.to_be_bytes();
    let skip = (eid.leading_zeros() / 8) as usize;
    out.extend_from_slice(&bytes[skip.min(3)..]);
}

/// The byte length of a minimal size vint for `v`.
pub(crate) fn size_len(v: u64) -> usize {
    let mut len = 1;
    // A length-n vint carries values below 2^(7n) - 1 (all ones is reserved).
    while len < 8 && v >= (1u64 << (7 * len)) - 1 {
        len += 1;
    }
    len
}

/// Appends a minimal size vint for `v` (at most 2^56 - 2).
pub(crate) fn put_size(out: &mut Vec<u8>, v: u64) {
    let len = size_len(v);
    let marked = v | (1u64 << (7 * len));
    out.extend_from_slice(&marked.to_be_bytes()[8 - len..]);
}

/// An 8-byte size vint for `v`, for sizes patched after the payload is
/// written.
pub(crate) fn size8(v: u64) -> [u8; 8] {
    let mut b = v.to_be_bytes();
    b[0] = 0x01;
    b
}

/// The 8-byte "unknown" size, written as a placeholder before a patch.
pub(crate) const SIZE8_UNKNOWN: [u8; 8] = [0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF];

pub(crate) fn put_elem(out: &mut Vec<u8>, eid: u32, payload: &[u8]) {
    put_id(out, eid);
    put_size(out, payload.len() as u64);
    out.extend_from_slice(payload);
}

pub(crate) fn put_uint(out: &mut Vec<u8>, eid: u32, v: u64) {
    let bytes = v.to_be_bytes();
    let skip = ((v.leading_zeros() / 8) as usize).min(7);
    put_elem(out, eid, &bytes[skip..]);
}

pub(crate) fn put_float(out: &mut Vec<u8>, eid: u32, v: f64) {
    put_elem(out, eid, &v.to_be_bytes());
}

// ---------------------------------------------------------------- CRC-32

/// The CRC-32 Matroska stores in an `EBMLCrc32` element: the IEEE (zlib)
/// CRC-32, reflected, initial value and final XOR all ones. FFmpeg's muxer
/// computes it with `AV_CRC_32_IEEE_LE` from `UINT32_MAX` and XORs the
/// result with `UINT32_MAX` (`end_ebml_master_crc32`); libebml's
/// `EbmlCrc32` uses the same table, start and final XOR (`CRC32_NEGL`).
/// crc-turbo names that variant CRC-32/ISO-HDLC.
pub(crate) const CRC32_ALGORITHM: crc_turbo::CrcAlgorithm = crc_turbo::CrcAlgorithm::Crc32IsoHdlc;

/// The length of a CRC-32 element: id 0xBF, size 0x84, four value bytes.
pub(crate) const CRC32_ELEMENT_LEN: usize = 6;

/// CRC-32 of `b`.
pub(crate) fn crc32(b: &[u8]) -> u32 {
    // A 32-bit CRC fits; crc-turbo returns every width as u64.
    crc_turbo::checksum(CRC32_ALGORITHM, b) as u32
}

/// A CRC-32 element holding `crc`. The value is stored little-endian, as
/// FFmpeg writes it (`AV_WL32`) and libebml renders it (the native-order
/// `m_crc_final` with the table chosen per byte order).
pub(crate) fn crc32_element(crc: u32) -> [u8; CRC32_ELEMENT_LEN] {
    let v = crc.to_le_bytes();
    [0xBF, 0x84, v[0], v[1], v[2], v[3]]
}

/// A level-1 master: its CRC-32 element as the first child, covering every
/// byte of the payload after it, as both FFmpeg and libebml place it.
pub(crate) fn put_master_crc(out: &mut Vec<u8>, eid: u32, payload: &[u8]) {
    put_id(out, eid);
    put_size(out, (CRC32_ELEMENT_LEN + payload.len()) as u64);
    out.extend_from_slice(&crc32_element(crc32(payload)));
    out.extend_from_slice(payload);
}

/// `b`, a well-formed run of elements, without its CRC-32 elements; every
/// other element is kept byte for byte. A copied master gets a fresh CRC-32
/// over what is written, so the input's own would be stale or a duplicate.
pub(crate) fn without_crc32(b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(b.len());
    let mut rest = b;
    while !rest.is_empty() {
        let parsed = (|| {
            let (eid, il) = parse_id(rest)?;
            let (size, sl) = parse_size(&rest[il..])?;
            let end = (il + sl).checked_add(usize::try_from(size).ok()?)?;
            (end <= rest.len()).then_some((eid, end))
        })();
        let Some((eid, end)) = parsed else {
            // Not well formed: keep the rest as it is.
            out.extend_from_slice(rest);
            break;
        };
        if eid != id::CRC32 {
            out.extend_from_slice(&rest[..end]);
        }
        rest = &rest[end..];
    }
    out
}

/// A Void element of exactly `n` bytes (`n` >= 2).
pub(crate) fn void(n: usize) -> Vec<u8> {
    let mut v = Vec::with_capacity(n);
    if n >= 9 {
        v.push(0xEC);
        v.extend_from_slice(&size8(n as u64 - 9));
    } else {
        v.push(0xEC);
        v.push(0x80 | (n.saturating_sub(2) as u8));
    }
    v.resize(n.max(2), 0);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_vints_round_trip_at_every_length_boundary() {
        for v in [
            0u64,
            1,
            126,
            127,
            128,
            16_382,
            16_383,
            (1 << 21) - 2,
            (1 << 21) - 1,
            (1 << 49) - 2,
            MAX_SIZE,
        ] {
            let mut b = vec![];
            put_size(&mut b, v);
            assert_eq!(parse_size(&b), Some((v, b.len())), "value {v}");
        }
        assert_eq!(parse_size(&size8(12_345)), Some((12_345, 8)));
        assert_eq!(parse_size(&SIZE8_UNKNOWN), Some((UNKNOWN_SIZE, 8)));
        assert_eq!(parse_size(&[0xFF]), Some((UNKNOWN_SIZE, 1)));
    }

    #[test]
    fn ids_round_trip_and_reject_bad_markers() {
        for eid in [id::VOID, id::SEEK, id::TIMESTAMP_SCALE, id::SEGMENT] {
            let mut b = vec![];
            put_id(&mut b, eid);
            assert_eq!(parse_id(&b), Some((eid, b.len())));
        }
        assert_eq!(parse_id(&[0x00, 0x11]), None);
        assert_eq!(parse_id(&[0x08, 0x11, 0x22, 0x33, 0x44]), None, "5-byte id");
        assert_eq!(parse_id(&[0x1A, 0x45]), None, "short id");
        assert_eq!(parse_id(&[]), None);
    }

    #[test]
    fn void_has_the_exact_requested_length() {
        for n in 2..300 {
            let v = void(n);
            assert_eq!(v.len(), n);
            let (eid, il) = parse_id(&v).unwrap();
            let (size, sl) = parse_size(&v[il..]).unwrap();
            assert_eq!(eid, id::VOID);
            assert_eq!(il + sl + size as usize, n);
        }
    }

    #[test]
    fn children_stop_at_an_overrun_without_panicking() {
        let mut b = vec![];
        put_uint(&mut b, id::TRACK_NUMBER, 3);
        b.extend_from_slice(&[0xD7, 0x85, 0x01]); // claims 5 bytes, has 1
        let got: Vec<_> = children(&b).collect();
        assert_eq!(got.len(), 2);
        assert!(got[0].is_ok());
        assert!(got[1].is_err());
        assert!(!well_formed(&b));
        // Unknown size inside an in-memory master is refused.
        assert!(!well_formed(&[0xD7, 0xFF, 0x00]));
    }

    #[test]
    fn uints_use_the_fewest_bytes_and_parse_back() {
        for v in [0u64, 1, 255, 256, u64::from(u32::MAX), u64::MAX] {
            let mut b = vec![];
            put_uint(&mut b, id::TRACK_UID, v);
            let mut c = children(&b);
            let (eid, p) = c.next().unwrap().unwrap();
            assert_eq!(eid, id::TRACK_UID);
            assert_eq!(parse_uint(p), Some(v));
        }
        assert_eq!(parse_uint(&[0; 9]), None);
    }
}
