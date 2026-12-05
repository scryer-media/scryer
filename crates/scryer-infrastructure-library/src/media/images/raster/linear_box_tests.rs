//! The row-at-a-time box resize against `processor::resize_rgba_linear_box`,
//! and the sRGB encoder against the per-sample `powf` form.

use image::RgbaImage;

use super::Rgba8View;
use super::linear_box::{SrgbEncoder, linear_to_srgb_u8_reference, resize_many};
use crate::media::images::processor;

fn picture(width: u32, height: u32, alpha: impl Fn(u32, u32) -> u8) -> RgbaImage {
    let mut state = 0x2545_F491u32;
    RgbaImage::from_fn(width, height, |x, y| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let [a, b, _, _] = state.to_le_bytes();
        image::Rgba([a, (x * 255 / width) as u8, b, alpha(x, y)])
    })
}

/// Smooth shading, a hard-edged disc and bar, and grain; opaque.
fn photo_like(width: u32, height: u32) -> RgbaImage {
    let mut state = 0x9E37_79B9u32;
    RgbaImage::from_fn(width, height, |x, y| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        let (u, v) = (x as f32 / width as f32, y as f32 / height as f32);
        let shade = 0.5 + 0.25 * (u * 7.0).sin() * (v * 5.0).cos() + 0.2 * (1.0 - v);
        let grain = ((state & 0x1f) as f32 - 15.5) / 255.0;
        let mut rgb = [shade * 0.9, shade * 0.75, shade * 0.6];
        if (u - 0.3).hypot(v - 0.35) < 0.12 {
            rgb = [0.95, 0.9, 0.7];
        }
        if (0.55..0.62).contains(&u) && v > 0.2 {
            rgb = [0.08, 0.1, 0.15];
        }
        let level = |c: f32| ((c + grain).clamp(0.0, 1.0) * 255.0).round() as u8;
        image::Rgba([level(rgb[0]), level(rgb[1]), level(rgb[2]), 255])
    })
}

fn sources() -> Vec<(&'static str, RgbaImage)> {
    vec![
        ("opaque", picture(203, 157, |_, _| 255)),
        (
            "translucent",
            picture(203, 157, |x, y| ((x * 7 + y * 3) % 256) as u8),
        ),
        (
            "holes",
            picture(
                203,
                157,
                |x, y| if (x / 9 + y / 7) % 3 == 0 { 0 } else { 255 },
            ),
        ),
        ("clear", picture(64, 48, |_, _| 0)),
        ("photo-like", photo_like(600, 900)),
    ]
}

#[test]
fn resizes_match_the_processor_byte_for_byte() {
    for (name, source) in sources() {
        let (w, h) = source.dimensions();
        let view = Rgba8View::new(w, h, source.as_raw()).unwrap();
        let mut sizes = vec![(w, h / 3), (w / 2, h), (1, 1), (w - 1, h - 1)];
        for width in [w / 2, w / 3, w / 7, 25, 3] {
            sizes.push((width, processor::scaled_height(w, h, width)));
        }
        let resized = resize_many(view, &sizes);
        for ((width, height), new) in sizes.into_iter().zip(resized) {
            let old = processor::resize_rgba_linear_box(&source, width, height).unwrap();
            assert_eq!(
                new.as_bytes(),
                old.as_raw().as_slice(),
                "{name} {width}x{height}"
            );
        }
    }
}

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
