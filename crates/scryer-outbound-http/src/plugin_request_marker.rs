//! The header that says a plugin of this process sent a request.
//!
//! A plugin may call loopback and private addresses, so a request it makes can
//! reach this server looking like one from a local browser. The host puts this
//! marker on every plugin request, and the server gives no access without a
//! login to a request that carries it.
//!
//! The marker goes to every destination, not only to private ones: behind an
//! operator's proxy, a reverse proxy or split DNS the host cannot tell where a
//! request ends up. Its value is random, made when the process first needs it
//! and kept nowhere, so it says nothing about the instance or its owner.

use std::fmt;
use std::sync::LazyLock;

use reqwest::header::HeaderMap;

/// The name of the marker header, in lower case.
pub const PLUGIN_REQUEST_MARKER_HEADER: &str = "x-plugin-request";

const MARKER_BYTES: usize = 32;

/// The system gave no random bytes, so plugin requests cannot be marked. A
/// request that cannot be marked is not sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("plugin requests cannot be marked: no random bytes are available")]
pub struct PluginRequestMarkerUnavailable;

struct Marker(String);

impl fmt::Debug for Marker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Marker(..)")
    }
}

static MARKER: LazyLock<Option<Marker>> = LazyLock::new(|| {
    let mut bytes = [0u8; MARKER_BYTES];
    rustls::crypto::aws_lc_rs::default_provider()
        .secure_random
        .fill(&mut bytes)
        .ok()?;
    Some(Marker(
        bytes.iter().map(|byte| format!("{byte:02x}")).collect(),
    ))
});

/// The value the host sets on every request a plugin makes.
pub fn plugin_request_marker() -> Result<&'static str, PluginRequestMarkerUnavailable> {
    MARKER
        .as_ref()
        .map(|marker| marker.0.as_str())
        .ok_or(PluginRequestMarkerUnavailable)
}

/// Whether `name` is the marker header, which a plugin may not set itself.
pub fn is_plugin_request_marker_header(name: &str) -> bool {
    name.trim()
        .eq_ignore_ascii_case(PLUGIN_REQUEST_MARKER_HEADER)
}

/// Whether a plugin of this process sent the request `headers` came with.
/// With several values, one that matches is enough.
pub fn carries_plugin_request_marker(headers: &HeaderMap) -> bool {
    let Ok(marker) = plugin_request_marker() else {
        // Without a marker no plugin request was sent.
        return false;
    };
    headers
        .get_all(PLUGIN_REQUEST_MARKER_HEADER)
        .iter()
        .fold(false, |found, value| {
            found | equal_in_constant_time(value.as_bytes(), marker.as_bytes())
        })
}

/// Compares without stopping at the first difference. The length is not
/// secret.
fn equal_in_constant_time(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    let difference = left
        .iter()
        .zip(right)
        .fold(0u8, |difference, (a, b)| difference | (a ^ b));
    std::hint::black_box(difference) == 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::HeaderValue;

    fn with_values(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(
                PLUGIN_REQUEST_MARKER_HEADER,
                HeaderValue::from_str(value).expect("header value"),
            );
        }
        headers
    }

    #[test]
    fn the_marker_is_one_random_value_per_process() {
        let marker = plugin_request_marker().expect("marker");
        assert_eq!(marker.len(), MARKER_BYTES * 2);
        assert!(marker.bytes().all(|byte| byte.is_ascii_hexdigit()));
        assert_ne!(marker, "0".repeat(MARKER_BYTES * 2));
        assert_eq!(plugin_request_marker(), Ok(marker));
    }

    #[test]
    fn only_the_marker_of_this_process_counts() {
        let marker = plugin_request_marker().expect("marker");
        assert!(carries_plugin_request_marker(&with_values(&[marker])));
        assert!(carries_plugin_request_marker(&with_values(&[
            "other", marker
        ])));
        assert!(!carries_plugin_request_marker(&HeaderMap::new()));
        assert!(!carries_plugin_request_marker(&with_values(&[""])));
        assert!(!carries_plugin_request_marker(&with_values(&[
            &"0".repeat(MARKER_BYTES * 2)
        ])));
        assert!(!carries_plugin_request_marker(&with_values(
            &[&marker[1..]]
        )));
    }

    #[test]
    fn the_header_name_is_recognised_in_any_case() {
        assert!(is_plugin_request_marker_header("X-Plugin-Request"));
        assert!(is_plugin_request_marker_header("x-plugin-request"));
        assert!(!is_plugin_request_marker_header("x-plugin"));
    }
}
