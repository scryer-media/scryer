//! The sRGB encoder against the per-sample `powf` form, and the NEON
//! across pass against its scalar form.

use super::linear_box::{SrgbEncoder, linear_to_srgb_u8_reference};

#[test]
fn encoder_matches_powf_around_every_level_and_across_the_range() {
    let encoder = SrgbEncoder::get();
    let check = |value: f32| {
        assert_eq!(
            encoder.encode(value),
            linear_to_srgb_u8_reference(value),
            "{value:e} ({:#x})",
            value.to_bits()
        );
    };
    for value in [0.0, -0.0, 1.0, 0.0031308, f32::MIN_POSITIVE, 1e-45] {
        check(value);
    }
    let one = 1f32.to_bits();
    // Each level's boundary and its neighbours.
    for level in 1..=255u8 {
        let (mut lo, mut hi) = (0u32, one);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if linear_to_srgb_u8_reference(f32::from_bits(mid)) >= level {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        for bits in lo.saturating_sub(8)..=(lo + 8).min(one) {
            check(f32::from_bits(bits));
        }
    }
    for bits in (0..=one).step_by(997) {
        check(f32::from_bits(bits));
    }
}

/// Every `f32` the resize can pass to the encoder: all of `[0, 1]`.
#[test]
#[ignore = "exhaustive; about a billion powf calls, run under a release profile"]
fn encoder_matches_powf_for_every_input() {
    let encoder = SrgbEncoder::get();
    let mismatches = (0..=1f32.to_bits())
        .filter(|&bits| {
            let value = f32::from_bits(bits);
            encoder.encode(value) != linear_to_srgb_u8_reference(value)
        })
        .count();
    assert_eq!(mismatches, 0);
    assert_eq!(encoder.encode(-0.0), linear_to_srgb_u8_reference(-0.0));
    println!("checked {} inputs", u64::from(1f32.to_bits()) + 2);
}

/// The portable across pass, which hosts without NEON run, gives the same
/// bits as the NEON one on every tap shape the box filter makes.
#[cfg(target_arch = "aarch64")]
#[test]
fn across_pass_matches_its_scalar_form_bit_for_bit() {
    use super::linear_box::{across, across_scalar, box_taps};
    let mut state = 0x1234_5678u32;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        f32::from_bits(0x3f80_0000 - (state >> 9)) // in (0, 1]
    };
    fn check<const C: usize>(from: u32, to: u32, next: &mut impl FnMut() -> f32) {
        let source: Vec<f32> = (0..from as usize * C).map(|_| next()).collect();
        let taps = box_taps(from, to);
        let (mut fast, mut plain) = (vec![0f32; to as usize * C], vec![0f32; to as usize * C]);
        across::<C>(&taps, &source, &mut fast);
        across_scalar::<C>(&taps, &source, &mut plain);
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(&fast), bits(&plain), "{C} channels, {from} to {to}");
    }
    for (from, to) in [
        (2000, 250),
        (2000, 70),
        (3840, 1280),
        (203, 202),
        (17, 1),
        (9, 9),
    ] {
        check::<3>(from, to, &mut next);
        check::<4>(from, to, &mut next);
    }
}
