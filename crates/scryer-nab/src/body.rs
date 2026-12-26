//! A response as the engine reads it: its body is text the host may still
//! hold, so reading it takes no copy.

use std::collections::BTreeMap;
use std::ops::Deref;

use bytes::Bytes;
use scryer_plugin_sdk::host::PluginHttpResponse;

/// One answered HTTP attempt whose body may be shared with the host that
/// read it.
#[derive(Clone, Debug)]
pub struct SharedHttpResponse {
    pub status: u16,
    pub headers: BTreeMap<String, String>,
    pub body: Bytes,
}

impl From<PluginHttpResponse> for SharedHttpResponse {
    /// Moves the body; nothing is copied.
    fn from(response: PluginHttpResponse) -> Self {
        Self {
            status: response.status,
            headers: response.headers,
            body: response.body.into(),
        }
    }
}

impl From<SharedHttpResponse> for PluginHttpResponse {
    /// Copies the body only while someone else still holds it.
    fn from(response: SharedHttpResponse) -> Self {
        Self {
            status: response.status,
            headers: response.headers,
            body: response.body.into(),
        }
    }
}

/// A response body as text. Valid UTF-8 is kept as received, sharing the
/// bytes it was built from; anything else is decoded lossily into its own.
#[derive(Clone, Debug)]
pub struct FeedBody(Bytes);

impl FeedBody {
    /// The body as an owned string, copied only while it is still shared.
    pub fn into_string(self) -> String {
        String::from_utf8(self.0.into())
            .unwrap_or_else(|error| String::from_utf8_lossy(error.as_bytes()).into_owned())
    }
}

impl From<Bytes> for FeedBody {
    fn from(body: Bytes) -> Self {
        if std::str::from_utf8(&body).is_ok() {
            Self(body)
        } else {
            Self(String::from_utf8_lossy(&body).into_owned().into())
        }
    }
}

impl From<String> for FeedBody {
    fn from(body: String) -> Self {
        Self(body.into())
    }
}

impl Deref for FeedBody {
    type Target = str;

    fn deref(&self) -> &str {
        // SAFETY: the field is private and set only by the two conversions
        // above, each from bytes already known to be valid UTF-8 (checked
        // there, or taken from a `String`), and the contents of a `Bytes`
        // never change while a handle to it exists.
        unsafe { std::str::from_utf8_unchecked(&self.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_valid_body_is_read_where_the_host_holds_it() {
        let held = Bytes::from("<rss>é</rss>".as_bytes().to_vec());
        let response = SharedHttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: held.clone(),
        };
        let body = FeedBody::from(response.body);
        assert_eq!(&*body, "<rss>é</rss>");
        assert_eq!(body.as_ptr(), held.as_ptr());
    }

    #[test]
    fn an_owned_response_becomes_a_shared_one_and_back_without_a_copy() {
        let owned = PluginHttpResponse {
            status: 404,
            headers: BTreeMap::from([("Retry-After".to_string(), "5".to_string())]),
            body: b"gone".to_vec(),
        };
        let address = owned.body.as_ptr();
        let shared = SharedHttpResponse::from(owned);
        assert_eq!(shared.status, 404);
        assert_eq!(shared.headers["Retry-After"], "5");
        assert_eq!(shared.body.as_ptr(), address);
        let owned = PluginHttpResponse::from(shared);
        assert_eq!(owned.body, b"gone");
        assert_eq!(owned.body.as_ptr(), address);
    }

    #[test]
    fn an_invalid_body_is_decoded_lossily() {
        let body = FeedBody::from(Bytes::from_static(b"a\xffb"));
        assert_eq!(&*body, "a\u{fffd}b");
        assert_eq!(body.into_string(), "a\u{fffd}b");
    }
}
