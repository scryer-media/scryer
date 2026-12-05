//! Refuses the progressive JPEG sampling layouts the JPEG decoder panics on.
//!
//! The decoder works out each component's row width from the largest
//! horizontal sampling factor among the components before it, and sizes the
//! progressive upsampling scratch from the first component alone. When a later
//! component has a larger horizontal factor than the first (for example a
//! progressive JPEG sampled 1x1, 2x2, 1x1), those sizes disagree and decoding
//! panics in the upsampler or the inverse DCT. Release builds abort on panic,
//! so such a file must never reach the decoder.
//!
//! Baseline frames size their scratch from the widest component and do not
//! panic on these layouts, and a component that is only vertically finer than
//! the first does not change any row width, so neither is refused. Every
//! layout encoders produce for photographs keeps the first component at the
//! largest factors and is unaffected: 4:4:4, 4:2:2, 4:2:0, 4:4:0, 4:1:1,
//! greyscale, CMYK and YCCK.

use scryer_application::{AppError, AppResult};

const MARKER_PREFIX: u8 = 0xFF;
const SOI: [u8; 2] = [0xFF, 0xD8];
const APP0: u8 = 0xE0;
const SOF2: u8 = 0xC2;

/// Walks the JPEG headers up to the first frame header and refuses a
/// progressive frame in which any component has a larger horizontal sampling
/// factor than the first component.
///
/// The walk reads only the bytes it is given, allocates nothing, and stops at
/// the first frame header. It consumes each segment exactly as the decoder
/// does, so both see the same frame header; the decoder refuses a second
/// frame header, so the first is the only one it uses. A stream the decoder
/// would reject before reaching a frame header is left for the decoder to
/// refuse.
pub(crate) fn refuse_unsupported_jpeg_sampling(bytes: &[u8]) -> AppResult<()> {
    match first_frame_sampling(bytes) {
        Some(frame) if frame.panics_decoder() => Err(AppError::validation_refused(
            crate::error_reasons::MEDIA_IMAGE_JPEG_SAMPLING_UNSUPPORTED,
            "progressive JPEG samples a colour channel more finely across than its first channel",
        )),
        _ => Ok(()),
    }
}

/// Coding and sampling factors of a frame header, read straight from its
/// bytes.
struct FrameSampling<'a> {
    marker: u8,
    /// Three bytes per component: id, sampling factors, quantisation table.
    components: &'a [u8],
}

impl FrameSampling<'_> {
    fn panics_decoder(&self) -> bool {
        if self.marker != SOF2 {
            return false;
        }
        let mut horizontal = self
            .components
            .chunks_exact(3)
            .map(|component| component[1] >> 4);
        let Some(first) = horizontal.next() else {
            return false;
        };
        horizontal.any(|factor| factor > first)
    }
}

/// Returns the component list of the first SOF0, SOF1 or SOF2 segment, the
/// only frames the decoder accepts. `None` when the stream ends, or the
/// decoder would fail, before one is reached.
fn first_frame_sampling(bytes: &[u8]) -> Option<FrameSampling<'_>> {
    if bytes.get(..2)? != SOI {
        return None;
    }
    let mut pos = 2;
    let mut last_byte = 0u8;
    loop {
        if last_byte != MARKER_PREFIX {
            // Stray bytes do nothing until the next 0xFF.
            pos += bytes.get(pos..)?.iter().position(|&b| b == MARKER_PREFIX)?;
        }
        let mut marker = *bytes.get(pos)?;
        pos += 1;
        // Fill bytes (0xFF) and stuffed zeros after a 0xFF are skipped
        // until the marker byte, as the decoder does; the byte before the
        // marker decides whether it starts a segment.
        if (marker == MARKER_PREFIX || marker == 0) && last_byte == MARKER_PREFIX {
            let run = bytes
                .get(pos..)?
                .iter()
                .position(|&b| b != MARKER_PREFIX && b != 0)?;
            last_byte = bytes[pos + run - 1];
            marker = bytes[pos + run];
            pos += run + 1;
        }
        if last_byte == MARKER_PREFIX {
            match marker {
                0xC0..=0xC2 => return frame_components(marker, bytes.get(pos..)?),
                // Start of scan before any frame, end of image, and the
                // arithmetic-coding and line-count markers all stop the decoder.
                0xDA | 0xD9 | 0xCC | 0xDC => return None,
                _ => pos += segment_len(marker, bytes.get(pos..)?)?,
            }
        }
        last_byte = marker;
    }
}

/// Bytes the decoder consumes after a non-frame marker, length field included.
fn segment_len(marker: u8, rest: &[u8]) -> Option<usize> {
    let length = usize::from(u16::from_be_bytes([*rest.first()?, *rest.get(1)?]));
    if length < 2 {
        return None;
    }
    // The decoder reads a five-byte identifier from any APP0 longer than five
    // bytes before skipping the rest, so a six-byte APP0 consumes seven.
    if marker == APP0 && length == 6 {
        return Some(7);
    }
    Some(length)
}

/// Reads a frame header that follows its marker: length, precision, height,
/// width, component count, then three bytes per component.
fn frame_components(marker: u8, rest: &[u8]) -> Option<FrameSampling<'_>> {
    let count = usize::from(*rest.get(7)?);
    let components = rest.get(8..8 + 3 * count)?;
    Some(FrameSampling { marker, components })
}

#[cfg(test)]
#[path = "jpeg_sampling_tests.rs"]
pub(super) mod tests;
