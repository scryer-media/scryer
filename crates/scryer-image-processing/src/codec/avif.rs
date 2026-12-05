//! RGBA8 to AVIF through rav1e directly.
//!
//! The output is byte-for-byte what `image`'s `AvifEncoder` produces today
//! through `ravif` 0.13 and `avif-serialize` 0.8: 8-bit YCbCr (BT.601 matrix,
//! BT.709 primaries, sRGB transfer), full range, 4:4:4, ravif's per-speed
//! tweaks and quality-to-quantizer mapping, and the same container layout.
//! A translucent image also gets ravif's monochrome alpha item, at the colour
//! quality, after ravif's clean-up of the colour under transparent pixels;
//! an opaque one has no alpha item.
//!
//! rav1e's nested work runs on the calling Rayon pool, which only decides
//! how many tiles encode at once. The tile count comes from the picture's
//! area alone (see [`PIXELS_PER_TILE`]), so the bytes never depend on the
//! pool or the host. `image` sets tiles from the host's cores instead, so
//! an image large enough for more than one tile encodes differently.

use rav1e::prelude::*;

/// AV1 caps each frame side at 65,536 pixels.
pub const MAX_DIMENSION: u32 = 65_536;
/// Matches the largest source the artwork pipeline accepts.
pub const MAX_PIXELS: u64 = 100_000_000;

/// Why an image was not encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AvifEncodeError {
    /// A side is zero or exceeds [`MAX_DIMENSION`], or the area exceeds
    /// [`MAX_PIXELS`].
    Dimensions { width: u32, height: u32 },
    /// The buffer is not `width * height * 4` bytes.
    BufferLength { expected: usize, actual: usize },
    /// The speed is outside 1 to 10.
    Speed(u8),
    /// The quality is outside 1 to 100.
    Quality(u8),
    /// The call is not on an artwork worker, so rav1e's work would land on
    /// some other pool.
    NotArtworkWorker,
    /// The encoded file would not fit the container's 32-bit offsets.
    TooLarge,
    /// rav1e refused the configuration or failed to encode.
    Encoder(String),
}

impl std::fmt::Display for AvifEncodeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Dimensions { width, height } => {
                write!(f, "AVIF dimensions {width}x{height} are out of range")
            }
            Self::BufferLength { expected, actual } => {
                write!(f, "RGBA buffer holds {actual} bytes, expected {expected}")
            }
            Self::Speed(speed) => write!(f, "AVIF speed {speed} is outside 1 to 10"),
            Self::Quality(quality) => write!(f, "AVIF quality {quality} is outside 1 to 100"),
            Self::NotArtworkWorker => f.write_str("AVIF encoding requires an artwork worker"),
            Self::TooLarge => f.write_str("encoded AVIF exceeds 4 GiB"),
            Self::Encoder(message) => write!(f, "AV1 encoder failed: {message}"),
        }
    }
}

impl std::error::Error for AvifEncodeError {}

/// The artwork pool's worker thread names start with this. It mirrors the
/// prefix the pool is built with in `processor`.
const ARTWORK_THREAD_PREFIX: &str = "scry-aw-";

/// Encode RGBA8 pixels (row-major, no padding) as AVIF, attaching
/// `exif` (a TIFF block, or an already framed HEIF Exif item) when given.
///
/// Runs only on an artwork worker. rav1e's parallel work stays on that
/// worker's pool, so concurrent encodes together use at most the pool's
/// threads; the tile count comes from the picture alone.
pub fn encode_rgba8(
    rgba: &[u8],
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    require_artwork_worker()?;
    let tiles = picture_tiles(width, height, speed, quality);
    encode_with_tiles(rgba, width, height, speed, quality, exif, tiles)
}

/// [`encode_rgba8`] of a buffer the caller gives up: it is freed once the
/// encoder's own planes are filled from it, before the encode runs, so it
/// is never held alongside the encoder's working memory. The bytes are
/// the same as [`encode_rgba8`] gives.
pub fn encode_rgba8_owned(
    rgba: Vec<u8>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    require_artwork_worker()?;
    let tiles = picture_tiles(width, height, speed, quality);
    encode_source(
        Rgba::Owned(rgba),
        width,
        height,
        speed,
        quality,
        exif,
        tiles,
    )
}

fn require_artwork_worker() -> Result<(), AvifEncodeError> {
    let on_artwork_worker = rayon::current_thread_index().is_some()
        && std::thread::current()
            .name()
            .is_some_and(|name| name.starts_with(ARTWORK_THREAD_PREFIX));
    if on_artwork_worker {
        Ok(())
    } else {
        Err(AvifEncodeError::NotArtworkWorker)
    }
}

/// The pixels an encode reads: borrowed, or owned and freed once read.
enum Rgba<'a> {
    Borrowed(&'a [u8]),
    Owned(Vec<u8>),
}

impl Rgba<'_> {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Borrowed(bytes) => bytes,
            Self::Owned(bytes) => bytes,
        }
    }
}

/// Picture area per AV1 tile: a 300x300 square. Tiles bound the encoder's
/// working memory, so more of them lower the peak. Measured on noise, a
/// 1000x1500 master falls from 103 MB on one tile to 39 MB on 16 (54 MB
/// with four tiles in flight), a 2000x3000 poster from 395 MB to 134 MB on
/// 64, and a 3840x2160 background from 542 MB to 180 MB on 56.
/// Output grows by under 0.2% on noise and PSNR is unchanged; a 250-wide or
/// smaller copy stays one tile.
pub(crate) const PIXELS_PER_TILE: usize = 300 * 300;

/// How many tiles an encode uses. The target is the picture's area over
/// [`PIXELS_PER_TILE`], capped by ravif's smallest tile area, rounded down
/// to a power of two, and at least one. rav1e cannot lay out every count:
/// asked for `n`, it encodes the first layout on its ladder with at least
/// `n` tiles, which on a 3840x2160 picture turns a request for 64 into 105.
/// So this returns the largest count rav1e actually lays out that does not
/// exceed the target, and requesting it yields exactly that many tiles.
/// The pool never enters into it.
pub(crate) fn picture_tiles(width: u32, height: u32, speed: u8, quality: u8) -> usize {
    // An empty picture has no layout; the encode refuses it afterwards.
    if width == 0 || height == 0 {
        return 1;
    }
    let wanted = (width as usize * height as usize) / PIXELS_PER_TILE;
    let target = 1
        << wanted
            .min(area_tiles(width, height, speed, quality))
            .max(1)
            .ilog2();
    (1..=target)
        .rev()
        .map(|requested| rav1e_tiles(width, height, requested))
        .find(|&actual| actual <= target)
        .unwrap_or(1)
}

/// The number of tiles rav1e encodes when asked for `requested`: its own
/// selection loop over [`rav1e::tiling::TilingInfo`], for a still picture
/// (one frame per second) with 64x64 superblocks and no 4:2:2.
pub(crate) fn rav1e_tiles(width: u32, height: u32, requested: usize) -> usize {
    use rav1e::tiling::TilingInfo;
    const SB_SIZE_LOG2: usize = 6;
    const FRAME_RATE: f64 = 1.0;
    let layout = |cols_log2, rows_log2| {
        TilingInfo::from_target_tiles(
            SB_SIZE_LOG2,
            width as usize,
            height as usize,
            FRAME_RATE,
            cols_log2,
            rows_log2,
            false,
        )
    };
    let mut tiling = layout(0, 0);
    let (mut rows_log2, mut cols_log2) = (0, 0);
    while rows_log2 < tiling.max_tile_rows_log2 || cols_log2 < tiling.max_tile_cols_log2 {
        tiling = layout(cols_log2, rows_log2);
        if tiling.rows * tiling.cols >= requested {
            break;
        }
        if (tiling.tile_height_sb >= tiling.tile_width_sb
            && tiling.tile_rows_log2 < tiling.max_tile_rows_log2)
            || cols_log2 >= tiling.max_tile_cols_log2
        {
            rows_log2 += 1;
        } else {
            cols_log2 += 1;
        }
    }
    tiling.rows * tiling.cols
}

/// ravif's tile cap: the image area over its smallest tile area.
pub(crate) fn area_tiles(width: u32, height: u32, speed: u8, quality: u8) -> usize {
    let quantizer = quality_to_quantizer(f32::from(quality));
    let (_, min_tile) = speed_settings(speed.min(10), quantizer);
    (width as usize * height as usize) / (min_tile * min_tile)
}

pub(crate) fn encode_with_tiles(
    rgba: &[u8],
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
    tiles: usize,
) -> Result<Vec<u8>, AvifEncodeError> {
    encode_source(
        Rgba::Borrowed(rgba),
        width,
        height,
        speed,
        quality,
        exif,
        tiles,
    )
}

fn encode_source(
    source: Rgba<'_>,
    width: u32,
    height: u32,
    speed: u8,
    quality: u8,
    exif: Option<&[u8]>,
    tiles: usize,
) -> Result<Vec<u8>, AvifEncodeError> {
    let rgba = source.bytes();
    let pixels = u64::from(width) * u64::from(height);
    if width == 0
        || height == 0
        || width > MAX_DIMENSION
        || height > MAX_DIMENSION
        || pixels > MAX_PIXELS
    {
        return Err(AvifEncodeError::Dimensions { width, height });
    }
    let expected = pixels as usize * 4;
    if rgba.len() != expected {
        return Err(AvifEncodeError::BufferLength {
            expected,
            actual: rgba.len(),
        });
    }
    if !(1..=10).contains(&speed) {
        return Err(AvifEncodeError::Speed(speed));
    }
    if !(1..=100).contains(&quality) {
        return Err(AvifEncodeError::Quality(quality));
    }
    let (w, h) = (width as usize, height as usize);
    let prepare = |chroma, fill: &dyn Fn(&mut Frame<u8>)| {
        prepare_av1(w, h, speed, quality, tiles, chroma, fill)
    };
    // Every plane is filled before any encode starts, so the source is
    // released first and never held beside the encoder's working memory.
    if rgba.as_chunks::<4>().0.iter().all(|px| px[3] == 255) {
        let color = prepare(ChromaSampling::Cs444, &|frame| {
            fill_color(frame, rgba, w, h, false)
        })?;
        drop(source);
        let color = finish_av1(color)?;
        return container(&color, None, width, height, exif);
    }
    let (color, alpha) = rayon::join(
        || {
            prepare(ChromaSampling::Cs444, &|frame| {
                fill_color(frame, rgba, w, h, true)
            })
        },
        || {
            prepare(ChromaSampling::Cs400, &|frame| {
                fill_alpha(frame, rgba, w, h)
            })
        },
    );
    let (color, alpha) = (color?, alpha?);
    drop(source);
    // ravif encodes colour and alpha side by side; both stay on this pool
    // and each takes the same tile count.
    let (color, alpha) = rayon::join(|| finish_av1(color), || finish_av1(alpha));
    container(&color?, Some(&alpha?), width, height, exif)
}

fn quality_to_quantizer(quality: f32) -> u8 {
    let q = quality / 100.;
    let x = if q >= 0.82 {
        (1. - q) * 2.6
    } else if q > 0.25 {
        q.mul_add(-0.5, 1. - 0.125)
    } else {
        1. - q
    };
    (x * 255.).round() as u8
}

/// ravif 0.13's speed tweaks, and the smallest tile side it allows.
fn speed_settings(speed: u8, quantizer: u8) -> (SpeedSettings, usize) {
    let low_quality = quantizer < quality_to_quantizer(55.);
    let high_quality = quantizer > quality_to_quantizer(80.);
    let max_block = if high_quality { 16 } else { 64 };
    let mut s = SpeedSettings::from_preset(speed);
    s.multiref = false;
    s.rdo_lookahead_frames = 1;
    s.scene_detection_mode = SceneDetectionSpeed::None;
    s.motion.include_near_mvs = false;
    s.fast_deblock = speed >= 7 && !high_quality;
    s.transform.reduced_tx_set = speed == 4 || speed >= 9;
    s.transform.tx_domain_rate = speed >= 10;
    s.partition.encode_bottomup = speed <= 2;
    s.transform.rdo_tx_decision = speed <= 4 && !high_quality;
    s.cdef = low_quality && speed <= 9;
    s.lrf = low_quality && speed <= 8;
    s.transform.enable_inter_tx_split = speed >= 9;
    s.sgr_complexity = if speed <= 2 {
        SGRComplexityLevel::Full
    } else {
        SGRComplexityLevel::Reduced
    };
    s.motion.use_satd_subpel = false;
    s.prediction.fine_directional_intra = speed <= 6;
    s.prediction.prediction_modes = if speed <= 1 {
        PredictionModesSetting::ComplexAll
    } else {
        PredictionModesSetting::Simple
    };
    let (min, max) = match speed {
        0 => (4, 64.min(max_block)),
        1 if low_quality => (4, 64.min(max_block)),
        2 if low_quality => (4, 32.min(max_block)),
        1..=4 => (4, 16),
        5..=8 => (8, 16),
        _ => (16, 16),
    };
    let block = |side: u8| match side {
        4 => BlockSize::BLOCK_4X4,
        8 => BlockSize::BLOCK_8X8,
        16 => BlockSize::BLOCK_16X16,
        32 => BlockSize::BLOCK_32X32,
        _ => BlockSize::BLOCK_64X64,
    };
    s.partition.partition_range = PartitionRange::new(block(min), block(max));
    let min_tile = match speed {
        0 => 4096,
        1 => 2048,
        2 => 1024,
        3 => 512,
        4 => 256,
        _ => 128,
    } * if high_quality { 2 } else { 1 };
    (s, min_tile)
}

const BT601: [f32; 3] = [0.2990, 0.5870, 0.1140];

#[inline(always)]
fn ycbcr(r: u8, g: u8, b: u8) -> [u8; 3] {
    let [kr, kg, kb] = BT601;
    let (r, g, b) = (f32::from(r), f32::from(g), f32::from(b));
    let y = kb.mul_add(b, kr.mul_add(r, kg * g));
    let cb = b.mul_add(1., -y).mul_add(0.5 / (1. - kb), 128.);
    let cr = r.mul_add(1., -y).mul_add(0.5 / (1. - kr), 128.);
    [y.round() as u8, cb.round() as u8, cr.round() as u8]
}

/// An encoder and its one frame, filled and not yet sent.
struct Prepared {
    ctx: Context<u8>,
    frame: Frame<u8>,
}

fn encoder_failed(err: &dyn std::fmt::Display) -> AvifEncodeError {
    AvifEncodeError::Encoder(err.to_string())
}

/// One AV1 still, set up and filled: 4:4:4 colour with its colour
/// description, or a 4:0:0 alpha plane without one, as ravif configures
/// each.
fn prepare_av1(
    width: usize,
    height: usize,
    speed: u8,
    quality: u8,
    tiles: usize,
    chroma_sampling: ChromaSampling,
    fill: &dyn Fn(&mut Frame<u8>),
) -> Result<Prepared, AvifEncodeError> {
    let quantizer = quality_to_quantizer(f32::from(quality));
    let (speed_settings, _) = speed_settings(speed, quantizer);
    // No `with_threads`: rav1e would build its own pool. With none, its
    // parallel work runs on the caller's Rayon pool.
    let config = Config::new().with_encoder_config(EncoderConfig {
        width,
        height,
        time_base: Rational::new(1, 1),
        sample_aspect_ratio: Rational::new(1, 1),
        bit_depth: 8,
        chroma_sampling,
        chroma_sample_position: ChromaSamplePosition::Unknown,
        pixel_range: PixelRange::Full,
        color_description: (!matches!(chroma_sampling, ChromaSampling::Cs400)).then_some(
            ColorDescription {
                transfer_characteristics: TransferCharacteristics::SRGB,
                color_primaries: ColorPrimaries::BT709,
                matrix_coefficients: MatrixCoefficients::BT601,
            },
        ),
        mastering_display: None,
        content_light: None,
        enable_timing_info: false,
        still_picture: true,
        error_resilient: false,
        switch_frame_interval: 0,
        min_key_frame_interval: 0,
        max_key_frame_interval: 0,
        reservoir_frame_delay: None,
        low_latency: false,
        quantizer: quantizer.into(),
        min_quantizer: quantizer,
        bitrate: 0,
        tune: Tune::Psychovisual,
        tile_cols: 0,
        tile_rows: 0,
        tiles,
        film_grain_params: None,
        level_idx: None,
        speed_settings,
    });
    let ctx: Context<u8> = config.new_context().map_err(|err| encoder_failed(&err))?;
    let mut frame = ctx.new_frame();
    fill(&mut frame);
    Ok(Prepared { ctx, frame })
}

/// The AV1 bitstream of a prepared still.
fn finish_av1(prepared: Prepared) -> Result<Vec<u8>, AvifEncodeError> {
    let failed = |err: &dyn std::fmt::Display| encoder_failed(err);
    let Prepared { mut ctx, frame } = prepared;
    ctx.send_frame(frame).map_err(|err| failed(&err))?;
    ctx.flush();
    let mut av1 = Vec::new();
    loop {
        match ctx.receive_packet() {
            Ok(mut packet) if packet.frame_type == FrameType::KEY => av1.append(&mut packet.data),
            Ok(_) => {}
            Err(EncoderStatus::Encoded | EncoderStatus::LimitReached) => break,
            Err(err) => return Err(failed(&err)),
        }
    }
    Ok(av1)
}

/// Fills the YCbCr planes. With `clean`, the colour under transparent
/// pixels is first changed the way ravif's `UnassociatedClean` mode does.
fn fill_color(frame: &mut Frame<u8>, rgba: &[u8], width: usize, height: usize, clean: bool) {
    let mut cleaner = clean.then(|| Cleaner::new(rgba, width, height)).flatten();
    let [y, u, v] = &mut frame.planes;
    let (mut y, mut u, mut v) = (
        y.mut_slice(Default::default()),
        u.mut_slice(Default::default()),
        v.mut_slice(Default::default()),
    );
    let rows = y
        .rows_iter_mut()
        .zip(u.rows_iter_mut())
        .zip(v.rows_iter_mut())
        .zip(rgba.chunks_exact(width * 4))
        .enumerate();
    for (row, (((y, u), v), source)) in rows {
        match cleaner.as_mut() {
            Some(cleaner) => {
                for (x, [r, g, b]) in cleaner.row(row).iter().enumerate() {
                    [y[x], u[x], v[x]] = ycbcr(*r, *g, *b);
                }
            }
            None => {
                for (x, px) in source.as_chunks::<4>().0.iter().enumerate() {
                    [y[x], u[x], v[x]] = ycbcr(px[0], px[1], px[2]);
                }
            }
        }
    }
}

/// Fills a monochrome frame's only plane with the alpha channel.
fn fill_alpha(frame: &mut Frame<u8>, rgba: &[u8], width: usize, height: usize) {
    let mut plane = frame.planes[0].mut_slice(Default::default());
    for (y, source) in plane
        .rows_iter_mut()
        .zip(rgba.chunks_exact(width * 4))
        .take(height)
    {
        for (x, px) in source.as_chunks::<4>().0.iter().enumerate() {
            y[x] = px[3];
        }
    }
}

/// ravif 0.13's `blurred_dirty_alpha`, streamed: rows of the bled image are
/// built three at a time instead of as whole-image copies. Neighbourhoods
/// are 3x3 with edge pixels repeated, as `loop9` reads them. Alpha is never
/// changed, so it is always read from the source.
struct Cleaner<'a> {
    rgba: &'a [u8],
    width: usize,
    height: usize,
    background: [u8; 3],
    /// Bled rows `y - 1`, `y` and `y + 1`, clamped to the image.
    bled: [Vec<[u8; 3]>; 3],
    out: Vec<[u8; 3]>,
}

impl<'a> Cleaner<'a> {
    /// `None` when ravif leaves the colour as it is: no partly transparent
    /// pixel touches a fully transparent one.
    fn new(rgba: &'a [u8], width: usize, height: usize) -> Option<Self> {
        let mut cleaner = Self {
            rgba,
            width,
            height,
            background: [0; 3],
            bled: [Vec::new(), Vec::new(), Vec::new()],
            out: vec![[0; 3]; width],
        };
        let mut sum = [0u64; 3];
        let mut weights = 0u64;
        for y in 0..height {
            for x in 0..width {
                let px = cleaner.px(x, y);
                if px[3] == 0 || px[3] == 255 {
                    continue;
                }
                if cleaner.around(x, y).any(|n| n[3] == 0) {
                    let weight = 256 - u64::from(px[3]);
                    weights += weight;
                    for c in 0..3 {
                        sum[c] += u64::from(px[c]) * weight;
                    }
                }
            }
        }
        if weights == 0 {
            return None;
        }
        cleaner.background = sum.map(|c| (c / weights) as u8);
        let first = cleaner.bleed_row(0);
        let second = cleaner.bleed_row(1.min(height - 1));
        cleaner.bled = [first.clone(), first, second];
        Some(cleaner)
    }

    fn px(&self, x: usize, y: usize) -> [u8; 4] {
        let at = (y * self.width + x) * 4;
        [
            self.rgba[at],
            self.rgba[at + 1],
            self.rgba[at + 2],
            self.rgba[at + 3],
        ]
    }

    /// The 3x3 neighbourhood's coordinates, edges repeated.
    fn neighbours(&self, x: usize, y: usize) -> impl Iterator<Item = (usize, usize)> + use<> {
        let rows = [y.saturating_sub(1), y, (y + 1).min(self.height - 1)];
        let cols = [x.saturating_sub(1), x, (x + 1).min(self.width - 1)];
        rows.into_iter()
            .flat_map(move |row| cols.into_iter().map(move |col| (col, row)))
    }

    fn around(&self, x: usize, y: usize) -> impl Iterator<Item = [u8; 4]> + '_ {
        self.neighbours(x, y).map(|(col, row)| self.px(col, row))
    }

    /// ravif's `bleed_opaque_color` for one row.
    fn bleed_row(&self, y: usize) -> Vec<[u8; 3]> {
        (0..self.width)
            .map(|x| {
                let px = self.px(x, y);
                if px[3] == 255 {
                    return [px[0], px[1], px[2]];
                }
                let mut sum = [0u32; 3];
                let mut weights = 0u32;
                for n in self.around(x, y).filter(|n| n[3] != 0) {
                    let weight = 256 - u32::from(n[3]);
                    weights += weight;
                    for c in 0..3 {
                        sum[c] += u32::from(n[c]) * weight;
                    }
                }
                if weights == 0 {
                    return self.background;
                }
                keep_premultiplied(
                    sum.map(|c| (c / weights) as u8),
                    [px[0], px[1], px[2]],
                    px[3],
                )
            })
            .collect()
    }

    /// ravif's `blur_transparent_pixels` for row `y`. Rows are asked for in
    /// order, starting at 0.
    fn row(&mut self, y: usize) -> &[[u8; 3]] {
        if y > 0 {
            self.bled.rotate_left(1);
            self.bled[2] = self.bleed_row((y + 1).min(self.height - 1));
        }
        for x in 0..self.width {
            let alpha = self.rgba[(y * self.width + x) * 4 + 3];
            let mid = self.bled[1][x];
            let blurred = if alpha == 255 {
                mid
            } else {
                let cols = [x.saturating_sub(1), x, (x + 1).min(self.width - 1)];
                let mut sum = [0u16; 3];
                for row in &self.bled {
                    for &col in &cols {
                        for c in 0..3 {
                            sum[c] += u16::from(row[col][c]);
                        }
                    }
                }
                keep_premultiplied(sum.map(|c| (c / 9) as u8), mid, alpha)
            };
            self.out[x] = blurred;
        }
        &self.out
    }
}

/// A fully transparent pixel takes `avg`; a partly transparent one moves
/// toward it only as far as premultiplied rounding hides.
fn keep_premultiplied(avg: [u8; 3], px: [u8; 3], alpha: u8) -> [u8; 3] {
    if alpha == 0 {
        return avg;
    }
    std::array::from_fn(|c| {
        let (low, high) = premultiplied_minmax(px[c], alpha);
        avg[c].max(low).min(high)
    })
}

/// ravif's safe range for a colour value at a given alpha.
fn premultiplied_minmax(px: u8, alpha: u8) -> (u8, u8) {
    let alpha = u16::from(alpha);
    let rounded = u16::from(px) * alpha / 255 * 255;
    let low = ((rounded + 16) / alpha) as u8;
    let high = ((rounded + 239) / alpha) as u8;
    (low.min(px), high.max(px))
}

const COLOR_ID: u16 = 1;
const ALPHA_ID: u16 = 2;
const EXIF_ID: u16 = 3;
/// The Exif item's leading offset to the TIFF header, zero when it follows.
const EXIF_TIFF_OFFSET_ZERO: [u8; 4] = [0; 4];

fn put_box(out: &mut Vec<u8>, kind: &[u8; 4], body: impl FnOnce(&mut Vec<u8>)) {
    let start = out.len();
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(kind);
    body(out);
    let len = (out.len() - start) as u32;
    out[start..start + 4].copy_from_slice(&len.to_be_bytes());
}

fn put_full_box(out: &mut Vec<u8>, kind: &[u8; 4], version: u8, body: impl FnOnce(&mut Vec<u8>)) {
    put_box(out, kind, |out| {
        out.extend_from_slice(&(u32::from(version) << 24).to_be_bytes());
        body(out);
    });
}

fn put_infe(out: &mut Vec<u8>, id: u16, kind: &[u8; 4]) {
    put_full_box(out, b"infe", 2, |out| {
        out.extend_from_slice(&id.to_be_bytes());
        out.extend_from_slice(&0u16.to_be_bytes());
        out.extend_from_slice(kind);
        out.push(0);
    });
}

/// The Exif item's extents. A raw TIFF block gets the zero offset prefix; an
/// item that already starts with a valid offset to a TIFF header is kept.
fn exif_extents(exif: &[u8]) -> Vec<&[u8]> {
    let framed = exif.get(..4).is_some_and(|offset| {
        let offset = u32::from_be_bytes([offset[0], offset[1], offset[2], offset[3]]) as usize;
        4usize
            .checked_add(offset)
            .and_then(|start| exif.get(start..))
            .is_some_and(|tiff| tiff.starts_with(b"II\x2a\0") || tiff.starts_with(b"MM\0\x2a"))
    });
    if framed {
        vec![exif]
    } else {
        vec![&EXIF_TIFF_OFFSET_ZERO, exif]
    }
}

/// ftyp, meta and mdat in avif-serialize's layout: the Exif item, then the
/// alpha item, then the colour item in `iloc` and in `mdat`; colour, Exif,
/// alpha in `iinf`.
fn container(
    av1: &[u8],
    alpha: Option<&[u8]>,
    width: u32,
    height: u32,
    exif: Option<&[u8]>,
) -> Result<Vec<u8>, AvifEncodeError> {
    let mut items: Vec<(u16, Vec<&[u8]>)> = Vec::with_capacity(3);
    if let Some(exif) = exif {
        items.push((EXIF_ID, exif_extents(exif)));
    }
    if let Some(alpha) = alpha {
        items.push((ALPHA_ID, vec![alpha]));
    }
    items.push((COLOR_ID, vec![av1]));
    let payload: usize = items.iter().flat_map(|(_, e)| e).map(|e| e.len()).sum();
    let mut out = Vec::with_capacity(payload + 400);
    put_box(&mut out, b"ftyp", |out| {
        out.extend_from_slice(b"avif");
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(b"mif1miaf");
    });
    let mut offset_slots = Vec::with_capacity(3);
    put_full_box(&mut out, b"meta", 0, |out| {
        put_full_box(out, b"hdlr", 0, |out| {
            out.extend_from_slice(&0u32.to_be_bytes());
            out.extend_from_slice(b"pict");
            out.extend_from_slice(&[0; 13]);
        });
        put_full_box(out, b"pitm", 0, |out| {
            out.extend_from_slice(&COLOR_ID.to_be_bytes())
        });
        put_full_box(out, b"iloc", 0, |out| {
            out.extend_from_slice(&[0x44, 0]); // 4-byte offsets and lengths
            out.extend_from_slice(&(items.len() as u16).to_be_bytes());
            for (id, extents) in &items {
                out.extend_from_slice(&id.to_be_bytes());
                out.extend_from_slice(&0u16.to_be_bytes()); // data_reference_index
                out.extend_from_slice(&(extents.len() as u16).to_be_bytes());
                for extent in extents {
                    offset_slots.push(out.len());
                    out.extend_from_slice(&0u32.to_be_bytes());
                    out.extend_from_slice(&(extent.len() as u32).to_be_bytes());
                }
            }
        });
        put_full_box(out, b"iinf", 0, |out| {
            out.extend_from_slice(&(items.len() as u16).to_be_bytes());
            put_infe(out, COLOR_ID, b"av01");
            if exif.is_some() {
                put_infe(out, EXIF_ID, b"Exif");
            }
            if alpha.is_some() {
                put_infe(out, ALPHA_ID, b"av01");
            }
        });
        if exif.is_some() || alpha.is_some() {
            let reference = |out: &mut Vec<u8>, kind: &[u8; 4], from: u16| {
                put_box(out, kind, |out| {
                    out.extend_from_slice(&from.to_be_bytes());
                    out.extend_from_slice(&1u16.to_be_bytes());
                    out.extend_from_slice(&COLOR_ID.to_be_bytes());
                });
            };
            put_full_box(out, b"iref", 0, |out| {
                if exif.is_some() {
                    reference(out, b"cdsc", EXIF_ID);
                }
                if alpha.is_some() {
                    reference(out, b"auxl", ALPHA_ID);
                }
            });
        }
        put_box(out, b"iprp", |out| {
            put_box(out, b"ipco", |out| {
                put_full_box(out, b"ispe", 0, |out| {
                    out.extend_from_slice(&width.to_be_bytes());
                    out.extend_from_slice(&height.to_be_bytes());
                });
                // Marker and version, profile 1 (4:4:4) at level 3.1, 8-bit.
                put_box(out, b"av1C", |out| {
                    out.extend_from_slice(&[0x81, (1 << 5) | 31, 0, 0])
                });
                put_full_box(out, b"pixi", 0, |out| out.extend_from_slice(&[3, 8, 8, 8]));
                // No colr: BT.709 primaries, sRGB transfer, BT.601 matrix and
                // full range are the defaults avif-serialize leaves implicit.
                if alpha.is_some() {
                    // Profile 0, level 3.1, 8-bit, monochrome, 4:2:0 flags.
                    put_box(out, b"av1C", |out| {
                        out.extend_from_slice(&[0x81, 31, (1 << 4) | (1 << 3) | (1 << 2), 0])
                    });
                    put_full_box(out, b"pixi", 0, |out| out.extend_from_slice(&[1, 8]));
                    put_full_box(out, b"auxC", 0, |out| {
                        out.extend_from_slice(b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha\0")
                    });
                }
            });
            put_full_box(out, b"ipma", 0, |out| {
                let entries: u32 = if alpha.is_some() { 2 } else { 1 };
                out.extend_from_slice(&entries.to_be_bytes());
                out.extend_from_slice(&COLOR_ID.to_be_bytes());
                // ispe, av1C (essential), pixi.
                out.extend_from_slice(&[3, 1, 0x80 | 2, 3]);
                if alpha.is_some() {
                    out.extend_from_slice(&ALPHA_ID.to_be_bytes());
                    // ispe, alpha av1C (essential), auxC, alpha pixi.
                    out.extend_from_slice(&[4, 1, 0x80 | 4, 6, 5]);
                }
            });
        });
    });
    let mdat_payload_start = out.len() + 8;
    let file_len = mdat_payload_start + payload;
    if u32::try_from(file_len).is_err() {
        return Err(AvifEncodeError::TooLarge);
    }
    let mut next = mdat_payload_start as u32;
    let extents = items.iter().flat_map(|(_, extents)| extents);
    for (slot, extent) in offset_slots.into_iter().zip(extents.clone()) {
        out[slot..slot + 4].copy_from_slice(&next.to_be_bytes());
        next += extent.len() as u32;
    }
    out.reserve_exact(file_len - out.len());
    put_box(&mut out, b"mdat", |out| {
        for extent in extents {
            out.extend_from_slice(extent);
        }
    });
    Ok(out)
}

#[cfg(test)]
#[path = "avif_tests.rs"]
mod tests;
