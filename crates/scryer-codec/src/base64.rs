//! Base64 for payloads: one engine per alphabet and padding rule, running on
//! the vector instructions the machine has.
//!
//! An engine looks for AVX2 on x86_64 and NEON on aarch64 the first time it is
//! used, and does the same work in scalar code when the machine has neither.
//! What it writes, what it accepts and the error it returns are the same
//! either way.
//!
//! Its table lookups are not constant-time. Keys, tokens, password hashes and
//! sign-in challenges do not go through here.

use std::sync::LazyLock;

use ::base64::Engine as _;
use ::base64::engine::Config as _;
use ::base64::engine::general_purpose::{GeneralPurposeConfig, NO_PAD, PAD};

pub use ::base64::DecodeError;

// Chosen by architecture alone. Building without the crate's vector engine is
// an error on these targets, not a quiet switch to the slow one.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
type Engine = ::base64::engine::Simd;
#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
type Engine = ::base64::engine::GeneralPurpose;

/// `+` and `/`, padded. Decoding requires the padding.
pub static STANDARD: Base64 = Base64(LazyLock::new(|| standard(PAD)));
/// `+` and `/`, without padding. Decoding refuses padding.
pub static STANDARD_NO_PAD: Base64 = Base64(LazyLock::new(|| standard(NO_PAD)));
/// `-` and `_`, padded. Decoding requires the padding.
pub static URL_SAFE: Base64 = Base64(LazyLock::new(|| url_safe(PAD)));
/// `-` and `_`, without padding. Decoding refuses padding.
pub static URL_SAFE_NO_PAD: Base64 = Base64(LazyLock::new(|| url_safe(NO_PAD)));

/// One alphabet and padding rule.
#[derive(Debug)]
pub struct Base64(LazyLock<Engine>);

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn standard(config: GeneralPurposeConfig) -> Engine {
    Engine::standard(config)
}

#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn url_safe(config: GeneralPurposeConfig) -> Engine {
    Engine::url_safe(config)
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn standard(config: GeneralPurposeConfig) -> Engine {
    Engine::new(&::base64::alphabet::STANDARD, config)
}

#[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
fn url_safe(config: GeneralPurposeConfig) -> Engine {
    Engine::new(&::base64::alphabet::URL_SAFE, config)
}

impl Base64 {
    /// The characters `bytes` raw bytes encode to, or none past what a length
    /// can hold.
    pub fn encoded_len(&self, bytes: usize) -> Option<usize> {
        ::base64::encoded_len(bytes, self.0.config().encode_padding())
    }

    /// Encode into one string of exactly the encoded length.
    pub fn encode(&self, bytes: impl AsRef<[u8]>) -> String {
        self.0.encode(bytes)
    }

    /// Encode onto the end of `text`. A payload can be encoded in pieces when
    /// every piece but the last is a multiple of three bytes long.
    pub fn encode_onto(&self, bytes: impl AsRef<[u8]>, text: &mut String) {
        self.0.encode_string(bytes, text);
    }

    /// Decode into one buffer sized from the length of `text`.
    pub fn decode(&self, text: impl AsRef<[u8]>) -> Result<Vec<u8>, DecodeError> {
        self.0.decode(text)
    }

    /// Decode onto the end of `bytes`. After an error, what was added to
    /// `bytes` is unspecified.
    pub fn decode_onto(
        &self,
        text: impl AsRef<[u8]>,
        bytes: &mut Vec<u8>,
    ) -> Result<(), DecodeError> {
        self.0.decode_vec(text, bytes)
    }
}

#[cfg(test)]
mod tests {
    use std::hint::black_box;
    use std::time::Instant;

    use ::base64::engine::GeneralPurpose;
    use ::base64::engine::general_purpose as scalar;

    use super::*;

    const ENGINES: [(&Base64, &GeneralPurpose); 4] = [
        (&STANDARD, &scalar::STANDARD),
        (&STANDARD_NO_PAD, &scalar::STANDARD_NO_PAD),
        (&URL_SAFE, &scalar::URL_SAFE),
        (&URL_SAFE_NO_PAD, &scalar::URL_SAFE_NO_PAD),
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
    fn every_length_encodes_and_decodes_as_the_scalar_engine_does() {
        let larger = [4_095, 4_096, 65_537, 1_000_001, 3 * 1024 * 1024];
        for (engine, scalar) in ENGINES {
            for len in (0..=1024).chain(larger) {
                let raw = noise(len as u64 + 1, len);
                let expected = scalar.encode(&raw);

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
        }
    }

    #[test]
    fn pieces_of_three_bytes_join_into_one_encoding() {
        let raw = noise(7, 100_001);
        for (engine, scalar) in ENGINES {
            for step in [3, 768, 24 * 1024, 48 * 1024] {
                let mut text = String::new();
                for piece in raw.chunks(step) {
                    engine.encode_onto(piece, &mut text);
                }
                assert_eq!(text, scalar.encode(&raw), "{step}");
            }
        }
    }

    #[test]
    fn refusals_name_the_same_cause_and_place() {
        // The bad byte sits inside the vector loop.
        let mut text = "A".repeat(400).into_bytes();
        text[200] = b'!';
        for (engine, _) in ENGINES {
            assert_eq!(
                engine.decode(&text),
                Err(DecodeError::InvalidByte(200, b'!'))
            );
        }
        // The other alphabet's characters are invalid bytes in this one.
        text[200] = b'-';
        assert_eq!(
            STANDARD.decode(&text),
            Err(DecodeError::InvalidByte(200, b'-'))
        );
        text[200] = b'+';
        assert_eq!(
            URL_SAFE.decode(&text),
            Err(DecodeError::InvalidByte(200, b'+'))
        );

        assert_eq!(STANDARD.decode("Zg"), Err(DecodeError::InvalidPadding));
        assert_eq!(
            STANDARD_NO_PAD.decode("Zg=="),
            Err(DecodeError::InvalidPadding)
        );
        assert!(matches!(
            STANDARD.decode("Zh=="),
            Err(DecodeError::InvalidLastSymbol { .. })
        ));
        assert!(matches!(
            STANDARD.decode("A".repeat(401)),
            Err(DecodeError::InvalidLength(_))
        ));
    }

    #[test]
    fn damaged_text_is_refused_exactly_as_the_scalar_engine_refuses_it() {
        let same = |engine: &Base64, scalar: &GeneralPurpose, text: &[u8]| {
            let expected = scalar.decode(text);
            assert_eq!(engine.decode(text), expected);
            expected.is_err()
        };
        let mut refused = 0_usize;
        for (engine, scalar) in ENGINES {
            // Every byte value, at the edges of the vector blocks and between.
            for len in [96, 97, 98, 300] {
                let text = scalar.encode(noise(len as u64, len)).into_bytes();
                for at in [0, 1, 15, 16, 31, 32, 63, 64, text.len() / 2]
                    .into_iter()
                    .chain(text.len() - 5..text.len())
                {
                    for value in 0..=u8::MAX {
                        let mut damaged = text.clone();
                        damaged[at] = value;
                        refused += usize::from(same(engine, scalar, &damaged));
                    }
                }
            }
            // Every truncation, and padding added or taken away.
            let text = scalar.encode(noise(3, 200)).into_bytes();
            for end in 0..text.len() {
                refused += usize::from(same(engine, scalar, &text[..end]));
                for padding in ["=", "==", "===", "===="] {
                    let mut padded = text[..end].to_vec();
                    padded.extend_from_slice(padding.as_bytes());
                    refused += usize::from(same(engine, scalar, &padded));
                }
            }
        }
        assert!(refused > 10_000, "{refused}");
    }

    /// Time per call for a 10 MB and a 40 MB payload. Reports only.
    #[test]
    #[ignore = "measurement, run by hand"]
    fn report_scalar_and_vector_time() {
        fn best_of_five<T>(mut run: impl FnMut() -> T) -> f64 {
            (0..5)
                .map(|_| {
                    let started = Instant::now();
                    black_box(run());
                    started.elapsed().as_secs_f64() * 1_000.0
                })
                .fold(f64::INFINITY, f64::min)
        }

        // The end of the engine's description names the instruction set in use.
        let engine = format!("{:?}", *STANDARD.0);
        println!("{}", engine.rsplit("config:").next().unwrap_or(&engine));
        for megabytes in [10, 40] {
            let raw = noise(11, megabytes * 1_000_000);
            let text = scalar::STANDARD.encode(&raw);
            let in_pieces = |encode: &dyn Fn(&[u8], &mut String)| {
                let mut step = String::new();
                for piece in raw.chunks(24 * 1024) {
                    step.clear();
                    encode(piece, &mut step);
                    black_box(&step);
                }
            };
            println!(
                "{megabytes} MB encode: scalar {:.2} ms, vector {:.2} ms",
                best_of_five(|| scalar::STANDARD.encode(&raw)),
                best_of_five(|| STANDARD.encode(&raw)),
            );
            println!(
                "{megabytes} MB encode in 24 KiB steps: scalar {:.2} ms, vector {:.2} ms",
                best_of_five(|| in_pieces(
                    &|piece, step| scalar::STANDARD.encode_string(piece, step)
                )),
                best_of_five(|| in_pieces(&|piece, step| STANDARD.encode_onto(piece, step))),
            );
            println!(
                "{megabytes} MB decode: scalar {:.2} ms, vector {:.2} ms",
                best_of_five(|| scalar::STANDARD.decode(&text)),
                best_of_five(|| STANDARD.decode(&text)),
            );
        }
    }
}
