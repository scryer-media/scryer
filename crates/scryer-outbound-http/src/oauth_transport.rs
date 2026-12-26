//! The one transport `scryer_media_auth` sends its requests through.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::header::{ACCEPT, AUTHORIZATION, CONTENT_TYPE};
use scryer_media_auth::{
    Error, HttpRequest, HttpResponse, HttpTransport, RequestBody, TransportError,
};

use crate::{BoundedBodyError, read_body_bounded};

/// Sends OAuth and OpenID Connect requests: certificates checked, no redirect
/// followed, every request bounded in time and every answer in size.
#[derive(Clone)]
pub struct OAuthTransport {
    client: reqwest::Client,
    timeout: Duration,
}

impl std::fmt::Debug for OAuthTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OAuthTransport")
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl OAuthTransport {
    /// Straight to the server, which may present a certificate from the
    /// operator's private CA: `extra_ca_bundle_pem` is added to the platform
    /// roots.
    pub fn with_extra_ca(
        extra_ca_bundle_pem: Option<&str>,
        timeout: Duration,
    ) -> Result<Self, Error> {
        let pem = extra_ca_bundle_pem.unwrap_or_default();
        if extra_ca_bundle_pem.is_some() && pem.trim().is_empty() {
            return Err(Error::CaCertificateInvalid);
        }
        let client = crate::no_redirect_reqwest_client_with_extra_ca(pem)
            .map_err(|_| Error::CaCertificateInvalid)?;
        Ok(Self { client, timeout })
    }

    /// Over a client the caller built for its own route, a proxy included.
    /// The client must follow no redirect.
    pub fn over(client: reqwest::Client, timeout: Duration) -> Self {
        Self { client, timeout }
    }
}

fn transport_error(error: &reqwest::Error) -> TransportError {
    if error.is_timeout() {
        TransportError::Timeout
    } else {
        TransportError::Unreachable
    }
}

#[async_trait]
impl HttpTransport for OAuthTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        let builder = match request.body {
            RequestBody::None => self.client.get(request.url),
            RequestBody::Form(form) => self
                .client
                .post(request.url)
                .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
                .body(form.expose().to_string()),
            RequestBody::Json(json) => self
                .client
                .post(request.url)
                .header(CONTENT_TYPE, "application/json")
                .body(json),
        };
        let mut builder = builder
            .timeout(self.timeout)
            .header(ACCEPT, "application/json");
        if let Some(authorization) = &request.authorization {
            builder = builder.header(AUTHORIZATION, authorization.expose());
        }
        let response = builder
            .send()
            .await
            .map_err(|error| transport_error(&error))?;
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim().to_ascii_lowercase());
        let body =
            read_body_bounded(response, request.limit)
                .await
                .map_err(|error| match error {
                    BoundedBodyError::TooLarge { .. } => TransportError::TooLarge,
                    BoundedBodyError::Read(error) => transport_error(&error),
                })?;
        Ok(HttpResponse {
            status,
            content_type,
            body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_media_auth::Secret;
    use scryer_media_auth::http::DEFAULT_TIMEOUT;
    use wiremock::matchers::{body_string, header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn request(server: &MockServer, at: &str, body: RequestBody, limit: usize) -> HttpRequest {
        HttpRequest {
            url: format!("{}{at}", server.uri()).parse().unwrap(),
            body,
            authorization: Some(Secret::new("Bearer t")),
            limit,
        }
    }

    #[test]
    fn a_ca_bundle_that_holds_no_certificate_is_refused() {
        for pem in ["not a certificate", "  "] {
            assert_eq!(
                OAuthTransport::with_extra_ca(Some(pem), DEFAULT_TIMEOUT).unwrap_err(),
                Error::CaCertificateInvalid
            );
        }
        OAuthTransport::with_extra_ca(None, DEFAULT_TIMEOUT).unwrap();
    }

    #[tokio::test]
    async fn each_body_kind_goes_out_with_its_content_type() {
        let server = MockServer::start().await;
        for (verb, at, content_type, body) in [
            (
                "POST",
                "/form",
                Some("application/x-www-form-urlencoded"),
                "a=b",
            ),
            ("POST", "/json", Some("application/json"), "{}"),
            ("GET", "/get", None, ""),
        ] {
            let mut mock = Mock::given(method(verb))
                .and(path(at))
                .and(header("accept", "application/json"))
                .and(header("authorization", "Bearer t"))
                .and(body_string(body));
            if let Some(content_type) = content_type {
                mock = mock.and(header("content-type", content_type));
            }
            mock.respond_with(ResponseTemplate::new(200).set_body_string("ok"))
                .mount(&server)
                .await;
        }
        let transport = OAuthTransport::with_extra_ca(None, DEFAULT_TIMEOUT).unwrap();
        for (at, body) in [
            ("/form", RequestBody::Form(Secret::new("a=b"))),
            ("/json", RequestBody::Json("{}".into())),
            ("/get", RequestBody::None),
        ] {
            let answer = transport
                .send(request(&server, at, body, 16))
                .await
                .unwrap();
            assert_eq!((answer.status, answer.body.as_slice()), (200, &b"ok"[..]));
        }
    }

    #[tokio::test]
    async fn a_redirect_is_the_answer_and_a_long_body_is_refused() {
        let server = MockServer::start().await;
        Mock::given(path("/moved"))
            .respond_with(ResponseTemplate::new(302).insert_header("location", "/elsewhere"))
            .mount(&server)
            .await;
        Mock::given(path("/long"))
            .respond_with(ResponseTemplate::new(200).set_body_string("x".repeat(17)))
            .mount(&server)
            .await;
        let transport = OAuthTransport::with_extra_ca(None, DEFAULT_TIMEOUT).unwrap();
        let moved = transport
            .send(request(&server, "/moved", RequestBody::None, 16))
            .await
            .unwrap();
        assert_eq!(moved.status, 302);
        assert_eq!(
            transport
                .send(request(&server, "/long", RequestBody::None, 16))
                .await
                .unwrap_err(),
            TransportError::TooLarge
        );
    }
}
