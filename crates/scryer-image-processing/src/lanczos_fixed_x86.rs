//! SSE4.1 and AVX2 forms of the fixed-point passes, picked at run time.
//!
//! They do the same integer arithmetic as the scalar passes and round the
//! same way, so they give the same bytes; the tests compare them with the
//! scalar passes on every host that has the feature. `_mm_madd_epi16`
//! multiplies pairs of 16-bit values and adds each pair, so the across pass
//! interleaves two pixels channel by channel and the down pass two ring
//! rows column by column, each pair against its two weights.

#[cfg(target_arch = "x86")]
use std::arch::x86::*;
#[cfg(target_arch = "x86_64")]
use std::arch::x86_64::*;

use super::{FixedTaps, Passes, RING_BIAS, down_one, rgb_to_rgba_scalar};

// SAFETY (every wrapper below): `Kernel::passes` hands these out only
// after detecting the feature, and each function checks its slice bounds
// itself.
pub(super) const SSE41: Passes = Passes {
    across4: |taps, source, out| unsafe { sse41::across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { sse41::across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { sse41::down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { sse41::widen(rgb, rgba) },
    reads_widened: true,
};

pub(super) const AVX2: Passes = Passes {
    across4: |taps, source, out| unsafe { avx2::across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { avx2::across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { avx2::down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { sse41::widen(rgb, rgba) },
    reads_widened: true,
};

/// Whether this host can run the SSE4.1 passes.
pub(super) fn has_sse41() -> bool {
    std::arch::is_x86_feature_detected!("sse4.1")
}

/// Whether this host can run the AVX2 passes (which also use SSE4.1).
pub(super) fn has_avx2() -> bool {
    has_sse41() && std::arch::is_x86_feature_detected!("avx2")
}

/// Two weights as one 32-bit lane, the first in the low half, for
/// `_mm_madd_epi16`.
fn pair(first: i16, second: i16) -> i32 {
    i32::from(first as u16) | (i32::from(second) << 16)
}

mod sse41 {
    use super::*;

    /// Bytes `[a0 b0 c0 d0 a1 b1 c1 d1 ...]` of two pixels per half to
    /// `[a0 a1 b0 b1 c0 c1 d0 d1 ...]`, channel by channel.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    fn interleave() -> __m128i {
        _mm_setr_epi8(0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15)
    }

    /// The across sums of one output pixel from tap `t` on, added to
    /// `acc`: four taps per step, then two, then one.
    ///
    /// # Safety
    ///
    /// `pixels` holds `weights.len()` four-byte pixels.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn across_rest(
        pixels: &[u8],
        weights: &[i16],
        mut t: usize,
        mut acc: __m128i,
    ) -> __m128i {
        let len = weights.len();
        assert!(pixels.len() >= len * 4);
        let p = pixels.as_ptr();
        let shuffle = interleave();
        // SAFETY: every load ends inside the first `len` pixels.
        unsafe {
            while t + 4 <= len {
                let paired = _mm_shuffle_epi8(_mm_loadu_si128(p.add(t * 4).cast()), shuffle);
                let lo = _mm_cvtepu8_epi16(paired);
                let hi = _mm_unpackhi_epi8(paired, _mm_setzero_si128());
                let w = _mm_loadl_epi64(weights.as_ptr().add(t).cast());
                acc = _mm_add_epi32(acc, _mm_madd_epi16(lo, _mm_shuffle_epi32::<0x00>(w)));
                acc = _mm_add_epi32(acc, _mm_madd_epi16(hi, _mm_shuffle_epi32::<0x55>(w)));
                t += 4;
            }
            while t + 2 <= len {
                let paired = _mm_shuffle_epi8(_mm_loadl_epi64(p.add(t * 4).cast()), shuffle);
                let w = _mm_set1_epi32(pair(weights[t], weights[t + 1]));
                acc = _mm_add_epi32(acc, _mm_madd_epi16(_mm_cvtepu8_epi16(paired), w));
                t += 2;
            }
        }
        if t < len {
            let bytes = u32::from_le_bytes(pixels[t * 4..t * 4 + 4].try_into().unwrap());
            let paired = _mm_shuffle_epi8(_mm_cvtsi32_si128(bytes as i32), shuffle);
            let w = _mm_set1_epi32(pair(weights[t], 0));
            acc = _mm_add_epi32(acc, _mm_madd_epi16(_mm_cvtepu8_epi16(paired), w));
        }
        acc
    }

    /// Four across sums rounded to ring samples, as `vqrshrn_n_s32::<7>`,
    /// stored as output pixel `i`'s first `O` samples.
    ///
    /// # Safety
    ///
    /// `out` holds `count * O` samples and `i < count`.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn store<const O: usize>(
        out: &mut [i16],
        i: usize,
        count: usize,
        acc: __m128i,
    ) {
        let rounded = _mm_srai_epi32::<7>(_mm_add_epi32(acc, _mm_set1_epi32(64)));
        let samples = _mm_packs_epi32(rounded, rounded);
        if O == 4 || i + 1 < count {
            assert!(i * O + 4 <= out.len());
            // SAFETY: four samples from `i * O` lie inside `out`.
            unsafe { _mm_storel_epi64(out.as_mut_ptr().add(i * O).cast(), samples) };
        } else {
            let mut last = [0i16; 8];
            // SAFETY: `last` holds eight samples.
            unsafe { _mm_storeu_si128(last.as_mut_ptr().cast(), samples) };
            out[i * O..i * O + O].copy_from_slice(&last[..O]);
        }
    }

    /// Across from four-byte pixels, keeping the first `O` sums of each
    /// output pixel (4, or 3 for an RGB row widened to four bytes).
    ///
    /// # Safety
    ///
    /// The host has SSE4.1.
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn across<const O: usize>(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
        let count = taps.starts.len();
        assert!(out.len() >= count * O);
        for (i, (&start, weights)) in taps
            .starts
            .iter()
            .zip(taps.weights.chunks_exact(taps.len))
            .enumerate()
        {
            let pixels = &source[start * 4..][..taps.len * 4];
            // SAFETY: SSE4.1 is enabled here; the bounds are checked.
            unsafe {
                let acc = across_rest(pixels, weights, 0, _mm_set1_epi32(-(RING_BIAS << 7)));
                store::<O>(out, i, count, acc);
            }
        }
    }

    /// Down columns `x..` of one output row, eight per step, then the
    /// scalar tail.
    ///
    /// # Safety
    ///
    /// Every row in `rows` holds `out.len()` samples inside `ring`, and
    /// `weights` has one weight per row.
    #[inline]
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn down_from(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
        mut x: usize,
    ) {
        let len = out.len();
        let (base, o) = (ring.as_ptr(), out.as_mut_ptr());
        let n = rows.len();
        // SAFETY: every read is below `len` past a row's start, inside
        // `ring` by the caller's check; every write is below `len`.
        unsafe {
            while x + 8 <= len {
                let (mut lo, mut hi) = (
                    _mm_set1_epi32(RING_BIAS << 14),
                    _mm_set1_epi32(RING_BIAS << 14),
                );
                let mut k = 0;
                while k + 2 <= n {
                    let a = _mm_loadu_si128(base.add(rows[k] + x).cast());
                    let b = _mm_loadu_si128(base.add(rows[k + 1] + x).cast());
                    let w = _mm_set1_epi32(pair(weights[k], weights[k + 1]));
                    lo = _mm_add_epi32(lo, _mm_madd_epi16(_mm_unpacklo_epi16(a, b), w));
                    hi = _mm_add_epi32(hi, _mm_madd_epi16(_mm_unpackhi_epi16(a, b), w));
                    k += 2;
                }
                if k < n {
                    let a = _mm_loadu_si128(base.add(rows[k] + x).cast());
                    let zero = _mm_setzero_si128();
                    let w = _mm_set1_epi32(pair(weights[k], 0));
                    lo = _mm_add_epi32(lo, _mm_madd_epi16(_mm_unpacklo_epi16(a, zero), w));
                    hi = _mm_add_epi32(hi, _mm_madd_epi16(_mm_unpackhi_epi16(a, zero), w));
                }
                let round = _mm_set1_epi32(1 << 20);
                let lo = _mm_srai_epi32::<21>(_mm_add_epi32(lo, round));
                let hi = _mm_srai_epi32::<21>(_mm_add_epi32(hi, round));
                let words = _mm_packs_epi32(lo, hi);
                _mm_storel_epi64(o.add(x).cast(), _mm_packus_epi16(words, words));
                x += 8;
            }
        }
        for (x, out) in out.iter_mut().enumerate().skip(x) {
            *out = down_one(ring, rows, weights, x);
        }
    }

    /// # Safety
    ///
    /// The host has SSE4.1.
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn down(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
        let len = out.len();
        assert!(weights.len() >= rows.len());
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        // SAFETY: checked above.
        unsafe { down_from(ring, rows, weights, out, 0) }
    }

    /// RGB bytes spread to RGBA with alpha 255, four pixels per step.
    ///
    /// # Safety
    ///
    /// The host has SSE4.1.
    #[target_feature(enable = "sse4.1")]
    pub(super) unsafe fn widen(rgb: &[u8], rgba: &mut [u8]) {
        let pixels = rgb.len() / 3;
        assert!(rgba.len() >= pixels * 4);
        let spread = _mm_setr_epi8(0, 1, 2, -1, 3, 4, 5, -1, 6, 7, 8, -1, 9, 10, 11, -1);
        let alpha = _mm_set1_epi32(0xff00_0000u32 as i32);
        let mut i = 0;
        // SAFETY: each 16-byte load ends inside `rgb` and each 16-byte
        // store inside `rgba`.
        unsafe {
            while i * 3 + 16 <= rgb.len() {
                let v = _mm_shuffle_epi8(_mm_loadu_si128(rgb.as_ptr().add(i * 3).cast()), spread);
                _mm_storeu_si128(rgba.as_mut_ptr().add(i * 4).cast(), _mm_or_si128(v, alpha));
                i += 4;
            }
        }
        rgb_to_rgba_scalar(&rgb[i * 3..pixels * 3], &mut rgba[i * 4..]);
    }
}

mod avx2 {
    use super::*;

    /// Across from four-byte pixels, eight taps per step, the rest as
    /// SSE4.1 does; keeps the first `O` sums of each output pixel.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and SSE4.1.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn across<const O: usize>(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
        let count = taps.starts.len();
        assert!(out.len() >= count * O);
        let len = taps.len;
        let shuffle = _mm256_setr_epi8(
            0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15, 0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9,
            13, 10, 14, 11, 15,
        );
        // Each half of a 128-bit lane holds a pixel pair; pick its weight
        // pair: lane 0 pairs 0 and 1 (taps 0-3), lane 1 pairs 2 and 3
        // (taps 4-7).
        let low_pairs = _mm256_setr_epi32(0, 0, 0, 0, 2, 2, 2, 2);
        let high_pairs = _mm256_setr_epi32(1, 1, 1, 1, 3, 3, 3, 3);
        for (i, (&start, weights)) in taps
            .starts
            .iter()
            .zip(taps.weights.chunks_exact(len))
            .enumerate()
        {
            let pixels = &source[start * 4..][..len * 4];
            let p = pixels.as_ptr();
            let mut wide = _mm256_setzero_si256();
            let mut t = 0;
            // SAFETY: each 32-byte pixel load and 16-byte weight load ends
            // inside the window's `len` pixels and weights.
            unsafe {
                while t + 8 <= len {
                    let paired =
                        _mm256_shuffle_epi8(_mm256_loadu_si256(p.add(t * 4).cast()), shuffle);
                    let lo = _mm256_unpacklo_epi8(paired, _mm256_setzero_si256());
                    let hi = _mm256_unpackhi_epi8(paired, _mm256_setzero_si256());
                    let w = _mm256_broadcastsi128_si256(_mm_loadu_si128(
                        weights.as_ptr().add(t).cast(),
                    ));
                    let wl = _mm256_permutevar8x32_epi32(w, low_pairs);
                    let wh = _mm256_permutevar8x32_epi32(w, high_pairs);
                    wide = _mm256_add_epi32(wide, _mm256_madd_epi16(lo, wl));
                    wide = _mm256_add_epi32(wide, _mm256_madd_epi16(hi, wh));
                    t += 8;
                }
            }
            let acc = _mm_add_epi32(
                _mm_set1_epi32(-(RING_BIAS << 7)),
                _mm_add_epi32(
                    _mm256_castsi256_si128(wide),
                    _mm256_extracti128_si256::<1>(wide),
                ),
            );
            // SAFETY: AVX2 implies SSE4.1; the bounds are checked.
            unsafe {
                let acc = sse41::across_rest(pixels, weights, t, acc);
                sse41::store::<O>(out, i, count, acc);
            }
        }
    }

    /// Down one output row, sixteen columns per step, the rest as SSE4.1
    /// does.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and SSE4.1.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn down(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
        let len = out.len();
        assert!(weights.len() >= rows.len());
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        let (base, o) = (ring.as_ptr(), out.as_mut_ptr());
        let n = rows.len();
        let mut x = 0;
        // SAFETY: every read is below `len` past a row's start, inside
        // `ring` by the check above; every write is below `len`.
        unsafe {
            while x + 16 <= len {
                let (mut lo, mut hi) = (
                    _mm256_set1_epi32(RING_BIAS << 14),
                    _mm256_set1_epi32(RING_BIAS << 14),
                );
                let mut k = 0;
                while k + 2 <= n {
                    let a = _mm256_loadu_si256(base.add(rows[k] + x).cast());
                    let b = _mm256_loadu_si256(base.add(rows[k + 1] + x).cast());
                    let w = _mm256_set1_epi32(pair(weights[k], weights[k + 1]));
                    // In each 128-bit lane: columns 0-3 (low) and 4-7 (high)
                    // of that lane's eight.
                    lo = _mm256_add_epi32(lo, _mm256_madd_epi16(_mm256_unpacklo_epi16(a, b), w));
                    hi = _mm256_add_epi32(hi, _mm256_madd_epi16(_mm256_unpackhi_epi16(a, b), w));
                    k += 2;
                }
                if k < n {
                    let a = _mm256_loadu_si256(base.add(rows[k] + x).cast());
                    let zero = _mm256_setzero_si256();
                    let w = _mm256_set1_epi32(pair(weights[k], 0));
                    lo = _mm256_add_epi32(lo, _mm256_madd_epi16(_mm256_unpacklo_epi16(a, zero), w));
                    hi = _mm256_add_epi32(hi, _mm256_madd_epi16(_mm256_unpackhi_epi16(a, zero), w));
                }
                let round = _mm256_set1_epi32(1 << 20);
                let lo = _mm256_srai_epi32::<21>(_mm256_add_epi32(lo, round));
                let hi = _mm256_srai_epi32::<21>(_mm256_add_epi32(hi, round));
                // Per lane: columns 0-7, so lane 0 holds 0-7, lane 1 8-15.
                let words = _mm256_packs_epi32(lo, hi);
                let bytes = _mm256_packus_epi16(words, words);
                // Quadwords 0 (columns 0-7) and 2 (columns 8-15) together.
                let ordered = _mm256_permute4x64_epi64::<0b00_00_10_00>(bytes);
                _mm_storeu_si128(o.add(x).cast(), _mm256_castsi256_si128(ordered));
                x += 16;
            }
            sse41::down_from(ring, rows, weights, out, x);
        }
    }
}
