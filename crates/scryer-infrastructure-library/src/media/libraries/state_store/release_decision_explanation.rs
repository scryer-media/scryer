use std::fmt;
use std::sync::LazyLock;

use scryer_application::ReleaseDecisionExplanation;
use zstd::dict::DecoderDictionary;

const FORMAT_ZSTD_DICTIONARY_V1: u8 = 1;
const COMPRESSION_LEVEL: i32 = 3;
const MAX_EXPLANATION_BYTES: usize = 64 * 1024;
const DICTIONARY_V1: &[u8] = include_bytes!("release_decision_explanation_v1.dict");

#[derive(Debug)]
pub struct ReleaseDecisionExplanationCodecError(String);

impl fmt::Display for ReleaseDecisionExplanationCodecError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

pub fn encode_release_decision_explanation(
    explanation_json: Option<&str>,
) -> Result<Option<Vec<u8>>, ReleaseDecisionExplanationCodecError> {
    ReleaseDecisionExplanationEncoder::new().encode(explanation_json)
}

/// Encodes a run of explanations through one zstd context, so the dictionary
/// is loaded and digested once for the run instead of once per explanation.
/// Each explanation encodes to exactly the bytes
/// [`encode_release_decision_explanation`] produces for it alone.
#[derive(Default)]
pub struct ReleaseDecisionExplanationEncoder {
    compressor: Option<zstd::bulk::Compressor<'static>>,
}

impl ReleaseDecisionExplanationEncoder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Encodes explanation text: read as an explanation, then written from
    /// that, so the stored text is always what the typed form writes. Text
    /// that is not an explanation of either shape is refused.
    pub fn encode(
        &mut self,
        explanation_json: Option<&str>,
    ) -> Result<Option<Vec<u8>>, ReleaseDecisionExplanationCodecError> {
        let Some(explanation_json) = explanation_json else {
            return Ok(None);
        };
        if explanation_json.len() > MAX_EXPLANATION_BYTES {
            return Err(oversized(explanation_json.len()));
        }
        let explanation: ReleaseDecisionExplanation =
            scryer_codec::json::from_str(explanation_json).map_err(|error| {
                codec_error(format!("explanation is not a release explanation: {error}"))
            })?;
        self.encode_explanation(Some(&explanation))
    }

    /// Encodes a decision's explanation as the text it writes.
    pub fn encode_explanation(
        &mut self,
        explanation: Option<&ReleaseDecisionExplanation>,
    ) -> Result<Option<Vec<u8>>, ReleaseDecisionExplanationCodecError> {
        let Some(explanation) = explanation else {
            return Ok(None);
        };
        let text = scryer_codec::json::to_vec(explanation)
            .map_err(|error| codec_error(format!("failed to write explanation JSON: {error}")))?;
        self.compress_canonical(&text).map(Some)
    }

    fn compress_canonical(
        &mut self,
        canonical: &[u8],
    ) -> Result<Vec<u8>, ReleaseDecisionExplanationCodecError> {
        if canonical.len() > MAX_EXPLANATION_BYTES {
            return Err(oversized(canonical.len()));
        }
        let compressor = match &mut self.compressor {
            Some(compressor) => compressor,
            None => self.compressor.insert(
                zstd::bulk::Compressor::with_dictionary(COMPRESSION_LEVEL, DICTIONARY_V1).map_err(
                    |error| codec_error(format!("failed to initialize zstd compressor: {error}")),
                )?,
            ),
        };
        let compressed = match compressor.compress(canonical) {
            Ok(compressed) => compressed,
            Err(error) => {
                // Start the next explanation from a fresh context rather than
                // trust one that just failed.
                self.compressor = None;
                return Err(codec_error(format!(
                    "failed to compress explanation JSON: {error}"
                )));
            }
        };
        let mut encoded = Vec::with_capacity(1 + compressed.len());
        encoded.push(FORMAT_ZSTD_DICTIONARY_V1);
        encoded.extend_from_slice(&compressed);
        Ok(encoded)
    }
}

fn oversized(len: usize) -> ReleaseDecisionExplanationCodecError {
    codec_error(format!(
        "explanation expands to {len} bytes, exceeding the {MAX_EXPLANATION_BYTES}-byte limit"
    ))
}

/// A stored explanation as the text its typed form writes.
pub fn decode_release_decision_explanation(
    encoded: Option<&[u8]>,
) -> Result<Option<String>, ReleaseDecisionExplanationCodecError> {
    decode_release_decision_explanation_record(encoded)?
        .map(|explanation| {
            scryer_codec::json::to_string(&explanation)
                .map_err(|error| codec_error(format!("failed to write explanation JSON: {error}")))
        })
        .transpose()
}

/// Decodes a stored explanation into the form a release decision carries.
/// The decompressed text is bounded by the storage limit before it is read.
/// Text that is not an explanation of either shape is refused.
pub(crate) fn decode_release_decision_explanation_record(
    encoded: Option<&[u8]>,
) -> Result<Option<ReleaseDecisionExplanation>, ReleaseDecisionExplanationCodecError> {
    let Some(decoded) = decompress_explanation(encoded)? else {
        return Ok(None);
    };
    scryer_codec::json::from_slice(&decoded)
        .map(Some)
        .map_err(|error| {
            codec_error(format!(
                "decompressed explanation is not a release explanation: {error}"
            ))
        })
}

// Digested once per process, as the domain-event payload decoder's is.
static DECODER_DICTIONARY_V1: LazyLock<Result<DecoderDictionary<'static>, String>> =
    LazyLock::new(|| DecoderDictionary::try_copy(DICTIONARY_V1).map_err(|error| error.to_string()));

fn decompress_explanation(
    encoded: Option<&[u8]>,
) -> Result<Option<Vec<u8>>, ReleaseDecisionExplanationCodecError> {
    let Some(encoded) = encoded else {
        return Ok(None);
    };
    let Some((&format, compressed)) = encoded.split_first() else {
        return Err(codec_error("explanation payload is empty"));
    };
    if format != FORMAT_ZSTD_DICTIONARY_V1 {
        return Err(codec_error(format!(
            "unsupported explanation storage format {format}"
        )));
    }

    let dictionary = (*DECODER_DICTIONARY_V1)
        .as_ref()
        .map_err(|error| codec_error(format!("failed to initialize zstd decompressor: {error}")))?;
    let mut decompressor = zstd::bulk::Decompressor::with_prepared_dictionary(dictionary)
        .map_err(|error| codec_error(format!("failed to initialize zstd decompressor: {error}")))?;
    let decoded = decompressor
        .decompress(compressed, MAX_EXPLANATION_BYTES + 1)
        .map_err(|error| codec_error(format!("failed to decompress explanation JSON: {error}")))?;
    if decoded.len() > MAX_EXPLANATION_BYTES {
        return Err(codec_error(format!(
            "explanation expands beyond the {MAX_EXPLANATION_BYTES}-byte limit"
        )));
    }
    Ok(Some(decoded))
}

fn codec_error(message: impl Into<String>) -> ReleaseDecisionExplanationCodecError {
    ReleaseDecisionExplanationCodecError(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    mod dictionary_training {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/support/release_decision_dictionary_training.rs"
        ));
    }

    const EXPECTED_DICTIONARY_BLAKE3: &str =
        "3c837a8f2ff701b4ba29266fd4a3f2e7e0648f4265def397cd253fd44a0af084";

    fn representative_explanation() -> String {
        serde_json::to_string(&json!({
            "candidate": {
                "source": "synthetic-indexer-2-Torznab",
                "source_kind": "torrent",
                "guid": "synthetic-guid-held-out",
                "download_url_present": true,
                "link_present": true,
                "external_id_conflicts": null,
            },
            "auto_decision": {
                "eligible": false,
                "code": "episode_mismatch",
                "summary": "Synthetic episode mismatch decision",
            },
            "quality_profile_decision": {
                "allowed": true,
                "block_codes": [],
                "release_score": 1150,
                "preference_score": 75,
                "scoring_log": [
                    {"code": "quality_tier", "delta": 1000},
                    {"code": "preferred_protocol", "delta": 50},
                    {"code": "release_group", "delta": 25},
                    {"code": "revision", "delta": 75},
                ],
            },
            "parsed": {
                "raw_title": "Synthetic.Show.S04E11.WEBDL-1080p.x265-PARITY",
                "normalized_title": "synthetic show",
                "normalized_title_variants": ["synthetic show", "synthetic show alternate"],
                "year": null,
                "quality": "WEBDL-1080p",
                "source": "Web",
                "release_group": "PARITY",
                "disposition": "Parsed",
                "parse_family": "Episode",
                "parse_confidence": 0.97,
                "is_ambiguous": false,
                "parse_hints": ["synthetic exact identity"],
            },
        }))
        .expect("representative explanation should serialize")
    }

    #[test]
    fn dictionary_identity_is_pinned() {
        assert_eq!(DICTIONARY_V1.len(), 8 * 1024);
        assert_eq!(
            blake3::hash(DICTIONARY_V1).to_hex().as_str(),
            EXPECTED_DICTIONARY_BLAKE3
        );
    }

    #[test]
    fn dictionary_regenerates_exactly_and_improves_held_out_compression() {
        let trained = dictionary_training::train_dictionary().unwrap();
        assert_eq!(trained.bytes, DICTIONARY_V1);
        assert_eq!(trained.training_samples, 807);
        assert_eq!(trained.held_out.len(), 74);
        let (raw, plain, dictionary) =
            dictionary_training::held_out_compression_totals(&trained.bytes, &trained.held_out)
                .unwrap();
        assert!(raw > 0);
        assert!(
            dictionary < plain,
            "dictionary compression should beat plain level-3 zstd across held-out samples ({dictionary} >= {plain})"
        );
    }

    #[test]
    fn explanation_round_trips_and_meets_compression_target() {
        let explanation = representative_explanation();
        let encoded = encode_release_decision_explanation(Some(&explanation))
            .expect("explanation should encode")
            .expect("explanation should be present");
        let decoded = decode_release_decision_explanation(Some(&encoded))
            .expect("explanation should decode")
            .expect("explanation should be present");

        assert_eq!(decoded, explanation);
        let without_dictionary = zstd::bulk::compress(explanation.as_bytes(), COMPRESSION_LEVEL)
            .expect("dictionary-free compression should succeed");
        assert!(
            encoded.len() - 1 < without_dictionary.len(),
            "dictionary compression should beat plain level-3 zstd ({} >= {})",
            encoded.len() - 1,
            without_dictionary.len()
        );
    }

    fn compress_raw(bytes: &[u8]) -> Vec<u8> {
        let mut compressor =
            zstd::bulk::Compressor::with_dictionary(COMPRESSION_LEVEL, DICTIONARY_V1)
                .expect("compressor should initialize");
        let mut encoded = vec![FORMAT_ZSTD_DICTIONARY_V1];
        encoded.extend(compressor.compress(bytes).expect("bytes should compress"));
        encoded
    }

    /// Explanations as 0.24.0 stored them: the compact text of the
    /// explanation document, compressed with the version 1 dictionary.
    const STORED_0_24_0: &[&str] = &[
        concat!(
            r#"{"candidate":{"source":"synthetic-indexer","source_kind":"torrent_file","guid":"synthetic-guid-1","download_url_present":true,"link_present":false,"external_id_conflicts":[{"kind":"tvdb","expected":"101","actual":"202"}]},"#,
            r#""auto_decision":{"eligible":false,"code":"upgrade_rejected","summary":"upgrade policy rejected this release","decided_by":"quality_tier"},"#,
            r#""quality_profile_decision":{"allowed":true,"block_codes":[],"release_score":1150,"preference_score":75,"scoring_log":[{"code":"quality_tier","delta":1000,"kind":"score_contribution"},{"code":"synthetic_rule","delta":-25,"kind":"mandatory_rejection"}]},"#,
            r#""parsed":{"raw_title":"Synthetic.Show.S02E07.1080p.WEB-DL.DDP5.1.H.264-SYNTH","normalized_title":"synthetic show","normalized_title_variants":["synthetic show"],"year":2026,"quality":"1080p","source":"WebDl","release_group":"SYNTH","disposition":"Parsed","parse_family":"StandardEpisode","parse_confidence":0.8999999761581421,"is_ambiguous":false,"parse_hints":[]}}"#
        ),
        concat!(
            r#"{"candidate":{"source":"synthetic-indexer","source_kind":null,"guid":null,"download_url_present":false,"link_present":false,"external_id_conflicts":null},"#,
            r#""auto_decision":{"eligible":null,"code":null,"summary":null,"decided_by":null},"#,
            r#""quality_profile_decision":{"allowed":null,"block_codes":null,"release_score":null,"preference_score":null,"scoring_log":[]},"#,
            r#""parsed":null}"#
        ),
        concat!(
            r#"{"candidate":{"source":"external","source_kind":"nzb_url","guid":null,"download_url_present":true,"link_present":false,"external_id_conflicts":null},"#,
            r#""auto_decision":{"eligible":false,"code":"pending_delay","summary":"held","decided_by":null},"#,
            r#""quality_profile_decision":{"allowed":true,"block_codes":[],"release_score":10,"preference_score":10,"scoring_log":[]},"#,
            r#""parsed":{"raw_title":"x","normalized_title":"x","normalized_title_variants":[],"year":null,"quality":null,"source":null,"release_group":null,"disposition":"Ambiguous","parse_family":"Unknown","parse_confidence":1.0,"is_ambiguous":true,"parse_hints":["h"]},"#,
            r#""external_announcement":{"flags":[],"tvdb_id":null,"tmdb_id":"7","imdb_id":null}}"#
        ),
        r#"[{"code":"quality_tier","delta":1000,"kind":"score_contribution"},{"code":"older","delta":-5}]"#,
    ];

    #[test]
    fn stored_0_24_0_explanations_read_back_identically() {
        let mut encoder = ReleaseDecisionExplanationEncoder::new();
        for stored in STORED_0_24_0 {
            let encoded = compress_raw(stored.as_bytes());
            let record = decode_release_decision_explanation_record(Some(&encoded))
                .expect("a stored explanation decodes")
                .expect("it is present");
            assert_eq!(scryer_codec::json::to_string(&record).unwrap(), *stored);
            assert_eq!(
                decode_release_decision_explanation(Some(&encoded))
                    .unwrap()
                    .as_deref(),
                Some(*stored)
            );
            // Writing it again stores the same bytes.
            assert_eq!(
                encoder.encode_explanation(Some(&record)).unwrap(),
                Some(encoded.clone())
            );
            assert_eq!(encoder.encode(Some(stored)).unwrap(), Some(encoded));
        }
    }

    #[test]
    fn a_shared_context_encodes_as_a_fresh_one() {
        let mut shared = ReleaseDecisionExplanationEncoder::new();
        for _ in 0..3 {
            for stored in STORED_0_24_0 {
                assert_eq!(
                    shared.encode(Some(stored)).unwrap(),
                    encode_release_decision_explanation(Some(stored)).unwrap()
                );
            }
        }
    }

    #[test]
    fn text_that_is_not_an_explanation_is_refused() {
        for text in [
            "not-json",
            "",
            "1",
            "null",
            r#""bare string""#,
            r#"{"auto_decision":{"decided_by":7}}"#,
            "[1,2]",
        ] {
            assert!(
                encode_release_decision_explanation(Some(text)).is_err(),
                "{text}"
            );
            assert!(
                decode_release_decision_explanation(Some(&compress_raw(text.as_bytes()))).is_err(),
                "{text}"
            );
        }
    }

    #[test]
    fn null_explanation_round_trips() {
        assert_eq!(encode_release_decision_explanation(None).unwrap(), None);
        assert_eq!(decode_release_decision_explanation(None).unwrap(), None);
        assert_eq!(
            ReleaseDecisionExplanationEncoder::new()
                .encode_explanation(None)
                .unwrap(),
            None
        );
    }

    #[test]
    fn oversized_explanations_are_refused_both_ways() {
        let hints = vec!["x".repeat(1024); 64];
        let oversized = format!(
            r#"{{"parsed":{{"parse_hints":{}}}}}"#,
            scryer_codec::json::to_string(&hints).unwrap()
        );
        assert!(oversized.len() > MAX_EXPLANATION_BYTES);
        assert!(encode_release_decision_explanation(Some(&oversized)).is_err());
        let explanation: ReleaseDecisionExplanation =
            scryer_codec::json::from_str(&oversized).unwrap();
        assert!(
            ReleaseDecisionExplanationEncoder::new()
                .encode_explanation(Some(&explanation))
                .is_err()
        );
        assert!(
            decode_release_decision_explanation(Some(&compress_raw(oversized.as_bytes()))).is_err()
        );
    }

    #[test]
    fn unknown_empty_and_corrupt_payloads_are_rejected() {
        assert!(decode_release_decision_explanation(Some(&[])).is_err());
        assert!(decode_release_decision_explanation(Some(&[2, 0])).is_err());
        assert!(decode_release_decision_explanation(Some(&[1, 0, 1, 2, 3])).is_err());
    }
}
