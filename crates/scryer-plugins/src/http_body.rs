//! Request bodies the plugin HTTP host sends.
//!
//! A body is either one buffer, or a list of shared pieces written to the
//! connection one after another. The second form is what lets a torrent or NZB
//! go out, raw or in base64, without a joined copy of it. Cloning either form
//! shares the buffers, so a redirect sends the same body again from the start.

use std::convert::Infallible;
use std::sync::Arc;

use bytes::Bytes;
use futures_util::stream;
use scryer_codec::base64::STANDARD as BASE64;

/// Raw bytes encoded in one step. A multiple of three, so only the last step
/// of a piece can write padding.
const BASE64_STEP_BYTES: usize = 24 * 1024;

/// Raw bytes handed to the connection in one step, as a view of the piece.
const RAW_STEP_BYTES: usize = 64 * 1024;

#[derive(Clone, Debug)]
pub(crate) enum HttpBody {
    Whole(Bytes),
    Pieces(PiecedBody),
}

#[derive(Clone, Debug)]
pub(crate) enum BodyPiece {
    Raw(Bytes),
    /// Written in base64: the standard alphabet, padded.
    Base64(Bytes),
}

#[derive(Clone, Debug)]
pub(crate) struct PiecedBody {
    pieces: Arc<[BodyPiece]>,
    length: u64,
}

impl BodyPiece {
    fn wire_length(&self) -> u64 {
        match self {
            Self::Raw(bytes) => bytes.len() as u64,
            Self::Base64(bytes) => (bytes.len() as u64).div_ceil(3).saturating_mul(4),
        }
    }
}

impl HttpBody {
    /// The body `pieces` make, or none when they hold no bytes.
    pub(crate) fn from_pieces(mut pieces: Vec<BodyPiece>) -> Option<Self> {
        pieces.retain(|piece| piece.wire_length() > 0);
        if let [BodyPiece::Raw(bytes)] = pieces.as_slice() {
            return Some(Self::Whole(bytes.clone()));
        }
        if pieces.is_empty() {
            return None;
        }
        let length = pieces
            .iter()
            .map(BodyPiece::wire_length)
            .fold(0, u64::saturating_add);
        Some(Self::Pieces(PiecedBody {
            pieces: pieces.into(),
            length,
        }))
    }

    /// Whether the HTTP client can send this body a second time by itself. It
    /// cannot rewind a streamed one, so redirects of those are followed here.
    pub(crate) fn client_can_resend(&self) -> bool {
        matches!(self, Self::Whole(_))
    }
}

impl From<Bytes> for HttpBody {
    fn from(bytes: Bytes) -> Self {
        Self::Whole(bytes)
    }
}

impl PiecedBody {
    /// The exact size of the body on the wire.
    pub(crate) fn length(&self) -> u64 {
        self.length
    }

    /// The body as a client writes it. A stream carries no length, so the
    /// request states [`Self::length`] in its `content-length` header.
    pub(crate) fn into_client_body(self) -> reqwest::Body {
        reqwest::Body::wrap_stream(stream::iter(self.steps().map(Ok::<_, Infallible>)))
    }

    fn steps(self) -> PiecedBodySteps {
        PiecedBodySteps {
            pieces: self.pieces,
            index: 0,
            taken: 0,
        }
    }
}

/// The pieces in order, one step at a time. A raw step is a view of its piece;
/// a base64 step is encoded when it is asked for.
struct PiecedBodySteps {
    pieces: Arc<[BodyPiece]>,
    index: usize,
    /// Bytes of the current piece already handed out.
    taken: usize,
}

impl Iterator for PiecedBodySteps {
    type Item = Bytes;

    fn next(&mut self) -> Option<Bytes> {
        loop {
            let piece = self.pieces.get(self.index)?;
            let (bytes, step) = match piece {
                BodyPiece::Raw(bytes) => (bytes, RAW_STEP_BYTES),
                BodyPiece::Base64(bytes) => (bytes, BASE64_STEP_BYTES),
            };
            if self.taken >= bytes.len() {
                self.index += 1;
                self.taken = 0;
                continue;
            }
            let end = self.taken.saturating_add(step).min(bytes.len());
            let taken = bytes.slice(self.taken..end);
            self.taken = end;
            return Some(match piece {
                BodyPiece::Raw(_) => taken,
                BodyPiece::Base64(_) => BASE64.encode(&taken).into(),
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(body: HttpBody) -> (u64, Vec<u8>) {
        let HttpBody::Pieces(body) = body else {
            panic!("a pieced body");
        };
        let length = body.length;
        let mut bytes = Vec::new();
        for step in body.steps() {
            assert!(!step.is_empty() && step.len() <= RAW_STEP_BYTES);
            bytes.extend_from_slice(&step);
        }
        (length, bytes)
    }

    #[test]
    fn pieces_go_out_in_order_with_an_exact_length() {
        let body = HttpBody::from_pieces(vec![
            BodyPiece::Raw(Bytes::from_static(b"{\"metainfo\":\"")),
            BodyPiece::Base64(Bytes::from_static(b"torrent")),
            BodyPiece::Raw(Bytes::from_static(b"\"}")),
        ])
        .expect("a body");
        let (length, bytes) = sent(body.clone());
        assert_eq!(bytes, b"{\"metainfo\":\"dG9ycmVudA==\"}");
        assert_eq!(length, 27);
        // A clone starts from the first byte again.
        assert_eq!(sent(body).1, bytes);
    }

    #[test]
    fn base64_is_padded_only_at_the_end_of_the_payload() {
        for raw in [
            BASE64_STEP_BYTES - 1,
            BASE64_STEP_BYTES,
            BASE64_STEP_BYTES + 1,
            3 * BASE64_STEP_BYTES + 2,
        ] {
            let payload: Vec<u8> = (0..raw).map(|index| (index % 251) as u8).collect();
            let body = HttpBody::from_pieces(vec![BodyPiece::Base64(payload.clone().into())])
                .expect("a body");
            let (length, bytes) = sent(body);
            assert_eq!(length, bytes.len() as u64);
            assert_eq!(
                BASE64.decode(&bytes).expect("one base64 string"),
                payload,
                "{raw}"
            );
        }
    }

    #[test]
    fn a_raw_piece_goes_out_in_views_of_itself() {
        let payload = Bytes::from(vec![7u8; 2 * RAW_STEP_BYTES + 1]);
        let Some(HttpBody::Pieces(body)) = HttpBody::from_pieces(vec![
            BodyPiece::Raw(Bytes::from_static(b"head")),
            BodyPiece::Raw(payload.clone()),
        ]) else {
            panic!("a pieced body");
        };
        let steps: Vec<Bytes> = body.steps().collect();
        let sizes: Vec<usize> = steps.iter().map(Bytes::len).collect();
        assert_eq!(sizes, [4, RAW_STEP_BYTES, RAW_STEP_BYTES, 1]);
        assert_eq!(steps[1].as_ptr(), payload.as_ptr());
    }

    #[test]
    fn a_single_raw_piece_is_sent_as_the_buffer_it_is() {
        let payload = Bytes::from_static(b"d8:announce0:e");
        let body = HttpBody::from_pieces(vec![
            BodyPiece::Raw(Bytes::new()),
            BodyPiece::Raw(payload.clone()),
        ]);
        let Some(HttpBody::Whole(bytes)) = body else {
            panic!("one buffer");
        };
        assert_eq!(bytes.as_ptr(), payload.as_ptr());
    }

    #[test]
    fn no_bytes_is_no_body() {
        assert!(HttpBody::from_pieces(Vec::new()).is_none());
        assert!(HttpBody::from_pieces(vec![BodyPiece::Base64(Bytes::new())]).is_none());
    }
}
