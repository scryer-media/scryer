//! Request bodies the plugin HTTP host sends.
//!
//! A body is either one buffer, or a list of shared pieces written to the
//! connection one after another. The second form is what lets a torrent or NZB
//! go out, raw or in base64, without a joined copy of it. Cloning either form
//! shares the buffers, so a redirect sends the same body again from the start.

use std::io::Read;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use bytes::Bytes;

/// Raw bytes encoded in one step. A multiple of three, so only the last step
/// of a piece can write padding.
const BASE64_STEP_BYTES: usize = 24 * 1024;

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

    /// The body as the client takes it. The client writes `content-length`
    /// from the exact size either form carries.
    pub(crate) fn into_client_body(self) -> reqwest::blocking::Body {
        match self {
            Self::Whole(bytes) => bytes.into(),
            Self::Pieces(body) => {
                let length = body.length;
                reqwest::blocking::Body::sized(body.reader(), length)
            }
        }
    }
}

impl From<Bytes> for HttpBody {
    fn from(bytes: Bytes) -> Self {
        Self::Whole(bytes)
    }
}

impl PiecedBody {
    fn reader(self) -> PiecedBodyReader {
        PiecedBodyReader {
            pieces: self.pieces,
            index: 0,
            taken: 0,
            encoded: String::new(),
            encoded_taken: 0,
        }
    }
}

/// Reads the pieces in order. It holds at most one encoded step.
struct PiecedBodyReader {
    pieces: Arc<[BodyPiece]>,
    index: usize,
    /// Bytes of the current piece already read or encoded.
    taken: usize,
    encoded: String,
    encoded_taken: usize,
}

impl Read for PiecedBodyReader {
    fn read(&mut self, out: &mut [u8]) -> std::io::Result<usize> {
        loop {
            let mut encoded = self
                .encoded
                .as_bytes()
                .get(self.encoded_taken..)
                .unwrap_or_default();
            if !encoded.is_empty() {
                let read = encoded.read(out)?;
                self.encoded_taken += read;
                return Ok(read);
            }
            let Some(piece) = self.pieces.get(self.index) else {
                return Ok(0);
            };
            let (BodyPiece::Raw(bytes) | BodyPiece::Base64(bytes)) = piece;
            let mut rest = bytes.get(self.taken..).unwrap_or_default();
            if rest.is_empty() {
                self.index += 1;
                self.taken = 0;
                continue;
            }
            match piece {
                BodyPiece::Raw(_) => {
                    let read = rest.read(out)?;
                    self.taken += read;
                    return Ok(read);
                }
                BodyPiece::Base64(_) => {
                    let step = rest.get(..BASE64_STEP_BYTES).unwrap_or(rest);
                    self.taken += step.len();
                    self.encoded.clear();
                    self.encoded_taken = 0;
                    BASE64.encode_string(step, &mut self.encoded);
                }
            }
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
        // A small, odd buffer crosses every piece boundary.
        let mut reader = body.reader();
        let mut buffer = [0u8; 7];
        loop {
            let read = reader.read(&mut buffer).expect("in-memory pieces read");
            if read == 0 {
                break;
            }
            bytes.extend_from_slice(&buffer[..read]);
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
