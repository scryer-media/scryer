//! Bounded HTTP to the provider, and the address rules every provider URL
//! follows.

use std::net::IpAddr;
use std::time::Duration;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use reqwest::Url;
use scryer_outbound_http::{BoundedBodyError, read_body_bounded, validate_operator_http_url};

use crate::error::{Endpoint, OAuthError};
use crate::secret::Secret;

/// How long one request to the provider may take, unless the caller says
/// otherwise.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

/// The HTTP client for one provider. It never follows a redirect, checks
/// certificates against the platform roots plus an optional private CA, and
/// bounds every request in time and every answer in size.
#[derive(Clone)]
pub struct HttpClient {
    client: reqwest::Client,
    timeout: Duration,
}

impl std::fmt::Debug for HttpClient {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HttpClient")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl HttpClient {
    /// `extra_ca_bundle_pem` is the operator's private CA certificate, in
    /// PEM, added to the platform roots. Certificate checks cannot be
    /// turned off.
    pub fn new(extra_ca_bundle_pem: Option<&str>, timeout: Duration) -> Result<Self, OAuthError> {
        let pem = extra_ca_bundle_pem.unwrap_or_default();
        if extra_ca_bundle_pem.is_some() && pem.trim().is_empty() {
            return Err(OAuthError::CaCertificateInvalid);
        }
        let client = scryer_outbound_http::no_redirect_reqwest_client_with_extra_ca(pem)
            .map_err(|_| OAuthError::CaCertificateInvalid)?;
        Ok(Self { client, timeout })
    }

    pub(crate) async fn get(
        &self,
        url: &Url,
        endpoint: Endpoint,
        limit: usize,
        bearer: Option<&Secret>,
    ) -> Result<HttpResponse, OAuthError> {
        let mut request = self
            .client
            .get(url.clone())
            .timeout(self.timeout)
            .header(reqwest::header::ACCEPT, "application/json");
        if let Some(token) = bearer {
            request = request.header(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {}", token.expose()),
            );
        }
        self.send(request, endpoint, limit).await
    }

    pub(crate) async fn post_form(
        &self,
        url: &Url,
        endpoint: Endpoint,
        limit: usize,
        form: &[(&str, &str)],
        basic: Option<(&str, &Secret)>,
    ) -> Result<HttpResponse, OAuthError> {
        let mut request = self
            .client
            .post(url.clone())
            .timeout(self.timeout)
            .header(reqwest::header::ACCEPT, "application/json")
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(form_encode(form));
        if let Some((user, password)) = basic {
            // RFC 6749 section 2.3.1: both parts are form-encoded first.
            let credentials = format!(
                "{}:{}",
                form_encode_component(user),
                form_encode_component(password.expose())
            );
            request = request.header(
                reqwest::header::AUTHORIZATION,
                format!("Basic {}", STANDARD.encode(credentials)),
            );
        }
        self.send(request, endpoint, limit).await
    }

    async fn send(
        &self,
        request: reqwest::RequestBuilder,
        endpoint: Endpoint,
        limit: usize,
    ) -> Result<HttpResponse, OAuthError> {
        let response = request
            .send()
            .await
            .map_err(|error| transport_error(&error, endpoint))?;
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim().to_ascii_lowercase());
        let body = read_body_bounded(response, limit)
            .await
            .map_err(|error| match error {
                BoundedBodyError::TooLarge { limit } => {
                    OAuthError::ResponseTooLarge { endpoint, limit }
                }
                BoundedBodyError::Read(error) => transport_error(&error, endpoint),
            })?;
        Ok(HttpResponse {
            status,
            content_type,
            body,
        })
    }
}

fn transport_error(error: &reqwest::Error, endpoint: Endpoint) -> OAuthError {
    if error.is_timeout() {
        OAuthError::ProviderTimeout { endpoint }
    } else {
        OAuthError::ProviderUnreachable { endpoint }
    }
}

pub(crate) struct HttpResponse {
    pub status: u16,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// The body decoded as `T`, borrowing from it, or `ResponseMalformed`.
    pub(crate) fn json<'a, T: serde::Deserialize<'a>>(
        &'a self,
        endpoint: Endpoint,
    ) -> Result<T, OAuthError> {
        scryer_codec::json::from_slice(&self.body)
            .map_err(|_| OAuthError::ResponseMalformed { endpoint })
    }

    /// The body as a JSON object, or `ResponseMalformed`.
    pub(crate) fn json_object(
        &self,
        endpoint: Endpoint,
    ) -> Result<serde_json::Map<String, serde_json::Value>, OAuthError> {
        scryer_codec::json::from_slice(&self.body)
            .map_err(|_| OAuthError::ResponseMalformed { endpoint })
    }

    pub(crate) fn content_type_is(&self, media_type: &str) -> bool {
        self.content_type.as_deref().is_some_and(|value| {
            value
                .split(';')
                .next()
                .is_some_and(|essence| essence.trim() == media_type)
        })
    }
}

/// `application/x-www-form-urlencoded` serialisation of `pairs`.
pub(crate) fn form_encode(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                form_encode_component(key),
                form_encode_component(value)
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn form_encode_component(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'*' => {
                out.push(byte as char);
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

/// Whether `url`'s host is `localhost` or a loopback address.
pub(crate) fn is_loopback_host(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    if host.eq_ignore_ascii_case("localhost") {
        return true;
    }
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .is_ok_and(|ip| ip.is_loopback())
}

/// A provider address: absolute, no credentials, no fragment, and `https`
/// unless the host is a loopback one.
pub(crate) fn parse_provider_url(raw: &str, error: OAuthError) -> Result<Url, OAuthError> {
    let url =
        validate_operator_http_url(raw.trim(), "OAuth provider").map_err(|_| error.clone())?;
    if url.fragment().is_some() {
        return Err(error);
    }
    if url.scheme() == "https" || is_loopback_host(&url) {
        Ok(url)
    } else {
        Err(error)
    }
}

/// An address of this client (callback, post-logout): absolute `http` or
/// `https`, no credentials, no fragment.
pub(crate) fn parse_client_url(raw: &str, error: OAuthError) -> Result<Url, OAuthError> {
    let url = validate_operator_http_url(raw.trim(), "OAuth client").map_err(|_| error.clone())?;
    if url.fragment().is_some() {
        return Err(error);
    }
    Ok(url)
}

/// A URL for `Debug` output: its query, which can carry `state`, `nonce`
/// or a PKCE challenge, is left out.
pub(crate) struct RedactedUrl<'a>(pub &'a Url);

impl std::fmt::Debug for RedactedUrl<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let url = self.0;
        write!(f, "{}://{}", url.scheme(), url.host_str().unwrap_or(""))?;
        if let Some(port) = url.port() {
            write!(f, ":{port}")?;
        }
        f.write_str(url.path())?;
        if url.query().is_some() {
            f.write_str("?<redacted>")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn form_encoding_follows_the_urlencoded_rules() {
        assert_eq!(
            form_encode(&[("a b", "c&d=e"), ("x", "é~/")]),
            "a+b=c%26d%3De&x=%C3%A9%7E%2F"
        );
    }

    #[test]
    fn provider_urls_need_https_unless_loopback() {
        let bad = || OAuthError::EndpointInvalid;
        parse_provider_url("https://idp.example.com/a", bad()).unwrap();
        parse_provider_url("http://127.0.0.1:9000/a", bad()).unwrap();
        parse_provider_url("http://[::1]:9000/a", bad()).unwrap();
        parse_provider_url("http://localhost/a", bad()).unwrap();
        assert!(parse_provider_url("http://idp.example.com/a", bad()).is_err());
        assert!(parse_provider_url("http://10.0.0.1/a", bad()).is_err());
        assert!(parse_provider_url("https://u:p@idp.example.com/a", bad()).is_err());
        assert!(parse_provider_url("https://idp.example.com/a#x", bad()).is_err());
        assert!(parse_provider_url("ftp://idp.example.com/a", bad()).is_err());
        assert!(parse_provider_url("/relative", bad()).is_err());
    }
}
