//! The two files of a transcode comparison, served to the browser that plays
//! them: `GET /api/transcode-comparisons/{id}/{source|encode}`, with byte
//! ranges so a player can seek.

use std::net::SocketAddr;

use axum::body::Body;
use axum::extract::{ConnectInfo, Path as AxumPath, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use scryer_application::disk::{Disk, Open};
use scryer_application::transcoding::compare::{CompareHalf, is_compare_job};
use scryer_application::{AppError, JwtSessionScope};
use tokio::io::{AsyncReadExt, AsyncSeekExt};
use tokio_util::io::ReaderStream;

use crate::middleware::{AuthState, resolve_actor};

/// Where the files are served; `{id}` is the comparison's, `{half}` is
/// `source` or `encode`.
pub(crate) const TRANSCODE_COMPARISON_PATH: &str = "/api/transcode-comparisons/{id}/{half}";

fn status(code: StatusCode) -> Response {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = code;
    response
}

/// The bytes a `Range` header asks for, of a file of `size` bytes: one
/// range, inclusive. `None` for no header or one this does not serve, which
/// is answered with the whole file; `Err` for a range outside the file.
pub(crate) fn requested_range(headers: &HeaderMap, size: u64) -> Option<Result<(u64, u64), ()>> {
    let value = headers.get(header::RANGE)?.to_str().ok()?;
    let spec = value.trim().strip_prefix("bytes=")?;
    if spec.contains(',') {
        return None;
    }
    let (first, last) = spec.split_once('-')?;
    let (first, last) = (first.trim(), last.trim());
    let range = if first.is_empty() {
        // The last `last` bytes.
        let count: u64 = last.parse().ok()?;
        if count == 0 || size == 0 {
            return Some(Err(()));
        }
        (size.saturating_sub(count), size - 1)
    } else {
        let first: u64 = first.parse().ok()?;
        let last = if last.is_empty() {
            size.saturating_sub(1)
        } else {
            last.parse::<u64>().ok()?.min(size.saturating_sub(1))
        };
        if first >= size || last < first {
            return Some(Err(()));
        }
        (first, last)
    };
    Some(Ok(range))
}

/// Serve a half of the viewer's comparison. Needs a full session and the
/// right to manage system settings; answers 404 for any comparison not the
/// viewer's or not ready.
pub(crate) async fn transcode_comparison_file_handler(
    State(state): State<AuthState>,
    headers: HeaderMap,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    AxumPath((id, half)): AxumPath<(String, String)>,
) -> Response {
    let Ok(Some(actor)) = resolve_actor(&state, &headers, Some(remote_addr)).await else {
        return status(StatusCode::UNAUTHORIZED);
    };
    if actor.token_claims.session_scope != JwtSessionScope::Full {
        return status(StatusCode::UNAUTHORIZED);
    }
    let half = match half.as_str() {
        "source" => CompareHalf::Source,
        "encode" => CompareHalf::Encode,
        _ => return status(StatusCode::NOT_FOUND),
    };
    if !is_compare_job(&id) {
        return status(StatusCode::NOT_FOUND);
    }
    let (path, size) = match state
        .app
        .transcode_comparison_file(&actor.user, &id, half)
        .await
    {
        Ok(Some(file)) => file,
        Ok(None) => return status(StatusCode::NOT_FOUND),
        Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
            return status(StatusCode::FORBIDDEN);
        }
        Err(error) => {
            tracing::warn!(comparison = %id, error = %error, "could not serve a comparison's file");
            return status(StatusCode::INTERNAL_SERVER_ERROR);
        }
    };
    let range = match requested_range(&headers, size) {
        Some(Err(())) => {
            let mut response = status(StatusCode::RANGE_NOT_SATISFIABLE);
            if let Ok(value) = HeaderValue::from_str(&format!("bytes */{size}")) {
                response.headers_mut().insert(header::CONTENT_RANGE, value);
            }
            return response;
        }
        Some(Ok(range)) => Some(range),
        None => None,
    };
    let mut file = match Disk::process().open(&path, Open::read()).await {
        Ok(file) => file,
        Err(error) => {
            tracing::warn!(comparison = %id, reason = error.reason(), error = %error, "could not open a comparison's file");
            return status(StatusCode::NOT_FOUND);
        }
    };
    let (first, last) = range.unwrap_or((0, size.saturating_sub(1)));
    let length = if size == 0 { 0 } else { last - first + 1 };
    if first > 0 && file.seek(std::io::SeekFrom::Start(first)).await.is_err() {
        return status(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let mut response = Response::new(Body::from_stream(ReaderStream::new(file.take(length))));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("video/mp4"));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, no-store"),
    );
    if let Ok(value) = HeaderValue::from_str(&length.to_string()) {
        headers.insert(header::CONTENT_LENGTH, value);
    }
    if range.is_some() {
        *response.status_mut() = StatusCode::PARTIAL_CONTENT;
        if let Ok(value) = HeaderValue::from_str(&format!("bytes {first}-{last}/{size}")) {
            response.headers_mut().insert(header::CONTENT_RANGE, value);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn range(value: &str, size: u64) -> Option<Result<(u64, u64), ()>> {
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, HeaderValue::from_str(value).unwrap());
        requested_range(&headers, size)
    }

    #[test]
    fn a_range_is_read_as_one_inclusive_span_of_the_file() {
        assert_eq!(requested_range(&HeaderMap::new(), 100), None);
        assert_eq!(range("bytes=0-", 100), Some(Ok((0, 99))));
        assert_eq!(range("bytes=10-19", 100), Some(Ok((10, 19))));
        assert_eq!(range("bytes=90-500", 100), Some(Ok((90, 99))));
        assert_eq!(range("bytes=-10", 100), Some(Ok((90, 99))));
        assert_eq!(range("bytes=-500", 100), Some(Ok((0, 99))));
        assert_eq!(range("bytes=100-", 100), Some(Err(())));
        assert_eq!(range("bytes=20-10", 100), Some(Err(())));
        assert_eq!(range("bytes=-0", 100), Some(Err(())));
        assert_eq!(
            range("bytes=0-1,5-6", 100),
            None,
            "several ranges: the whole file"
        );
        assert_eq!(range("items=0-1", 100), None);
        assert_eq!(range("bytes=a-b", 100), None);
    }
}
