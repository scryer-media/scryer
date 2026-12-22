//! The torrent or NZB of one add, kept on the host for a guest that asks for
//! it by name instead of receiving it.

use bytes::Bytes;

use super::command_host::MAX_HOST_REQUEST_BYTES;
use crate::http_body::{BodyPiece, HttpBody};
use crate::plugin_http_host::HostHttpErrorKind;

/// The most one `read` call hands the guest.
pub(crate) const MAX_READ_BYTES: usize = 1024 * 1024;

/// One piece of a request body as the guest describes it.
pub(crate) enum GuestBodyPart {
    Bytes(Vec<u8>),
    Payload,
    PayloadBase64,
}

/// Why a request with a composed body has no response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ComposedHttpError {
    /// The body names the payload and this command has none.
    NoPayload,
    /// The body names the payload more than once.
    RepeatedPayload,
    /// What the guest supplied itself exceeds [`MAX_HOST_REQUEST_BYTES`].
    PartsTooLarge {
        supplied_bytes: usize,
    },
    Transport(HostHttpErrorKind),
}

/// Build the body `parts` describe. `head_bytes` is the size of the URL,
/// method and headers, which count towards the same bound as the guest's own
/// bytes. The payload does not: its size was accepted when it was fetched, and
/// one request can carry it once.
pub(crate) fn compose_body(
    payload: Option<&Bytes>,
    head_bytes: usize,
    parts: Vec<GuestBodyPart>,
) -> Result<Option<HttpBody>, ComposedHttpError> {
    let mut supplied = head_bytes;
    let mut unused_payload = payload;
    let mut pieces = Vec::with_capacity(parts.len());
    for part in parts {
        let encode: fn(Bytes) -> BodyPiece = match part {
            GuestBodyPart::Bytes(bytes) => {
                supplied = supplied.saturating_add(bytes.len());
                pieces.push(BodyPiece::Raw(bytes.into()));
                continue;
            }
            GuestBodyPart::Payload => BodyPiece::Raw,
            GuestBodyPart::PayloadBase64 => BodyPiece::Base64,
        };
        match unused_payload.take() {
            Some(payload) => pieces.push(encode(payload.clone())),
            None if payload.is_some() => return Err(ComposedHttpError::RepeatedPayload),
            None => return Err(ComposedHttpError::NoPayload),
        }
    }
    if supplied > MAX_HOST_REQUEST_BYTES {
        return Err(ComposedHttpError::PartsTooLarge {
            supplied_bytes: supplied,
        });
    }
    Ok(HttpBody::from_pieces(pieces))
}

/// Up to `length` bytes from `offset`, and at most [`MAX_READ_BYTES`]. Empty at
/// or past the end, and when there is no payload.
pub(crate) fn read(payload: Option<&Bytes>, offset: u64, length: u32) -> Vec<u8> {
    let rest = payload
        .zip(usize::try_from(offset).ok())
        .and_then(|(payload, offset)| payload.get(offset..))
        .unwrap_or_default();
    let wanted = usize::try_from(length)
        .unwrap_or(MAX_READ_BYTES)
        .min(MAX_READ_BYTES)
        .min(rest.len());
    rest.get(..wanted).unwrap_or_default().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn composed(
        payload: Option<&Bytes>,
        head_bytes: usize,
        parts: Vec<GuestBodyPart>,
    ) -> Result<bool, ComposedHttpError> {
        compose_body(payload, head_bytes, parts).map(|body| body.is_some())
    }

    #[test]
    fn a_body_takes_the_payload_once_and_only_when_there_is_one() {
        let payload = Bytes::from_static(b"torrent");
        assert_eq!(
            composed(None, 0, vec![GuestBodyPart::Payload]),
            Err(ComposedHttpError::NoPayload)
        );
        assert_eq!(
            composed(None, 0, vec![GuestBodyPart::PayloadBase64]),
            Err(ComposedHttpError::NoPayload)
        );
        assert_eq!(
            composed(
                Some(&payload),
                0,
                vec![GuestBodyPart::Payload, GuestBodyPart::PayloadBase64]
            ),
            Err(ComposedHttpError::RepeatedPayload)
        );
        assert_eq!(
            composed(Some(&payload), 0, vec![GuestBodyPart::Payload]),
            Ok(true)
        );
        assert_eq!(composed(Some(&payload), 0, Vec::new()), Ok(false));
    }

    #[test]
    fn the_guests_own_bytes_are_bounded_and_the_payload_is_not_counted() {
        let payload = Bytes::from(vec![0u8; MAX_HOST_REQUEST_BYTES + 1]);
        let framing = |length: usize| vec![GuestBodyPart::Bytes(vec![0; length])];

        let mut at_the_bound = framing(MAX_HOST_REQUEST_BYTES - 10);
        at_the_bound.push(GuestBodyPart::Payload);
        assert_eq!(composed(Some(&payload), 10, at_the_bound), Ok(true));
        assert_eq!(
            composed(Some(&payload), 10, framing(MAX_HOST_REQUEST_BYTES - 9)),
            Err(ComposedHttpError::PartsTooLarge {
                supplied_bytes: MAX_HOST_REQUEST_BYTES + 1
            })
        );
    }

    #[test]
    fn the_payload_piece_is_the_shared_buffer() {
        let payload = Bytes::from_static(b"d8:announce0:e");
        let body = compose_body(Some(&payload), 0, vec![GuestBodyPart::Payload]);
        let Ok(Some(HttpBody::Whole(bytes))) = body else {
            panic!("one buffer");
        };
        assert_eq!(bytes.as_ptr(), payload.as_ptr());
    }

    #[test]
    fn reads_stop_at_the_end_and_at_the_call_bound() {
        let payload = Bytes::from(vec![7u8; MAX_READ_BYTES + 3]);
        assert_eq!(read(Some(&payload), 0, u32::MAX).len(), MAX_READ_BYTES);
        assert_eq!(
            read(Some(&payload), MAX_READ_BYTES as u64, u32::MAX),
            vec![7; 3]
        );
        assert_eq!(read(Some(&payload), 1, 2), vec![7; 2]);
        assert!(read(Some(&payload), payload.len() as u64, 1).is_empty());
        assert!(read(Some(&payload), u64::MAX, 1).is_empty());
        assert!(read(None, 0, 1).is_empty());
    }
}
