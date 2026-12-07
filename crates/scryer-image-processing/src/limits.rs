//! Limits shared by the artwork pipeline and its callers.

/// Most pixels source artwork may have on any host. Provider artwork tops
/// out around 3840x2160; this leaves an order of magnitude more. The AVIF
/// encoder refuses a larger picture, and the host may set a lower,
/// memory-scaled limit for its decoders.
pub const MAX_SOURCE_PIXELS: u64 = 100_000_000;
