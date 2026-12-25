//! Base64 for payloads: one encoding per alphabet and padding rule, running on
//! the vector instructions the machine has.
//!
//! `base64-simd` picks AVX2 or SSSE3 on x86_64 when it runs and uses NEON on
//! aarch64, and does the same work in scalar code when the machine has none of
//! them. What it writes and what it accepts are the same either way. It says
//! that text is not base64, not where or why.
//!
//! It is not constant-time throughout. Keys, tokens, password hashes and
//! sign-in challenges do not go through here.

/// The text is not base64 in the alphabet and padding rule asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DecodeError;

impl std::fmt::Display for DecodeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("the text is not valid base64")
    }
}

impl std::error::Error for DecodeError {}

/// `+` and `/`, padded. Decoding requires the padding.
pub static STANDARD: Base64 = Base64(base64_simd::STANDARD);
/// `+` and `/`, without padding. Decoding refuses padding.
pub static STANDARD_NO_PAD: Base64 = Base64(base64_simd::STANDARD_NO_PAD);
/// `-` and `_`, padded. Decoding requires the padding.
pub static URL_SAFE: Base64 = Base64(base64_simd::URL_SAFE);
/// `-` and `_`, without padding. Decoding refuses padding.
pub static URL_SAFE_NO_PAD: Base64 = Base64(base64_simd::URL_SAFE_NO_PAD);

/// One alphabet and padding rule. Decoding also refuses white space and a last
/// character that carries bits past the last byte.
#[derive(Debug)]
pub struct Base64(base64_simd::Base64);

impl Base64 {
    /// The characters `bytes` raw bytes encode to, or none past what a buffer
    /// can hold.
    pub fn encoded_len(&self, bytes: usize) -> Option<usize> {
        // `encoded_length` panics past this.
        (bytes <= usize::MAX / 2).then(|| self.0.encoded_length(bytes))
    }

    /// Encode into one string of exactly the encoded length.
    pub fn encode(&self, bytes: impl AsRef<[u8]>) -> String {
        self.0.encode_to_string(bytes)
    }

    /// Encode onto the end of `text`. A payload can be encoded in pieces when
    /// every piece but the last is a multiple of three bytes long.
    pub fn encode_onto(&self, bytes: impl AsRef<[u8]>, text: &mut String) {
        let bytes = bytes.as_ref();
        // `encode_append` grows `text` to the exact length each time, which
        // would copy it once per piece. Growing it here first does not.
        text.reserve(self.0.encoded_length(bytes.len()));
        self.0.encode_append(bytes, text);
    }

    /// Decode into one buffer of exactly the decoded length.
    pub fn decode(&self, text: impl AsRef<[u8]>) -> Result<Vec<u8>, DecodeError> {
        self.0.decode_to_vec(text).map_err(|_| DecodeError)
    }

    /// Decode onto the end of `bytes`. After an error, `bytes` holds what it
    /// held before.
    pub fn decode_onto(
        &self,
        text: impl AsRef<[u8]>,
        bytes: &mut Vec<u8>,
    ) -> Result<(), DecodeError> {
        let text = text.as_ref();
        // As in `encode_onto`: grow for the pieces still to come.
        bytes.reserve(self.0.estimated_decoded_length(text.len()));
        self.0.decode_append(text, bytes).map_err(|_| DecodeError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The encoding written out from RFC 4648, one character at a time.
    #[derive(Clone, Copy)]
    struct Plain {
        last_two: [u8; 2],
        padded: bool,
    }

    impl Plain {
        fn alphabet(self) -> Vec<u8> {
            (b'A'..=b'Z')
                .chain(b'a'..=b'z')
                .chain(b'0'..=b'9')
                .chain(self.last_two)
                .collect()
        }

        fn encode(self, raw: &[u8]) -> String {
            let alphabet = self.alphabet();
            let mut text = String::new();
            for group in raw.chunks(3) {
                let mut bytes = [0_u8; 3];
                bytes[..group.len()].copy_from_slice(group);
                let bits = u32::from_be_bytes([0, bytes[0], bytes[1], bytes[2]]);
                for at in 0..4 {
                    if at <= group.len() {
                        let value = (bits >> (18 - 6 * at)) & 0x3f;
                        text.push(char::from(alphabet[value as usize]));
                    } else if self.padded {
                        text.push('=');
                    }
                }
            }
            text
        }

        /// The bytes of `text`, or none when it is not what [`Self::encode`]
        /// writes for them.
        fn decode(self, text: &[u8]) -> Option<Vec<u8>> {
            let mut values = [None; 256];
            for (value, known) in (0_u32..).zip(self.alphabet()) {
                values[usize::from(known)] = Some(value);
            }
            let end = text.iter().rposition(|byte| *byte != b'=');
            let mut raw = Vec::new();
            for group in text[..end.map_or(0, |at| at + 1)].chunks(4) {
                let mut bits = 0_u32;
                for at in 0..4 {
                    let value = match group.get(at) {
                        Some(byte) => values[usize::from(*byte)]?,
                        None => 0,
                    };
                    bits = (bits << 6) | value;
                }
                raw.extend_from_slice(&bits.to_be_bytes()[1..group.len()]);
            }
            (self.encode(&raw).as_bytes() == text).then_some(raw)
        }
    }

    const fn plain(last_two: [u8; 2], padded: bool) -> Plain {
        Plain { last_two, padded }
    }

    const ENGINES: [(&Base64, Plain); 4] = [
        (&STANDARD, plain(*b"+/", true)),
        (&STANDARD_NO_PAD, plain(*b"+/", false)),
        (&URL_SAFE, plain(*b"-_", true)),
        (&URL_SAFE_NO_PAD, plain(*b"-_", false)),
    ];

    /// Bytes that differ per seed and are the same on every run.
    fn noise(seed: u64, len: usize) -> Vec<u8> {
        let mut state = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1;
        (0..len)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                (state >> 32) as u8
            })
            .collect()
    }

    #[test]
    fn known_vectors() {
        for (raw, padded, unpadded) in [
            ("", "", ""),
            ("f", "Zg==", "Zg"),
            ("fo", "Zm8=", "Zm8"),
            ("foo", "Zm9v", "Zm9v"),
            ("foob", "Zm9vYg==", "Zm9vYg"),
            ("fooba", "Zm9vYmE=", "Zm9vYmE"),
            ("foobar", "Zm9vYmFy", "Zm9vYmFy"),
        ] {
            for engine in [&STANDARD, &URL_SAFE] {
                assert_eq!(engine.encode(raw), padded);
                assert_eq!(engine.decode(padded).as_deref(), Ok(raw.as_bytes()));
            }
            for engine in [&STANDARD_NO_PAD, &URL_SAFE_NO_PAD] {
                assert_eq!(engine.encode(raw), unpadded);
                assert_eq!(engine.decode(unpadded).as_deref(), Ok(raw.as_bytes()));
            }
        }
        // Long enough for the vector loop, in the two characters that differ.
        assert_eq!(
            STANDARD.encode([0xfb, 0xff, 0xbf].repeat(100)),
            "+/+/".repeat(100)
        );
        assert_eq!(
            URL_SAFE.encode([0xfb, 0xff, 0xbf].repeat(100)),
            "-_-_".repeat(100)
        );
    }

    #[test]
    fn every_length_encodes_and_decodes_as_the_rfc_says() {
        // Every length up to several of the widest vector blocks, then a few
        // that keep the vector loop going, with and without a tail.
        let larger = [1_023, 1_024, 1_025, 4_095, 4_096, 16_385];
        for (engine, plain) in ENGINES {
            for len in (0..=260).chain(larger) {
                let raw = noise(len as u64 + 1, len);
                let expected = plain.encode(&raw);

                let encoded = engine.encode(&raw);
                assert_eq!(encoded, expected, "{len}");
                assert_eq!(engine.encoded_len(len), Some(expected.len()), "{len}");
                assert_eq!(encoded.capacity(), expected.len(), "{len}");

                let mut text = String::from("before:");
                engine.encode_onto(&raw, &mut text);
                assert_eq!(text.strip_prefix("before:"), Some(expected.as_str()));

                assert_eq!(engine.decode(&expected).as_deref(), Ok(raw.as_slice()));
                let mut bytes = b"before:".to_vec();
                assert_eq!(engine.decode_onto(&expected, &mut bytes), Ok(()));
                assert_eq!(bytes.strip_prefix(b"before:"), Some(raw.as_slice()));
            }
            assert_eq!(engine.encoded_len(usize::MAX), None);
        }
    }

    #[test]
    fn pieces_of_three_bytes_join_into_one_encoding() {
        let raw = noise(7, 100_001);
        for (engine, plain) in ENGINES {
            for step in [3, 768, 24 * 1024, 48 * 1024] {
                let mut text = String::new();
                for piece in raw.chunks(step) {
                    engine.encode_onto(piece, &mut text);
                }
                assert_eq!(text, plain.encode(&raw), "{step}");

                // Pieces share the buffer's growth: it does not end at the
                // exact length after every one of them.
                let mut growths = 0;
                let mut text = String::new();
                for piece in raw.chunks(step) {
                    let before = text.capacity();
                    engine.encode_onto(piece, &mut text);
                    growths += usize::from(text.capacity() != before);
                }
                assert!(growths <= 20, "{step}: {growths}");
            }
        }
    }

    #[test]
    fn refused_text_leaves_the_buffer_as_it_was() {
        // The bad byte sits inside the vector loop.
        let mut text = "A".repeat(400).into_bytes();
        text[200] = b'!';
        for (engine, _) in ENGINES {
            assert_eq!(engine.decode(&text), Err(DecodeError));
            let mut bytes = b"before".to_vec();
            assert_eq!(engine.decode_onto(&text, &mut bytes), Err(DecodeError));
            assert_eq!(bytes, b"before");
        }
        // The other alphabet's characters are invalid bytes in this one.
        text[200] = b'-';
        assert_eq!(STANDARD.decode(&text), Err(DecodeError));
        text[200] = b'+';
        assert_eq!(URL_SAFE.decode(&text), Err(DecodeError));

        for refused in ["Zg", "Zg=", "Zh==", "Zg==\n", "Zm9v\nZm9v", "===="] {
            assert_eq!(STANDARD.decode(refused), Err(DecodeError), "{refused:?}");
        }
        for refused in ["Zg==", "Zg=", "Zh", "Z", "Zg\n"] {
            assert_eq!(
                STANDARD_NO_PAD.decode(refused),
                Err(DecodeError),
                "{refused:?}"
            );
        }
    }

    #[test]
    fn damaged_text_is_refused_unless_it_is_another_encoding() {
        let same = |engine: &Base64, plain: Plain, text: &[u8]| {
            let expected = plain.decode(text);
            assert_eq!(engine.decode(text).ok(), expected);
            expected.is_none()
        };
        // Both sides of every range an alphabet is made of, and the bytes that
        // whitespace, padding and text that is not ASCII would bring.
        let edges = b"\0\t\n\r +,-./09:=@AZ[^_`az{~\x7f\x80\xc3\xff";
        let mut refused = 0_usize;
        for (engine, plain) in ENGINES {
            // Every byte value in the vector loop and at the very end, and the
            // edge values at the block boundaries and in the rest of the tail.
            for len in [96, 97, 98] {
                let text = plain.encode(&noise(len as u64, len)).into_bytes();
                let all: Vec<u8> = (0..=u8::MAX).collect();
                let last = text.len() - 1;
                for at in [0, 1, 15, 16, 31, 32, 63, 64, text.len() / 2]
                    .into_iter()
                    .chain(text.len() - 5..text.len())
                {
                    let values = if at == 0 || at == 32 || at == last {
                        all.as_slice()
                    } else {
                        edges
                    };
                    for &value in values {
                        let mut damaged = text.clone();
                        damaged[at] = value;
                        refused += usize::from(same(engine, plain, &damaged));
                    }
                }
            }
            // Every truncation, and padding added or taken away.
            let text = plain.encode(&noise(3, 200)).into_bytes();
            for end in 0..text.len() {
                refused += usize::from(same(engine, plain, &text[..end]));
                for padding in ["=", "==", "===", "===="] {
                    let mut padded = text[..end].to_vec();
                    padded.extend_from_slice(padding.as_bytes());
                    refused += usize::from(same(engine, plain, &padded));
                }
            }
        }
        assert!(refused > 5_000, "{refused}");
    }
}
