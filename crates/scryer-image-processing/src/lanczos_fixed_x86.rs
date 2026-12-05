//! x86-64 forms of the fixed-point passes, picked at run time: SSE2 (the
//! x86-64 baseline, so every x86-64 host has one), SSSE3, AVX2, AVX2 with
//! AVX-VNNI, and AVX-512 (F, BW and VL). AVX-512 VNNI's fused multiply-add
//! was no clear gain over AVX-512's own on Intel or AMD, so it has no kernel.
//! SSE4.1 adds nothing these passes use faster than SSSE3 does, so it has
//! no kernel of its own.
//!
//! SSE2, SSSE3 and AVX-512 run the across pass on a row converted once into
//! 16-bit channel pairs; AVX-512 sums four outputs per 512-bit step. AVX2
//! and AVX-VNNI interleave the source bytes per output, which was faster on
//! the stills and no slower on the posters with a smaller peak; they read
//! RGB rows as they are, spreading each load, not the row. The down
//! pass is 128-bit for SSE2 and SSSE3, 256-bit for AVX2 and AVX-VNNI, and
//! 512-bit for AVX-512.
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
//! The bodies are generic over [`Dot`] and always inlined
//! into an entry point that enables the features, so one body serves every
//! kernel.

use std::arch::x86_64::*;

use super::{
    Across, FixedTaps, Paired, PairedTaps, Passes, RING_BIAS, across_scalar, down_one,
    pair_row_scalar, rgb_to_rgba_scalar, weight_pair as pair,
};

// SAFETY (every wrapper below): `Kernel::passes` hands these out only
// after detecting the features, and each body checks its slice bounds
// itself.
pub(super) const SSE2: Passes = Passes {
    across: Across::Paired(Paired {
        pair4: |row, pairs| unsafe { entry::sse2_pair::<4>(row, pairs) },
        pair3: |row, pairs| unsafe { entry::sse2_pair::<3>(row, pairs) },
        across4: |taps, pairs, out| unsafe { entry::sse2_across::<4>(taps, pairs, out) },
        across3: |taps, pairs, out| unsafe { entry::sse2_across::<3>(taps, pairs, out) },
    }),
    down: |ring, rows, weights, out| unsafe { entry::sse2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::sse2_widen(rgb, rgba) },
};

pub(super) const SSSE3: Passes = Passes {
    across: Across::Paired(Paired {
        pair4: |row, pairs| unsafe { entry::ssse3_pair::<4>(row, pairs) },
        pair3: |row, pairs| unsafe { entry::ssse3_pair::<3>(row, pairs) },
        across4: |taps, pairs, out| unsafe { entry::sse2_across::<4>(taps, pairs, out) },
        across3: |taps, pairs, out| unsafe { entry::sse2_across::<3>(taps, pairs, out) },
    }),
    down: |ring, rows, weights, out| unsafe { entry::sse2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
};

pub(super) const AVX2: Passes = Passes {
    across: Across::Colour {
        four: |taps, source, out| unsafe { entry::avx2_across::<3>(taps, source, out) },
        three: |taps, source, out| unsafe { entry::avx2_across_rgb(taps, source, out) },
    },
    down: |ring, rows, weights, out| unsafe { entry::avx2_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
};

pub(super) const AVX_VNNI: Passes = Passes {
    across: Across::Colour {
        four: |taps, source, out| unsafe { entry::avx_vnni_across::<3>(taps, source, out) },
        three: |taps, source, out| unsafe { entry::avx_vnni_across_rgb(taps, source, out) },
    },
    down: |ring, rows, weights, out| unsafe { entry::avx_vnni_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
};

/// [`AVX2`] with each RGB row first spread to RGBA, which the RGBA across
/// then reads: the path the harness times the direct RGB read against.
#[cfg(feature = "harness")]
pub(super) const AVX2_WIDENED: Passes = Passes {
    across: Across::Bytes {
        four: |taps, source, out| unsafe { entry::avx2_across::<4>(taps, source, out) },
        three: |taps, _, widened, out| unsafe { entry::avx2_across::<3>(taps, widened, out) },
        reads_widened: true,
    },
    ..AVX2
};

/// [`AVX_VNNI`] with each RGB row first spread to RGBA, as [`AVX2_WIDENED`].
#[cfg(feature = "harness")]
pub(super) const AVX_VNNI_WIDENED: Passes = Passes {
    across: Across::Bytes {
        four: |taps, source, out| unsafe { entry::avx_vnni_across::<4>(taps, source, out) },
        three: |taps, _, widened, out| unsafe { entry::avx_vnni_across::<3>(taps, widened, out) },
        reads_widened: true,
    },
    ..AVX_VNNI
};

pub(super) const AVX512: Passes = Passes {
    across: Across::Paired(Paired {
        pair4: |row, pairs| unsafe { entry::avx2_pair::<4>(row, pairs) },
        pair3: |row, pairs| unsafe { entry::avx2_pair::<3>(row, pairs) },
        across4: |taps, pairs, out| unsafe { entry::avx512_across::<4>(taps, pairs, out) },
        across3: |taps, pairs, out| unsafe { entry::avx512_across::<3>(taps, pairs, out) },
    }),
    down: |ring, rows, weights, out| unsafe { entry::avx512_down(ring, rows, weights, out) },
    widen: |rgb, rgba| unsafe { entry::ssse3_widen(rgb, rgba) },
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

/// Whether this host can run the AVX-512 passes: F, BW and VL, and AVX2.
pub(super) fn has_avx512() -> bool {
    has_avx2()
        && std::arch::is_x86_feature_detected!("avx512f")
        && std::arch::is_x86_feature_detected!("avx512bw")
        && std::arch::is_x86_feature_detected!("avx512vl")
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

/// The entry points: each enables its kernel's features and inlines the
/// shared bodies.
mod entry {
    use super::*;

    /// # Safety
    ///
    /// None beyond x86-64.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sse2_pair<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { sse::pair_sse2::<L>(row, pairs) }
    }

    /// # Safety
    ///
    /// None beyond x86-64.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn sse2_across<const O: usize>(
        taps: &PairedTaps,
        pairs: &[i16],
        out: &mut [i16],
    ) {
        // SAFETY: SSE2 is baseline on x86-64.
        unsafe { sse::across::<O, Madd>(taps, pairs, out) }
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
    pub(super) unsafe fn ssse3_pair<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        // SAFETY: SSSE3 is enabled here.
        unsafe { sse::pairs::<L>(row, pairs) }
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
    pub(super) unsafe fn avx2_pair<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        // SAFETY: AVX2 is enabled here.
        unsafe { avx2::pairs::<L>(row, pairs) }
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
    pub(super) unsafe fn avx2_across_rgb(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
        // SAFETY: AVX2 is enabled here.
        unsafe { avx2::across_rgb::<Madd>(taps, source, out) }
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
    pub(super) unsafe fn avx_vnni_across_rgb(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
        // SAFETY: AVX2 and AVX-VNNI are enabled here.
        unsafe { avx2::across_rgb::<AvxVnni>(taps, source, out) }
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

    /// # Safety
    ///
    /// The host has AVX-512F, BW and VL.
    #[target_feature(enable = "avx2,avx512f,avx512bw,avx512vl")]
    pub(super) unsafe fn avx512_across<const O: usize>(
        taps: &PairedTaps,
        pairs: &[i16],
        out: &mut [i16],
    ) {
        // SAFETY: the features are enabled here.
        unsafe { avx512::across::<O>(taps, pairs, out) }
    }

    /// # Safety
    ///
    /// The host has AVX-512F, BW and VL.
    #[target_feature(enable = "avx2,avx512f,avx512bw,avx512vl")]
    pub(super) unsafe fn avx512_down(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
    ) {
        // SAFETY: the features are enabled here.
        unsafe { avx512::down(ring, rows, weights, out) }
    }
}

/// `pshufb` masks taking pixels `first` and `first + 1` of `L` bytes each
/// to their pair: each channel of the two in turn, widened to 16 bits by a
/// zero high byte (`-1` selects zero). Channels past `L` come out zero.
#[inline(always)]
fn pair_mask<const L: usize>(first: usize) -> [i8; 16] {
    let mut mask = [-1i8; 16];
    for c in 0..L {
        mask[c * 4] = (first * L + c) as i8;
        mask[c * 4 + 2] = ((first + 1) * L + c) as i8;
    }
    mask
}

/// A `pshufb` mask taking the two RGB pixels from byte `at` to their pair,
/// as [`pair_mask`] does, the fourth channel zero.
#[inline(always)]
fn rgb_pair_mask(at: usize) -> [i8; 16] {
    let mut mask = [-1i8; 16];
    for c in 0..3 {
        mask[c * 4] = (at + c) as i8;
        mask[c * 4 + 2] = (at + 3 + c) as i8;
    }
    mask
}

/// Checks a paired across's slices: every window lies inside `pairs` and
/// `out` holds `O` samples per output.
#[inline(always)]
fn check_across<const O: usize>(taps: &PairedTaps, pairs: &[i16], out: &[i16]) {
    assert!(taps.len % 4 == 0 && taps.weights.len() == taps.starts.len() * taps.len / 2);
    assert!(
        taps.starts
            .iter()
            .all(|&s| s % 2 == 0 && (s + taps.len) * 4 <= pairs.len())
    );
    assert!(out.len() >= taps.starts.len() * O);
}

/// 128-bit bodies. Every function is always inlined into an entry point
/// with the features its `Dot` needs.
mod sse {
    use super::*;

    /// The across sums of one output pixel from four-byte pixels, from tap
    /// `t` on, added to `acc`: four taps per step, then two, then one, each
    /// pixel pair interleaved by one `pshufb` and widened with zero.
    ///
    /// # Safety
    ///
    /// The host has SSSE3 and `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn across_rest<D: Dot>(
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
            let interleave = _mm_setr_epi8(0, 4, 1, 5, 2, 6, 3, 7, 8, 12, 9, 13, 10, 14, 11, 15);
            let zero = _mm_setzero_si128();
            while t + 4 <= len {
                let paired = _mm_shuffle_epi8(_mm_loadu_si128(p.add(t * 4).cast()), interleave);
                let w = _mm_loadl_epi64(weights.as_ptr().add(t).cast());
                acc = D::dot128(
                    acc,
                    _mm_unpacklo_epi8(paired, zero),
                    _mm_shuffle_epi32::<0x00>(w),
                );
                acc = D::dot128(
                    acc,
                    _mm_unpackhi_epi8(paired, zero),
                    _mm_shuffle_epi32::<0x55>(w),
                );
                t += 4;
            }
            let two =
                |pixels: __m128i| _mm_unpacklo_epi8(_mm_shuffle_epi8(pixels, interleave), zero);
            while t + 2 <= len {
                let w = _mm_set1_epi32(pair(weights[t], weights[t + 1]));
                acc = D::dot128(acc, two(_mm_loadl_epi64(p.add(t * 4).cast())), w);
                t += 2;
            }
            if t < len {
                let bytes = u32::from_le_bytes(pixels[t * 4..t * 4 + 4].try_into().unwrap());
                let w = _mm_set1_epi32(pair(weights[t], 0));
                acc = D::dot128(acc, two(_mm_cvtsi32_si128(bytes as i32)), w);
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

    /// Across from the pairs, one output per step, two pairs (four taps)
    /// at a time in two sums.
    ///
    /// # Safety
    ///
    /// The host has `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn across<const O: usize, D: Dot>(
        taps: &PairedTaps,
        pairs: &[i16],
        out: &mut [i16],
    ) {
        check_across::<O>(taps, pairs, out);
        let (count, len) = (taps.starts.len(), taps.len);
        let (p, w) = (pairs.as_ptr(), taps.weights.as_ptr());
        // SAFETY: every window's pairs lie inside `pairs` and its weights
        // inside `weights`, by the check above; the caller has the
        // features.
        unsafe {
            for (i, &start) in taps.starts.iter().enumerate() {
                let (p, w) = (p.add(start * 4), w.add(i * len / 2));
                let (mut a, mut b) = (_mm_set1_epi32(-(RING_BIAS << 7)), _mm_setzero_si128());
                let mut t = 0;
                while t < len {
                    let weights = _mm_loadl_epi64(w.add(t / 2).cast());
                    a = D::dot128(
                        a,
                        _mm_loadu_si128(p.add(t * 4).cast()),
                        _mm_shuffle_epi32::<0x00>(weights),
                    );
                    b = D::dot128(
                        b,
                        _mm_loadu_si128(p.add(t * 4 + 8).cast()),
                        _mm_shuffle_epi32::<0x55>(weights),
                    );
                    t += 4;
                }
                store::<O>(out, i, count, _mm_add_epi32(a, b));
            }
        }
    }

    /// A row of `L`-byte pixels to its pairs, four pixels per step with
    /// two `pshufb`.
    ///
    /// # Safety
    ///
    /// The host has SSSE3.
    #[inline(always)]
    pub(super) unsafe fn pairs<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        let pixels = row.len() / L;
        assert!(pairs.len() >= pixels.next_multiple_of(2) * 4);
        let mut x = 0;
        // SAFETY: each 16-byte load ends inside `row` and each 32-byte
        // store inside `pairs`; the caller has SSSE3.
        unsafe {
            let (first, second) = (
                _mm_loadu_si128(pair_mask::<L>(0).as_ptr().cast()),
                _mm_loadu_si128(pair_mask::<L>(2).as_ptr().cast()),
            );
            while x * L + 16 <= row.len() {
                let v = _mm_loadu_si128(row.as_ptr().add(x * L).cast());
                let o = pairs.as_mut_ptr().add(x * 4);
                _mm_storeu_si128(o.cast(), _mm_shuffle_epi8(v, first));
                _mm_storeu_si128(o.add(8).cast(), _mm_shuffle_epi8(v, second));
                x += 4;
            }
        }
        pair_row_scalar::<L>(&row[x * L..pixels * L], &mut pairs[x * 4..]);
    }

    /// A row of `L`-byte pixels to its pairs, four pixels per step: RGB
    /// spread to four bytes a pixel first, as [`widen_sse2`] does, then
    /// each pair widened by unpacking with zero and its words interleaved.
    ///
    /// # Safety
    ///
    /// None beyond x86-64.
    #[inline(always)]
    pub(super) unsafe fn pair_sse2<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        let pixels = row.len() / L;
        assert!(pairs.len() >= pixels.next_multiple_of(2) * 4);
        let mut x = 0;
        // SAFETY: each 16-byte load ends inside `row` and each 32-byte
        // store inside `pairs`; SSE2 is baseline on x86-64.
        unsafe {
            let pixel = _mm_set_epi32(0, 0, 0, 0x00ff_ffff);
            let (m1, m2, m3) = (
                _mm_slli_si128::<4>(pixel),
                _mm_slli_si128::<8>(pixel),
                _mm_slli_si128::<12>(pixel),
            );
            let zero = _mm_setzero_si128();
            while x * L + 16 <= row.len() {
                let v = _mm_loadu_si128(row.as_ptr().add(x * L).cast());
                let v = if L == 4 {
                    v
                } else {
                    _mm_or_si128(
                        _mm_or_si128(
                            _mm_and_si128(v, pixel),
                            _mm_and_si128(_mm_slli_si128::<1>(v), m1),
                        ),
                        _mm_or_si128(
                            _mm_and_si128(_mm_slli_si128::<2>(v), m2),
                            _mm_and_si128(_mm_slli_si128::<3>(v), m3),
                        ),
                    )
                };
                let (lo, hi) = (_mm_unpacklo_epi8(v, zero), _mm_unpackhi_epi8(v, zero));
                let o = pairs.as_mut_ptr().add(x * 4);
                _mm_storeu_si128(o.cast(), _mm_unpacklo_epi16(lo, _mm_unpackhi_epi64(lo, lo)));
                _mm_storeu_si128(
                    o.add(8).cast(),
                    _mm_unpacklo_epi16(hi, _mm_unpackhi_epi64(hi, hi)),
                );
                x += 4;
            }
        }
        pair_row_scalar::<L>(&row[x * L..pixels * L], &mut pairs[x * 4..]);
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
                let acc = sse::across_rest::<D>(pixels, weights, t, acc);
                sse::store::<O>(out, i, count, acc);
            }
        }
    }

    /// Across from RGB pixels, keeping the three colour sums of each output
    /// pixel, with no copy of the row at four bytes a pixel. Eight taps per
    /// step: pixels 0-3 by a 16-byte load into the low lane and 4-7 by one
    /// ending at the step's last byte into the high lane, each pixel pair
    /// then spread to 16-bit channel pairs by one `vpshufb`. The four taps
    /// left in a window take one 16-byte load, from a copy of their 12
    /// bytes when 16 would run past the row.
    ///
    /// # Safety
    ///
    /// The host has AVX2 and `D`'s features.
    #[inline(always)]
    pub(super) unsafe fn across_rgb<D: Dot>(taps: &FixedTaps, source: &[u8], out: &mut [i16]) {
        let count = taps.starts.len();
        assert!(out.len() >= count * 3);
        let len = taps.len;
        if len % 4 != 0 {
            // Windows are padded to whole steps unless the source is
            // narrower than one: a few pixels a row.
            across_scalar::<3>(taps, source, out);
            return;
        }
        // SAFETY (whole body): the caller has AVX2 and `D`'s features.
        unsafe {
            let (low, high) = (rgb_pair_mask(0), rgb_pair_mask(6));
            let wide_low =
                _mm256_loadu2_m128i(rgb_pair_mask(4).as_ptr().cast(), low.as_ptr().cast());
            let wide_high =
                _mm256_loadu2_m128i(rgb_pair_mask(10).as_ptr().cast(), high.as_ptr().cast());
            let (low, high) = (
                _mm_loadu_si128(low.as_ptr().cast()),
                _mm_loadu_si128(high.as_ptr().cast()),
            );
            let low_pairs = _mm256_setr_epi32(0, 0, 0, 0, 2, 2, 2, 2);
            let high_pairs = _mm256_setr_epi32(1, 1, 1, 1, 3, 3, 3, 3);
            for (i, (&start, weights)) in taps
                .starts
                .iter()
                .zip(taps.weights.chunks_exact(len))
                .enumerate()
            {
                let pixels = &source[start * 3..][..len * 3];
                let p = pixels.as_ptr();
                let (mut wide_lo, mut wide_hi) = (_mm256_setzero_si256(), _mm256_setzero_si256());
                let mut t = 0;
                // Both pixel loads end inside the step's 24 bytes, and the
                // 16-byte weight load inside the window's weights.
                while t + 8 <= len {
                    let v = _mm256_loadu2_m128i(p.add(t * 3 + 8).cast(), p.add(t * 3).cast());
                    let w = _mm256_broadcastsi128_si256(_mm_loadu_si128(
                        weights.as_ptr().add(t).cast(),
                    ));
                    wide_lo = D::dot256(
                        wide_lo,
                        _mm256_shuffle_epi8(v, wide_low),
                        _mm256_permutevar8x32_epi32(w, low_pairs),
                    );
                    wide_hi = D::dot256(
                        wide_hi,
                        _mm256_shuffle_epi8(v, wide_high),
                        _mm256_permutevar8x32_epi32(w, high_pairs),
                    );
                    t += 8;
                }
                let wide = _mm256_add_epi32(wide_lo, wide_hi);
                let mut acc = _mm_add_epi32(
                    _mm_set1_epi32(-(RING_BIAS << 7)),
                    _mm_add_epi32(
                        _mm256_castsi256_si128(wide),
                        _mm256_extracti128_si256::<1>(wide),
                    ),
                );
                // `len` is a multiple of four, so four taps are left or none.
                if t < len {
                    let at = (start + t) * 3;
                    let four = if at + 16 <= source.len() {
                        _mm_loadu_si128(source.as_ptr().add(at).cast())
                    } else {
                        let mut copy = [0u8; 16];
                        copy[..12].copy_from_slice(&pixels[t * 3..t * 3 + 12]);
                        _mm_loadu_si128(copy.as_ptr().cast())
                    };
                    let w = _mm_loadl_epi64(weights.as_ptr().add(t).cast());
                    acc = D::dot128(
                        acc,
                        _mm_shuffle_epi8(four, low),
                        _mm_shuffle_epi32::<0x00>(w),
                    );
                    acc = D::dot128(
                        acc,
                        _mm_shuffle_epi8(four, high),
                        _mm_shuffle_epi32::<0x55>(w),
                    );
                }
                sse::store::<3>(out, i, count, acc);
            }
        }
    }

    /// A row of `L`-byte pixels to its pairs, four pixels per step: the
    /// sixteen bytes in both lanes, then one `vpshufb` makes the first pair
    /// in the low lane and the second in the high one.
    ///
    /// # Safety
    ///
    /// The host has AVX2.
    #[inline(always)]
    pub(super) unsafe fn pairs<const L: usize>(row: &[u8], pairs: &mut [i16]) {
        let pixels = row.len() / L;
        assert!(pairs.len() >= pixels.next_multiple_of(2) * 4);
        let mut x = 0;
        // SAFETY: each 16-byte load ends inside `row` and each 32-byte
        // store inside `pairs`; the caller has AVX2.
        unsafe {
            let mask = _mm256_loadu2_m128i(
                pair_mask::<L>(2).as_ptr().cast(),
                pair_mask::<L>(0).as_ptr().cast(),
            );
            while x * L + 16 <= row.len() {
                let v =
                    _mm256_broadcastsi128_si256(_mm_loadu_si128(row.as_ptr().add(x * L).cast()));
                _mm256_storeu_si256(
                    pairs.as_mut_ptr().add(x * 4).cast(),
                    _mm256_shuffle_epi8(v, mask),
                );
                x += 4;
            }
        }
        pair_row_scalar::<L>(&row[x * L..pixels * L], &mut pairs[x * 4..]);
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

/// 512-bit across. Always inlined into an entry point with AVX-512F, BW and
/// VL.
///
/// Down takes 32 columns per step on two accumulator chains, then finishes
/// the row on the 256-bit and 128-bit bodies.
mod avx512 {
    use super::*;

    /// `vpmaddwd` then `vpaddd` on 512-bit vectors.
    ///
    /// # Safety
    ///
    /// The host has AVX-512BW.
    #[inline(always)]
    unsafe fn dot512(acc: __m512i, a: __m512i, b: __m512i) -> __m512i {
        // SAFETY: the caller has AVX-512BW.
        unsafe { _mm512_add_epi32(acc, _mm512_madd_epi16(a, b)) }
    }

    /// Across from the pairs, four outputs per step, each four pairs (eight
    /// taps) at a time, the last four taps by a masked load; their sums
    /// folded into one vector and narrowed together. Up to three outputs
    /// left at the end of a row take the 256-bit body's way.
    ///
    /// # Safety
    ///
    /// The host has AVX-512F, BW and VL.
    #[inline(always)]
    pub(super) unsafe fn across<const O: usize>(
        taps: &PairedTaps,
        pairs: &[i16],
        out: &mut [i16],
    ) {
        check_across::<O>(taps, pairs, out);
        let (count, len) = (taps.starts.len(), taps.len);
        let (p, w) = (pairs.as_ptr(), taps.weights.as_ptr());
        // SAFETY: every window's pairs lie inside `pairs` and its weights
        // inside `weights`, by the check above, and masked loads read
        // nothing past their mask; the caller has the features.
        unsafe {
            let bias = _mm512_set1_epi32(-(RING_BIAS << 7) + 64);
            let zero = _mm512_setzero_si512();
            // Pixel `i * 3 + c` of four RGB outputs from their four lanes.
            let rgb = _mm256_setr_epi16(0, 1, 2, 4, 5, 6, 8, 9, 10, 12, 13, 14, 0, 0, 0, 0);
            // Pair `k` of a 128-bit weight load to the four channels of lane
            // `k`'s pair.
            let spread = _mm512_setr_epi32(0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3);
            let mut i = 0;
            while i + 4 <= count {
                let q = [0, 1, 2, 3].map(|k| p.add(taps.starts[i + k] * 4));
                let v = [0, 1, 2, 3].map(|k| w.add((i + k) * len / 2));
                let mut s = [zero; 4];
                let mut t = 0;
                while t + 8 <= len {
                    for k in 0..4 {
                        let weights =
                            _mm512_castsi128_si512(_mm_loadu_si128(v[k].add(t / 2).cast()));
                        s[k] = dot512(
                            s[k],
                            _mm512_loadu_si512(q[k].add(t * 4).cast()),
                            _mm512_permutexvar_epi32(spread, weights),
                        );
                    }
                    t += 8;
                }
                if t < len {
                    for k in 0..4 {
                        // Two pairs of weights; the masked pixels zero the
                        // lanes that would take the others.
                        let weights =
                            _mm512_castsi128_si512(_mm_loadl_epi64(v[k].add(t / 2).cast()));
                        s[k] = dot512(
                            s[k],
                            _mm512_maskz_loadu_epi32(0x00ff, q[k].add(t * 4).cast()),
                            _mm512_permutexvar_epi32(spread, weights),
                        );
                    }
                }
                // Lane `j` of output `k` is `s[k]` lane `j`: fold pairs of
                // lanes until lane `k` holds output `k`'s four sums.
                let u = _mm512_add_epi32(
                    _mm512_shuffle_i64x2::<0b01_00_01_00>(s[0], s[1]),
                    _mm512_shuffle_i64x2::<0b11_10_11_10>(s[0], s[1]),
                );
                let x = _mm512_add_epi32(
                    _mm512_shuffle_i64x2::<0b01_00_01_00>(s[2], s[3]),
                    _mm512_shuffle_i64x2::<0b11_10_11_10>(s[2], s[3]),
                );
                let sums = _mm512_add_epi32(
                    _mm512_shuffle_i64x2::<0b10_00_10_00>(u, x),
                    _mm512_shuffle_i64x2::<0b11_01_11_01>(u, x),
                );
                // Rounded and saturated as `vqrshrn_n_s32::<7>`, in order.
                let samples =
                    _mm512_cvtsepi32_epi16(_mm512_srai_epi32::<7>(_mm512_add_epi32(sums, bias)));
                let o = out.as_mut_ptr().add(i * O);
                if O == 4 {
                    _mm256_storeu_si256(o.cast(), samples);
                } else {
                    _mm256_mask_storeu_epi16(o, 0x0fff, _mm256_permutexvar_epi16(rgb, samples));
                }
                i += 4;
            }
            let bias = _mm_set1_epi32(-(RING_BIAS << 7));
            while i < count {
                let (pa, wa) = (p.add(taps.starts[i] * 4), w.add(i * len / 2));
                let first = _mm256_setr_epi32(0, 0, 0, 0, 1, 1, 1, 1);
                let mut a = _mm256_setzero_si256();
                let mut t = 0;
                while t < len {
                    let weights = _mm256_castsi128_si256(_mm_loadl_epi64(wa.add(t / 2).cast()));
                    a = Madd::dot256(
                        a,
                        _mm256_loadu_si256(pa.add(t * 4).cast()),
                        _mm256_permutevar8x32_epi32(weights, first),
                    );
                    t += 4;
                }
                let sums =
                    _mm_add_epi32(_mm256_castsi256_si128(a), _mm256_extracti128_si256::<1>(a));
                sse::store::<O>(out, i, count, _mm_add_epi32(bias, sums));
                i += 1;
            }
        }
    }

    /// Down one output row, thirty-two columns per step with two chains of
    /// sums, then sixteen and eight as the narrower bodies do.
    ///
    /// # Safety
    ///
    /// The host has AVX-512F and BW, and AVX2.
    #[inline(always)]
    pub(super) unsafe fn down(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        out: &mut [u8],
    ) {
        let len = out.len();
        assert!(weights.len() >= rows.len());
        assert!(rows.iter().all(|&r| r + len <= ring.len()));
        let (base, o) = (ring.as_ptr(), out.as_mut_ptr());
        let n = rows.len();
        let mut x = 0;
        // SAFETY: every read is below `len` past a row's start, inside
        // `ring` by the check above; every write is below `len`.
        unsafe {
            // Quadword 0 of each 128-bit lane, in order.
            let order = _mm512_setr_epi64(0, 2, 4, 6, 1, 3, 5, 7);
            let load = |k: usize, x: usize| _mm512_loadu_si512(base.add(rows[k] + x).cast());
            while x + 32 <= len {
                let (mut lo, mut hi) = (
                    _mm512_set1_epi32(RING_BIAS << 14),
                    _mm512_set1_epi32(RING_BIAS << 14),
                );
                let (mut lo2, mut hi2) = (_mm512_setzero_si512(), _mm512_setzero_si512());
                let mut k = 0;
                while k + 4 <= n {
                    let (a, b, c, d) = (load(k, x), load(k + 1, x), load(k + 2, x), load(k + 3, x));
                    let w = _mm512_set1_epi32(pair(weights[k], weights[k + 1]));
                    let v = _mm512_set1_epi32(pair(weights[k + 2], weights[k + 3]));
                    lo = dot512(lo, _mm512_unpacklo_epi16(a, b), w);
                    hi = dot512(hi, _mm512_unpackhi_epi16(a, b), w);
                    lo2 = dot512(lo2, _mm512_unpacklo_epi16(c, d), v);
                    hi2 = dot512(hi2, _mm512_unpackhi_epi16(c, d), v);
                    k += 4;
                }
                let (mut lo, mut hi) = (_mm512_add_epi32(lo, lo2), _mm512_add_epi32(hi, hi2));
                if k + 2 <= n {
                    let (a, b) = (load(k, x), load(k + 1, x));
                    let w = _mm512_set1_epi32(pair(weights[k], weights[k + 1]));
                    lo = dot512(lo, _mm512_unpacklo_epi16(a, b), w);
                    hi = dot512(hi, _mm512_unpackhi_epi16(a, b), w);
                    k += 2;
                }
                if k < n {
                    let (a, zero) = (load(k, x), _mm512_setzero_si512());
                    let w = _mm512_set1_epi32(pair(weights[k], 0));
                    lo = dot512(lo, _mm512_unpacklo_epi16(a, zero), w);
                    hi = dot512(hi, _mm512_unpackhi_epi16(a, zero), w);
                }
                let round = _mm512_set1_epi32(1 << 20);
                let lo = _mm512_srai_epi32::<21>(_mm512_add_epi32(lo, round));
                let hi = _mm512_srai_epi32::<21>(_mm512_add_epi32(hi, round));
                // Per lane: that lane's eight columns in order.
                let words = _mm512_packs_epi32(lo, hi);
                let bytes = _mm512_packus_epi16(words, words);
                let ordered = _mm512_permutexvar_epi64(order, bytes);
                _mm256_storeu_si256(o.add(x).cast(), _mm512_castsi512_si256(ordered));
                x += 32;
            }
            let x = avx2::down_16::<Madd>(ring, rows, weights, out, x);
            sse::down_from::<Madd>(ring, rows, weights, out, x);
        }
    }
}
