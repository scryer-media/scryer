//! Builds without media analysis write downloaded subtitles as the provider
//! sent them.

pub(crate) fn utf8_subtitle_content(
    _format: &str,
    _language: &str,
    _bytes: &[u8],
) -> Option<Vec<u8>> {
    None
}
