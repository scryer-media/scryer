//! The row-at-a-time box resize against `processor::resize_rgba_linear_box`.

use image::RgbaImage;
use scryer_image_processing::Rgba8View;
use scryer_image_processing::linear_box::resize_many;

use super::processor;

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
