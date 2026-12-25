//! Limits shared by the artwork pipeline and its callers.

/// Most pixels source artwork may have on any host. Provider artwork tops
/// out around 3840x2160; this leaves an order of magnitude more. The AVIF
/// encoder refuses a larger picture, and the host may set a lower,
/// memory-scaled limit for its decoders.
pub const MAX_SOURCE_PIXELS: u64 = 100_000_000;

/// Bytes a resize may hold, with the pictures it makes, for each pixel its
/// source may have.
const RESIZE_BYTES_PER_SOURCE_PIXEL: u64 = 20;
/// What a resize may hold however few pixels its source may have.
const MIN_RESIZE_MEMORY: u64 = 64 << 20;
/// What a resize may hold however many pixels its source may have.
const MAX_RESIZE_MEMORY: u64 = 1 << 30;

/// The most bytes a resize of a picture of at most `max_pixels` may hold,
/// beside that picture. The sizes artwork is stored at stay far below it.
pub(crate) fn resize_memory(max_pixels: u64) -> usize {
    max_pixels
        .saturating_mul(RESIZE_BYTES_PER_SOURCE_PIXEL)
        .clamp(MIN_RESIZE_MEMORY, MAX_RESIZE_MEMORY) as usize
}
