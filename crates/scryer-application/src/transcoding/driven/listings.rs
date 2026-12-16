//! What a listing command of an ffmpeg printed, read with the worker
//! link's own reader ([`scryer_transcode_link::listings`]).

use scryer_transcode_link::listings::Output;

/// The longest version line kept, in characters.
pub const MAX_VERSION_LINE_CHARS: usize = 512;

/// What one listing command printed and how it exited.
pub(crate) struct ListingRun {
    pub(crate) success: bool,
    /// At most [`scryer_transcode_link::listings::MAX_LISTING`]` + 1` bytes.
    pub(crate) stdout: Vec<u8>,
}

impl ListingRun {
    pub(crate) fn output(&self) -> Output<'_> {
        Output {
            success: self.success,
            stdout: &self.stdout,
        }
    }
}

/// The first line of `ffmpeg -version`, without control characters and cut
/// to [`MAX_VERSION_LINE_CHARS`].
pub(crate) fn version_line(stdout: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(stdout);
    let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
    let line: String = line
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_VERSION_LINE_CHARS)
        .collect();
    (!line.is_empty()).then_some(line)
}
