//! x86-64 forms of the premultiplied passes: SSE2, which every x86-64 host
//! has, and AVX2 for the across and down passes. They do the same integer
//! arithmetic as the scalar passes, wrapping the same way, and the same
//! `f32` operations one at a time, so they give the same bytes.
//!
//! `pmaddwd` multiplies pairs of 16-bit values and adds each pair, so the
//! across pass interleaves two pixels channel by channel against their two
//! weights, and the down pass two ring rows column by column.

use std::arch::x86_64::*;

use super::{
    AlphaPasses, DOWN_BIAS, FINE_BITS, FULL, FixedTaps, WEIGHT_BITS, down_from, premultiply_scalar,
    unpremultiply_scalar,
};
use crate::lanczos_fixed::weight_pair as pair;

// SAFETY (every wrapper below): `Kernel::alpha_passes` hands the AVX2 ones
// out only after detecting AVX2, SSE2 is part of every x86-64 target, and
// each body checks its slice bounds itself.
pub(super) const SSE2: AlphaPasses = AlphaPasses {
    premultiply: |rgba, out| unsafe { sse::premultiply(rgba, out) },
    across: |taps, whole, lanes, out| unsafe { sse::across(taps, whole, lanes, out) },
    down: |ring, rows, weights, whole, out| unsafe { sse::down(ring, rows, weights, whole, out) },
    unpremultiply: |sums, out| unsafe { sse::unpremultiply(sums, out) },
};

pub(super) const AVX2: AlphaPasses = AlphaPasses {
    premultiply: |rgba, out| unsafe { sse::premultiply(rgba, out) },
    across: |taps, whole, lanes, out| unsafe { avx2::across(taps, whole, lanes, out) },
    down: |ring, rows, weights, whole, out| unsafe { avx2::down(ring, rows, weights, whole, out) },
    unpremultiply: |sums, out| unsafe { sse::unpremultiply(sums, out) },
};

/// The window checks every across body relies on.
fn check_across(taps: &FixedTaps, whole: &[u16], lanes: &[i16], out: &[i16]) {
    let (count, len) = (taps.starts.len(), taps.len);
    assert!(taps.weights.len() >= count * len);
    assert!(whole.is_empty() || whole.len() >= count);
    assert!(out.len() >= count * 8);
    assert!(taps.starts.iter().all(|&s| (s + len) * 4 <= lanes.len()));
    assert!(whole.iter().all(|&k| usize::from(k) < len));
}

/// The row checks every down body relies on.
fn check_down(ring: &[i16], rows: &[usize], weights: &[i16], whole: Option<usize>, len: usize) {
    assert!(weights.len() >= rows.len());
    assert!(
        rows.iter()
            .chain(&whole)
            .all(|&r| r + 2 * len <= ring.len())
    );
}

mod sse {
    use super::*;

    /// Four pixels per step: each pixel's alpha spread over its colour
    /// lanes and 255 over its alpha lane, then one 16-bit multiply.
    ///
    /// # Safety
    ///
    /// SSE2, which every x86-64 host has.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn premultiply(rgba: &[u8], out: &mut [i16]) {
        let pixels = rgba.len() / 4;
        assert!(out.len() >= pixels * 4);
        let mut x = 0;
        // SAFETY: each load and store covers four whole pixels inside the
        // slices.
        unsafe {
            let zero = _mm_setzero_si128();
            // `c * a` fits a `u16`; flipping the top bit takes 32768.
            let flip = _mm_set1_epi16(-32768);
            let colour = _mm_set_epi16(0, -1, -1, -1, 0, -1, -1, -1);
            let full = _mm_set_epi16(255, 0, 0, 0, 255, 0, 0, 0);
            let lanes = |v: __m128i| {
                let a = _mm_shufflehi_epi16::<0xff>(_mm_shufflelo_epi16::<0xff>(v));
                let by = _mm_or_si128(_mm_and_si128(a, colour), full);
                _mm_xor_si128(_mm_mullo_epi16(v, by), flip)
            };
            while x + 4 <= pixels {
                let v = _mm_loadu_si128(rgba.as_ptr().add(x * 4).cast());
                let o = out.as_mut_ptr().add(x * 4);
                _mm_storeu_si128(o.cast(), lanes(_mm_unpacklo_epi8(v, zero)));
                _mm_storeu_si128(o.add(8).cast(), lanes(_mm_unpackhi_epi8(v, zero)));
                x += 4;
            }
        }
        premultiply_scalar(&rgba[x * 4..pixels * 4], &mut out[x * 4..]);
    }

    /// Four lanes at a whole (negated) weight, from the low four of `v`.
    #[inline(always)]
    pub(super) unsafe fn whole(v: __m128i) -> __m128i {
        // SAFETY: SSE2.
        unsafe {
            let wide = _mm_srai_epi32::<16>(_mm_unpacklo_epi16(v, v));
            _mm_sub_epi32(_mm_setzero_si128(), _mm_slli_epi32::<{ WEIGHT_BITS }>(wide))
        }
    }

    /// Taps `t..len` of one window into `acc`: two pixels per `pmaddwd`,
    /// their eight lanes interleaved channel by channel, the last tap
    /// alone.
    ///
    /// # Safety
    ///
    /// `window` holds `len` pixels' lanes and `weights` `len` weights.
    #[inline(always)]
    pub(super) unsafe fn taps_from(
        window: *const i16,
        weights: *const i16,
        mut t: usize,
        len: usize,
        mut acc: __m128i,
    ) -> __m128i {
        // SAFETY: every load ends inside the window, by the caller.
        unsafe {
            while t + 2 <= len {
                let v = _mm_loadu_si128(window.add(t * 4).cast());
                let pixels = _mm_unpacklo_epi16(v, _mm_unpackhi_epi64(v, v));
                let w = _mm_set1_epi32(pair(*weights.add(t), *weights.add(t + 1)));
                acc = _mm_add_epi32(acc, _mm_madd_epi16(pixels, w));
                t += 2;
            }
            if t < len {
                let v = _mm_loadl_epi64(window.add(t * 4).cast());
                let pixels = _mm_unpacklo_epi16(v, _mm_setzero_si128());
                let w = _mm_set1_epi32(pair(*weights.add(t), 0));
                acc = _mm_add_epi32(acc, _mm_madd_epi16(pixels, w));
            }
            acc
        }
    }

    /// Output `i`'s four sums to its ring halves, as `split_ring` makes
    /// them.
    #[inline(always)]
    pub(super) unsafe fn store_ring(out: &mut [i16], i: usize, sums: __m128i) {
        let (coarse, fine) = out.split_at_mut(out.len() / 2);
        // SAFETY: the caller checked `out` holds every output's halves.
        unsafe {
            let round = _mm_set1_epi32(1 << (WEIGHT_BITS - FINE_BITS));
            let steps =
                _mm_srai_epi32::<{ WEIGHT_BITS + 1 - FINE_BITS }>(_mm_sub_epi32(round, sums));
            let high = _mm_srai_epi32::<{ FINE_BITS }>(steps);
            let low = _mm_and_si128(steps, _mm_set1_epi32((1 << FINE_BITS) - 1));
            _mm_storel_epi64(
                coarse.as_mut_ptr().add(i * 4).cast(),
                _mm_packs_epi32(high, high),
            );
            _mm_storel_epi64(
                fine.as_mut_ptr().add(i * 4).cast(),
                _mm_packs_epi32(low, low),
            );
        }
    }

    /// One output per step.
    ///
    /// # Safety
    ///
    /// SSE2, which every x86-64 host has.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn across(
        taps: &FixedTaps,
        whole_taps: &[u16],
        lanes: &[i16],
        out: &mut [i16],
    ) {
        check_across(taps, whole_taps, lanes, out);
        let len = taps.len;
        // SAFETY: every window's lanes lie inside `lanes` and its weights
        // inside `weights`, by the check above.
        unsafe {
            for (i, &start) in taps.starts.iter().enumerate() {
                let window = lanes.as_ptr().add(start * 4);
                let acc = match whole_taps.get(i) {
                    Some(&k) => whole(_mm_loadl_epi64(window.add(usize::from(k) * 4).cast())),
                    None => _mm_setzero_si128(),
                };
                let sums = taps_from(window, taps.weights.as_ptr().add(i * len), 0, len, acc);
                store_ring(out, i, sums);
            }
        }
    }

    /// Columns `x..` eight at a time; returns the first column left.
    ///
    /// # Safety
    ///
    /// The rows were checked as [`check_down`] does.
    #[inline(always)]
    pub(super) unsafe fn down_8(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        whole_row: Option<usize>,
        out: &mut [i32],
        mut x: usize,
    ) -> usize {
        let len = out.len();
        let (base, n) = (ring.as_ptr(), rows.len());
        // SAFETY: every read is below `2 * len` past a row's start, inside
        // `ring` by the caller's check; every write is below `len`.
        unsafe {
            let load = |r: usize, x: usize| _mm_loadu_si128(base.add(r + x).cast());
            let half = _mm_set1_epi32(1 << (FINE_BITS - 1));
            while x + 8 <= len {
                // Coarse low and high columns, then fine.
                let mut s = [_mm_setzero_si128(); 4];
                if let Some(r) = whole_row {
                    let (c, f) = (load(r, x), load(r + len, x));
                    s = [
                        whole(c),
                        whole(_mm_unpackhi_epi64(c, c)),
                        whole(f),
                        whole(_mm_unpackhi_epi64(f, f)),
                    ];
                }
                let mut k = 0;
                while k < n {
                    let (w, second) = if k + 1 < n {
                        (pair(weights[k], weights[k + 1]), Some(rows[k + 1]))
                    } else {
                        (pair(weights[k], 0), None)
                    };
                    let w = _mm_set1_epi32(w);
                    for (half_row, sums) in [(0, 0), (len, 2)] {
                        let a = load(rows[k] + half_row, x);
                        let b = second.map_or(_mm_setzero_si128(), |r| load(r + half_row, x));
                        s[sums] =
                            _mm_add_epi32(s[sums], _mm_madd_epi16(_mm_unpacklo_epi16(a, b), w));
                        s[sums + 1] =
                            _mm_add_epi32(s[sums + 1], _mm_madd_epi16(_mm_unpackhi_epi16(a, b), w));
                    }
                    k += 2;
                }
                let join = |c, f| {
                    _mm_add_epi32(c, _mm_srai_epi32::<{ FINE_BITS }>(_mm_add_epi32(f, half)))
                };
                let o = out.as_mut_ptr().add(x);
                _mm_storeu_si128(o.cast(), join(s[0], s[2]));
                _mm_storeu_si128(o.add(4).cast(), join(s[1], s[3]));
                x += 8;
            }
        }
        x
    }

    /// # Safety
    ///
    /// SSE2, which every x86-64 host has.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn down(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        whole_row: Option<usize>,
        out: &mut [i32],
    ) {
        check_down(ring, rows, weights, whole_row, out.len());
        // SAFETY: checked above.
        let x = unsafe { down_8(ring, rows, weights, whole_row, out, 0) };
        down_from(ring, rows, weights, whole_row, out, x);
    }

    /// `x` clamped to `[0, top]` lane by lane, without SSE4.1's `pminsd`.
    #[inline(always)]
    unsafe fn clamp(x: __m128i, top: __m128i) -> __m128i {
        // SAFETY: SSE2.
        unsafe {
            let x = _mm_and_si128(x, _mm_cmpgt_epi32(x, _mm_setzero_si128()));
            let over = _mm_cmpgt_epi32(x, top);
            _mm_or_si128(_mm_and_si128(over, top), _mm_andnot_si128(over, x))
        }
    }

    /// One pixel per vector, four per step; `f32` operations one at a
    /// time, as the scalar pass does them.
    ///
    /// # Safety
    ///
    /// SSE2, which every x86-64 host has.
    #[target_feature(enable = "sse2")]
    pub(super) unsafe fn unpremultiply(sums: &[i32], out: &mut [u8]) {
        let pixels = sums.len() / 4;
        assert!(out.len() >= pixels * 4);
        let mut x = 0;
        // SAFETY: each load and store covers four whole pixels inside the
        // slices.
        unsafe {
            let (bias, full) = (_mm_set1_epi32(DOWN_BIAS), _mm_set1_epi32(FULL));
            let (scale, half) = (_mm_set1_ps(255.0), _mm_set1_ps(0.5));
            let to_byte = _mm_set1_ps(1.0 / 4_177_920.0);
            let alpha_lane = _mm_set_epi32(-1, 0, 0, 0);
            let pixel = |s: __m128i| {
                let d = _mm_sub_epi32(bias, s);
                let alpha = clamp(_mm_shuffle_epi32::<0xff>(d), full);
                let a = _mm_cvtepi32_ps(alpha);
                let colour = _mm_cvtepi32_ps(clamp(d, alpha));
                // With no alpha the division is NaN, and `minps` gives 255;
                // the mask below makes the pixel zeros.
                let level = _mm_cvttps_epi32(_mm_min_ps(
                    _mm_add_ps(_mm_div_ps(_mm_mul_ps(colour, scale), a), half),
                    scale,
                ));
                let alpha_byte = _mm_cvttps_epi32(_mm_add_ps(_mm_mul_ps(a, to_byte), half));
                let bytes = _mm_or_si128(
                    _mm_andnot_si128(alpha_lane, level),
                    _mm_and_si128(alpha_lane, alpha_byte),
                );
                _mm_andnot_si128(_mm_cmpeq_epi32(alpha, _mm_setzero_si128()), bytes)
            };
            while x + 4 <= pixels {
                let p = sums.as_ptr().add(x * 4);
                let load = |k: usize| pixel(_mm_loadu_si128(p.add(k * 4).cast()));
                let words = (
                    _mm_packs_epi32(load(0), load(1)),
                    _mm_packs_epi32(load(2), load(3)),
                );
                _mm_storeu_si128(
                    out.as_mut_ptr().add(x * 4).cast(),
                    _mm_packus_epi16(words.0, words.1),
                );
                x += 4;
            }
        }
        unpremultiply_scalar(&sums[x * 4..pixels * 4], &mut out[x * 4..pixels * 4]);
    }
}

mod avx2 {
    use super::*;

    /// One output per step, four taps per 256-bit `vpmaddwd` on two chains
    /// of sums, the rest of the window as the 128-bit body takes it.
    ///
    /// # Safety
    ///
    /// The host has AVX2.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn across(
        taps: &FixedTaps,
        whole_taps: &[u16],
        lanes: &[i16],
        out: &mut [i16],
    ) {
        check_across(taps, whole_taps, lanes, out);
        let len = taps.len;
        // SAFETY: every window's lanes lie inside `lanes` and its weights
        // inside `weights`, by the check above; the host has AVX2.
        unsafe {
            // Weight pair 0 to the low lane's four channels, pair 1 to the
            // high lane's.
            let spread = _mm256_setr_epi32(0, 0, 0, 0, 1, 1, 1, 1);
            for (i, &start) in taps.starts.iter().enumerate() {
                let window = lanes.as_ptr().add(start * 4);
                let weights = taps.weights.as_ptr().add(i * len);
                let mut a = _mm256_setzero_si256();
                let mut b = _mm256_setzero_si256();
                let step = |t: usize, acc: __m256i| {
                    let v = _mm256_loadu_si256(window.add(t * 4).cast());
                    let pixels = _mm256_unpacklo_epi16(v, _mm256_unpackhi_epi64(v, v));
                    let w = _mm256_castsi128_si256(_mm_loadl_epi64(weights.add(t).cast()));
                    _mm256_add_epi32(
                        acc,
                        _mm256_madd_epi16(pixels, _mm256_permutevar8x32_epi32(w, spread)),
                    )
                };
                let mut t = 0;
                while t + 8 <= len {
                    a = step(t, a);
                    b = step(t + 4, b);
                    t += 8;
                }
                if t + 4 <= len {
                    a = step(t, a);
                    t += 4;
                }
                let ab = _mm256_add_epi32(a, b);
                let acc = _mm_add_epi32(
                    _mm256_castsi256_si128(ab),
                    _mm256_extracti128_si256::<1>(ab),
                );
                let acc = match whole_taps.get(i) {
                    Some(&k) => _mm_add_epi32(
                        acc,
                        sse::whole(_mm_loadl_epi64(window.add(usize::from(k) * 4).cast())),
                    ),
                    None => acc,
                };
                sse::store_ring(out, i, sse::taps_from(window, weights, t, len, acc));
            }
        }
    }

    /// Sixteen columns per step, then eight as the 128-bit body does.
    ///
    /// # Safety
    ///
    /// The host has AVX2.
    #[target_feature(enable = "avx2")]
    pub(super) unsafe fn down(
        ring: &[i16],
        rows: &[usize],
        weights: &[i16],
        whole_row: Option<usize>,
        out: &mut [i32],
    ) {
        let len = out.len();
        check_down(ring, rows, weights, whole_row, len);
        let (base, n) = (ring.as_ptr(), rows.len());
        let mut x = 0;
        // SAFETY: every read is below `2 * len` past a row's start, inside
        // `ring` by the check above; every write is below `len`; the host
        // has AVX2.
        unsafe {
            let load = |r: usize, x: usize| _mm256_loadu_si256(base.add(r + x).cast());
            let half = _mm256_set1_epi32(1 << (FINE_BITS - 1));
            let whole = |v: __m256i| {
                let wide = _mm256_srai_epi32::<16>(_mm256_unpacklo_epi16(v, v));
                let high = _mm256_srai_epi32::<16>(_mm256_unpackhi_epi16(v, v));
                let neg = |w: __m256i| {
                    _mm256_sub_epi32(
                        _mm256_setzero_si256(),
                        _mm256_slli_epi32::<{ WEIGHT_BITS }>(w),
                    )
                };
                (neg(wide), neg(high))
            };
            while x + 16 <= len {
                // Per 128-bit lane: coarse columns 0-3 and 4-7, then fine.
                let mut s = [_mm256_setzero_si256(); 4];
                if let Some(r) = whole_row {
                    let (c, f) = (whole(load(r, x)), whole(load(r + len, x)));
                    s = [c.0, c.1, f.0, f.1];
                }
                let mut k = 0;
                while k < n {
                    let (w, second) = if k + 1 < n {
                        (pair(weights[k], weights[k + 1]), Some(rows[k + 1]))
                    } else {
                        (pair(weights[k], 0), None)
                    };
                    let w = _mm256_set1_epi32(w);
                    for (half_row, sums) in [(0, 0), (len, 2)] {
                        let a = load(rows[k] + half_row, x);
                        let b = second.map_or(_mm256_setzero_si256(), |r| load(r + half_row, x));
                        s[sums] = _mm256_add_epi32(
                            s[sums],
                            _mm256_madd_epi16(_mm256_unpacklo_epi16(a, b), w),
                        );
                        s[sums + 1] = _mm256_add_epi32(
                            s[sums + 1],
                            _mm256_madd_epi16(_mm256_unpackhi_epi16(a, b), w),
                        );
                    }
                    k += 2;
                }
                let join = |c, f| {
                    _mm256_add_epi32(
                        c,
                        _mm256_srai_epi32::<{ FINE_BITS }>(_mm256_add_epi32(f, half)),
                    )
                };
                let (lo, hi) = (join(s[0], s[2]), join(s[1], s[3]));
                // Lane-wise unpacks: columns 0-3, 8-11 in `lo`, 4-7, 12-15
                // in `hi`.
                let o = out.as_mut_ptr().add(x);
                _mm256_storeu_si256(o.cast(), _mm256_permute2x128_si256::<0x20>(lo, hi));
                _mm256_storeu_si256(o.add(8).cast(), _mm256_permute2x128_si256::<0x31>(lo, hi));
                x += 16;
            }
            x = sse::down_8(ring, rows, weights, whole_row, out, x);
        }
        down_from(ring, rows, weights, whole_row, out, x);
    }
}
