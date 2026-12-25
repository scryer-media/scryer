use std::collections::BTreeMap;
use std::io::Cursor;
use std::sync::Arc;

use async_trait::async_trait;
use image::{ImageFormat, Rgb, RgbImage};
use scryer_application::AppResult;
use scryer_application::overlays::{
    MAX_COLLECTION_LOGO_BYTES, MAX_PUSH_BYTES, OverlayFields, OverlayMediaFacts,
    OverlayTemplateShape, PosterCountdownStyle, PosterOverlayEngine, PosterOverlayRenderRequest,
    PosterOverlayVariant, PushComposeRequest, PushComposeSource, PushImageFormat, PushShape,
    reasons,
};

use super::render::{
    COUNTDOWN_LANDSCAPE_TEMPLATE, COUNTDOWN_TEMPLATE, EPISODE_THUMBNAIL_HEIGHT,
    EPISODE_THUMBNAIL_WIDTH, POSTER_THUMBNAIL_HEIGHT, POSTER_THUMBNAIL_WIDTH, PushImage,
    description_exif, encode_image, encode_master, encode_push, normalize_collection_logo,
    pixel_identity,
};
use super::*;
use scryer_image_processing::{Rgba8, artwork};

/// `image`'s pixels as the image crate holds them.
fn rgba8(image: &image::RgbaImage) -> Rgba8 {
    Rgba8::from_vec(image.width(), image.height(), image.as_raw().clone()).unwrap()
}

/// `image`'s pixels as the `image` crate holds them.
fn rgba_image(image: Rgba8) -> image::RgbaImage {
    image::RgbaImage::from_raw(image.width(), image.height(), image.into_vec()).unwrap()
}

/// Pixel reads on a composite, as the `image` crate gives them.
trait ComposedPixels {
    fn get_pixel(&self, x: u32, y: u32) -> image::Rgba<u8>;
    fn pixels(&self) -> impl Iterator<Item = image::Rgba<u8>>;
}

impl ComposedPixels for Rgba8 {
    fn get_pixel(&self, x: u32, y: u32) -> image::Rgba<u8> {
        let start = (y as usize * self.width() as usize + x as usize) * 4;
        image::Rgba(self.as_bytes()[start..start + 4].try_into().unwrap())
    }

    fn pixels(&self) -> impl Iterator<Item = image::Rgba<u8>> {
        self.as_bytes()
            .as_chunks::<4>()
            .0
            .iter()
            .map(|pixel| image::Rgba(*pixel))
    }
}

/// `image` handed to the push encoder as owned pixels.
fn owned(image: image::RgbaImage) -> PushImage<'static> {
    PushImage::Owned(rgba8(&image))
}

/// `image` through the artwork resize every push copy is shrunk with.
fn artwork_resized(image: &image::RgbaImage, width: u32, height: u32) -> image::RgbaImage {
    rgba_image(artwork::resize(rgba8(image).view(), width, height).unwrap())
}

fn empty_values() -> BTreeMap<&'static str, String> {
    TEMPLATE_FIELDS
        .iter()
        .map(|field| (*field, String::new()))
        .collect()
}

fn values(pairs: &[(&'static str, &str)]) -> BTreeMap<&'static str, String> {
    let mut values = empty_values();
    for (key, value) in pairs {
        values.insert(key, value.to_string());
    }
    values
}

fn poster(format: ImageFormat, width: u32, height: u32) -> Vec<u8> {
    let image = RgbImage::from_fn(width, height, |x, y| {
        Rgb([(x % 256) as u8, (y % 256) as u8, 96])
    });
    let mut out = Cursor::new(Vec::new());
    image
        .write_to(&mut out, format)
        .expect("encode poster fixture");
    out.into_inner()
}

// ── Template substitution and conditionals ────────────────────────────────

const HEADER: &str =
    r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 150" data-scryer-version="1">"#;

fn template(body: &str) -> String {
    format!("{HEADER}{body}</svg>")
}

#[test]
fn placeholders_are_substituted_in_text_and_attributes() {
    let svg = template(r#"<text class="{{hdr}}">{{resolution_label}} / {{audio_label}}</text>"#);
    let out = preprocess(
        &svg,
        &values(&[
            ("hdr", "dv"),
            ("resolution_label", "4K"),
            ("audio_label", "DD+"),
        ]),
    )
    .expect("preprocess");
    assert!(out.contains(r#"class="dv""#), "{out}");
    assert!(out.contains(">4K / DD+</text>"), "{out}");
    assert!(
        !out.contains("data-scryer-version"),
        "contract attributes are stripped"
    );
}

#[test]
fn substituted_values_are_xml_escaped() {
    let svg = template("<text>{{edition_label}}</text>");
    let out =
        preprocess(&svg, &values(&[("edition_label", "<CUT & \"FINAL\">")])).expect("preprocess");
    assert!(out.contains("&lt;CUT &amp; &quot;FINAL&quot;&gt;"), "{out}");
}

#[test]
fn existing_entities_in_templates_are_left_alone() {
    let svg = template("<text>R&amp;D {{resolution}}</text>");
    let out = preprocess(&svg, &values(&[("resolution", "1080p")])).expect("preprocess");
    assert!(out.contains("R&amp;D 1080p"), "{out}");
}

#[test]
fn conditional_elements_render_only_when_the_field_matches() {
    let svg = template(concat!(
        r#"<g data-scryer-if="hdr=dv|hdr10plus"><text>HDR</text></g>"#,
        r#"<g data-scryer-if="hdr"><text>ANY</text></g>"#,
        r#"<g data-scryer-unless="hdr=dv"><text>NOT-DV</text></g>"#,
        r#"<rect data-scryer-if="resolution=2160p;hdr!=sdr" width="1" height="1"/>"#,
    ));

    let dv = preprocess(&svg, &values(&[("hdr", "dv"), ("resolution", "2160p")])).unwrap();
    assert!(dv.contains("HDR") && dv.contains("ANY") && !dv.contains("NOT-DV"));
    assert!(dv.contains("<rect"), "all clauses hold");

    let sdr = preprocess(&svg, &values(&[("hdr", "sdr"), ("resolution", "2160p")])).unwrap();
    assert!(!sdr.contains(">HDR<") && sdr.contains("ANY") && sdr.contains("NOT-DV"));
    assert!(
        !sdr.contains("<rect"),
        "one failing clause excludes the element"
    );

    let none = preprocess(&svg, &empty_values()).unwrap();
    assert!(!none.contains("ANY"), "a bare field tests for presence");
}

#[test]
fn excluded_subtrees_are_dropped_with_their_descendants() {
    let svg = template(
        r#"<g data-scryer-if="hdr=dv"><g><text>{{hdr_label}}</text></g></g><text>after</text>"#,
    );
    let out = preprocess(&svg, &empty_values()).unwrap();
    assert!(!out.contains("<g>"), "{out}");
    assert!(out.contains("after"), "{out}");
}

#[test]
fn contract_violations_are_rejected() {
    let cases = [
        ("unknown placeholder", template("<text>{{rating}}</text>")),
        ("unknown condition field", template(r#"<g data-scryer-if="rating=pg"/>"#)),
        ("empty condition", template(r#"<g data-scryer-if=" "/>"#)),
        ("unterminated placeholder", template("<text>{{hdr</text>")),
        ("image element", template(r#"<image href="file:///etc/passwd"/>"#)),
        (
            "missing version",
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1"/>"#.to_string(),
        ),
        (
            "future version",
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1 1" data-scryer-version="99"/>"#
                .to_string(),
        ),
        ("not svg", "<html data-scryer-version=\"1\"/>".to_string()),
    ];
    for (name, svg) in cases {
        assert!(validate(&svg).is_err(), "{name} should be rejected");
    }
}

#[test]
fn validation_checks_conditions_inside_branches_that_are_not_taken() {
    let svg = template(r#"<g data-scryer-if="hdr=dv"><g data-scryer-if="ratng"/></g>"#);
    assert!(validate(&svg).is_err());
}

#[test]
fn shipped_poster_template_satisfies_the_contract() {
    OverlayRenderer::new()
        .validate(POSTER_SHIPPED_TEMPLATE)
        .expect("built-in template must validate");
}

#[test]
fn shipped_episode_template_satisfies_the_contract_and_draws_on_a_still() {
    let renderer = OverlayRenderer::new();
    renderer
        .validate(EPISODE_SHIPPED_TEMPLATE)
        .expect("shipped episode template must validate");
    let original = poster(ImageFormat::Png, 1280, 720);
    let composed = renderer
        .compose(
            &original,
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .expect("compose");
    assert_eq!((composed.width(), composed.height()), (1280, 720));
    let source = image::load_from_memory(&original).unwrap().to_rgba8();
    // The resolution badge sits over the top-left corner.
    assert_ne!(composed.get_pixel(60, 40), *source.get_pixel(60, 40));
    // The bottom band is left to the countdown.
    for x in (0..1280).step_by(64) {
        assert_eq!(composed.get_pixel(x, 700), *source.get_pixel(x, 700));
    }
}

// ── Marker detection ──────────────────────────────────────────────────────

/// An opaque image of seeded noise: lossless copies of it grow with their
/// pixel count, and lossy ones differ from it.
fn noisy(width: u32, height: u32) -> image::RgbaImage {
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    image::RgbaImage::from_fn(width, height, |_, _| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        let [r, g, b, ..] = state.to_le_bytes();
        image::Rgba([r, g, b, 255])
    })
}

#[test]
fn webp_and_png_copies_carry_the_marker() {
    let image = noisy(40, 60);
    for format in [PushImageFormat::Webp, PushImageFormat::Png] {
        let plain = encode_image(rgba8(&image).view(), format, None).unwrap();
        assert!(!has_marker(&plain), "{format:?}");
        let marked = encode_image(rgba8(&image).view(), format, Some("abc123")).unwrap();
        assert!(has_marker(&marked), "{format:?}");
        assert_eq!(marker_input_hash(&marked).as_deref(), Some("abc123"));
    }
}

#[test]
fn webp_copies_are_lossy_and_close_to_the_source() {
    let image = image::RgbaImage::from_fn(64, 96, |x, y| {
        image::Rgba([(x * 4) as u8, (y * 2) as u8, 128, 255])
    });
    let webp = encode_image(rgba8(&image).view(), PushImageFormat::Webp, Some("h")).unwrap();
    assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);
    // A lossy VP8 bitstream, never VP8L.
    assert_eq!(&webp[12..16], b"VP8X");
    assert!(webp.windows(4).any(|chunk| chunk == b"VP8 "));
    assert!(!webp.windows(4).any(|chunk| chunk == b"VP8L"));
    let decoded = image::load_from_memory(&webp).unwrap().to_rgba8();
    assert_eq!(decoded.dimensions(), image.dimensions());
    let error: u64 = decoded
        .as_raw()
        .iter()
        .zip(image.as_raw())
        .map(|(a, b)| u64::from(a.abs_diff(*b)))
        .sum();
    let mean = error as f64 / image.as_raw().len() as f64;
    assert!(mean < 3.0, "mean error {mean}");
}

#[test]
fn png_copies_are_lossless_and_keep_alpha() {
    let mut image = noisy(64, 96);
    image.put_pixel(3, 5, image::Rgba([10, 20, 30, 40]));
    let png = encode_image(rgba8(&image).view(), PushImageFormat::Png, Some("h")).unwrap();
    assert_eq!(image::guess_format(&png).unwrap(), ImageFormat::Png);
    let decoded = image::load_from_memory(&png).unwrap().to_rgba8();
    assert_eq!(decoded, image, "every pixel survives");
}

/// A JPEG carrying the overlay marker, as another tool's render might.
fn marked_jpeg(width: u32, height: u32, input_hash: &str) -> Vec<u8> {
    let image = RgbImage::from_pixel(width, height, Rgb([90, 120, 150]));
    let mut out = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 90);
    image::ImageEncoder::set_exif_metadata(&mut encoder, super::render::marker_exif(input_hash))
        .unwrap();
    image::ImageEncoder::write_image(
        encoder,
        image.as_raw(),
        width,
        height,
        image::ExtendedColorType::Rgb8,
    )
    .unwrap();
    out
}

#[test]
fn add_marker_keeps_the_format() {
    let jpeg = poster(ImageFormat::Jpeg, 40, 60);
    assert!(add_marker(jpeg, "abc123").is_err(), "Scryer writes no JPEG");
    let marked = marked_jpeg(40, 60, "abc123");
    assert_eq!(image::guess_format(&marked).unwrap(), ImageFormat::Jpeg);
    assert_eq!(marker_input_hash(&marked).as_deref(), Some("abc123"));

    let webp = encode_image(rgba8(&noisy(20, 30)).view(), PushImageFormat::Webp, None).unwrap();
    let marked = add_marker(webp, "def456").expect("add marker");
    assert_eq!(image::guess_format(&marked).unwrap(), ImageFormat::WebP);
    assert_eq!(marker_input_hash(&marked).as_deref(), Some("def456"));

    let png = poster(ImageFormat::Png, 20, 30);
    let marked = add_marker(png, "ghi789").expect("add marker");
    assert_eq!(image::guess_format(&marked).unwrap(), ImageFormat::Png);
    assert_eq!(marker_input_hash(&marked).as_deref(), Some("ghi789"));
}

#[test]
fn unmarked_images_and_other_descriptions_are_not_markers() {
    assert!(!has_marker(&poster(ImageFormat::Png, 10, 10)));
    assert!(!has_marker(&poster(ImageFormat::Jpeg, 10, 10)));
    assert!(!has_marker(b"not an image"));
    assert!(!has_marker(&[]));

    let rgb = image::DynamicImage::ImageRgba8(noisy(10, 10)).to_rgb8();
    let mut described = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new(&mut described);
    image::ImageEncoder::set_exif_metadata(
        &mut encoder,
        description_exif(b"made with some editor"),
    )
    .unwrap();
    image::ImageEncoder::write_image(
        encoder,
        rgb.as_raw(),
        10,
        10,
        image::ExtendedColorType::Rgb8,
    )
    .unwrap();
    assert!(!has_marker(&described));
}

// ── Push copies ───────────────────────────────────────────────────────────

fn webp_pixels(bytes: &[u8]) -> image::RgbaImage {
    assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::WebP);
    image::load_from_memory(bytes).unwrap().to_rgba8()
}

#[test]
fn push_copies_are_downscaled_with_the_artwork_resize() {
    let source = noisy(2000, 3000);
    let webp = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Webp,
        Some("h"),
        MAX_PUSH_BYTES,
    )
    .unwrap();
    assert_eq!(webp_pixels(&webp).dimensions(), (1000, 1500));
    assert!(has_marker(&webp));
    // The lossless copy shows the exact pixels every format starts from.
    let png = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Png,
        None,
        MAX_PUSH_BYTES,
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&png).unwrap().to_rgba8(),
        artwork_resized(&source, 1000, 1500)
    );

    let card = encode_push(
        owned(noisy(3840, 2160)),
        PushShape::Landscape,
        PushImageFormat::Webp,
        None,
        MAX_PUSH_BYTES,
    )
    .unwrap();
    assert_eq!(webp_pixels(&card).dimensions(), (1920, 1080));
}

#[test]
fn push_copies_are_never_enlarged() {
    let source = noisy(600, 900);
    let webp = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Webp,
        None,
        MAX_PUSH_BYTES,
    )
    .unwrap();
    assert_eq!(webp_pixels(&webp).dimensions(), (600, 900));
    let png = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Png,
        None,
        MAX_PUSH_BYTES,
    )
    .unwrap();
    assert_eq!(
        image::load_from_memory(&png).unwrap().to_rgba8(),
        source,
        "same size, same pixels"
    );
}

#[test]
fn an_oversized_copy_is_shrunk_then_refused_in_the_same_format() {
    let source = noisy(400, 600);
    let full = encode_image(rgba8(&source).view(), PushImageFormat::Webp, None).unwrap();
    // One byte under the full-size copy: one 75% step fits.
    let shrunk = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Webp,
        None,
        full.len() - 1,
    )
    .unwrap();
    assert_eq!(webp_pixels(&shrunk).dimensions(), (300, 450));

    // A ceiling nothing fits: two steps, then a coded refusal.
    let error = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Webp,
        None,
        16,
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(reasons::PUSH_IMAGE_TOO_LARGE)
    );

    // PNG is held to the same ceiling and steps.
    let full = encode_image(rgba8(&source).view(), PushImageFormat::Png, None).unwrap();
    let shrunk = encode_push(
        owned(source.clone()),
        PushShape::Portrait,
        PushImageFormat::Png,
        None,
        full.len() - 1,
    )
    .unwrap();
    assert_eq!(image::guess_format(&shrunk).unwrap(), ImageFormat::Png);
    assert_eq!(
        image::load_from_memory(&shrunk).unwrap().to_rgba8(),
        artwork_resized(&source, 300, 450)
    );
    let error = encode_push(
        owned(source),
        PushShape::Portrait,
        PushImageFormat::Png,
        None,
        16,
    )
    .unwrap_err();
    assert_eq!(
        error.validation_reason(),
        Some(reasons::PUSH_IMAGE_TOO_LARGE)
    );
}

// ── Rendering ─────────────────────────────────────────────────────────────

fn sample_fields() -> BTreeMap<&'static str, String> {
    OverlayFields::aggregate(&[OverlayMediaFacts {
        video_width: Some(3840),
        video_height: Some(2160),
        video_hdr_format: Some("Dolby Vision".into()),
        audio_codec: Some("eac3".into()),
        audio_profile: Some("Dolby Digital Plus + Dolby Atmos".into()),
        audio_channels: Some(6),
        ..OverlayMediaFacts::default()
    }])
    .template_values()
}

#[test]
fn compose_draws_badges_at_the_source_size() {
    let original = poster(ImageFormat::Png, 500, 750);
    let composed = OverlayRenderer::new()
        .compose(
            &original,
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .expect("compose");
    let composed = rgba_image(composed);
    assert_eq!(composed.dimensions(), (500, 750));
    // The resolution badge sits over the top-left corner.
    let source = image::load_from_memory(&original).unwrap().to_rgba8();
    assert_ne!(
        composed.get_pixel(60, 40),
        source.get_pixel(60, 40),
        "badge drawn"
    );
}

/// Peak heap held while one 1000x1500 poster is rendered with every served
/// copy and the push base, beyond what was live before.
fn render_peak(source: &[u8]) -> usize {
    let renderer = OverlayRenderer::new();
    let values = sample_fields();
    let pool = crate::media::images::processor::artwork_pool(2).unwrap();
    let before = crate::test_alloc::reset_peak();
    let rendered = pool
        .install(|| {
            renderer.render(
                source,
                POSTER_SHIPPED_TEMPLATE,
                COUNTDOWN_TEMPLATE,
                &values,
                true,
            )
        })
        .expect("render");
    let peak = crate::test_alloc::peak() - before;
    assert_eq!(rendered.variants.len(), PosterOverlayVariant::ALL.len());
    peak
}

/// The most heap one 1000x1500 render may add: about the AVIF encoder's own
/// state on 16 tiles and a two-thread pool (50.1 MB measured alone), with
/// slack. Measured at 50.6 MB.
const RENDER_PEAK_BOUND: usize = 52_000_000;

/// Allowance for small allocations around the encoder's peak.
const PEAK_SLACK: usize = 1024 * 1024;

#[test]
fn rendering_a_poster_measures_its_peak_memory() {
    let mut jpeg = Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(noisy(1000, 1500))
        .to_rgb8()
        .write_to(&mut jpeg, ImageFormat::Jpeg)
        .unwrap();
    let pool = crate::media::images::processor::artwork_pool(2).unwrap();
    let before = crate::test_alloc::reset_peak();
    let master = pool
        .install(|| encode_master(jpeg.get_ref()))
        .expect("master");
    let master_peak = crate::test_alloc::peak() - before;
    eprintln!("master encode peak from a 1000x1500 JPEG: {master_peak} bytes");
    let pixels = noisy(1000, 1500);
    let before = crate::test_alloc::reset_peak();
    pool.install(|| {
        artwork::encode_avif(
            rgba8(&pixels).view(),
            crate::media::images::encode_policy::POSTER_AVIF_SPEED,
            crate::media::images::encode_policy::POSTER_AVIF_QUALITY,
            scryer_image_processing::codec::avif::pool_threads(),
        )
    })
    .expect("encode");
    let encoder_peak = crate::test_alloc::peak() - before;
    drop((pool, pixels));
    eprintln!("one 1000x1500 AVIF encode alone: {encoder_peak} bytes");
    let peak = render_peak(&master);
    eprintln!("render peak from a 1000x1500 master: {peak} bytes");
    assert!(
        peak <= RENDER_PEAK_BOUND,
        "render peak {peak} bytes is over {RENDER_PEAK_BOUND}"
    );
    // Beyond the encoder's own state, at most the one full-size canvas is
    // alive at the peak.
    let full_size = 1000 * 1500 * 4;
    assert!(
        peak <= encoder_peak + full_size + PEAK_SLACK,
        "render peak {peak} bytes holds more than one full-size buffer beyond the \
         encoder's {encoder_peak}"
    );
}

#[test]
fn masters_are_avif_within_the_bounds_and_never_enlarged() {
    let pool = crate::media::images::processor::artwork_pool(2).unwrap();
    let encode_master = |bytes: &[u8]| pool.install(|| encode_master(bytes));
    for ((width, height), expected) in [
        ((2000, 3000), (1000, 1500)),
        ((3000, 1000), (1000, 333)),
        ((600, 900), (600, 900)),
        ((1000, 1500), (1000, 1500)),
    ] {
        let master = encode_master(&poster(ImageFormat::Png, width, height)).expect("master");
        assert_eq!(image::guess_format(&master).unwrap(), ImageFormat::Avif);
        assert!(!has_marker(&master), "a master never carries a marker");
        let picture = scryer_image_processing::codec::avif_decode::read_avif(&master, u64::MAX)
            .expect("decode master");
        assert_eq!(
            (picture.width(), picture.height()),
            expected,
            "{width}x{height}"
        );
    }
    assert!(encode_master(b"not an image").is_err());
}

fn countdown_values(days: &str) -> BTreeMap<&'static str, String> {
    let mut values = sample_fields();
    values.insert("lifecycle_days_left", days.to_string());
    values.insert("lifecycle_days_text", format!("Leaving in {days} days"));
    values.insert("lifecycle_date", "2026-03-10".to_string());
    values
}

#[test]
fn the_countdown_template_satisfies_the_contract() {
    template::validate(COUNTDOWN_TEMPLATE).expect("countdown template validates");
    assert!(template::uses_lifecycle_fields(COUNTDOWN_TEMPLATE));
    assert!(!template::uses_lifecycle_fields(POSTER_SHIPPED_TEMPLATE));
    // A comment naming a field places nothing.
    assert!(!template::uses_lifecycle_fields(&template(
        "<!-- {{lifecycle_days_left}} --><rect width=\"1\" height=\"1\"/>"
    )));
    assert!(template::uses_lifecycle_fields(&template(
        "<text>{{lifecycle_days_text}}</text>"
    )));
    assert!(template::uses_lifecycle_fields(&template(
        "<rect data-scryer-if=\"lifecycle_date\" width=\"1\" height=\"1\"/>"
    )));
}

#[test]
fn the_default_countdown_draws_over_a_template_that_places_none() {
    let original = poster(ImageFormat::Png, 500, 750);
    let renderer = OverlayRenderer::new();
    let undated = renderer
        .compose(
            &original,
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .unwrap();
    let dated = renderer
        .compose(
            &original,
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &countdown_values("3"),
        )
        .unwrap();
    // The ribbon crosses the top-right corner.
    let (x, y) = (880 * 500 / 1000, 200 * 750 / 1500);
    assert_ne!(
        dated.get_pixel(x, y),
        undated.get_pixel(x, y),
        "ribbon drawn"
    );
    // Away from the ribbon the poster is as before.
    for (x, y) in [(20, 20), (20, 525), (250, 300), (480, 700)] {
        assert_eq!(dated.get_pixel(x, y), undated.get_pixel(x, y), "at {x},{y}");
    }

    // A template that shows the countdown its own way gets no second one.
    let own = template(
        "<text data-scryer-if=\"lifecycle_days_left\" x=\"1\" y=\"10\" font-size=\"8\">{{lifecycle_days_text}}</text>",
    );
    let own_dated = renderer
        .compose(&original, &own, COUNTDOWN_TEMPLATE, &countdown_values("3"))
        .unwrap();
    let own_undated = renderer
        .compose(&original, &own, COUNTDOWN_TEMPLATE, &sample_fields())
        .unwrap();
    assert_eq!(own_dated.get_pixel(x, y), own_undated.get_pixel(x, y));
}

#[test]
fn render_hashes_the_composed_pixels() {
    let original = poster(ImageFormat::Png, 500, 750);
    let renderer = OverlayRenderer::new();
    let pool = crate::media::images::processor::artwork_pool(1).unwrap();
    let rendered = pool
        .install(|| {
            renderer.render(
                &original,
                POSTER_SHIPPED_TEMPLATE,
                COUNTDOWN_TEMPLATE,
                &sample_fields(),
                false,
            )
        })
        .expect("render");
    assert_eq!(rendered.variants.len(), PosterOverlayVariant::ALL.len());
    assert!(rendered.push_base.is_none());
    let composed = renderer
        .compose(
            &original,
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .unwrap();
    assert_eq!(
        rendered.output_hash,
        scryer_application::overlays::output_digest(&pixel_identity(&composed))
    );
}

#[test]
fn text_renders_from_the_embedded_font() {
    // A template that is only text: if no font resolved, nothing is drawn
    // and the poster comes back unchanged.
    let svg = template(
        r##"<rect width="100" height="150" fill="#000"/><text x="5" y="80" font-size="40" fill="#fff">4K</text>"##,
    );
    let original = poster(ImageFormat::Png, 100, 150);
    let full = OverlayRenderer::new()
        .compose(&original, &svg, COUNTDOWN_TEMPLATE, &empty_values())
        .expect("compose");
    assert!(full.pixels().any(|pixel| pixel.0[0] > 200), "glyphs drawn");
}

/// Width and height from an AVIF's `ispe` box.
fn avif_dimensions(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[4..8], b"ftyp");
    let ispe = bytes
        .windows(4)
        .position(|v| v == b"ispe")
        .expect("ispe box");
    let read = |at: usize| u32::from_be_bytes(bytes[at..at + 4].try_into().unwrap());
    (read(ispe + 8), read(ispe + 12))
}

#[tokio::test]
async fn served_copies_are_avif_at_the_poster_widths() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let rendered = engine
        .render(PosterOverlayRenderRequest {
            original: poster(ImageFormat::Png, 1000, 1500),
            template_svg: POSTER_SHIPPED_TEMPLATE.to_string(),
            countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
            values: sample_fields(),
            keep_push_base: false,
        })
        .await
        .expect("render");
    assert_eq!(rendered.variants.len(), PosterOverlayVariant::ALL.len());
    for (variant, bytes) in &rendered.variants {
        assert_eq!(
            scryer_application::overlays::image_content_type(bytes),
            Some("image/avif"),
            "{variant:?}"
        );
        let (width, height) = avif_dimensions(bytes);
        match variant.width() {
            Some(target) => assert_eq!((width, height), (target, target * 3 / 2), "{variant:?}"),
            None => assert_eq!((width, height), (1000, 1500)),
        }
        assert!(!has_marker(bytes), "served copies carry no marker");
    }
}

#[tokio::test]
async fn pushed_copies_carry_the_marker_in_every_format() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let pixels = engine
        .compose_push(PushComposeRequest {
            source: PushComposeSource::Original(poster(ImageFormat::Png, 1400, 2100)),
            template_svg: POSTER_SHIPPED_TEMPLATE.to_string(),
            countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
            values: sample_fields(),
        })
        .await
        .expect("compose");
    for format in [PushImageFormat::Webp, PushImageFormat::Png] {
        let bytes = engine
            .encode_push(pixels.clone(), format, "input-7")
            .await
            .expect("push copy");
        assert_eq!(
            scryer_application::overlays::image_content_type(&bytes),
            Some(format.content_type())
        );
        assert_eq!(
            marker_input_hash(&bytes).as_deref(),
            Some("input-7"),
            "{format:?}"
        );
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (1000, 1500));
    }
    assert!(
        !dir.path().join("overlays").exists(),
        "push copies are never written to disk"
    );
}

#[test]
fn push_copies_are_made_without_copying_the_shared_pixels() {
    let renderer = OverlayRenderer::new();
    let pixels = renderer
        .compose_push(
            PushComposeSource::Original(poster(ImageFormat::Png, 1400, 2100)),
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .expect("compose");
    // The overlay is handed back as it is, not copied.
    let reused = renderer
        .compose_push(
            PushComposeSource::Overlay(pixels.clone()),
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .expect("compose from the overlay");
    assert!(Arc::ptr_eq(&reused.rgba, &pixels.rgba));
    // Encoding from the borrowed pixels gives the bytes an owned copy gives.
    let copy =
        image::RgbaImage::from_raw(pixels.width, pixels.height, pixels.rgba.to_vec()).unwrap();
    for format in [PushImageFormat::Webp, PushImageFormat::Png] {
        assert_eq!(
            renderer.encode_push(&pixels, format, "input-7").unwrap(),
            encode_push(
                owned(copy.clone()),
                PushShape::Portrait,
                format,
                Some("input-7"),
                scryer_application::overlays::MAX_PUSH_BYTES,
            )
            .unwrap(),
            "{format:?}"
        );
    }
    // JPEG drops alpha the way the decoder's own conversion does.
    let rgb: image::RgbImage = image::buffer::ConvertBuffer::convert(&copy);
    assert_eq!(rgb, image::DynamicImage::ImageRgba8(copy).to_rgb8());
}

#[tokio::test]
async fn a_push_from_the_drawn_overlay_matches_one_from_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let original = poster(ImageFormat::Png, 1400, 2100);
    // Scryer's copy is drawn with the countdown; the push sends it as it is.
    for (template_svg, values) in [
        (POSTER_SHIPPED_TEMPLATE.to_string(), countdown_values("3")),
        (POSTER_SHIPPED_TEMPLATE.to_string(), sample_fields()),
        // A template that places the countdown itself draws it alike.
        (
            template(
                "<text data-scryer-if=\"lifecycle_days_left\" x=\"1\" y=\"10\" font-size=\"8\">{{lifecycle_days_text}}</text>",
            ),
            countdown_values("3"),
        ),
    ] {
        let rendered = engine
            .render(PosterOverlayRenderRequest {
                original: original.clone(),
                template_svg: template_svg.clone(),
                countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
                values: values.clone(),
                keep_push_base: true,
            })
            .await
            .expect("render");
        let base = rendered.push_base.expect("base kept");
        let from_overlay = engine
            .compose_push(PushComposeRequest {
                source: PushComposeSource::Overlay(base),
                template_svg: template_svg.clone(),
                countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
                values: values.clone(),
            })
            .await
            .expect("compose from overlay");
        let from_original = engine
            .compose_push(PushComposeRequest {
                source: PushComposeSource::Original(original.clone()),
                template_svg,
                countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
                values,
            })
            .await
            .expect("compose from original");
        assert_eq!(
            (from_overlay.width, from_overlay.height),
            (from_original.width, from_original.height)
        );
        assert!(
            from_overlay.rgba == from_original.rgba,
            "same pixels either way"
        );
    }
}

#[test]
fn a_dated_poster_in_scryer_is_the_pushed_copy() {
    let renderer = OverlayRenderer::new();
    let pool = crate::media::images::processor::artwork_pool(1).unwrap();
    // A master is never larger than the push bounds, so the copy Scryer
    // keeps and the copy pushed are the same pixels.
    let original = poster(ImageFormat::Png, 1000, 1500);
    let dated = countdown_values("3");
    let pushed = renderer
        .compose_push(
            PushComposeSource::Original(original.clone()),
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &dated,
        )
        .expect("compose dated");
    let undated = renderer
        .compose_push(
            PushComposeSource::Original(original.clone()),
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .expect("compose undated");
    assert!(pushed.rgba != undated.rgba, "the countdown is drawn");
    let rendered = pool
        .install(|| {
            renderer.render(
                &original,
                POSTER_SHIPPED_TEMPLATE,
                COUNTDOWN_TEMPLATE,
                &dated,
                true,
            )
        })
        .expect("render dated");
    assert_eq!(
        rendered.output_hash,
        scryer_application::overlays::output_digest_of_pixels(
            pushed.width,
            pushed.height,
            &pushed.rgba
        )
    );
    let base = rendered.push_base.expect("base kept");
    assert!(base.rgba == pushed.rgba, "the push sends Scryer's copy");
    // Each day is another image, so another ETag.
    let next_day = pool
        .install(|| {
            renderer.render(
                &original,
                POSTER_SHIPPED_TEMPLATE,
                COUNTDOWN_TEMPLATE,
                &countdown_values("2"),
                false,
            )
        })
        .expect("render the next day");
    assert_ne!(next_day.output_hash, rendered.output_hash);
    // The grid widths are the same image made smaller.
    for (variant, bytes) in &rendered.variants {
        if let Some(width) = variant.width() {
            assert_eq!(
                avif_dimensions(bytes),
                (width, width * 3 / 2),
                "{variant:?}"
            );
        }
    }
}

#[test]
fn the_chosen_countdown_template_draws_the_pushed_countdown() {
    let renderer = OverlayRenderer::new();
    let original = poster(ImageFormat::Png, 600, 900);
    let compose = |countdown_svg: &str| {
        renderer
            .compose_push(
                PushComposeSource::Original(original.clone()),
                POSTER_SHIPPED_TEMPLATE,
                countdown_svg,
                &countdown_values("3"),
            )
            .expect("compose")
    };
    let builtin = compose(COUNTDOWN_TEMPLATE);
    let own = template(
        r##"<rect data-scryer-if="lifecycle_days_left" x="0" y="140" width="100" height="10" fill="#ff0000"/>"##,
    );
    let custom = compose(&own);
    assert!(custom.rgba != builtin.rgba);
    let bottom = (custom.height - 2) as usize * custom.width as usize * 4;
    assert_eq!(&custom.rgba[bottom..bottom + 4], &[255, 0, 0, 255]);

    // Nothing is kept between draws: the built-in one draws as before.
    assert!(compose(COUNTDOWN_TEMPLATE).rgba == builtin.rgba);
}

#[test]
fn a_dated_episode_overlay_is_drawn_as_its_pushed_badge() {
    let renderer = OverlayRenderer::new();
    let values = {
        let mut values = countdown_values("3");
        values.insert("resolution", "2160p".to_string());
        values
    };
    let still = poster(ImageFormat::Png, 1280, 720);
    // The overlay Scryer keeps for the episode, before it is encoded.
    let stored = renderer
        .compose(
            &still,
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            &values,
        )
        .expect("stored overlay");
    let undated = renderer
        .compose(
            &still,
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            &values_without_countdown(&values),
        )
        .expect("undated overlay");
    assert!(stored != undated, "the countdown is drawn");
    let pushed = renderer
        .render_badge_push(
            &still,
            Some(EPISODE_SHIPPED_TEMPLATE),
            Some(COUNTDOWN_LANDSCAPE_TEMPLATE),
            &values,
            Some("input-7"),
            PushShape::Landscape,
            PushImageFormat::Png,
        )
        .expect("pushed badge");
    let pushed = image::load_from_memory(&pushed).unwrap().to_rgba8();
    assert_eq!(pushed.dimensions(), (stored.width(), stored.height()));
    assert!(pushed.as_raw() == stored.as_bytes(), "the same pixels");
}

fn values_without_countdown(
    values: &BTreeMap<&'static str, String>,
) -> BTreeMap<&'static str, String> {
    let mut values = values.clone();
    for field in [
        "lifecycle_days_left",
        "lifecycle_days_text",
        "lifecycle_date",
    ] {
        values.insert(field, String::new());
    }
    values
}

// ── Engine file ownership (synthetic fixtures only) ───────────────────────

struct FixedFetch(Vec<u8>);

#[async_trait]
impl OverlaySourceFetch for FixedFetch {
    async fn fetch(&self, _source_url: &str) -> AppResult<Vec<u8>> {
        Ok(self.0.clone())
    }
}

fn engine(dir: &std::path::Path) -> OverlayEngine {
    OverlayEngine::new(dir, Arc::new(FixedFetch(Vec::new()))).expect("engine")
}

async fn render_and_write(engine: &OverlayEngine, title_id: &str) {
    let rendered = engine
        .render(PosterOverlayRenderRequest {
            original: poster(ImageFormat::Jpeg, 300, 450),
            template_svg: POSTER_SHIPPED_TEMPLATE.to_string(),
            countdown_svg: Arc::from(COUNTDOWN_TEMPLATE),
            values: empty_values(),
            keep_push_base: false,
        })
        .await
        .expect("render");
    engine
        .write_outputs(title_id, rendered.variants)
        .await
        .expect("write");
}

#[tokio::test]
async fn remove_outputs_deletes_only_that_titles_rendered_files() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    engine
        .store_original("title-a", poster(ImageFormat::Jpeg, 30, 45))
        .await
        .unwrap();
    render_and_write(&engine, "title-a").await;
    render_and_write(&engine, "title-b").await;
    let output_a = dir.path().join("overlays/output/title-a");
    let stray = output_a.join("keep-me.txt");
    std::fs::write(&stray, b"not ours").unwrap();
    let unrelated = dir.path().join("library.db");
    std::fs::write(&unrelated, b"user data").unwrap();

    engine.remove_outputs("title-a").await.unwrap();

    for variant in PosterOverlayVariant::ALL {
        assert!(
            engine
                .read_output("title-a", variant)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            engine
                .read_output("title-b", variant)
                .await
                .unwrap()
                .is_some()
        );
    }
    assert!(
        stray.exists(),
        "unknown files survive; the directory is kept"
    );
    assert!(unrelated.exists());
    assert!(
        engine.read_original("title-a").await.unwrap().is_some(),
        "masters are kept"
    );
}

#[tokio::test]
async fn remove_outputs_removes_the_empty_directory_and_tolerates_absence() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    render_and_write(&engine, "title-a").await;
    engine.remove_outputs("title-a").await.unwrap();
    assert!(!dir.path().join("overlays/output/title-a").exists());
    engine.remove_outputs("title-a").await.unwrap();
    engine.remove_outputs("never-rendered").await.unwrap();
}

#[tokio::test]
async fn store_original_replaces_atomically() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let first = engine
        .store_original("title-a", poster(ImageFormat::Jpeg, 30, 45))
        .await
        .unwrap();
    let second = engine
        .store_original("title-a", poster(ImageFormat::Png, 40, 60))
        .await
        .unwrap();
    assert_ne!(first.master, second.master);
    assert_eq!(
        engine.read_original("title-a").await.unwrap(),
        Some(second.master.clone())
    );
    let masters = dir.path().join("overlays/masters");
    assert_eq!(
        std::path::Path::new(&second.path),
        masters.join("title-a.avif")
    );
    assert_eq!(
        std::fs::read(masters.join("title-a.avif")).unwrap(),
        second.master
    );
    let leftovers = std::fs::read_dir(&masters).unwrap().count();
    assert_eq!(leftovers, 1, "no temp file left behind");
}

#[tokio::test]
async fn an_unreadable_fetch_stores_no_master() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    assert!(
        engine
            .store_original("title-a", b"not an image".to_vec())
            .await
            .is_err()
    );
    assert!(engine.read_original("title-a").await.unwrap().is_none());
    assert!(!dir.path().join("overlays/masters/title-a.avif").exists());
}

#[tokio::test]
async fn unsafe_title_ids_never_reach_the_filesystem() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let victim = dir.path().join("victim.txt");
    std::fs::write(&victim, b"keep").unwrap();
    for title_id in ["", "..", "../victim.txt", "a/b", "a\\b", "title\0id"] {
        assert!(
            engine.remove_outputs(title_id).await.is_err(),
            "{title_id:?}"
        );
        assert!(engine.store_original(title_id, vec![1]).await.is_err());
        assert!(
            engine
                .read_output(title_id, PosterOverlayVariant::Full)
                .await
                .is_err()
        );
    }
    assert!(victim.exists());
}

fn preview_template() -> String {
    // A white block over the top-left quarter of the built-in template's
    // 1000x1500 viewBox, shown only when a resolution is set.
    r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1500" data-scryer-version="1"><rect data-scryer-if="resolution" x="0" y="0" width="500" height="750" fill="#ffffff"/></svg>"##.to_string()
}

#[test]
fn preview_draws_on_the_placeholder_without_a_marker() {
    let renderer = OverlayRenderer::new();
    let jpeg = renderer
        .render_preview(
            None,
            &preview_template(),
            COUNTDOWN_TEMPLATE,
            &values(&[("resolution", "2160p")]),
        )
        .expect("preview");

    assert!(
        !has_marker(&jpeg),
        "previews are never stored, so carry no marker"
    );
    assert_eq!(image::guess_format(&jpeg).unwrap(), ImageFormat::WebP);
    let image = image::load_from_memory(&jpeg).unwrap().to_rgb8();
    assert_eq!(image.dimensions(), (PREVIEW_WIDTH, PREVIEW_HEIGHT));
    // viewBox (500, 750) is preview pixel (250, 375): the block covers the
    // top-left quarter and nothing else.
    assert!(
        image
            .get_pixel(100, 100)
            .0
            .iter()
            .all(|channel| *channel > 240)
    );
    assert!(
        image
            .get_pixel(400, 600)
            .0
            .iter()
            .all(|channel| *channel < 120)
    );
}

#[test]
fn a_preview_layer_is_a_transparent_webp_of_the_template_alone() {
    let webp = OverlayRenderer::new()
        .render_preview_layer(
            &preview_template(),
            COUNTDOWN_TEMPLATE,
            &values(&[("resolution", "2160p")]),
        )
        .expect("layer");

    assert_eq!(image::guess_format(&webp).unwrap(), ImageFormat::WebP);
    assert!(!has_marker(&webp), "previews are never stored");
    let image = image::load_from_memory(&webp).unwrap();
    assert!(
        image.color().has_alpha(),
        "the editor stacks the layer over a poster, so it keeps its alpha"
    );
    let image = image.to_rgba8();
    assert_eq!(image.dimensions(), (PREVIEW_WIDTH, PREVIEW_HEIGHT));
    let [r, g, b, a] = image.get_pixel(100, 100).0;
    assert_eq!(a, 255);
    assert!(
        [r, g, b].iter().all(|channel| *channel > 240),
        "{r} {g} {b}"
    );
    assert_eq!(
        image.get_pixel(400, 600).0[3],
        0,
        "no placeholder behind it"
    );

    let empty = OverlayRenderer::new()
        .render_preview_layer(&preview_template(), COUNTDOWN_TEMPLATE, &empty_values())
        .expect("layer");
    let empty = image::load_from_memory(&empty).unwrap().to_rgba8();
    assert!(empty.pixels().all(|pixel| pixel.0[3] == 0));
}

#[test]
fn preview_skips_elements_whose_sample_value_is_unset() {
    let jpeg = OverlayRenderer::new()
        .render_preview(
            None,
            &preview_template(),
            COUNTDOWN_TEMPLATE,
            &empty_values(),
        )
        .expect("preview");
    let image = image::load_from_memory(&jpeg).unwrap().to_rgb8();
    assert!(
        image
            .get_pixel(100, 100)
            .0
            .iter()
            .all(|channel| *channel < 120)
    );
}

#[test]
fn preview_crops_a_library_poster_to_the_template_shape() {
    let square = poster(ImageFormat::Png, 900, 900);
    let jpeg = OverlayRenderer::new()
        .render_preview(
            Some(&square),
            &preview_template(),
            COUNTDOWN_TEMPLATE,
            &empty_values(),
        )
        .expect("preview");
    let image = image::load_from_memory(&jpeg).unwrap();
    assert_eq!(
        (image.width(), image.height()),
        (PREVIEW_WIDTH, PREVIEW_HEIGHT)
    );
}

#[test]
fn preview_falls_back_to_the_placeholder_for_an_unreadable_poster() {
    let jpeg = OverlayRenderer::new()
        .render_preview(
            Some(b"not an image"),
            &preview_template(),
            COUNTDOWN_TEMPLATE,
            &empty_values(),
        )
        .expect("an unreadable background must not fail the preview");
    let image = image::load_from_memory(&jpeg).unwrap();
    assert_eq!(
        (image.width(), image.height()),
        (PREVIEW_WIDTH, PREVIEW_HEIGHT)
    );
}

#[test]
fn preview_rejects_templates_that_break_the_contract() {
    let error = OverlayRenderer::new()
        .render_preview(
            None,
            &template("<text>{{rating}}</text>"),
            COUNTDOWN_TEMPLATE,
            &empty_values(),
        )
        .expect_err("unknown field");
    assert!(error.to_string().contains("unknown field"), "{error}");
}

#[test]
fn conditions_on_values_a_field_never_takes_are_rejected() {
    for (condition, message) in [
        ("resolution=4K", "use one of 2160p, 1080p, 720p, sd"),
        ("resolution!=4k", "resolution is never \"4k\""),
        ("hdr=dv|dolby", "hdr is never \"dolby\""),
        ("audio_codec=atmos", "truehd_atmos"),
        ("resolution=2160p;hdr=HDR10", "hdr is never \"HDR10\""),
        ("audio_channels=9.2", "or a count such as 10ch"),
        ("edition=Director's Cut", "\"directors_cut\""),
    ] {
        let svg = template(&format!(
            r#"<g data-scryer-if="{condition}"><text>x</text></g>"#
        ));
        let error = validate(&svg).expect_err(condition).to_string();
        assert!(error.contains(message), "{condition}: {error}");
    }
}

#[test]
fn conditions_on_real_values_tokens_and_labels_are_accepted() {
    for condition in [
        "resolution",
        "resolution=2160p",
        "resolution=2160p|1080p",
        "resolution_label=4K",
        "hdr=hdr10plus|hdr10|hlg",
        "hdr_label=DOLBY VISION",
        "audio_codec!=other",
        "audio_label=DD+ ATMOS",
        "audio_channels=7.1|10ch",
        "edition=directors_cut",
    ] {
        let svg = template(&format!(
            r#"<g data-scryer-if="{condition}" data-scryer-unless="resolution=sd"><text>x</text></g>"#
        ));
        validate(&svg).unwrap_or_else(|error| panic!("{condition}: {error}"));
    }
}

#[test]
fn series_status_conditions_use_tokens_or_labels() {
    for condition in [
        "series_status=ended|canceled",
        "series_status_label=CONTINUING",
    ] {
        validate(&template(&format!(
            r#"<g data-scryer-if="{condition}"><text>{{{{series_status_label}}}}</text></g>"#
        )))
        .unwrap_or_else(|error| panic!("{condition}: {error}"));
    }
    let error = validate(&template(
        r#"<g data-scryer-if="series_status=Ended"><text>x</text></g>"#,
    ))
    .expect_err("label used as token");
    assert!(
        error
            .to_string()
            .contains("use one of continuing, upcoming, ended, canceled"),
        "{error}"
    );
}

#[test]
fn edition_conditions_match_any_of_a_titles_editions() {
    let both = values(&[
        ("edition", "directors_cut,theatrical"),
        ("edition_label", "DIRECTOR'S CUT / THEATRICAL"),
    ]);
    for (condition, expected) in [
        ("edition", true),
        ("edition=theatrical", true),
        ("edition=extended|directors_cut", true),
        ("edition=extended", false),
        ("edition!=theatrical", false),
        ("edition!=extended", true),
        ("edition_label=THEATRICAL", true),
    ] {
        assert_eq!(
            evaluate_condition(condition, &both).unwrap(),
            expected,
            "{condition}"
        );
    }
    let none = empty_values();
    assert!(!evaluate_condition("edition", &none).unwrap());
    assert!(!evaluate_condition("edition=theatrical", &none).unwrap());
    assert!(evaluate_condition("edition!=theatrical", &none).unwrap());
}

// ── Stacks and logos ───────────────────────────────────────────────────────

#[test]
fn stacks_close_the_gaps_left_by_hidden_children() {
    let svg = template(
        r##"<g data-scryer-stack="down" data-scryer-step="20"><g data-scryer-if="rating_imdb"><text>a</text></g><g data-scryer-if="rating_tmdb"><text>b</text></g><g data-scryer-if="rating_trakt" transform="scale(2)"><text>c</text></g></g>"##,
    );
    let out = preprocess(
        &svg,
        &values(&[("rating_imdb", "7.8"), ("rating_trakt", "80")]),
    )
    .expect("preprocess");
    assert!(
        out.contains(r#"<g transform="translate(0 0)"><text>a</text>"#),
        "{out}"
    );
    assert!(
        out.contains(r#"<g transform="translate(0 20) scale(2)"><text>c</text>"#),
        "the second visible child takes the second slot: {out}"
    );
    assert!(!out.contains(">b<"));
    assert!(!out.contains("data-scryer-stack") && !out.contains("data-scryer-step"));
}

#[test]
fn referenced_logos_are_added_once_and_only_when_drawn() {
    let svg = template(
        r##"<g data-scryer-if="rating_imdb"><use href="#scryer-logo-imdb" width="10" height="5"/><use href="#scryer-logo-imdb" y="5" width="10" height="5"/></g><g data-scryer-if="rating_tmdb"><use href="#scryer-logo-tmdb" width="10" height="5"/></g>"##,
    );
    let out = preprocess(&svg, &values(&[("rating_imdb", "7.8")])).expect("preprocess");
    assert_eq!(
        out.matches(r#"<symbol id="scryer-logo-imdb""#).count(),
        1,
        "{out}"
    );
    assert!(!out.contains("scryer-logo-tmdb"), "{out}");
    assert!(out.ends_with("</defs></svg>"), "{out}");

    let out = preprocess(&svg, &empty_values()).expect("preprocess");
    assert!(!out.contains("<defs>"), "no logo drawn, none added");
}

#[test]
fn logo_and_stack_misuse_is_rejected() {
    for body in [
        r##"<use href="#scryer-logo-netflix" width="10" height="10"/>"##,
        r##"<g data-scryer-if="rating_imdb"><use href="#scryer-logo-nope"/></g>"##,
        r##"<rect id="scryer-logo-imdb" width="1" height="1"/>"##,
        r##"<g data-scryer-stack="down"/>"##,
        r##"<g data-scryer-step="10"/>"##,
        r##"<g data-scryer-stack="sideways" data-scryer-step="10"/>"##,
        r##"<g data-scryer-stack="down" data-scryer-step="-4"/>"##,
    ] {
        assert!(validate(&template(body)).is_err(), "{body}");
    }
    assert!(validate(&template(
        r##"<g data-scryer-stack="right" data-scryer-step="12.5"><use href="#scryer-logo-mdblist"/></g>"##
    ))
    .is_ok());
}

#[test]
fn every_bundled_logo_renders() {
    for (name, _) in LOGOS {
        let svg = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 150" data-scryer-version="1"><rect width="100" height="150" fill="#000"/><use href="#scryer-logo-{name}" x="0" y="0" width="100" height="150" fill="#ffffff"/></svg>"##
        );
        let original = poster(ImageFormat::Png, 100, 150);
        let full = OverlayRenderer::new()
            .compose(&original, &svg, COUNTDOWN_TEMPLATE, &empty_values())
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert!(
            full.pixels()
                .any(|pixel| pixel.0.iter().any(|channel| *channel > 120)),
            "{name} draws something over black"
        );
    }
}

// ── Fitted text ────────────────────────────────────────────────────────────

fn font_size(svg: &str) -> f64 {
    let start = svg.find("font-size=\"").expect("font-size") + "font-size=\"".len();
    svg[start..start + svg[start..].find('"').unwrap()]
        .parse()
        .unwrap()
}

#[test]
fn fitted_text_shrinks_to_its_box_and_wraps_when_allowed() {
    let text = |lines: &str| {
        template(&format!(
            r##"<text x="50" y="0" font-size="40" data-scryer-fit="0 0 200 120"{lines}>{{{{edition_label}}}}</text>"##
        ))
    };
    let edition = values(&[("edition_label", "UNRATED EDITION")]);

    let one_line = preprocess(&text(""), &edition).unwrap();
    assert_eq!(one_line.matches("<tspan").count(), 1, "{one_line}");
    assert!(font_size(&one_line) < 40.0, "shrunk to fit: {one_line}");
    assert!(!one_line.contains("data-scryer-fit"));

    let two_lines = preprocess(&text(r#" data-scryer-fit-lines="2""#), &edition).unwrap();
    assert_eq!(two_lines.matches("<tspan").count(), 2, "{two_lines}");
    assert!(two_lines.contains(">UNRATED</tspan>") && two_lines.contains(">EDITION</tspan>"));
    assert!(
        font_size(&two_lines) > font_size(&one_line),
        "wrapping keeps the text larger"
    );

    // Short text keeps its own size.
    let short = preprocess(&text(""), &values(&[("edition_label", "IMAX")])).unwrap();
    assert_eq!(font_size(&short), 40.0);
    // Missing text renders nothing.
    let empty = preprocess(&text(""), &empty_values()).unwrap();
    assert!(!empty.contains("<tspan"), "{empty}");
}

#[test]
fn fitted_text_misuse_is_rejected() {
    for body in [
        r##"<rect data-scryer-fit="0 0 10 10" width="1" height="1"/>"##,
        r##"<text data-scryer-fit="0 0 10">x</text>"##,
        r##"<text data-scryer-fit="0 0 10 -1">x</text>"##,
        r##"<text data-scryer-fit="0 0 10 10" data-scryer-fit-lines="9">x</text>"##,
        r##"<text data-scryer-fit-lines="2">x</text>"##,
        r##"<text data-scryer-fit="0 0 10 10"><tspan>x</tspan></text>"##,
    ] {
        assert!(validate(&template(body)).is_err(), "{body}");
    }
}

#[test]
fn fitted_text_stays_inside_its_box_when_rendered() {
    // A 400x200 box at (200, 300) of the 1000x1500 viewBox; the 500x750
    // preview halves it to x 100..300, y 150..250.
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1500" data-scryer-version="1"><text x="400" y="0" font-size="200" fill="#ff0000" text-anchor="middle" data-scryer-fit="200 300 400 200" data-scryer-fit-lines="2">{{edition_label}}</text></svg>"##;
    let jpeg = OverlayRenderer::new()
        .render_preview(
            None,
            svg,
            COUNTDOWN_TEMPLATE,
            &values(&[("edition_label", "DIRECTOR'S CUT EXTENDED")]),
        )
        .expect("preview");
    let image = image::load_from_memory(&jpeg).unwrap().to_rgb8();
    let red = |pixel: &image::Rgb<u8>| pixel.0[0] > 200 && pixel.0[1] < 80 && pixel.0[2] < 80;
    let mut inside = 0;
    for (x, y, pixel) in image.enumerate_pixels() {
        if !red(pixel) {
            continue;
        }
        let within = (96..=304).contains(&x) && (146..=254).contains(&y);
        assert!(within, "text drawn outside its box at ({x}, {y})");
        inside += 1;
    }
    assert!(inside > 200, "text drawn inside the box");
}

// ── Collection posters ─────────────────────────────────────────────────────

fn collection_poster(logo: Option<&str>, text: &str) -> image::RgbImage {
    render_collection(logo, None, text)
}

fn render_collection(logo: Option<&str>, custom: Option<&[u8]>, text: &str) -> image::RgbImage {
    let png = OverlayRenderer::new()
        .render_collection_poster([0x7a, 0x62, 0x00], logo, custom, text, PushImageFormat::Png)
        .unwrap();
    image::load_from_memory(&png).unwrap().to_rgb8()
}

/// A wide red logo on a transparent background, as a PNG.
fn red_logo(width: u32, height: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_fn(width, height, |x, _| {
        if x < width / 10 || x >= width - width / 10 {
            image::Rgba([0, 0, 0, 0])
        } else {
            image::Rgba([255, 0, 0, 255])
        }
    });
    let mut out = Cursor::new(Vec::new());
    image.write_to(&mut out, ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn collection_posters_are_full_size_with_a_glow_in_the_colour() {
    let poster = collection_poster(None, "");
    assert_eq!(poster.dimensions(), (1000, 1500));
    let corner = poster.get_pixel(5, 5).0;
    let centre = poster.get_pixel(500, 630).0;
    assert!(corner[0] < centre[0], "edges are darker than the centre");
    assert!(
        corner[0] > corner[2] && centre[0] > centre[2],
        "it keeps the colour's hue"
    );
}

#[test]
fn a_collection_poster_logo_sits_in_the_upper_half() {
    let plain = collection_poster(None, "");
    let with_logo = collection_poster(Some("imdb"), "");
    let differs = |from: u32, to: u32| {
        (from..to).step_by(10).any(|y| {
            (0..1000).step_by(10).any(|x| {
                let a = plain.get_pixel(x, y).0;
                let b = with_logo.get_pixel(x, y).0;
                a.iter().zip(b).any(|(a, b)| a.abs_diff(b) > 40)
            })
        })
    };
    assert!(differs(330, 790), "the logo is drawn");
    assert!(!differs(1000, 1500), "nothing else moves");
    // An unknown logo is simply left out.
    let unknown = collection_poster(Some("not-a-logo"), "");
    assert_eq!(unknown.get_pixel(500, 560), plain.get_pixel(500, 560));
}

#[test]
fn a_long_collection_label_stays_in_its_box() {
    let poster = collection_poster(None, "A Very Long Collection Name That Has To Wrap {{x}}");
    let white = |x: u32, y: u32| {
        poster
            .get_pixel(x, y)
            .0
            .iter()
            .all(|channel| *channel > 200)
    };
    assert!(
        (1020..1320)
            .step_by(4)
            .any(|y| (70..930).step_by(4).any(|x| white(x, y))),
        "the label is drawn"
    );
    for y in (0..1000).step_by(5).chain((1340..1500).step_by(5)) {
        for x in (0..1000).step_by(5) {
            assert!(
                !white(x, y),
                "nothing white outside the label box at {x},{y}"
            );
        }
    }
}

#[test]
fn a_custom_collection_logo_fills_the_logo_box_keeping_its_shape() {
    // 400x100 scales to 700x175 in the 700x460 box at (150, 330), centred
    // at y 472..648; its transparent sides show the background.
    let logo = red_logo(400, 100);
    let poster = render_collection(Some("imdb"), Some(&logo), "");
    let red = |pixel: &Rgb<u8>| pixel.0[0] > 200 && pixel.0[1] < 60 && pixel.0[2] < 60;
    let mut inside = 0;
    for (x, y, pixel) in poster.enumerate_pixels() {
        if !red(pixel) {
            continue;
        }
        assert!(
            (210..=790).contains(&x) && (466..=654).contains(&y),
            "logo drawn outside its place at ({x}, {y})"
        );
        inside += 1;
    }
    assert!(inside > 50_000, "the logo is drawn: {inside} red pixels");
    // The custom logo replaces the provider's.
    let plain = collection_poster(None, "");
    assert_eq!(poster.get_pixel(500, 360), plain.get_pixel(500, 360));
}

#[test]
fn collection_logos_are_normalised_to_bounded_pngs() {
    let big = poster(ImageFormat::Png, 3000, 1000);
    let png = normalize_collection_logo(&big).unwrap();
    let image = image::load_from_memory_with_format(&png, ImageFormat::Png).unwrap();
    assert_eq!(image.width(), MAX_COLLECTION_LOGO_DIMENSION);
    assert!(normalize_collection_logo(&poster(ImageFormat::Jpeg, 40, 20)).is_ok());
    assert!(normalize_collection_logo(&poster(ImageFormat::WebP, 40, 20)).is_ok());
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="10"/>"#;
    assert!(normalize_collection_logo(svg).is_err(), "SVG is refused");
    assert!(normalize_collection_logo(b"not an image").is_err());
}

/// A source JPEG cut short is refused with its own code by the overlay
/// master and the collection logo, never drawn with its missing part filled.
#[test]
fn jpegs_cut_short_are_refused_as_truncated_by_masters_and_logos() {
    let whole = poster(ImageFormat::Jpeg, 400, 600);
    let cut = &whole[..whole.len() * 2 / 3];
    let pool = crate::media::images::processor::artwork_pool(2).unwrap();
    let truncated = Some(crate::error_reasons::MEDIA_IMAGE_TRUNCATED);
    let error = pool.install(|| encode_master(cut)).unwrap_err();
    assert_eq!(error.validation_reason(), truncated);
    let error = normalize_collection_logo(cut).unwrap_err();
    assert_eq!(error.validation_reason(), truncated);
    assert!(pool.install(|| encode_master(&whole)).is_ok());
}

#[tokio::test]
async fn collection_logos_are_stored_per_list_and_replaced_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    assert_eq!(engine.read_collection_logo("list-1").await.unwrap(), None);
    engine
        .store_collection_logo("list-1", red_logo(40, 20))
        .await
        .unwrap();
    let first = engine
        .read_collection_logo("list-1")
        .await
        .unwrap()
        .unwrap();
    engine
        .store_collection_logo("list-1", red_logo(80, 20))
        .await
        .unwrap();
    let second = engine
        .read_collection_logo("list-1")
        .await
        .unwrap()
        .unwrap();
    assert_ne!(first, second, "a new upload replaces the old one");
    assert_eq!(engine.read_collection_logo("list-2").await.unwrap(), None);
    let files = std::fs::read_dir(dir.path().join("overlays/collection-logos"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(files, vec!["list-1.png".to_string()]);

    let oversize = vec![0_u8; MAX_COLLECTION_LOGO_BYTES + 1];
    assert!(
        engine
            .store_collection_logo("list-1", oversize)
            .await
            .is_err()
    );
    assert!(
        engine
            .store_collection_logo("list-1", b"not an image".to_vec())
            .await
            .is_err()
    );
    assert_eq!(
        engine
            .read_collection_logo("list-1")
            .await
            .unwrap()
            .unwrap(),
        second,
        "a refused upload keeps the stored logo"
    );
    assert!(
        engine
            .store_collection_logo("../escape", red_logo(40, 20))
            .await
            .is_err()
    );
}

#[tokio::test]
async fn logo_listing_agrees_with_reading_each_logo() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    // No folder yet: no logos, as each read finds none.
    assert!(engine.collection_logo_ids().await.unwrap().is_empty());
    for list in ["list-1", "list-3"] {
        engine
            .store_collection_logo(list, red_logo(40, 20))
            .await
            .unwrap();
    }
    // Strays that are not a list's logo.
    let logos = dir.path().join("overlays/collection-logos");
    std::fs::write(logos.join(".list-4.png.tmp"), b"partial").unwrap();
    std::fs::write(logos.join("notes.txt"), b"not a logo").unwrap();

    let listed = engine.collection_logo_ids().await.unwrap();
    for list in ["list-1", "list-2", "list-3", "list-4"] {
        assert_eq!(
            listed.contains(list),
            engine.read_collection_logo(list).await.unwrap().is_some(),
            "{list}"
        );
    }
    assert_eq!(listed.len(), 2);
}

// ── Format logos ───────────────────────────────────────────────────────────

/// The numbers of attribute `name` on the first `<use>` of `logo`.
fn logo_box(out: &str, logo: &str) -> (f64, f64, f64, f64) {
    let start = out
        .find(&format!("<use href=\"#scryer-logo-{logo}\""))
        .unwrap_or_else(|| panic!("no {logo} logo in {out}"));
    let element = &out[start..start + out[start..].find("/>").unwrap()];
    let number = |name: &str| -> f64 {
        let at = element.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
        element[at..at + element[at..].find('"').unwrap()]
            .parse()
            .unwrap()
    };
    (number("x"), number("y"), number("width"), number("height"))
}

#[test]
fn format_logos_replace_their_labels_at_the_text_size() {
    let svg = template(
        r##"<text x="500" y="100" font-size="50" fill="#f5c542" text-anchor="middle" data-scryer-logos="true">{{audio_label}} {{audio_channels}}</text>"##,
    );
    let out = preprocess(
        &svg,
        &values(&[
            ("audio_codec", "truehd_atmos"),
            ("audio_label", "TRUEHD ATMOS"),
            ("audio_channels", "7.1"),
        ]),
    )
    .unwrap();
    assert!(
        !out.contains("TRUEHD ATMOS"),
        "the label is replaced: {out}"
    );
    assert!(out.contains(">7.1</text>"), "the rest stays text: {out}");
    assert!(out.contains("<symbol id=\"scryer-logo-dolby-atmos\""));
    assert!(!out.contains("data-scryer-logos"));
    let (_, y, width, height) = logo_box(&out, "dolby-atmos");
    // Sized from the font, in the logo's own proportions (2440x320), and
    // centred on the text's capitals; it takes the text's colour.
    assert!((height - 40.0).abs() < 0.01, "{height}");
    assert!((width / height - 2440.0 / 320.0).abs() < 0.01);
    assert!((y + height / 2.0 - (100.0 - 50.0 * 0.36)).abs() < 0.01);
    assert!(out.contains("fill=\"#f5c542\"/>"), "{out}");
}

#[test]
fn text_without_a_format_logo_is_unchanged_by_the_switch() {
    let plain = r#"<text x="500" y="100" font-size="50" text-anchor="middle" data-scryer-fit="300 50 400 100">{{audio_label}} {{audio_channels}}</text>"#;
    let with_logos = plain.replace("<text ", "<text data-scryer-logos=\"true\" ");
    let values = values(&[
        ("audio_codec", "aac"),
        ("audio_label", "AAC"),
        ("audio_channels", "2.0"),
    ]);
    assert_eq!(
        preprocess(&template(plain), &values).unwrap(),
        preprocess(&template(&with_logos), &values).unwrap()
    );
}

#[test]
fn fitted_format_logos_shrink_with_the_text() {
    // Too wide for the box at 60: the logo and text shrink together, and the
    // line stays centred on x.
    let svg = template(
        r#"<text x="500" y="0" font-size="60" text-anchor="middle" data-scryer-logos="true" data-scryer-fit="400 0 200 100">{{audio_label}} {{audio_channels}}</text>"#,
    );
    let out = preprocess(
        &svg,
        &values(&[
            ("audio_codec", "ddp_atmos"),
            ("audio_label", "DD+ ATMOS"),
            ("audio_channels", "5.1"),
        ]),
    )
    .unwrap();
    let (x, _, width, height) = logo_box(&out, "dolby-atmos");
    assert!(height < 60.0 * 0.8, "shrunk: {height}");
    assert!(
        x >= 400.0 && x + width <= 600.0,
        "inside the box: {x} {width}"
    );
    let at = out.find("font-size=\"").unwrap() + "font-size=\"".len();
    let size: f64 = out[at..at + out[at..].find('"').unwrap()].parse().unwrap();
    assert!(
        (height - size * 0.8).abs() < 0.05,
        "the text shrinks to the same size: {size} {height}"
    );
}

#[test]
fn imax_editions_and_hdr_formats_show_their_logos() {
    let svg = template(
        r#"<text x="0" y="100" font-size="40" data-scryer-logos="true">{{edition_label}}</text><text x="0" y="300" font-size="40" data-scryer-logos="true">{{hdr_label}}</text>"#,
    );
    let out = preprocess(
        &svg,
        &values(&[
            ("edition_label", "IMAX ENHANCED"),
            ("hdr", "dv"),
            ("hdr_label", "DOLBY VISION"),
        ]),
    )
    .unwrap();
    logo_box(&out, "imax");
    logo_box(&out, "dolby-vision");
    assert!(out.contains(">ENHANCED</text>"), "{out}");
    // HLG has no logo and stays text.
    let hlg = preprocess(
        &template(r#"<text data-scryer-logos="true">{{hdr_label}}</text>"#),
        &values(&[("hdr", "hlg"), ("hdr_label", "HLG")]),
    )
    .unwrap();
    assert!(
        hlg.contains(">HLG</text>") && !hlg.contains("<use"),
        "{hlg}"
    );
}

#[test]
fn format_logo_misuse_is_rejected() {
    for body in [
        r#"<rect data-scryer-logos="true"/>"#,
        r#"<text data-scryer-logos="yes">{{hdr_label}}</text>"#,
        r#"<text data-scryer-logos="true"><tspan>{{hdr_label}}</tspan></text>"#,
    ] {
        assert!(validate(&template(body)).is_err(), "{body}");
    }
    assert!(validate(&template(r#"<text data-scryer-logos="false">x</text>"#)).is_ok());
}

#[test]
fn a_format_logo_is_drawn_where_its_label_was() {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1000 1500" data-scryer-version="1"><text x="500" y="800" font-size="100" fill="#ff0000" text-anchor="middle" data-scryer-logos="true">{{audio_label}}</text></svg>"##;
    let jpeg = OverlayRenderer::new()
        .render_preview(
            None,
            svg,
            COUNTDOWN_TEMPLATE,
            &values(&[("audio_codec", "dtshd_ma"), ("audio_label", "DTS-HD MA")]),
        )
        .expect("preview");
    let image = image::load_from_memory(&jpeg).unwrap().to_rgb8();
    let (width, height) = image.dimensions();
    let red = |pixel: &image::Rgb<u8>| pixel.0[0] > 180 && pixel.0[1] < 90 && pixel.0[2] < 90;
    let (mut inside, mut left, mut right) = (0, u32::MAX, 0);
    for (x, y, pixel) in image.enumerate_pixels() {
        if red(pixel) {
            // The 80-unit-high logo centred on y 764 of 1500.
            let unit_y = f64::from(y) * 1500.0 / f64::from(height);
            assert!(
                (715.0..=815.0).contains(&unit_y),
                "logo outside its line at {y}"
            );
            inside += 1;
            left = left.min(x);
            right = right.max(x);
        }
    }
    assert!(inside > 200, "the logo is drawn in the text's colour");
    // Centred on x 500, where the label was anchored.
    let centre = f64::from(left + right) / 2.0 * 1000.0 / f64::from(width);
    assert!((centre - 500.0).abs() < 15.0, "centred: {centre}");
}

#[test]
fn every_countdown_style_draws_each_day_and_the_side_ones_keep_the_top_badges() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let original = poster(ImageFormat::Png, 500, 750);
    let renderer = OverlayRenderer::new();
    let undated = renderer
        .compose(
            &original,
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            &sample_fields(),
        )
        .unwrap();
    assert_eq!(
        engine.countdown_style_template(PosterCountdownStyle::CornerRibbon),
        COUNTDOWN_TEMPLATE
    );
    let mut drawn = std::collections::HashSet::new();
    for style in PosterCountdownStyle::ALL {
        let svg = engine.countdown_style_template(style);
        assert!(drawn.insert(svg), "{style:?} has a template of its own");
        template::validate(svg).unwrap_or_else(|error| panic!("{style:?}: {error}"));
        assert!(template::uses_lifecycle_fields(svg), "{style:?}");
        let mut days_drawn = Vec::new();
        for days in ["0", "1", "3", "30", "365"] {
            let dated = renderer
                .compose(
                    &original,
                    POSTER_SHIPPED_TEMPLATE,
                    svg,
                    &countdown_values(days),
                )
                .unwrap();
            assert!(dated != undated, "{style:?} draws {days} days");
            // The lower half, where the built-in template's edition and
            // audio badges sit, is never covered.
            for y in (375..750).step_by(5) {
                for x in (0..500).step_by(5) {
                    assert_eq!(dated.get_pixel(x, y), undated.get_pixel(x, y), "{style:?}");
                }
            }
            // The flag and the badge sit below the top badge row.
            if matches!(
                style,
                PosterCountdownStyle::Flag | PosterCountdownStyle::Badge
            ) {
                for y in (0..85).step_by(3) {
                    for x in (0..500).step_by(3) {
                        assert_eq!(
                            dated.get_pixel(x, y),
                            undated.get_pixel(x, y),
                            "{style:?} at {x},{y}"
                        );
                    }
                }
            }
            days_drawn.push(dated);
        }
        assert!(
            days_drawn.windows(2).all(|pair| pair[0] != pair[1]),
            "{style:?} shows each day differently"
        );
    }
}

#[test]
fn every_landscape_countdown_style_draws_each_day_and_keeps_the_episode_badges() {
    let dir = tempfile::tempdir().unwrap();
    let engine = engine(dir.path());
    let original = poster(ImageFormat::Png, 1280, 720);
    let renderer = OverlayRenderer::new();
    let undated = renderer
        .compose(
            &original,
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            &sample_fields(),
        )
        .unwrap();
    // The corner ribbon style's landscape form is the band along the bottom.
    assert_eq!(
        engine.landscape_countdown_template(PosterCountdownStyle::CornerRibbon),
        COUNTDOWN_LANDSCAPE_TEMPLATE
    );
    let mut drawn = std::collections::HashSet::new();
    for style in PosterCountdownStyle::ALL {
        let svg = engine.landscape_countdown_template(style);
        assert!(drawn.insert(svg), "{style:?} has a template of its own");
        assert_ne!(svg, engine.countdown_style_template(style), "{style:?}");
        template::validate(svg).unwrap_or_else(|error| panic!("{style:?}: {error}"));
        assert!(template::uses_lifecycle_fields(svg), "{style:?}");
        let mut days_drawn = Vec::new();
        for days in ["0", "1", "3", "30", "365"] {
            let dated = renderer
                .compose(
                    &original,
                    EPISODE_SHIPPED_TEMPLATE,
                    svg,
                    &countdown_values(days),
                )
                .unwrap();
            assert_eq!((dated.width(), dated.height()), (1280, 720));
            assert!(dated != undated, "{style:?} draws {days} days");
            // The shipped template's badges along the top are never
            // covered: resolution and audio on the left, HDR on the right.
            for y in (0..110).step_by(3) {
                for x in (0..660).chain(946..1280).step_by(3) {
                    assert_eq!(
                        dated.get_pixel(x, y),
                        undated.get_pixel(x, y),
                        "{style:?} at {x},{y}"
                    );
                }
            }
            days_drawn.push(dated);
        }
        assert!(
            days_drawn.windows(2).all(|pair| pair[0] != pair[1]),
            "{style:?} shows each day differently"
        );
    }
}

/// Peak heap of the first run of `work` on `pool`, and the median time of
/// `runs` runs, in milliseconds.
fn peak_and_median_ms<T: Send>(
    pool: &rayon::ThreadPool,
    runs: usize,
    work: impl Fn() -> T + Sync,
) -> (usize, f64) {
    let before = crate::test_alloc::reset_peak();
    let first = pool.install(&work);
    let peak = crate::test_alloc::peak() - before;
    drop(first);
    let mut samples = (0..runs)
        .map(|_| {
            let clock = std::time::Instant::now();
            std::hint::black_box(pool.install(&work));
            clock.elapsed().as_secs_f64() * 1000.0
        })
        .collect::<Vec<_>>();
    samples.sort_by(f64::total_cmp);
    (peak, samples[samples.len() / 2])
}

/// A 1000x1500 poster as a PNG, opaque or with alpha falling from top to
/// bottom.
fn measured_source(translucent: bool) -> Vec<u8> {
    let mut image = noisy(1000, 1500);
    if translucent {
        for (_, y, pixel) in image.enumerate_pixels_mut() {
            pixel[3] = (255 - y * 200 / 1500) as u8;
        }
    }
    let mut png = Cursor::new(Vec::new());
    image.write_to(&mut png, ImageFormat::Png).unwrap();
    png.into_inner()
}

/// Peak heap and time of one full 1000x1500 poster render, end to end and
/// stage by stage, opaque and translucent, on a two-thread artwork pool
/// (colour and alpha AVIF encodes may run at once) and a one-thread pool
/// (they run one after the other). Run with
/// `--cargo-profile release-thin --run-ignored only --no-capture`.
#[test]
#[ignore = "measurement"]
fn measure_a_full_poster_render() {
    use crate::media::images::encode_policy::{POSTER_AVIF_QUALITY, POSTER_AVIF_SPEED};
    use crate::media::images::processor::artwork_pool;
    let encode = |image: &Rgba8| {
        artwork::encode_avif(
            image.view(),
            POSTER_AVIF_SPEED,
            POSTER_AVIF_QUALITY,
            scryer_image_processing::codec::avif::pool_threads(),
        )
    };
    const RUNS: usize = 5;
    let renderer = OverlayRenderer::new();
    let values = sample_fields();
    for translucent in [false, true] {
        for threads in [2, 1] {
            let pool = artwork_pool(threads).unwrap();
            let label = format!(
                "{} on {threads} thread{}",
                if translucent { "translucent" } else { "opaque" },
                if threads == 1 { "" } else { "s" }
            );
            let source = measured_source(translucent);
            let (master_peak, master_ms) =
                peak_and_median_ms(&pool, RUNS, || encode_master(&source).unwrap());
            let master = pool.install(|| encode_master(&source).unwrap());
            let (decode_peak, decode_ms) = peak_and_median_ms(&pool, RUNS, || {
                crate::media::images::pixels::load(&master).unwrap()
            });
            let (compose_peak, compose_ms) = peak_and_median_ms(&pool, RUNS, || {
                renderer
                    .compose(
                        &master,
                        POSTER_SHIPPED_TEMPLATE,
                        COUNTDOWN_TEMPLATE,
                        &values,
                    )
                    .unwrap()
            });
            let composed = renderer
                .compose(
                    &master,
                    POSTER_SHIPPED_TEMPLATE,
                    COUNTDOWN_TEMPLATE,
                    &values,
                )
                .unwrap();
            let has_alpha = !composed.is_opaque();
            let (full_peak, full_ms) =
                peak_and_median_ms(&pool, RUNS, || encode(&composed).unwrap());
            let (w250_peak, w250_ms) = peak_and_median_ms(&pool, RUNS, || {
                encode(&artwork::resize(composed.view(), 250, 375).unwrap()).unwrap()
            });
            let (w70_peak, w70_ms) = peak_and_median_ms(&pool, RUNS, || {
                encode(&artwork::resize(composed.view(), 70, 105).unwrap()).unwrap()
            });
            let rendered = pool
                .install(|| {
                    renderer.render(
                        &master,
                        POSTER_SHIPPED_TEMPLATE,
                        COUNTDOWN_TEMPLATE,
                        &values,
                        true,
                    )
                })
                .unwrap();
            let push_base = rendered.push_base.clone().expect("push base kept");
            drop(rendered);
            let (webp_peak, webp_ms) = peak_and_median_ms(&pool, RUNS, || {
                renderer
                    .encode_push(&push_base, PushImageFormat::Webp, "change-key")
                    .unwrap()
            });
            drop(push_base);
            let (total_peak, total_ms) = peak_and_median_ms(&pool, RUNS, || {
                let rendered = renderer
                    .render(
                        &master,
                        POSTER_SHIPPED_TEMPLATE,
                        COUNTDOWN_TEMPLATE,
                        &values,
                        true,
                    )
                    .unwrap();
                let pushed = renderer
                    .encode_push(
                        rendered.push_base.as_ref().unwrap(),
                        PushImageFormat::Webp,
                        "change-key",
                    )
                    .unwrap();
                (rendered.variants, pushed)
            });
            let dated = countdown_values("3");
            let (dated_peak, dated_ms) = peak_and_median_ms(&pool, RUNS, || {
                renderer
                    .render(
                        &master,
                        POSTER_SHIPPED_TEMPLATE,
                        COUNTDOWN_TEMPLATE,
                        &dated,
                        true,
                    )
                    .unwrap()
            });
            eprintln!(
                "{label} (composed has alpha: {has_alpha}):\n  \
                 master encode {master_peak} B {master_ms:.1} ms\n  \
                 master decode {decode_peak} B {decode_ms:.1} ms\n  \
                 compose (decode, canvas, SVG) {compose_peak} B {compose_ms:.1} ms\n  \
                 full AVIF {full_peak} B {full_ms:.1} ms\n  \
                 w250 shrink + AVIF {w250_peak} B {w250_ms:.1} ms\n  \
                 w70 shrink + AVIF {w70_peak} B {w70_ms:.1} ms\n  \
                 WebP push copy {webp_peak} B {webp_ms:.1} ms\n  \
                 end to end (render + WebP push) {total_peak} B {total_ms:.1} ms\n  \
                 dated render (countdown drawn, base kept) {dated_peak} B {dated_ms:.1} ms"
            );
        }
    }
}

// ── Episode template previews ─────────────────────────────────────────────

/// True for a lossy WebP: a `VP8 ` image chunk, never the lossless `VP8L`.
fn is_lossy_webp(bytes: &[u8]) -> bool {
    assert_eq!(image::guess_format(bytes).unwrap(), ImageFormat::WebP);
    bytes.windows(4).any(|chunk| chunk == b"VP8 ") && !bytes.windows(4).any(|c| c == b"VP8L")
}

#[test]
fn thumbnails_are_small_lossy_webp_of_each_shape_with_the_badges_drawn() {
    let renderer = OverlayRenderer::new();
    let sample = values(&[("resolution", "2160p")]);
    for (template, countdown, shape, size) in [
        (
            POSTER_SHIPPED_TEMPLATE,
            COUNTDOWN_TEMPLATE,
            OverlayTemplateShape::Poster,
            (POSTER_THUMBNAIL_WIDTH, POSTER_THUMBNAIL_HEIGHT),
        ),
        (
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            OverlayTemplateShape::Episode,
            (EPISODE_THUMBNAIL_WIDTH, EPISODE_THUMBNAIL_HEIGHT),
        ),
    ] {
        let drawn = renderer
            .render_thumbnail(template, countdown, &sample, shape)
            .expect("thumbnail");
        assert!(is_lossy_webp(&drawn));
        assert!(!has_marker(&drawn), "thumbnails are never stored");
        let image = image::load_from_memory(&drawn).unwrap();
        assert_eq!((image.width(), image.height()), size, "{shape:?}");

        let bare = renderer
            .render_thumbnail(template, countdown, &empty_values(), shape)
            .expect("bare thumbnail");
        let bare = image::load_from_memory(&bare).unwrap();
        assert_ne!(
            image.to_rgb8().into_raw(),
            bare.to_rgb8().into_raw(),
            "{shape:?}: the sample's badge is drawn"
        );
    }
}

#[test]
fn episode_previews_are_landscape_lossy_webp() {
    let renderer = OverlayRenderer::new();
    let sample = values(&[("resolution", "2160p")]);

    let placeholder = renderer
        .render_episode_preview(
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            &sample,
        )
        .expect("placeholder preview");
    assert!(is_lossy_webp(&placeholder));
    let image = image::load_from_memory(&placeholder).unwrap();
    assert_eq!(
        (image.width(), image.height()),
        (EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)
    );

    // A still of another aspect is cropped to fill the landscape frame.
    let still = poster(ImageFormat::Png, 1920, 1200);
    let fitted = renderer
        .render_episode_preview_still(&still)
        .expect("fitted still");
    assert!(is_lossy_webp(&fitted));
    let image = image::load_from_memory(&fitted).unwrap();
    assert_eq!(
        (image.width(), image.height()),
        (EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)
    );

    // The layer drawn over a still is the same size, transparent where the
    // template draws nothing.
    let layer = renderer
        .render_episode_preview_layer(
            EPISODE_SHIPPED_TEMPLATE,
            COUNTDOWN_LANDSCAPE_TEMPLATE,
            &sample,
        )
        .expect("layer");
    let layer = webp_pixels(&layer);
    assert_eq!(
        layer.dimensions(),
        (EPISODE_PREVIEW_WIDTH, EPISODE_PREVIEW_HEIGHT)
    );
    assert!(layer.pixels().any(|pixel| pixel.0[3] == 0));
    assert!(layer.pixels().any(|pixel| pixel.0[3] > 0));
}

#[test]
fn a_refused_template_says_where_and_what() {
    use scryer_application::RefusalFactValue;
    use scryer_application::overlays::reasons::{self, facts};

    let fact = |error: &scryer_application::AppError, key: &str| {
        error
            .refusal_facts()
            .iter()
            .find(|fact| fact.key == key)
            .map(|fact| match &fact.value {
                RefusalFactValue::Text(value) => value.clone(),
                RefusalFactValue::List(values) => values.join(","),
            })
    };

    // The forbidden element is on the third line, after two spaces.
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" data-scryer-version=\"1\">\n  <g/>\n  <script/>\n</svg>";
    let error = template::validate(svg).expect_err("script is refused");
    assert_eq!(error.validation_reason(), Some(reasons::TEMPLATE_INVALID));
    assert_eq!(fact(&error, facts::ELEMENT).as_deref(), Some("script"));
    assert_eq!(fact(&error, facts::LINE).as_deref(), Some("3"));
    assert_eq!(fact(&error, facts::COLUMN).as_deref(), Some("3"));

    // A bad attribute value names the element, the attribute and the value.
    let svg = "<svg xmlns=\"http://www.w3.org/2000/svg\" data-scryer-version=\"99\"/>";
    let error = template::validate(svg).expect_err("version is refused");
    assert_eq!(fact(&error, facts::ELEMENT).as_deref(), Some("svg"));
    assert_eq!(
        fact(&error, facts::ATTRIBUTE).as_deref(),
        Some("data-scryer-version")
    );
    assert_eq!(fact(&error, facts::VALUE).as_deref(), Some("99"));
    assert_eq!(fact(&error, facts::LINE).as_deref(), Some("1"));
    assert_eq!(fact(&error, facts::COLUMN).as_deref(), Some("1"));
}

#[test]
fn line_and_column_count_characters_not_bytes() {
    assert_eq!(template::line_and_column("abc", 0), (1, 1));
    assert_eq!(template::line_and_column("a\nbc", 3), (2, 2));
    // "é" is two bytes and one column.
    assert_eq!(template::line_and_column("é<x", 2), (1, 2));
    // An offset inside a character, or past the end, is clamped.
    assert_eq!(template::line_and_column("é", 1), (1, 1));
    assert_eq!(template::line_and_column("ab", 99), (1, 3));
}
