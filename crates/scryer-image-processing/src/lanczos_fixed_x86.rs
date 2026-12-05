//! x86-64 forms of the fixed-point passes, picked at run time: SSE2 (the
//! x86-64 baseline, so every x86-64 host has one), SSSE3, AVX2, and AVX2
//! with AVX-VNNI. SSE4.1 adds nothing these passes use faster than SSSE3
//! does, so it has no kernel of its own.
//!
//! They do the same integer arithmetic as the scalar passes and round the
//! same way, so they give the same bytes; the tests compare them with the
//! scalar passes on every host that has the feature. `_mm_madd_epi16`
//! multiplies pairs of 16-bit values and adds each pair, so the across pass
//! interleaves two pixels channel by channel and the down pass two ring
//! rows column by column, each pair against its two weights. VNNI's
//! `vpdpwssd` does that multiply and the add into the running sums in one
//! instruction, with the same result.
//!
//! The bodies are generic over [`Dot`] and [`Pairs`] and always inlined
//! into an entry point that enables the features, so one body serves every
//! kernel.

use std::arch::x86_64::*;

use super::{FixedTaps, Passes, RING_BIAS, down_one, rgb_to_rgba_scalar};

// SAFETY (every wrapper below): `Kernel::passes` hands these out only
// after detecting the features, and each body checks its slice bounds
// itself.
pub(super) const SSE2: Passes = Passes {
    across4: |taps, source, out| unsafe { entry::sse2_across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { entry::sse2_across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { entry::sse2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::sse2_widen(rgb, rgba) },
    reads_widened: true,
};

pub(super) const SSSE3: Passes = Passes {
    across4: |taps, source, out| unsafe { entry::ssse3_across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { entry::ssse3_across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { entry::sse2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
    reads_widened: true,
};

pub(super) const AVX2: Passes = Passes {
    across4: |taps, source, out| unsafe { entry::avx2_across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { entry::avx2_across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { entry::avx2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
    reads_widened: true,
};

pub(super) const AVX_VNNI: Passes = Passes {
    across4: |taps, source, out| unsafe { entry::avx_vnni_across::<4>(taps, source, out) },
    across3: |taps, _, widened, out| unsafe { entry::avx_vnni_across::<3>(taps, widened, out) },
    down: |ring, rows, weights, out| unsafe { entry::avx_vnni_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
    reads_widened: true,
};

/// Whether this host can run the SSSE3 passes.
pub(super) fn has_ssse3() -> bool {
    std::arch::is_x86_feature_detected!("ssse3")
}

/// Whether this host can run the AVX2 passes (which also use SSSE3).
pub(super) fn has_avx2() -> bool {
    has_ssse3() && std::arch::is_x86_feature_detected!("avx2")
}

/// Whether this host can run the AVX-VNNI passes (AVX2 with `vpdpwssd`).
pub(super) fn has_avx_vnni() -> bool {
    has_avx2() && std::arch::is_x86_feature_detected!("avxvnni")
}

/// Two weights as one 32-bit lane, the first in the low half, for
/// `_mm_madd_epi16`.
fn pair(first: i16, second: i16) -> i32 {
    i32::from(first as u16) | (i32::from(second) << 16)
}

/// How a kernel multiplies 16-bit pairs, adds each pair, and adds that to
/// 32-bit sums: `acc + madd(a, b)`.
trait Dot {
    /// # Safety
    ///
    /// The host has the kernel's features.
    unsafe fn dot128(acc: __m128i, a: __m128i, b: __m128i) -> __m128i;
    /// # Safety
    ///
    /// The host has the kernel's features.
    unsafe fn dot256(acc: __m256i, a: __m256i, b: __m256i) -> __m256i;
}

/// `pmaddwd` then `paddd`.
struct Madd;

impl Dot for Madd {
    #[inline(always)]
    unsafe fn dot128(acc: __m128i, a: __m128i, b: __m128i) -> __m128i {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { _mm_add_epi32(acc, _mm_madd_epi16(a, b)) }
    }

    #[inline(always)]
    unsafe fn dot256(acc: __m256i, a: __m256i, b: __m256i) -> __m256i {
        // SAFETY: the caller's kernel has AVX2.
        unsafe { _mm256_add_epi32(acc, _mm256_madd_epi16(a, b)) }
    }
}

/// AVX-VNNI's fused `vpdpwssd`.
struct AvxVnni;

impl Dot for AvxVnni {
    #[inline(always)]
    unsafe fn dot128(acc: __m128i, a: __m128i, b: __m128i) -> __m128i {
        // SAFETY: the caller's kernel has AVX-VNNI.
        unsafe { _mm_dpwssd_avx_epi32(acc, a, b) }
    }

    #[inline(always)]
    unsafe fn dot256(acc: __m256i, a: __m256i, b: __m256i) -> __m256i {
        // SAFETY: the caller's kernel has AVX-VNNI.
        unsafe { _mm256_dpwssd_avx_epi32(acc, a, b) }
    }
}

/// How a kernel turns four-byte pixels into the channel-by-channel pairs
/// `[a0 a1 b0 b1 c0 c1 d0 d1]` of 16-bit values that `Dot` multiplies
/// against weight pairs.
trait Pairs {
    /// Four pixels to the pairs of pixels 0 and 1, and of 2 and 3.
    ///
    /// # Safety
    ///
    /// The host has the kernel's features.
    unsafe fn four(pixels: __m128i) -> (__m128i, __m128i);
    /// The two pixels in the low eight bytes to their pairs.
    ///
    /// # Safety
    ///
    /// The host has the kernel's features.
    unsafe fn two(pixels: __m128i) -> __m128i;
}

/// SSE2 only: widen to 16 bits by unpacking with zero, then interleave the
/// two pixels' words.
struct UnpackPairs;

impl Pairs for UnpackPairs {
    #[inline(always)]
    unsafe fn four(pixels: __m128i) -> (__m128i, __m128i) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe {
            let zero = _mm_setzero_si128();
            let (first, second) = (
                _mm_unpacklo_epi8(pixels, zero),
                _mm_unpackhi_epi8(pixels, zero),
            );
            (
                _mm_unpacklo_epi16(first, _mm_unpackhi_epi64(first, first)),
                _mm_unpacklo_epi16(second, _mm_unpackhi_epi64(second, second)),
            )
        }
    }

    #[inline(always)]
    unsafe fn two(pixels: __m128i) -> __m128i {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe {
            let words = _mm_unpacklo_epi8(pixels, _mm_setzero_si128());
            _mm_unpacklo_epi16(words, _mm_unpackhi_epi64(words, words))
        }
    }
}

/// Bytes `[a0 b0 c0 d0 a1 b1 c1 d1 ...]` of two pixels per half to
/// `[a0 a1 b0 b1 c0 c1 d0 d1 ...]`, channel by channel, for `pshufb`.
#[inline(always)]
fn interleave() -> __m128i {
    // SAFETY: SSE2 is baseline on x86-64.
    unsafe { _mm_setr_epi8(0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15) }
}

/// SSSE3: interleave the bytes with one `pshufb`, then widen by unpacking
/// with zero.
struct ShufflePairs;

impl Pairs for ShufflePairs {
    #[inline(always)]
    unsafe fn four(pixels: __m128i) -> (__m128i, __m128i) {
        // SAFETY: the caller's kernel has SSSE3.
        unsafe {
            let paired = _mm_shuffle_epi8(pixels, interleave());
            let zero = _mm_setzero_si128();
            (
                _mm_unpacklo_epi8(paired, zero),
                _mm_unpackhi_epi8(paired, zero),
            )
        }
    }

    #[inline(always)]
    unsafe fn two(pixels: __m128i) -> __m128i {
        // SAFETY: the caller's kernel has SSSE3.
        unsafe { _mm_unpacklo_epi8(_mm_shuffle_epi8(pixels, interleave()), _mm_setzero_si128()) }
    }
}

/// The entry points: each enables its kernel's features and inlines the
/// shared bodies.
mod entry {
    use super::*;

    /// # Safety
    ///
    /// None beyond x86-64.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sse2_across<const O: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { sse::across::<O, Madd, UnpackPairs>(taps, source, out) }
    }

    /// # Safety
    ///
    /// None beyond x86-64.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sse2_down(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { sse::down::<Madd>(ring, rows, weights, out) }
    }

    /// # Safety
    ///
    /// None beyond x86-64.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sse2_widen(rgb: &[u8], rgba: &mut [u8]) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { sse::widen_sse2(rgb, rgba) }
    }

    /// # Safety
    ///
    /// The host has SSSE3.
    #[target_feature(enable = "ssse3")]
    pub(super) unsafe fn ssse3_across<const O: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        // SAFETY: SSSE3 is enabled here.
        unsafe { sse::across::<O, Madd, ShufflePairs>(taps, source, out) }
    }

    /// # Safety
    ///
    /// The host has SSSE3.
    #[target_feature(enable = "ssse3")]
    pub(super) unsafe fn ssse3_widen(rgb: &[u8], rgba: &mut [u8]) {
        // SAFETY: SSSE3 is enabled here.
        unsafe { sse::widen(rgb, rgba) }
    }

    /// # Safety
    ///
    /// The host has AVX2.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn avx2_across<const O: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        // SAFETY: AVX2 is enabled here.
        unsafe { avx2::across::<O, Madd>(taps, source, out) }
    }

    /// # Safety
    ///
    /// The host has AVX2.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn avx2_down(ring: &[i16], rows: &[usize], weights: &[i16], out: &mut [u8]) {
        // SAFETY: AVX2 is enabled here.
        unsafe { avx2::down::<Madd>(ring, rows, weights, out) }
    }

    /// # Safety
    ///
    /// The host has AVX2 and AVX-VNNI.
    #[target_feature(enable = "avx2,avxvnni")]
    pub(super) unsafe fn avx_vnni_across<const O: usize>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        // SAFETY: AVX2 and AVX-VNNI are enabled here.
        unsafe { avx2::across::<O, AvxVnni>(taps, source, out) }
    }

    /// # Safety
    ///
    /// The host has AVX2 and AVX-VNNI.
    #[target_feature(enable = "avx2,avxvnni")]
    pub(super) unsafe fn avx_vnni_down(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
    ) {
        // SAFETY: AVX2 and AVX-VNNI are enabled here.
        unsafe { avx2::down::<AvxVnni>(ring, rows, weights, out) }
    }
}

/// 128-bit bodies. Every function is always inlined into an entry point
/// with the features its `Dot` and `Pairs` need.
mod sse {
    use super::*;

    /// The across sums of one output pixel from tap `t` on, added to
    /// `acc`: four taps per step, then two, then one.
    ///
    /// # Safety
    ///
    /// The host has `D`'s and `P`'s features.
    #[inline(always)]
    pub(super) unsafe fn across_rest<D: Dot, P: Pairs>(
        pixels: &[u8],
        weights: &[i16],
        mut t: usize,
        mut acc: __m128i,
    ) -> __m128i {
        let len = weights.len();
        assert!(pixels.len() >= len * 4);
        let p = pixels.as_ptr();
        // SAFETY: every load ends inside the first `len` pixels; the
        // caller has the features.
        unsafe {
            while t + 4 <= len {
                let (lo, hi) = P::four(_mm_loadu_si128(p.add(t * 4).cast()));
                let w = _mm_loadl_epi64(weights.as_ptr().add(t).cast());
                acc = D::dot128(acc, lo, _mm_shuffle_epi32::<0x00>(w));
                acc = D::dot128(acc, hi, _mm_shuffle_epi32::<0x55>(w));
                t += 4;
            }
            while t + 2 <= len {
                let paired = P::two(_mm_loadl_epi64(p.add(t * 4).cast()));
                let w = _mm_set1_epi32(pair(weights[t], weights[t + 1]));
                acc = D::dot128(acc, paired, w);
                t += 2;
            }
            if t < len {
                let bytes = u32::from_le_bytes(pixels[t * 4..t * 4 + 4].try_into().unwrap());
                let paired = P::two(_mm_cvtsi32_si128(bytes as i32));
                let w = _mm_set1_epi32(pair(weights[t], 0));
                acc = D::dot128(acc, paired, w);
            }
        }
        acc
    }

    /// Four across sums rounded to ring samples, as `vqrshrn_n_s32::<7>`,
    /// stored as output pixel `i`'s first `O` samples.
    ///
    /// # Safety
    ///
    /// None beyond x86-64.
    #[inline(always)]
    pub(super) unsafe fn store<const O: usize>(
        out: &mut [i16],
        i: usize,
        count: usize,
        acc: __m128i,
    ) {
        // SAFETY: SSE2 is baseline on x86-64.
        let samples = unsafe {
            let rounded = _mm_srai_epi32::<7>(_mm_add_epi32(acc, _mm_set1_epi32(64)));
            _mm_packs_epi32(rounded, rounded)
        };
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
    /// The host has `D`'s and `P`'s features.
    #[inline(always)]
    pub(super) unsafe fn across<const O: usize, D: Dot, P: Pairs>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        let count = taps.starts.len();
        assert!(out.len() >= count * O);
        for (i, (&start, weights)) in taps
            .starts
            .iter()
            .zip(taps.weights.chunks_exact(taps.len))
            .enumerate()
        {
            let pixels = &source[start * 4..][..taps.len * 4];
            // SAFETY: the caller has the features; the bounds are checked.
            unsafe {
                let acc =
                    across_rest::<D, P>(pixels, weights, 0, _mm_set1_epi32(-(RING_BIAS << 7)));
                store::<O>(out, i, count, acc);
            }
        }
    }

    /// Down columns `x..` of one output row, eight per step, then the
    /// scalar tail.
    ///
    /// # Safety
    ///
    /// The host has `D`'s features. Every row in `rows` holds
    /// `out.len()` samples inside `ring`, and `weights` has one weight per
    /// row.
    #[inline(always)]
    pub(super) unsafe fn down_from<D: Dot>(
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
                    lo = D::dot128(lo, _mm_unpacklo_epi16(a, b), w);
                    hi = D::dot128(hi, _mm_unpackhi_epi16(a, b), w);
                    k += 2;
                }
                if k < n {
                    let a = _mm_loadu_si128(base.add(rows[k] + x).cast());
                    let zero = _mm_setzero_si128();
                    let w = _mm_set1_epi32(pair(weights[k], 0));
                    lo = D::dot128(lo, _mm_unpacklo_epi16(a, zero), w);
                    hi = D::dot128(hi, _mm_unpackhi_epi16(a, zero), w);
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
    /// The host has `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn down<D: Dot>(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
    ) {
        let len = out.len();
        assert!(weights.len() >= rows.len());
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        // SAFETY: checked above.
        unsafe { down_from::<D>(ring, rows, weights, out, 0) }
    }

    /// RGB bytes spread to RGBA with alpha 255, four pixels per step, with
    /// one `pshufb`.
    ///
    /// # Safety
    ///
    /// The host has SSSE3.
    #[inline(always)]
    pub(super) unsafe fn widen(rgb: &[u8], rgba: &mut [u8]) {
        let pixels = rgb.len() / 3;
        assert!(rgba.len() >= pixels * 4);
        let mut i = 0;
        // SAFETY: each 16-byte load ends inside `rgb` and each 16-byte
        // store inside `rgba`; the caller has SSSE3.
        unsafe {
            let spread = _mm_setr_epi8(0, 1, 2, -1, 3, 4, 5, -1, 6, 7, 8, -1, 9, 10, 11, -1);
            let alpha = _mm_set1_epi32(0xff00_0000u32 as i32);
            while i * 3 + 16 <= rgb.len() {
                let v = _mm_shuffle_epi8(_mm_loadu_si128(rgb.as_ptr().add(i * 3).cast()), spread);
                _mm_storeu_si128(rgba.as_mut_ptr().add(i * 4).cast(), _mm_or_si128(v, alpha));
                i += 4;
            }
        }
        rgb_to_rgba_scalar(&rgb[i * 3..pixels * 3], &mut rgba[i * 4..]);
    }

    /// RGB bytes spread to RGBA with alpha 255, four pixels per step:
    /// pixel `k` of the four moves up `k` bytes, so each is shifted and
    /// masked into place.
    ///
    /// # Safety
    ///
    /// None beyond x86-64.
    #[inline(always)]
    pub(super) unsafe fn widen_sse2(rgb: &[u8], rgba: &mut [u8]) {
        let pixels = rgb.len() / 3;
        assert!(rgba.len() >= pixels * 4);
        let mut i = 0;
        // SAFETY: each 16-byte load ends inside `rgb` and each 16-byte
        // store inside `rgba`; SSE2 is baseline on x86-64.
        unsafe {
            let pixel = _mm_set_epi32(0, 0, 0, 0x00ff_ffff);
            let (m1, m2, m3) = (
                _mm_slli_si128::<4>(pixel),
                _mm_slli_si128::<8>(pixel),
                _mm_slli_si128::<12>(pixel),
            );
            let alpha = _mm_set1_epi32(0xff00_0000u32 as i32);
            while i * 3 + 16 <= rgb.len() {
                let v = _mm_loadu_si128(rgb.as_ptr().add(i * 3).cast());
                let spread = _mm_or_si128(
                    _mm_or_si128(
                        _mm_and_si128(v, pixel),
                        _mm_and_si128(_mm_slli_si128::<1>(v), m1),
                    ),
                    _mm_or_si128(
                        _mm_and_si128(_mm_slli_si128::<2>(v), m2),
                        _mm_and_si128(_mm_slli_si128::<3>(v), m3),
                    ),
                );
                _mm_storeu_si128(
                    rgba.as_mut_ptr().add(i * 4).cast(),
                    _mm_or_si128(spread, alpha),
                );
                i += 4;
            }
        }
        rgb_to_rgba_scalar(&rgb[i * 3..pixels * 3], &mut rgba[i * 4..]);
    }
}

/// 256-bit bodies. Every function is always inlined into an entry point
/// with at least AVX2.
mod avx2 {
    use super::*;

    /// Across from four-byte pixels, eight taps per step, the rest as the
    /// 128-bit body does; keeps the first `O` sums of each output pixel.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn across<const O: usize, D: Dot>(
        taps: &FixedTaps,
        source: &[u8],
        out: &mut [i16],
    ) {
        let count = taps.starts.len();
        assert!(out.len() >= count * O);
        let len = taps.len;
        // SAFETY (whole body): the caller has AVX2 and `D`'s features.
        unsafe {
            let shuffle = _mm256_setr_epi8(
                0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15, 0, 4, 1, 5, 2, 6, 3, 7, 8,
                12, 9, 13, 10, 14, 11, 15,
            );
            // Each half of a 128-bit lane holds a pixel pair; pick its
            // weight pair: lane 0 pairs 0 and 1 (taps 0-3), lane 1 pairs 2
            // and 3 (taps 4-7).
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
                // Two sums, so that a fused multiply-add's latency does not
                // chain every step.
                let (mut wide_lo, mut wide_hi) = (_mm256_setzero_si256(), _mm256_setzero_si256());
                let mut t = 0;
                // Each 32-byte pixel load and 16-byte weight load ends
                // inside the window's `len` pixels and weights.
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
                    wide_lo = D::dot256(wide_lo, lo, wl);
                    wide_hi = D::dot256(wide_hi, hi, wh);
                    t += 8;
                }
                let wide = _mm256_add_epi32(wide_lo, wide_hi);
                let acc = _mm_add_epi32(
                    _mm_set1_epi32(-(RING_BIAS << 7)),
                    _mm_add_epi32(
                        _mm256_castsi256_si128(wide),
                        _mm256_extracti128_si256::<1>(wide),
                    ),
                );
                let acc = sse::across_rest::<D, ShufflePairs>(pixels, weights, t, acc);
                sse::store::<O>(out, i, count, acc);
            }
        }
    }

    /// Down one output row, sixteen columns per step, the rest as the
    /// 128-bit body does.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn down<D: Dot>(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
    ) {
        let len = out.len();
        assert!(weights.len() >= rows.len());
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        // SAFETY: checked above.
        unsafe {
            let x = down_16::<D>(ring, rows, weights, out, 0);
            sse::down_from::<D>(ring, rows, weights, out, x);
        }
    }

    /// Down columns `x..` sixteen per step; returns the first column left.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and `D`'s features. Every row in `rows` holds
    /// `out.len()` samples inside `ring`, and `weights` has one weight per
    /// row.
    #[inline(always)]
    pub(super) unsafe fn down_16<D: Dot>(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
        mut x: usize,
    ) -> usize {
        let len = out.len();
        let (base, o) = (ring.as_ptr(), out.as_mut_ptr());
        let n = rows.len();
        // SAFETY: every read is below `len` past a row's start, inside
        // `ring` by the caller's check; every write is below `len`.
        unsafe {
            while x + 16 <= len {
                let (mut lo, mut hi) = (
                    _mm256_set1_epi32(RING_BIAS << 14),
                    _mm256_set1_epi32(RING_BIAS << 14),
                );
                // Second sums for every other row pair, so that a fused
                // multiply-add's latency does not chain every step.
                let (mut lo2, mut hi2) = (_mm256_setzero_si256(), _mm256_setzero_si256());
                let mut k = 0;
                while k + 4 <= n {
                    let a = _mm256_loadu_si256(base.add(rows[k] + x).cast());
                    let b = _mm256_loadu_si256(base.add(rows[k + 1] + x).cast());
                    let c = _mm256_loadu_si256(base.add(rows[k + 2] + x).cast());
                    let d = _mm256_loadu_si256(base.add(rows[k + 3] + x).cast());
                    let w = _mm256_set1_epi32(pair(weights[k], weights[k + 1]));
                    let v = _mm256_set1_epi32(pair(weights[k + 2], weights[k + 3]));
                    // In each 128-bit lane: columns 0-3 (low) and 4-7
                    // (high) of that lane's eight.
                    lo = D::dot256(lo, _mm256_unpacklo_epi16(a, b), w);
                    hi = D::dot256(hi, _mm256_unpackhi_epi16(a, b), w);
                    lo2 = D::dot256(lo2, _mm256_unpacklo_epi16(c, d), v);
                    hi2 = D::dot256(hi2, _mm256_unpackhi_epi16(c, d), v);
                    k += 4;
                }
                let (mut lo, mut hi) = (_mm256_add_epi32(lo, lo2), _mm256_add_epi32(hi, hi2));
                if k + 2 <= n {
                    let a = _mm256_loadu_si256(base.add(rows[k] + x).cast());
                    let b = _mm256_loadu_si256(base.add(rows[k + 1] + x).cast());
                    let w = _mm256_set1_epi32(pair(weights[k], weights[k + 1]));
                    lo = D::dot256(lo, _mm256_unpacklo_epi16(a, b), w);
                    hi = D::dot256(hi, _mm256_unpackhi_epi16(a, b), w);
                    k += 2;
                }
                if k < n {
                    let a = _mm256_loadu_si256(base.add(rows[k] + x).cast());
                    let zero = _mm256_setzero_si256();
                    let w = _mm256_set1_epi32(pair(weights[k], 0));
                    lo = D::dot256(lo, _mm256_unpacklo_epi16(a, zero), w);
                    hi = D::dot256(hi, _mm256_unpackhi_epi16(a, zero), w);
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
        }
        x
    }
}
