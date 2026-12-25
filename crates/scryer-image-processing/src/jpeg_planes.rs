//! A trial: a JPEG's own YCbCr planes resized and encoded to AVIF, without
//! raising the chroma to the size of the luma or passing through RGB.
//!
//! A JFIF JPEG is full-range YCbCr with the BT.601 matrix, which is what
//! [`avif`](super::codec::avif) signals for the planes the encoder makes of
//! RGB, so the samples need no conversion and the signal stays as it is:
//! BT.709 primaries, the sRGB transfer, the BT.601 matrix, full range.
//!
//! JFIF centres a chroma sample among the luma samples it stands for. The
//! resize centres its taps the same way, so a chroma plane resized straight to
//! its size in the AVIF is in place: on the luma samples for 4:4:4, amid each
//! two by two of them for 4:2:0. Only where the JPEG's side is not a multiple
//! of its subsampling does the plane reach past the picture, by less than one
//! chroma sample, which is stretched over the whole side.

use avif_turbo::{
    Channel as Out, Cicp, InputPlane, InputRows, PlanarFormat, PlanarImage, Samples, SamplesMut,
    encode_planes, encode_planes_rows,
};
use image_resize_turbo::{PlaneResize, ResizeOptions};
use jpeg_turbo::{Channel, Color, Layout};

use super::codec::avif::{AvifEncodeError, options};
use super::jpeg::{ProgressiveRows, open};
use super::limits::resize_memory;
use super::{ImageError, ImageResult};

/// BT.709 primaries, the sRGB transfer, the BT.601 matrix and full range.
const COLOR: Cicp = Cicp::new(1, 13, 6, true);

/// Rows of a plane that are freed together once the encoder has them: as many
/// as it asks for at a time.
const BLOCK_ROWS: usize = 16;

/// The chroma of the AVIF.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chroma {
    /// At the size of the luma, as every other AVIF of this crate has it.
    Full,
    /// Half as wide and half as high.
    Quarter,
}

/// How the resized planes reach the encoder, which takes no planes by rows as
/// they are made. The file is the same either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handover {
    /// Copied to the encoder's own planes, and freed as they are.
    Rows,
    /// Lent until the file is made; the encoder copies the tiles it is at.
    Lent,
}

/// A resized plane, in blocks of rows.
struct Plane {
    width: usize,
    height: usize,
    /// Rows in a block.
    rows: usize,
    blocks: Vec<Vec<u8>>,
}

impl Plane {
    fn new((width, height): (u32, u32), handover: Handover) -> Self {
        let (width, height) = (width as usize, height as usize);
        let rows = match handover {
            Handover::Rows => BLOCK_ROWS,
            Handover::Lent => height,
        };
        Self {
            width,
            height,
            rows,
            blocks: Vec::with_capacity(height.div_ceil(rows)),
        }
    }

    fn push(&mut self, row: &[u8]) {
        let full = self.rows * self.width;
        if self.blocks.last().is_none_or(|block| block.len() == full) {
            let left = self.height - self.blocks.len() * self.rows;
            let rows = self.rows.min(left);
            self.blocks.push(Vec::with_capacity(rows * self.width));
        }
        if let Some(block) = self.blocks.last_mut() {
            block.extend_from_slice(row);
        }
    }

    /// Copies the rows asked for, and frees the blocks that end with them.
    fn give(&mut self, out: &mut avif_turbo::InputPlaneRows<'_>) {
        let rows = out.rows();
        for y in rows.clone() {
            let block = &self.blocks[y / self.rows];
            let row = &block[y % self.rows * self.width..][..self.width];
            if let Some(SamplesMut::U8(out)) = out.row_mut(y) {
                out.copy_from_slice(row);
            }
        }
        let given = if rows.end == self.height {
            self.blocks.len()
        } else {
            rows.end / self.rows
        };
        for block in &mut self.blocks[..given] {
            *block = Vec::new();
        }
    }
}

/// The planes of one AVIF, luma first.
pub struct Planes {
    size: (u32, u32),
    chroma: Chroma,
    handover: Handover,
    planes: [Plane; 3],
}

impl Planes {
    /// The AVIF of the planes, as
    /// [`encode_avif_owned`](super::artwork::encode_avif_owned) makes that of
    /// a picture.
    pub fn encode(self, speed: u8, quality: u8, threads: u16) -> ImageResult<Vec<u8>> {
        let options = options(speed, quality, None, threads);
        let layout = match self.chroma {
            Chroma::Full => avif_turbo::Layout::I444,
            Chroma::Quarter => avif_turbo::Layout::I420,
        };
        let (width, height) = self.size;
        let mut planes = self.planes;
        let encoded = match self.handover {
            Handover::Rows => {
                let format = PlanarFormat::new(width, height, layout, 8, COLOR);
                encode_planes_rows(&format, &options, |rows: &mut InputRows<'_>| {
                    for (channel, plane) in
                        [Out::Luma, Out::Cb, Out::Cr].into_iter().zip(&mut planes)
                    {
                        if let Some(out) = rows.plane_mut(channel) {
                            plane.give(out);
                        }
                    }
                    Ok(())
                })
            }
            Handover::Lent => {
                let planes = planes.each_ref().map(|plane| {
                    let samples = plane.blocks.first().map_or(&[][..], Vec::as_slice);
                    InputPlane::new(Samples::U8(samples), plane.width)
                });
                let image = PlanarImage::new(width, height, layout, 8, COLOR, &planes);
                encode_planes(&image, &options)
            }
        };
        Ok(encoded.map_err(AvifEncodeError::from)?)
    }
}

/// The planes of an upright JPEG resized to each of `sizes`, decoded in rows
/// that are not kept. `None` when the JPEG is not YCbCr with chroma planes of
/// one of the usual sizes, which then has to go through RGB.
pub fn resize_jpeg_planes(
    bytes: &[u8],
    max_pixels: u64,
    progressive: ProgressiveRows,
    chroma: Chroma,
    handover: Handover,
    sizes: &[(u32, u32)],
) -> ImageResult<Option<Vec<Planes>>> {
    let still = open(bytes, max_pixels)?;
    let (width, height) = (still.width(), still.height());
    let coded = match (still.color(), still.layout()) {
        (Color::YCbCr, Layout::I444) => (width, height),
        (Color::YCbCr, Layout::I422) => (width.div_ceil(2), height),
        (Color::YCbCr, Layout::I440) => (width, height.div_ceil(2)),
        (Color::YCbCr, Layout::I420) => (width.div_ceil(2), height.div_ceil(2)),
        (Color::YCbCr, Layout::I411) => (width.div_ceil(4), height),
        _ => return Ok(None),
    };
    let from = [(width, height), coded, coded];
    let options = ResizeOptions::new().with_max_memory(resize_memory(max_pixels));
    let mut made = sizes
        .iter()
        .map(|&size| {
            let small = match chroma {
                Chroma::Full => size,
                Chroma::Quarter => (size.0.div_ceil(2), size.1.div_ceil(2)),
            };
            let to = [size, small, small];
            let resizes = from
                .into_iter()
                .zip(to)
                .map(|(from, to)| PlaneResize::new(from, to, &options))
                .collect::<Result<Vec<_>, _>>()?;
            let planes = Planes {
                size,
                chroma,
                handover,
                planes: to.map(|size| Plane::new(size, handover)),
            };
            Ok((resizes, planes))
        })
        .collect::<ImageResult<Vec<_>>>()?;
    still
        .with_progressive_bands(progressive == ProgressiveRows::Banded)
        .decode_coded_rows(|coded| {
            for (resizes, planes) in &mut made {
                let channels = [Channel::Luma, Channel::Cb, Channel::Cr];
                for ((channel, resize), plane) in
                    channels.into_iter().zip(resizes).zip(&mut planes.planes)
                {
                    let Some(rows) = coded.plane(channel) else {
                        continue;
                    };
                    for y in rows.rows() {
                        let row = rows.row(y).unwrap_or_default();
                        resize.push(row, |row| plane.push(row))?;
                    }
                }
            }
            Ok::<(), ImageError>(())
        })?;
    made.into_iter()
        .map(|(resizes, planes)| {
            resizes.into_iter().try_for_each(PlaneResize::finish)?;
            Ok(planes)
        })
        .collect::<ImageResult<Vec<_>>>()
        .map(Some)
}

#[cfg(test)]
#[path = "jpeg_planes_tests.rs"]
mod tests;
