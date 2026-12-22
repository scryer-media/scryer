//! The postcard bytes of the host calls that carry a payload.
//!
//! The SDK's `PluginHostRequest` and `PluginHostResponse` own their payloads,
//! so going through them copies every HTTP body and archive once on the way in
//! and again on the way out. The types here read and write the same bytes with
//! the payload left where it is. Everything else goes through the SDK types.

use std::collections::BTreeMap;

use bytes::Bytes;
use scryer_plugin_sdk::host::{PluginHostRequest, PluginHostResponse};
use scryer_plugin_sdk::{PluginError, PluginResult};
use serde::{Deserialize, Serialize, Serializer};

/// Position of `Http` in the SDK's request and response enums, which is what
/// postcard writes for it.
const HTTP_ORDINAL: u32 = 4;
/// Position of `ArchiveExtract` in the same enums.
const ARCHIVE_EXTRACT_ORDINAL: u32 = 12;

/// One HTTP request a guest makes, whichever door it came through.
#[derive(Clone, Debug)]
pub(crate) struct GuestHttpRequest {
    pub(crate) url: String,
    pub(crate) method: Option<String>,
    pub(crate) headers: BTreeMap<String, String>,
    pub(crate) body: Bytes,
}

/// What the guest gets back.
#[derive(Clone, Debug)]
pub(crate) struct GuestHttpResponse {
    pub(crate) status: u16,
    pub(crate) headers: BTreeMap<String, String>,
    pub(crate) body: Bytes,
}

#[derive(Debug)]
pub(crate) struct GuestArchiveRequest {
    pub(crate) content: Bytes,
    pub(crate) format: String,
    pub(crate) filename: Option<String>,
    pub(crate) password: Option<String>,
}

#[derive(Debug, Serialize)]
pub(crate) struct ExtractedFile {
    pub(crate) relative_path: String,
    #[serde(serialize_with = "whole_bytes")]
    pub(crate) content: Vec<u8>,
}

/// The encoded answer to an extraction, written file by file so that no file is
/// held beside its encoding.
#[derive(Debug)]
pub(crate) struct ExtractedReply(Vec<u8>);

impl ExtractedReply {
    /// Start an answer of exactly `count` files. `expected_bytes` is what their
    /// paths and contents are expected to take.
    pub(crate) fn of(count: usize, expected_bytes: usize) -> Result<Self, postcard::Error> {
        // A length takes at most ten bytes.
        let envelope = count.saturating_add(1).saturating_mul(20);
        let buffer = Vec::with_capacity(expected_bytes.saturating_add(envelope));
        postcard::to_extend(
            &(ARCHIVE_EXTRACT_ORDINAL, PluginResult::Ok(()), count),
            buffer,
        )
        .map(Self)
    }

    pub(crate) fn push(self, file: &ExtractedFile) -> Result<Self, postcard::Error> {
        postcard::to_extend(file, self.0).map(Self)
    }
}

/// One decoded host call.
#[derive(Debug)]
pub(crate) enum GuestCall {
    Http(GuestHttpRequest),
    ArchiveExtract(GuestArchiveRequest),
    /// Every call without a large payload, `Http` and `ArchiveExtract` never.
    Plain(PluginHostRequest),
}

/// The answer to one host call, not yet encoded.
#[derive(Debug)]
pub(crate) enum HostReply {
    Http(PluginResult<GuestHttpResponse>),
    ArchiveExtract(Result<ExtractedReply, PluginError>),
    Plain(PluginHostResponse),
}

#[derive(Deserialize)]
struct HttpRequestFields<'a> {
    url: String,
    method: Option<String>,
    headers: BTreeMap<String, String>,
    #[serde(borrow)]
    body: &'a [u8],
}

#[derive(Serialize)]
struct HttpRequestSize<'a> {
    url: &'a str,
    method: &'a Option<String>,
    headers: &'a BTreeMap<String, String>,
    #[serde(serialize_with = "whole_bytes")]
    body: &'a [u8],
}

#[derive(Serialize)]
struct HttpResponseFields<'a> {
    status: u16,
    headers: &'a BTreeMap<String, String>,
    #[serde(serialize_with = "whole_bytes")]
    body: &'a [u8],
}

#[derive(Deserialize)]
struct ArchiveRequestFields<'a> {
    #[serde(borrow)]
    content: &'a [u8],
    format: String,
    filename: Option<String>,
    password: Option<String>,
}

/// postcard writes a byte string and a list of `u8` alike: a length, then the
/// bytes. The byte string goes out in one piece.
fn whole_bytes<S: Serializer>(
    bytes: &(impl AsRef<[u8]> + ?Sized),
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_bytes(bytes.as_ref())
}

/// Decode one host call. A payload stays a slice of `encoded`.
pub(crate) fn decode_call(encoded: &Bytes) -> Result<GuestCall, postcard::Error> {
    let (ordinal, fields) = postcard::take_from_bytes::<u32>(encoded)?;
    match ordinal {
        HTTP_ORDINAL => {
            let request: HttpRequestFields<'_> = postcard::from_bytes(fields)?;
            Ok(GuestCall::Http(GuestHttpRequest {
                url: request.url,
                method: request.method,
                headers: request.headers,
                body: encoded.slice_ref(request.body),
            }))
        }
        ARCHIVE_EXTRACT_ORDINAL => {
            let request: ArchiveRequestFields<'_> = postcard::from_bytes(fields)?;
            Ok(GuestCall::ArchiveExtract(GuestArchiveRequest {
                content: encoded.slice_ref(request.content),
                format: request.format,
                filename: request.filename,
                password: request.password,
            }))
        }
        _ => postcard::from_bytes(encoded).map(GuestCall::Plain),
    }
}

/// Why a reply did not become bytes.
#[derive(Debug)]
pub(crate) enum EncodeReplyError {
    TooLarge,
    Encoding(postcard::Error),
}

/// Encode a reply once. All but an extraction, which arrives encoded, go into a
/// buffer of exactly their size.
pub(crate) fn encode_reply(reply: HostReply, limit: usize) -> Result<Vec<u8>, EncodeReplyError> {
    match reply {
        HostReply::Http(PluginResult::Ok(response)) => encode_exact(&http_reply(&response), limit),
        HostReply::Http(PluginResult::Err(error)) => {
            encode_exact(&(HTTP_ORDINAL, PluginResult::<()>::Err(error)), limit)
        }
        HostReply::ArchiveExtract(Ok(ExtractedReply(encoded))) if encoded.len() > limit => {
            Err(EncodeReplyError::TooLarge)
        }
        HostReply::ArchiveExtract(Ok(ExtractedReply(encoded))) => Ok(encoded),
        HostReply::ArchiveExtract(Err(error)) => encode_exact(
            &(ARCHIVE_EXTRACT_ORDINAL, PluginResult::<()>::Err(error)),
            limit,
        ),
        HostReply::Plain(response) => encode_exact(&response, limit),
    }
}

fn encode_exact(value: &impl Serialize, limit: usize) -> Result<Vec<u8>, EncodeReplyError> {
    let size =
        postcard::experimental::serialized_size(value).map_err(EncodeReplyError::Encoding)?;
    if size > limit {
        return Err(EncodeReplyError::TooLarge);
    }
    postcard::to_extend(value, Vec::with_capacity(size)).map_err(EncodeReplyError::Encoding)
}

fn http_reply(response: &GuestHttpResponse) -> (u32, PluginResult<HttpResponseFields<'_>>) {
    (
        HTTP_ORDINAL,
        PluginResult::Ok(HttpResponseFields {
            status: response.status,
            headers: &response.headers,
            body: &response.body,
        }),
    )
}

/// The size `request` has, or would have, as an encoded host call.
pub(crate) fn encoded_request_size(request: &GuestHttpRequest) -> Result<usize, postcard::Error> {
    postcard::experimental::serialized_size(&(
        HTTP_ORDINAL,
        HttpRequestSize {
            url: &request.url,
            method: &request.method,
            headers: &request.headers,
            body: &request.body,
        },
    ))
}

/// The size `response` has, or would have, as an encoded host reply.
pub(crate) fn encoded_response_size(
    response: &GuestHttpResponse,
) -> Result<usize, postcard::Error> {
    postcard::experimental::serialized_size(&http_reply(response))
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_plugin_sdk::host::{
        PluginArchiveExtractRequest, PluginArchiveExtractResponse, PluginArchiveExtractedFile,
        PluginConfigGetRequest, PluginHttpRequest, PluginHttpResponse,
    };
    use scryer_plugin_sdk::{PluginError, PluginErrorCode};

    fn headers() -> BTreeMap<String, String> {
        BTreeMap::from([("X-One".to_string(), "1".to_string())])
    }

    /// Longer than 127 bytes, so its length takes more than one byte.
    fn payload() -> Vec<u8> {
        (0..=255).collect()
    }

    fn refusal() -> PluginError {
        PluginError {
            code: PluginErrorCode::Temporary,
            public_message: "failed".into(),
            debug_message: Some("why".into()),
            retry_after_seconds: Some(0),
            details: None,
        }
    }

    #[test]
    fn an_http_call_is_read_from_the_sdk_bytes_without_copying_its_body() {
        let encoded = Bytes::from(
            postcard::to_allocvec(&PluginHostRequest::Http(PluginHttpRequest {
                url: "https://client.example/add".into(),
                method: Some("POST".into()),
                headers: headers(),
                body: payload(),
            }))
            .unwrap(),
        );

        let GuestCall::Http(request) = decode_call(&encoded).unwrap() else {
            panic!("an HTTP call must decode as one");
        };

        assert_eq!(request.url, "https://client.example/add");
        assert_eq!(request.method.as_deref(), Some("POST"));
        assert_eq!(request.headers, headers());
        assert_eq!(request.body, payload());
        let body_starts_at = encoded.len() - payload().len();
        assert_eq!(
            request.body.as_ptr(),
            encoded[body_starts_at..].as_ptr(),
            "the body is a slice of the call"
        );
        assert_eq!(encoded_request_size(&request).unwrap(), encoded.len());
    }

    #[test]
    fn an_archive_call_is_read_from_the_sdk_bytes_without_copying_its_content() {
        let encoded = Bytes::from(
            postcard::to_allocvec(&PluginHostRequest::ArchiveExtract(
                PluginArchiveExtractRequest {
                    content: payload(),
                    format: "zip".into(),
                    filename: Some("subs.zip".into()),
                    password: None,
                },
            ))
            .unwrap(),
        );

        let GuestCall::ArchiveExtract(request) = decode_call(&encoded).unwrap() else {
            panic!("an archive call must decode as one");
        };

        assert_eq!(request.content, payload());
        assert!(encoded.as_ptr_range().contains(&request.content.as_ptr()));
        assert_eq!(request.format, "zip");
        assert_eq!(request.filename.as_deref(), Some("subs.zip"));
        assert_eq!(request.password, None);
    }

    #[test]
    fn a_call_without_a_payload_decodes_as_the_sdk_type() {
        let encoded = Bytes::from(
            postcard::to_allocvec(&PluginHostRequest::ConfigGet(PluginConfigGetRequest {
                key: "url".into(),
            }))
            .unwrap(),
        );
        let GuestCall::Plain(PluginHostRequest::ConfigGet(request)) =
            decode_call(&encoded).unwrap()
        else {
            panic!("a config call must stay the SDK's own type");
        };
        assert_eq!(request.key, "url");
    }

    #[test]
    fn a_truncated_call_is_refused() {
        let encoded = postcard::to_allocvec(&PluginHostRequest::Http(PluginHttpRequest {
            url: "https://client.example/add".into(),
            method: None,
            headers: BTreeMap::new(),
            body: payload(),
        }))
        .unwrap();
        let truncated = Bytes::copy_from_slice(&encoded[..encoded.len() - 1]);
        assert!(decode_call(&truncated).is_err());
        assert!(decode_call(&Bytes::new()).is_err());
    }

    #[test]
    fn replies_have_the_bytes_the_sdk_types_have() {
        let http = encode_reply(
            HostReply::Http(PluginResult::Ok(GuestHttpResponse {
                status: 207,
                headers: headers(),
                body: payload().into(),
            })),
            usize::MAX,
        )
        .unwrap();
        assert_eq!(
            http,
            postcard::to_allocvec(&PluginHostResponse::Http(PluginResult::Ok(
                PluginHttpResponse {
                    status: 207,
                    headers: headers(),
                    body: payload(),
                }
            )))
            .unwrap()
        );
        assert_eq!(http.capacity(), http.len(), "the reply is sized exactly");

        assert_eq!(
            encode_reply(HostReply::Http(PluginResult::Err(refusal())), usize::MAX).unwrap(),
            postcard::to_allocvec(&PluginHostResponse::Http(PluginResult::Err(refusal()))).unwrap()
        );
        assert_eq!(
            encode_reply(
                HostReply::ArchiveExtract(Ok(ExtractedReply::of(1, 0)
                    .unwrap()
                    .push(&ExtractedFile {
                        relative_path: "a/b.srt".into(),
                        content: payload(),
                    })
                    .unwrap())),
                usize::MAX,
            )
            .unwrap(),
            postcard::to_allocvec(&PluginHostResponse::ArchiveExtract(PluginResult::Ok(
                PluginArchiveExtractResponse {
                    files: vec![PluginArchiveExtractedFile {
                        relative_path: "a/b.srt".into(),
                        content: payload(),
                    }],
                }
            )))
            .unwrap()
        );
        assert_eq!(
            encode_reply(HostReply::ArchiveExtract(Err(refusal())), usize::MAX,).unwrap(),
            postcard::to_allocvec(&PluginHostResponse::ArchiveExtract(PluginResult::Err(
                refusal()
            )))
            .unwrap()
        );
    }

    #[test]
    fn a_reply_over_the_limit_is_refused_and_one_at_the_limit_is_not() {
        let http = || {
            HostReply::Http(PluginResult::Ok(GuestHttpResponse {
                status: 200,
                headers: BTreeMap::new(),
                body: payload().into(),
            }))
        };
        let archive = || {
            HostReply::ArchiveExtract(Ok(ExtractedReply::of(1, 0)
                .unwrap()
                .push(&ExtractedFile {
                    relative_path: "a.srt".into(),
                    content: payload(),
                })
                .unwrap()))
        };
        for reply in [&http as &dyn Fn() -> HostReply, &archive] {
            let size = encode_reply(reply(), usize::MAX).unwrap().len();
            assert!(encode_reply(reply(), size).is_ok());
            assert!(matches!(
                encode_reply(reply(), size - 1),
                Err(EncodeReplyError::TooLarge)
            ));
        }
    }
}
