//! Dolby Vision profile 7 as one HEVC track: a disc carries the base layer
//! and the enhancement layer (with its RPU) as two HEVC streams, frame for
//! frame. A single-track dual-layer stream carries each access unit's
//! enhancement layer NAL units after the base layer's, each wrapped in a
//! NAL unit of type 63, and the RPU, unwrapped, last.
//!
//! The access unit rules, as the open-source muxers that build this stream
//! apply them:
//!
//! - every enhancement layer NAL unit but the RPU is prefixed with the
//!   two-byte NAL header `0x7E 0x01` (type 63, layer 0,
//!   `nuh_temporal_id_plus1` 1) and keeps its own header after it;
//! - the RPU (type 62, header `0x7C 0x01`) is copied as it is, after every
//!   other NAL unit of the access unit;
//! - the enhancement layer's access unit delimiter and end of sequence or
//!   bitstream NAL units are dropped: the base layer's delimit the merged
//!   access unit;
//! - a base layer access unit that ends in end of sequence or bitstream
//!   NAL units keeps them at its end, after the enhancement layer: they
//!   must close the access unit.

use crate::error::DvLayerMalformation;

const NAL_AUD: u8 = 35;
const NAL_EOS: u8 = 36;
const NAL_EOB: u8 = 37;
const NAL_RPU: u8 = 62;
/// The header that wraps an enhancement layer NAL unit: type 63, layer 0,
/// `nuh_temporal_id_plus1` 1.
const EL_WRAP: [u8; 2] = [0x7E, 0x01];

/// The Dolby Vision profile the merged track carries.
pub(crate) const PROFILE: u8 = 7;
/// A profile 7 base layer is HDR10 compatible (BL signal compatibility 6).
const BL_COMPATIBILITY_ID: u8 = 6;
/// The size of a DOVIDecoderConfigurationRecord.
pub(crate) const DVCC_SIZE: usize = 24;
/// BlockAddIDType of the Dolby Vision configuration: 'dvcC'.
pub(crate) const BLOCK_ADD_ID_TYPE_DVCC: u64 = 0x6476_6343;
/// BlockAddIDType of the enhancement layer's HEVC configuration: 'hvcE'.
pub(crate) const BLOCK_ADD_ID_TYPE_HVCE: u64 = 0x6876_6345;
pub(crate) const DVCC_NAME: &str = "Dolby Vision configuration";
pub(crate) const HVCE_NAME: &str = "HEVC enhancement-layer configuration";
pub(crate) const HEVC_CODEC: &[u8] = b"V_MPEGH/ISO/HEVC";

/// The Dolby Vision levels: (most luma pixels per second, widest picture).
/// Level `n` is entry `n - 1`. These are the profiles and levels limits as
/// FFmpeg's encoder-side configuration (`dv_levels`) states them; the
/// bitrate limits are not checked, as a copy cannot change them.
const LEVELS: [(u64, u64); 13] = [
    (1280 * 720 * 24, 1280),
    (1280 * 720 * 30, 1280),
    (1920 * 1080 * 24, 1920),
    (1920 * 1080 * 30, 2560),
    (1920 * 1080 * 60, 3840),
    (3840 * 2160 * 24, 3840),
    (3840 * 2160 * 30, 3840),
    (3840 * 2160 * 48, 3840),
    (3840 * 2160 * 60, 3840),
    (3840 * 2160 * 120, 3840),
    (3840 * 2160 * 120, 7680),
    (7680 * 4320 * 60, 7680),
    (7680 * 4320 * 120, 7680),
];

/// The lowest level whose limits hold a picture of `width` x `height`
/// shown every `frame_ns`: luma pixels per second rounded down.
pub(crate) fn level(width: u64, height: u64, frame_ns: u64) -> Option<u8> {
    if width == 0 || height == 0 || frame_ns == 0 {
        return None;
    }
    let pps = u128::from(width) * u128::from(height) * 1_000_000_000 / u128::from(frame_ns);
    LEVELS
        .iter()
        .position(|&(max_pps, max_width)| pps <= u128::from(max_pps) && width <= max_width)
        .map(|i| i as u8 + 1)
}

/// The DOVIDecoderConfigurationRecord of a profile 7 dual-layer stream at
/// `level`. The bit layout is the one libavformat's `ff_isom_put_dvcc_dvvc`
/// writes and `ff_isom_parse_dvcc_dvvc` reads: version major and minor (one
/// byte each), profile (7 bits), level (6), rpu, el and bl present flags
/// (1 each), BL signal compatibility id (4), metadata compression (2), then
/// zeros to 24 bytes.
pub(crate) fn dvcc(level: u8) -> [u8; DVCC_SIZE] {
    let mut out = [0u8; DVCC_SIZE];
    out[0] = 1; // dv_version_major
    out[1] = 0; // dv_version_minor
    let bits: u16 = (u16::from(PROFILE) << 9)
        | (u16::from(level & 0x3F) << 3)
        | (1 << 2) // rpu_present_flag
        | (1 << 1) // el_present_flag
        | 1; // bl_present_flag
    out[2..4].copy_from_slice(&bits.to_be_bytes());
    out[4] = BL_COMPATIBILITY_ID << 4; // dv_md_compression 0: none
    out
}

/// The NAL length size an HEVC configuration record (hvcC) declares:
/// `lengthSizeMinusOne` + 1, from the low two bits of byte 21.
pub(crate) fn hvcc_length_size(hvcc: &[u8]) -> Option<usize> {
    if hvcc.len() < 23 || hvcc[0] != 1 {
        return None;
    }
    match (hvcc[21] & 3) + 1 {
        n @ (1 | 2 | 4) => Some(usize::from(n)),
        _ => None,
    }
}

/// The NAL units of a length-prefixed sample, with each one's offset in
/// it (of its length prefix). Stops at the first malformed length.
struct Nals<'a> {
    data: &'a [u8],
    pos: usize,
    size: usize,
}

impl<'a> Iterator for Nals<'a> {
    type Item = Result<(usize, &'a [u8]), DvLayerMalformation>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.data.len() {
            return None;
        }
        let at = self.pos;
        let r = (|| {
            let head = self
                .data
                .get(at..at + self.size)
                .ok_or(DvLayerMalformation::NalLength)?;
            let len = head.iter().fold(0usize, |v, &b| (v << 8) | usize::from(b));
            let start = at + self.size;
            if len < 2 {
                return Err(DvLayerMalformation::NalLength);
            }
            let nal = start
                .checked_add(len)
                .and_then(|end| self.data.get(start..end))
                .ok_or(DvLayerMalformation::NalLength)?;
            Ok((at, nal))
        })();
        match &r {
            Ok((_, nal)) => self.pos = at + self.size + nal.len(),
            Err(_) => self.pos = self.data.len(),
        }
        Some(r)
    }
}

fn nals(data: &[u8], size: usize) -> Nals<'_> {
    Nals { data, pos: 0, size }
}

fn nal_type(nal: &[u8]) -> u8 {
    (nal[0] >> 1) & 0x3F
}

fn put_len(out: &mut Vec<u8>, len: usize, size: usize) -> Result<(), DvLayerMalformation> {
    if size < 8 && len >> (8 * size) != 0 {
        return Err(DvLayerMalformation::LengthOverflow);
    }
    let be = (len as u64).to_be_bytes();
    out.extend_from_slice(&be[8 - size..]);
    Ok(())
}

/// One access unit of the merged track: the base layer's sample (NAL
/// lengths of `base_size` bytes, which the output keeps) with the
/// enhancement layer's sample (NAL lengths of `el_size` bytes) merged in.
pub(crate) fn merge(
    base: &[u8],
    base_size: usize,
    el: &[u8],
    el_size: usize,
) -> Result<Vec<u8>, DvLayerMalformation> {
    // The base layer's trailing end of sequence or bitstream NAL units.
    let mut tail = base.len();
    for n in nals(base, base_size) {
        let (at, nal) = n?;
        match nal_type(nal) {
            NAL_EOS | NAL_EOB => tail = tail.min(at),
            _ => tail = base.len(),
        }
    }
    let mut out = Vec::with_capacity(base.len() + el.len() + 64);
    out.extend_from_slice(&base[..tail]);
    let mut rpu: Option<&[u8]> = None;
    for n in nals(el, el_size) {
        let (_, nal) = n?;
        match nal_type(nal) {
            NAL_AUD | NAL_EOS | NAL_EOB => {}
            NAL_RPU => {
                if rpu.replace(nal).is_some() {
                    return Err(DvLayerMalformation::MultipleRpus);
                }
            }
            _ => {
                put_len(&mut out, nal.len() + EL_WRAP.len(), base_size)?;
                out.extend_from_slice(&EL_WRAP);
                out.extend_from_slice(nal);
            }
        }
    }
    let rpu = rpu.ok_or(DvLayerMalformation::NoRpu)?;
    put_len(&mut out, rpu.len(), base_size)?;
    out.extend_from_slice(rpu);
    out.extend_from_slice(&base[tail..]);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lp(nals: &[&[u8]], size: usize) -> Vec<u8> {
        let mut out = vec![];
        for n in nals {
            put_len(&mut out, n.len(), size).unwrap();
            out.extend_from_slice(n);
        }
        out
    }

    #[test]
    fn the_record_matches_ffmpegs_bit_layout_for_profile_7_level_6() {
        let r = dvcc(6);
        assert_eq!(&r[..5], &[0x01, 0x00, 0x0E, 0x37, 0x60]);
        assert!(r[5..].iter().all(|b| *b == 0));
        // Read back the way ff_isom_parse_dvcc_dvvc does.
        let buf = u16::from_be_bytes([r[2], r[3]]);
        assert_eq!((buf >> 9) & 0x7F, 7);
        assert_eq!((buf >> 3) & 0x3F, 6);
        assert_eq!(buf & 7, 7);
        assert_eq!(r[4] >> 4, 6);
    }

    #[test]
    fn levels_follow_the_table() {
        assert_eq!(level(3840, 2160, 41_708_333), Some(6)); // 23.976
        assert_eq!(level(3840, 2160, 41_666_667), Some(6)); // 24
        assert_eq!(level(3840, 2160, 40_000_000), Some(7)); // 25
        assert_eq!(level(3840, 2160, 16_683_333), Some(9)); // 59.94
        assert_eq!(level(1920, 1080, 41_708_333), Some(3));
        assert_eq!(level(7680, 4320, 4_000_000), None);
        assert_eq!(level(3840, 2160, 0), None);
    }

    #[test]
    fn hvcc_length_sizes() {
        let mut h = vec![0u8; 23];
        h[0] = 1;
        for (bits, want) in [(0, Some(1)), (1, Some(2)), (2, None), (3, Some(4))] {
            h[21] = 0xFC | bits;
            assert_eq!(hvcc_length_size(&h), want);
        }
        assert_eq!(hvcc_length_size(&h[..22]), None);
        h[0] = 0;
        assert_eq!(hvcc_length_size(&h), None);
    }

    #[test]
    fn enhancement_nals_are_wrapped_and_the_rpu_goes_last() {
        let slice: &[u8] = &[0x02, 0x01, 0xAA];
        let aud: &[u8] = &[0x46, 0x01, 0x50];
        let el_slice: &[u8] = &[0x02, 0x01, 0xBB, 0xCC];
        let el_sei: &[u8] = &[0x4E, 0x01, 0x05];
        let rpu: &[u8] = &[0x7C, 0x01, 0x19, 0x08];
        let eos: &[u8] = &[0x48, 0x01];
        let base = lp(&[aud, slice], 4);
        let el = lp(&[aud, rpu, el_sei, el_slice, eos], 2);
        let got = merge(&base, 4, &el, 2).unwrap();
        let want = lp(
            &[
                aud,
                slice,
                &[&EL_WRAP[..], el_sei].concat(),
                &[&EL_WRAP[..], el_slice].concat(),
                rpu,
            ],
            4,
        );
        assert_eq!(got, want);

        // A base layer ending in EOS/EOB keeps them last.
        let eob: &[u8] = &[0x4A, 0x01];
        let base = lp(&[slice, eos, eob], 4);
        let got = merge(&base, 4, &lp(&[el_slice, rpu], 4), 4).unwrap();
        let want = lp(
            &[slice, &[&EL_WRAP[..], el_slice].concat(), rpu, eos, eob],
            4,
        );
        assert_eq!(got, want);
    }

    #[test]
    fn malformed_access_units_are_refused() {
        let rpu: &[u8] = &[0x7C, 0x01, 0x19];
        let slice: &[u8] = &[0x02, 0x01, 0xAA];
        let base = lp(&[slice], 4);
        assert_eq!(
            merge(&base, 4, &lp(&[slice], 4), 4),
            Err(DvLayerMalformation::NoRpu)
        );
        assert_eq!(
            merge(&base, 4, &lp(&[rpu, slice, rpu], 4), 4),
            Err(DvLayerMalformation::MultipleRpus)
        );
        let mut cut = lp(&[slice, rpu], 4);
        cut.pop();
        assert_eq!(
            merge(&base, 4, &cut, 4),
            Err(DvLayerMalformation::NalLength)
        );
        assert_eq!(
            merge(&base, 4, &[0, 0, 0], 4),
            Err(DvLayerMalformation::NalLength)
        );
        assert_eq!(
            merge(&base, 4, &lp(&[&[0x02], rpu], 4), 4),
            Err(DvLayerMalformation::NalLength)
        );
        assert_eq!(
            merge(&[0xFF, 0xFF, 0xFF, 0xFF, 0x02], 4, &lp(&[rpu], 4), 4),
            Err(DvLayerMalformation::NalLength)
        );
        // A one-byte output length cannot hold a 254-byte NAL plus its wrap.
        let big = [&[0x02u8, 0x01][..], &[0u8; 252]].concat();
        assert_eq!(
            merge(&lp(&[slice], 1), 1, &lp(&[&big, rpu], 2), 2),
            Err(DvLayerMalformation::LengthOverflow)
        );
    }
}
