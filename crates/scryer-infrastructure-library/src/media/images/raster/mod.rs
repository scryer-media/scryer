//! Artwork pixels without the `image` crate: an owned RGBA8 buffer and a
//! borrowed view of one, JPEG and PNG decoding into it, PNG encoding from
//! it, EXIF orientation, and the format sniff that decides which decoder
//! runs. Each decoder refuses oversized artwork on its own header, before
//! any pixel buffer exists.

pub(crate) mod artwork;
#[cfg(test)]
mod artwork_tests;
pub(crate) mod jpeg;
#[cfg(test)]
mod lanczos;
#[cfg(test)]
mod lanczos_fixed;
#[cfg(test)]
mod lanczos_tests;
pub(crate) mod linear_box;
#[cfg(test)]
mod linear_box_tests;
pub(crate) mod orient;
pub(crate) mod png;
pub(crate) mod proxy;
#[cfg(test)]
mod proxy_tests;
#[cfg(test)]
mod resample_reference;
#[cfg(test)]
mod resize_bench;
pub(crate) mod sample;
pub(crate) mod sniff;

use scryer_application::{AppError, AppResult};

/// An owned RGBA8 picture, rows packed with no padding.
#[derive(Clone)]
pub(crate) struct Rgba8 {
    width: u32,
    height: u32,
    data: Vec<u8>,
    /// Every alpha is known to be 255, from the decoder; `false` means
    /// unknown, not translucent. Mutable access clears it.
    opaque: bool,
}

impl PartialEq for Rgba8 {
    fn eq(&self, other: &Self) -> bool {
        (self.width, self.height, &self.data) == (other.width, other.height, &other.data)
    }
}

impl Eq for Rgba8 {}

/// Whether every alpha byte in packed RGBA8 `rows` is 255.
fn all_opaque<'a>(mut rows: impl Iterator<Item = &'a [u8]>) -> bool {
    rows.all(|row| row.as_chunks::<4>().0.iter().all(|pixel| pixel[3] == 255))
}

impl std::fmt::Debug for Rgba8 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Rgba8({}x{})", self.width, self.height)
    }
}

impl Rgba8 {
    /// A transparent black picture, refused before allocating when a side
    /// is zero or it has more than `max_pixels`.
    pub(crate) fn new(width: u32, height: u32, max_pixels: u64) -> AppResult<Self> {
        let len = checked_len(width, height, max_pixels)?;
        Ok(Self {
            width,
            height,
            data: vec![0; len],
            opaque: false,
        })
    }

    /// Wraps packed RGBA8 rows; `None` when the length does not match.
    pub(crate) fn from_vec(width: u32, height: u32, data: Vec<u8>) -> Option<Self> {
        (width > 0 && height > 0 && Some(data.len()) == rgba_len(width, height)).then_some(Self {
            width,
            height,
            data,
            opaque: false,
        })
    }

    /// Records that every alpha is 255, for a decoder that knows it from
    /// the format.
    fn known_opaque(mut self) -> Self {
        self.opaque = true;
        self
    }

    /// Whether every alpha is 255: known from the decoder, or scanned.
    pub(crate) fn is_opaque(&self) -> bool {
        self.opaque || all_opaque(std::iter::once(self.data.as_slice()))
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn height(&self) -> u32 {
        self.height
    }

    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.data
    }

    pub(crate) fn as_bytes_mut(&mut self) -> &mut [u8] {
        self.opaque = false;
        &mut self.data
    }

    pub(crate) fn into_vec(self) -> Vec<u8> {
        self.data
    }

    pub(crate) fn view(&self) -> Rgba8View<'_> {
        Rgba8View {
            width: self.width,
            height: self.height,
            stride: self.width as usize * 4,
            data: &self.data,
            opaque: self.opaque,
        }
    }
}

/// A borrowed RGBA8 picture, or a rectangle of one: `height` rows of
/// `width` pixels, each row starting `stride` bytes after the last.
#[derive(Clone, Copy)]
pub(crate) struct Rgba8View<'a> {
    width: u32,
    height: u32,
    stride: usize,
    data: &'a [u8],
    /// As [`Rgba8`]'s: every alpha known to be 255, or unknown.
    opaque: bool,
}

impl<'a> Rgba8View<'a> {
    /// Views packed RGBA8 rows; `None` when the length does not match.
    pub(crate) fn new(width: u32, height: u32, data: &'a [u8]) -> Option<Self> {
        (width > 0 && height > 0 && Some(data.len()) == rgba_len(width, height)).then_some(Self {
            width,
            height,
            stride: width as usize * 4,
            data,
            opaque: false,
        })
    }

    pub(crate) fn width(&self) -> u32 {
        self.width
    }

    pub(crate) fn height(&self) -> u32 {
        self.height
    }

    /// Row `y`, `width * 4` bytes.
    pub(crate) fn row(&self, y: u32) -> &'a [u8] {
        let start = y as usize * self.stride;
        &self.data[start..start + self.width as usize * 4]
    }

    pub(crate) fn rows(&self) -> impl Iterator<Item = &'a [u8]> + '_ {
        (0..self.height).map(|y| self.row(y))
    }

    /// Whether every alpha is 255: known from the decoder, or scanned.
    pub(crate) fn is_opaque(&self) -> bool {
        self.opaque || all_opaque(self.rows())
    }

    /// The packed bytes, when the rows have no gaps between them.
    pub(crate) fn as_packed(&self) -> Option<&'a [u8]> {
        (self.stride == self.width as usize * 4).then_some(self.data)
    }

    /// The rectangle at `x`, `y`; `None` when it is empty or leaves the view.
    pub(crate) fn crop(&self, x: u32, y: u32, width: u32, height: u32) -> Option<Self> {
        let inside =
            |at: u32, len: u32, of: u32| len > 0 && at.checked_add(len).is_some_and(|e| e <= of);
        if !inside(x, width, self.width) || !inside(y, height, self.height) {
            return None;
        }
        let start = y as usize * self.stride + x as usize * 4;
        let end = (y + height - 1) as usize * self.stride + (x + width) as usize * 4;
        Some(Self {
            width,
            height,
            stride: self.stride,
            data: &self.data[start..end],
            opaque: self.opaque,
        })
    }

    /// A packed copy.
    pub(crate) fn to_owned(&self) -> Rgba8 {
        let data = match self.as_packed() {
            Some(packed) => packed.to_vec(),
            None => self.rows().flatten().copied().collect(),
        };
        Rgba8 {
            width: self.width,
            height: self.height,
            data,
            opaque: self.opaque,
        }
    }
}

fn rgba_len(width: u32, height: u32) -> Option<usize> {
    usize::try_from(u64::from(width) * u64::from(height))
        .ok()?
        .checked_mul(4)
}

/// The byte length of a `width` by `height` RGBA8 picture, after the same
/// refusals the decoders make on header dimensions.
fn checked_len(width: u32, height: u32, max_pixels: u64) -> AppResult<usize> {
    if width == 0 || height == 0 {
        return Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_EMPTY,
            "image dimensions must be non-zero".to_string(),
        ));
    }
    let pixels = u64::from(width) * u64::from(height);
    match rgba_len(width, height) {
        Some(len) if pixels <= max_pixels => Ok(len),
        _ => Err(oversized_image(
            format!(
                "image is {width}x{height}, more than the {max_pixels} pixels artwork may have"
            ),
            max_pixels,
            Some(pixels),
        )),
    }
}

fn oversized_image(message: String, max_pixels: u64, pixels: Option<u64>) -> AppError {
    let mut facts = vec![scryer_application::RefusalFact::new(
        "maxPixels",
        max_pixels.to_string(),
    )];
    if let Some(pixels) = pixels {
        facts.push(scryer_application::RefusalFact::new(
            "pixels",
            pixels.to_string(),
        ));
    }
    AppError::validation_refused_with_facts(
        crate::error_reasons::MEDIA_IMAGE_DIMENSIONS_TOO_LARGE,
        message,
        facts,
    )
}

fn decode_failed(detail: impl std::fmt::Display) -> AppError {
    AppError::validation_refused(
        crate::error_reasons::MEDIA_IMAGE_DECODE_FAILED,
        format!("failed to decode image: {detail}"),
    )
}

/// Spreads `channels`-byte pixels packed at the front of `data` out to
/// RGBA8 in place, from the last pixel back so no source byte is
/// overwritten before it is read. Grey and grey-alpha are replicated to
/// RGB; a missing alpha is opaque.
fn expand_to_rgba(data: &mut [u8], channels: usize) {
    let pixels = data.len() / 4;
    for i in (0..pixels).rev() {
        let s = i * channels;
        let px = match channels {
            1 => [data[s], data[s], data[s], 255],
            2 => [data[s], data[s], data[s], data[s + 1]],
            3 => [data[s], data[s + 1], data[s + 2], 255],
            _ => return,
        };
        data[i * 4..i * 4 + 4].copy_from_slice(&px);
    }
}

#[cfg(test)]
mod tests;
