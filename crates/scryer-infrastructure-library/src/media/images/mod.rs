#[cfg(all(test, feature = "image-processing"))]
mod artwork_memory_tests;
#[cfg(all(test, feature = "image-processing"))]
mod artwork_pool_tests;
#[cfg(all(test, feature = "image-processing"))]
mod artwork_tests;
#[cfg(feature = "image-processing")]
pub(crate) mod encode_policy;
mod image_proxy_runtime;
pub mod image_proxy_store;
#[cfg(feature = "image-processing")]
pub(crate) mod pixels;
#[cfg(feature = "image-processing")]
pub mod processor;
#[cfg(all(test, feature = "image-processing"))]
mod proxy_tests;
#[cfg(feature = "image-processing")]
pub(crate) mod raster;
#[cfg(feature = "image-processing")]
pub(crate) mod sniff;
pub(crate) mod title_artwork_store;
pub mod title_image_store;
pub use image_proxy_runtime::{ImageProxyAnswer, ImageProxyBlob, ImageProxyRuntime};
pub use image_proxy_store::ImageProxyStore;

pub(crate) use scryer_application::MAX_SOURCE_IMAGE_BYTES as MAX_SOURCE_BYTES;
use scryer_application::{AppError, AppResult, ImageFormat, TitleImageKind};

pub fn normalize_title_image_source_url(source_url: &str) -> AppResult<String> {
    let trimmed = source_url.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleImageReason::UrlEmpty,
            "title image URL must not be empty",
        ));
    }

    let mut parsed = match url::Url::parse(trimmed) {
        Ok(parsed) => parsed,
        Err(_) => {
            let relative = trimmed.trim_start_matches('/');
            url::Url::parse(&format!("https://artworks.thetvdb.com/{relative}")).map_err(
                |error| {
                    AppError::validation_refused(
                        crate::error_reasons::TitleImageReason::UrlInvalid,
                        format!("invalid title image URL: {error}"),
                    )
                },
            )?
        }
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleImageReason::UrlSchemeUnsupported,
            "title image URL must use http or https",
        ));
    }
    if parsed.host_str().is_none() {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleImageReason::UrlHostRequired,
            "title image URL must include a host",
        ));
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return Err(AppError::validation_refused(
            crate::error_reasons::TitleImageReason::UrlCredentialsForbidden,
            "title image URL must not include credentials",
        ));
    }

    let normalized_path = parsed
        .path()
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect::<Vec<_>>()
        .join("/");
    parsed.set_path(&format!("/{normalized_path}"));
    image_proxy_store::approved_upstream_url(parsed.as_str()).ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::TitleImageReason::HostUnapproved,
            "title image URL host must be image.tmdb.org, artworks.thetvdb.com, \
             cdn.myanimelist.net, cdn.anidb.net, or an AniList CDN shard",
        )
    })
}

static BASE_PATH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// Install the base path the server resolved at startup. Local image URLs are
/// synthesized under it. The first installation wins; the composition root
/// installs it once before any store is built.
pub fn install_base_path(normalized: &str) {
    let _ = BASE_PATH.set(normalized.trim_end_matches('/').to_string());
}

/// The installed base path, empty at the root or before installation.
pub fn normalized_base_path() -> String {
    BASE_PATH.get().cloned().unwrap_or_default()
}

pub fn synthesize_local_title_image_url(
    base_path: &str,
    title_id: &str,
    kind: TitleImageKind,
    variant_key: &str,
    version_hash: &str,
) -> String {
    let version_value = version_hash
        .split_once(':')
        .map(|(_, digest)| digest)
        .unwrap_or(version_hash);
    let version = version_value.chars().take(16).collect::<String>();
    format!(
        "{base_path}/images/titles/{title_id}/{}/{variant_key}?v={version}",
        kind.as_str()
    )
}

/// The failure for an image source that answered that the image is not
/// there: 403, 404 or 410. Every other status, a timeout, a redirect or a
/// wrong content type says nothing about whether the image exists.
pub(crate) fn image_source_gone(status: reqwest::StatusCode) -> Option<AppError> {
    matches!(
        status,
        reqwest::StatusCode::FORBIDDEN | reqwest::StatusCode::NOT_FOUND | reqwest::StatusCode::GONE
    )
    .then(|| AppError::RepositoryFailed {
        message: format!("image source answered {status}"),
        reason: scryer_application::MediaReason::ImageSourceGone.code(),
    })
}

pub fn title_image_blob_digest(bytes: &[u8]) -> String {
    format!("blake3:{}", blake3::hash(bytes).to_hex())
}

pub fn content_type_for_format(format: String) -> String {
    let name = format.trim().to_ascii_lowercase();
    match ImageFormat::from_name(&name) {
        Some(format) => format.content_type().to_string(),
        None => format!("image/{name}"),
    }
}

#[cfg(test)]
mod tests {
    /// Only a host that says the image is not there marks it gone; a server
    /// error, a rate limit, a redirect or success says nothing about that.
    #[test]
    fn only_forbidden_not_found_and_gone_mean_the_image_is_gone() {
        use reqwest::StatusCode;
        for status in [
            StatusCode::FORBIDDEN,
            StatusCode::NOT_FOUND,
            StatusCode::GONE,
        ] {
            let error = super::image_source_gone(status).expect("gone");
            assert!(scryer_application::is_image_source_gone(&error), "{status}");
        }
        for status in [
            StatusCode::OK,
            StatusCode::NOT_MODIFIED,
            StatusCode::MOVED_PERMANENTLY,
            StatusCode::UNAUTHORIZED,
            StatusCode::REQUEST_TIMEOUT,
            StatusCode::TOO_MANY_REQUESTS,
            StatusCode::INTERNAL_SERVER_ERROR,
            StatusCode::BAD_GATEWAY,
            StatusCode::SERVICE_UNAVAILABLE,
            StatusCode::GATEWAY_TIMEOUT,
        ] {
            assert!(super::image_source_gone(status).is_none(), "{status}");
        }
        assert!(!scryer_application::is_image_source_gone(
            &scryer_application::AppError::Repository("image source answered 404".into())
        ));
    }

    #[test]
    fn stored_formats_name_their_content_type() {
        for (format, content_type) in [
            ("jpeg", "image/jpeg"),
            ("jpg", "image/jpeg"),
            (" JPG ", "image/jpeg"),
            ("png", "image/png"),
            ("webp", "image/webp"),
            ("AVIF", "image/avif"),
            ("Gif", "image/gif"),
        ] {
            assert_eq!(
                super::content_type_for_format(format.to_string()),
                content_type,
                "{format}"
            );
        }
    }
}
