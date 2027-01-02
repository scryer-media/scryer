use scryer_application::{AppError, AppResult};

pub const RESPONSE_BODY_PREVIEW_LIMIT_BYTES: usize = 4 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseBodyPreview {
    pub text: String,
    pub preview_bytes: usize,
    pub content_length: Option<u64>,
    pub content_type: Option<String>,
    pub truncated: bool,
}

impl ResponseBodyPreview {
    pub fn from_text(text: &str) -> Self {
        Self::from_bytes(
            text.as_bytes(),
            None,
            None,
            text.len() > RESPONSE_BODY_PREVIEW_LIMIT_BYTES,
        )
    }

    /// A preview of a body already read whole, for logging a decode failure.
    pub fn from_body(body: &[u8]) -> Self {
        Self::from_bytes(
            body,
            None,
            None,
            body.len() > RESPONSE_BODY_PREVIEW_LIMIT_BYTES,
        )
    }

    fn from_bytes(
        bytes: &[u8],
        content_length: Option<u64>,
        content_type: Option<String>,
        truncated: bool,
    ) -> Self {
        let preview_len = bytes.len().min(RESPONSE_BODY_PREVIEW_LIMIT_BYTES);
        // Lossy on purpose: a log preview of a refused answer, cut at a byte
        // limit that may split a character, must show whatever was sent.
        let text = String::from_utf8_lossy(&bytes[..preview_len]).into_owned();
        let truncated = truncated
            || bytes.len() > RESPONSE_BODY_PREVIEW_LIMIT_BYTES
            || content_length.map_or_default(|len| len > preview_len as u64);

        Self {
            text,
            preview_bytes: preview_len,
            content_length,
            content_type,
            truncated,
        }
    }

    pub fn escaped_text(&self) -> String {
        self.text.escape_debug().collect()
    }
}

/// The first [`RESPONSE_BODY_PREVIEW_LIMIT_BYTES`] of a refused answer, kept
/// as sent so a caller can decode it and log a preview from the one buffer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResponseBodyPrefix {
    pub bytes: Vec<u8>,
    pub content_length: Option<u64>,
    pub content_type: Option<String>,
    read_truncated: bool,
}

impl ResponseBodyPrefix {
    /// Whether the bytes are the whole body, judged as the preview judges it.
    pub fn is_complete(&self) -> bool {
        !(self.read_truncated
            || self.bytes.len() > RESPONSE_BODY_PREVIEW_LIMIT_BYTES
            || self.content_length.is_some_and(|len| {
                len > self.bytes.len().min(RESPONSE_BODY_PREVIEW_LIMIT_BYTES) as u64
            }))
    }

    pub fn preview(&self) -> ResponseBodyPreview {
        ResponseBodyPreview::from_bytes(
            &self.bytes,
            self.content_length,
            self.content_type.clone(),
            self.read_truncated,
        )
    }
}

pub async fn read_response_body_prefix(
    response: reqwest::Response,
    read_context: &str,
) -> AppResult<ResponseBodyPrefix> {
    let content_length = response.content_length();
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);

    let prefix =
        scryer_outbound_http::read_body_prefix(response, RESPONSE_BODY_PREVIEW_LIMIT_BYTES)
            .await
            .map_err(|error| AppError::Repository(format!("{read_context}: {error}")))?;

    Ok(ResponseBodyPrefix {
        bytes: prefix.bytes,
        content_length,
        content_type,
        read_truncated: prefix.truncated,
    })
}

pub async fn read_response_body_preview(
    response: reqwest::Response,
    read_context: &str,
) -> AppResult<ResponseBodyPreview> {
    Ok(read_response_body_prefix(response, read_context)
        .await?
        .preview())
}

#[cfg(test)]
mod tests {
    use super::{RESPONSE_BODY_PREVIEW_LIMIT_BYTES, ResponseBodyPrefix, ResponseBodyPreview};

    #[test]
    fn preview_escapes_multiline_html_for_single_line_logging() {
        let preview = ResponseBodyPreview::from_text("<!DOCTYPE html>\n<html>bad gateway</html>");

        assert_eq!(
            preview.escaped_text(),
            "<!DOCTYPE html>\\n<html>bad gateway</html>"
        );
        assert!(!preview.truncated);
    }

    #[test]
    fn a_prefix_is_complete_exactly_when_its_preview_is_not_truncated() {
        for (bytes, content_length, read_truncated) in [
            (b"{}".to_vec(), Some(2), false),
            (b"{}".to_vec(), None, false),
            (b"{}".to_vec(), Some(3), false),
            (b"{}".to_vec(), None, true),
            (
                vec![b'x'; RESPONSE_BODY_PREVIEW_LIMIT_BYTES],
                Some(RESPONSE_BODY_PREVIEW_LIMIT_BYTES as u64 + 1),
                false,
            ),
        ] {
            let prefix = ResponseBodyPrefix {
                bytes,
                content_length,
                content_type: None,
                read_truncated,
            };
            assert_eq!(prefix.is_complete(), !prefix.preview().truncated);
        }
    }

    #[test]
    fn preview_truncates_large_bodies() {
        let body = "x".repeat(RESPONSE_BODY_PREVIEW_LIMIT_BYTES + 10);
        let preview = ResponseBodyPreview::from_text(&body);

        assert_eq!(preview.preview_bytes, RESPONSE_BODY_PREVIEW_LIMIT_BYTES);
        assert_eq!(preview.text.len(), RESPONSE_BODY_PREVIEW_LIMIT_BYTES);
        assert!(preview.truncated);
    }
}
