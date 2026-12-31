//! Stable names for what a transcode's output will not carry from its
//! source, or carries only in part.
//!
//! A notice does not stop the job. It is kept with the plan, so the job and
//! its Activity run can say what the output loses in the client's own
//! language. A name states the condition, never the wording, and is API once
//! released.

use serde::{Deserialize, Serialize};

use crate::reason_codes::StoredReason;

crate::reason_codes! {
    /// What a plan's output will not carry from the source.
    pub enum PlanNoticeCode {
        /// The source video carries HDR10+ dynamic metadata, which the encode does
        /// not carry; the output keeps HDR10's static metadata only.
        LosesHdr10Plus => "TRANSCODE_PLAN_LOSES_HDR10_PLUS",
        /// The source video carries closed captions inside its picture (CEA-608 or
        /// CEA-708), which the encode does not carry; `captionStandards` lists them.
        LosesEmbeddedCaptions => "TRANSCODE_PLAN_LOSES_EMBEDDED_CAPTIONS",
        /// The source's cover pictures are not carried into the output, whatever
        /// their picture type: the run's executor is not on Scryer's ffmpeg build,
        /// one of the pictures is a type that build does not write as an
        /// attachment, or the pass has no side stream to carry them in. `stream`
        /// names the source stream when the analysis gives the cover as one.
        CoverNotCarried => "TRANSCODE_PLAN_COVER_NOT_CARRIED",
        /// The analysis could not tell whether every picture of the source video
        /// is progressive, and the encode goes ahead; it would keep any combing.
        /// `stream` names the video. When the analysis read pictures, `pictures`,
        /// `progressivePictures` and `interlacedPictures` count them; the rest were
        /// left open by the bitstream.
        ScanUndecided => "TRANSCODE_PLAN_SCAN_UNDECIDED",
        /// The source video is HDR but leaves part of its colour description out;
        /// the encode writes only what the source states. `missingColour` lists
        /// the parts.
        HdrColourIncomplete => "TRANSCODE_PLAN_HDR_COLOUR_INCOMPLETE",
        /// The source video is HDR and the run's encoder is given no mastering
        /// display or light-level metadata; `encoder` names it.
        HdrMasteringNotWritten => "TRANSCODE_PLAN_HDR_MASTERING_NOT_WRITTEN",
        /// The source video's chroma is not 4:2:0 (4:2:2 or 4:4:4, for
        /// example); the encode is 4:2:0, so it plays everywhere, and keeps less
        /// colour detail. `chromaSubsampling` gives the source's, as `4:2:2`.
        ChromaSubsampledTo420 => "TRANSCODE_PLAN_CHROMA_SUBSAMPLED_TO_420",
        /// A lossy track with object-based audio (E-AC-3 with Dolby Atmos, for
        /// example) is copied, not converted to Opus with the other tracks: Opus
        /// would keep the channel bed and drop the objects. `stream` names the
        /// source stream and `objectAudio` the format, as `dolby_atmos`.
        ObjectAudioCopied => "TRANSCODE_PLAN_OBJECT_AUDIO_COPIED",
    }
}

/// The most values a list fact holds.
pub const MAX_LISTED: usize = 8;

/// Parts of a colour description, as `missingColour` names them.
pub const COLOUR_PRIMARIES: &str = "primaries";
pub const COLOUR_TRANSFER: &str = "transfer";
pub const COLOUR_MATRIX: &str = "matrix";

/// The caption standards found in the picture, such as `CEA-608`.
pub const CAPTION_STANDARDS_FACT: &str = "captionStandards";

/// The source stream a notice is about, by its index.
pub const STREAM_FACT: &str = "stream";

/// How many of the source video's pictures the analysis read.
pub const PICTURES_FACT: &str = "pictures";
/// How many of the pictures read were progressive.
pub const PROGRESSIVE_PICTURES_FACT: &str = "progressivePictures";
/// How many of the pictures read were interlaced.
pub const INTERLACED_PICTURES_FACT: &str = "interlacedPictures";
/// The parts of the colour description the source leaves out.
pub const MISSING_COLOUR_FACT: &str = "missingColour";
/// The run's encoder, by its ffmpeg name.
pub const ENCODER_FACT: &str = "encoder";

/// The source's chroma subsampling, as `4:2:2`.
pub const CHROMA_SUBSAMPLING_FACT: &str = "chromaSubsampling";

/// The object-based audio format a track carries: `dolby_atmos` or
/// `dts_x`.
pub const OBJECT_AUDIO_FACT: &str = "objectAudio";

/// Every fact key a notice publishes.
pub const ALL_FACTS: &[&str] = &[
    CAPTION_STANDARDS_FACT,
    STREAM_FACT,
    PICTURES_FACT,
    PROGRESSIVE_PICTURES_FACT,
    INTERLACED_PICTURES_FACT,
    MISSING_COLOUR_FACT,
    ENCODER_FACT,
    CHROMA_SUBSAMPLING_FACT,
    OBJECT_AUDIO_FACT,
];

/// One fact behind a notice: a single value or a list.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanNoticeFact {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub values: Vec<String>,
}

/// Something the output will not carry from the source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanNotice {
    /// One of this module's codes.
    pub code: StoredReason<PlanNoticeCode>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub facts: Vec<PlanNoticeFact>,
}

impl PlanNotice {
    pub fn new(code: PlanNoticeCode) -> Self {
        Self {
            code: code.into(),
            facts: Vec::new(),
        }
    }

    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.facts.push(PlanNoticeFact {
            key: key.to_string(),
            value: Some(value.into()),
            values: Vec::new(),
        });
        self
    }

    pub fn with_list(mut self, key: &str, values: Vec<String>) -> Self {
        self.facts.push(PlanNoticeFact {
            key: key.to_string(),
            value: None,
            values,
        });
        self
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn notices_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for code in PlanNoticeCode::CODES {
            assert!(code.starts_with("TRANSCODE_PLAN_"), "{code}");
            assert!(
                code.bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit() || byte == b'_'),
                "{code}"
            );
            assert!(unique.insert(code), "{code} is listed twice");
        }
        let facts = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(facts.len(), ALL_FACTS.len());
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
        }
    }
}
