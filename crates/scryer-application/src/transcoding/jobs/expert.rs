//! An Expert profile's own ffmpeg arguments, as a job plans and runs them.
//!
//! The arguments stand in for the modelled encoder settings of their side:
//! the video arguments name the encoder and everything it is given, the
//! audio arguments encode every audio track. Scryer still gives the input,
//! maps the streams, copies the subtitles and attachments, writes the
//! Matroska output and reads the progress. A side with no arguments is
//! copied.

use scryer_transcode_command as command;

use super::plan::PlannedEncoder;
use super::refusal;
use crate::transcode_profiles::TranscodeProfile;
use crate::{AppError, AppResult, RefusalFact};

/// An Expert profile's arguments, split into what ffmpeg is given. An empty
/// side is copied.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExpertArguments {
    pub video: Vec<String>,
    pub audio: Vec<String>,
}

impl ExpertArguments {
    /// Each side's text split as the profile splits it; `None` or blank
    /// copies that side.
    pub fn from_text(video: Option<&str>, audio: Option<&str>) -> AppResult<Self> {
        Ok(Self {
            video: split(video, command::expert::Side::Video)?,
            audio: split(audio, command::expert::Side::Audio)?,
        })
    }
}

/// The Expert arguments `profile` encodes with, or `None` for a profile
/// whose encodes are modelled.
pub fn profile_arguments(profile: &TranscodeProfile) -> AppResult<Option<ExpertArguments>> {
    profile
        .expert
        .as_ref()
        .map(|expert| {
            ExpertArguments::from_text(
                expert.video_arguments.as_deref(),
                expert.audio_arguments.as_deref(),
            )
        })
        .transpose()
}

fn split(text: Option<&str>, side: command::expert::Side) -> AppResult<Vec<String>> {
    let Some(text) = text.map(str::trim).filter(|text| !text.is_empty()) else {
        return Ok(Vec::new());
    };
    let arguments =
        command::expert::split(text).map_err(|refused| refused_arguments(&refused, side))?;
    Ok(arguments)
}

/// Checks one side's arguments as the pass builder will, so a job is
/// refused when it is planned rather than when its pass is built.
pub fn check(arguments: &[String], side: command::expert::Side) -> AppResult<()> {
    command::expert::check(arguments, side).map_err(|refused| refused_arguments(&refused, side))
}

/// The encoder the video arguments name, when it is one a pass runs: an AV1
/// or HEVC encoder Scryer knows how to route, feed and check.
pub fn video_encoder(arguments: &[String]) -> AppResult<PlannedEncoder> {
    let named = command::expert::video_encoder(arguments);
    named
        .and_then(PlannedEncoder::from_ffmpeg_name)
        .ok_or_else(|| {
            let mut facts = vec![RefusalFact::new(refusal::FIELD_FACT, VIDEO_FIELD)];
            if let Some(named) = named {
                facts.push(RefusalFact::new(refusal::ENCODER_FACT, named));
            }
            AppError::validation_refused_with_facts(
                refusal::EXPERT_ENCODER_UNKNOWN,
                "The video arguments do not name an AV1 or HEVC encoder a transcode runs.",
                facts,
            )
        })
}

/// The path of each side's text in the profile.
pub const VIDEO_FIELD: &str = "expert.videoArguments";
pub const AUDIO_FIELD: &str = "expert.audioArguments";

/// A refusal of the command crate's Expert guard as Scryer raises it: the
/// guard's own code is the reason, with the profile field, the argument at
/// fault and the spelling to use instead as facts beside it.
fn refused_arguments(refused: &command::Refusal, side: command::expert::Side) -> AppError {
    let field = match side {
        command::expert::Side::Video => VIDEO_FIELD,
        command::expert::Side::Audio => AUDIO_FIELD,
    };
    let mut facts = vec![RefusalFact::new(refusal::FIELD_FACT, field)];
    facts.extend(refused_facts(refused));
    AppError::validation_refused_with_facts(
        refused.code,
        format!("The Expert arguments cannot be used: {}", refused.detail),
        facts,
    )
}

fn refused_facts(refused: &command::Refusal) -> Vec<RefusalFact> {
    let mut facts = Vec::new();
    if let Some(argument) = &refused.argument {
        facts.push(RefusalFact::new(refusal::ARGUMENT_FACT, argument.as_str()));
    }
    if let Some(accepted) = refused.accepted {
        facts.push(RefusalFact::new(refusal::ACCEPTED_FACT, accepted));
    }
    facts
}

/// A refusal of the pass builder (the guard, or the translator) for a pass
/// built from Expert arguments: its code is the reason, with the argument
/// at fault and the spelling to use as facts.
pub fn refused(refused: &command::Refusal) -> AppError {
    AppError::validation_refused_with_facts(
        refused.code,
        format!("The pass cannot be built: {}", refused.detail),
        refused_facts(refused),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(text: &str) -> Vec<String> {
        command::expert::split(text).unwrap()
    }

    fn text_fact<'a>(error: &'a AppError, key: &str) -> Option<&'a str> {
        error
            .refusal_facts()
            .iter()
            .find(|fact| fact.key == key)
            .and_then(|fact| match &fact.value {
                crate::RefusalFactValue::Text(value) => Some(value.as_str()),
                crate::RefusalFactValue::List(_) => None,
            })
    }

    #[test]
    fn the_video_encoder_is_one_scryer_routes() {
        assert_eq!(
            video_encoder(&words("-c:v libx265 -crf 20")).unwrap(),
            PlannedEncoder::X265
        );
        assert_eq!(
            video_encoder(&words("-c:v hevc_nvenc")).unwrap(),
            PlannedEncoder::HevcNvenc
        );
        assert_eq!(
            video_encoder(&words("-c:v av1_qsv")).unwrap(),
            PlannedEncoder::Av1Qsv
        );
        for text in ["-c:v libx264"] {
            let error = video_encoder(&words(text)).unwrap_err();
            assert_eq!(
                error.validation_reason(),
                Some(refusal::EXPERT_ENCODER_UNKNOWN),
                "{text}"
            );
        }
    }

    #[test]
    fn arguments_the_pass_builder_refuses_are_refused_at_planning() {
        let error = check(&words("-c:v libx265 -ss 10"), command::expert::Side::Video).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(command::codes::EXPERT_OPTION)
        );
        assert_eq!(text_fact(&error, refusal::FIELD_FACT), Some(VIDEO_FIELD));
        assert_eq!(text_fact(&error, refusal::ARGUMENT_FACT), Some("-ss"));
        assert_eq!(text_fact(&error, refusal::ACCEPTED_FACT), None);
        let error = check(&words("-vcodec libx265"), command::expert::Side::Video).unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(command::codes::EXPERT_SPELLING)
        );
        assert_eq!(text_fact(&error, refusal::ARGUMENT_FACT), Some("-vcodec"));
        assert_eq!(text_fact(&error, refusal::ACCEPTED_FACT), Some("-c:v"));
        let error = ExpertArguments::from_text(None, Some("-c:a 'libopus")).unwrap_err();
        assert_eq!(error.validation_reason(), Some(command::codes::EXPERT_TEXT));
        assert_eq!(text_fact(&error, refusal::FIELD_FACT), Some(AUDIO_FIELD));
        assert_eq!(
            ExpertArguments::from_text(Some("  "), None).unwrap(),
            ExpertArguments::default()
        );
    }
}
