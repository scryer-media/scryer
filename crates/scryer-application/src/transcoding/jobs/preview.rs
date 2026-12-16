//! The ffmpeg command an Expert profile's arguments run in, as the profile
//! editor shows it.
//!
//! The command is built by the same planner, pass builder and translator a
//! real job uses, for a representative source: an HEVC video, one audio
//! track and one subtitle track, an hour long. Each piece is marked as the
//! pass's own (`fixed`) or the operator's; the source and the video output
//! are shown as `{input}` and `{output}`.

use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind};
use scryer_transcode_command as command;

use super::expert::ExpertArguments;
use crate::transcode_profiles::{
    TranscodeEncoder, TranscodeLevel, TranscodeProfile, TranscodeProfileKind,
};
use crate::{AppResult, AppUseCase, User};

/// What the preview shows in place of the source.
pub const INPUT_PLACEHOLDER: &str = "{input}";
/// What the preview shows in place of the video's output.
pub const OUTPUT_PLACEHOLDER: &str = "{output}";

/// One piece of the previewed command. The pieces, joined as they are,
/// make the command line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandSegment {
    pub text: String,
    /// The pass's own text, which the operator's arguments cannot change.
    pub fixed: bool,
}

/// The command `expert` runs in. Arguments the guard refuses are refused
/// as a job would refuse them.
pub fn command_preview(expert: ExpertArguments) -> AppResult<Vec<CommandSegment>> {
    let plan = super::plan::compose_expert(&preview_profile(), expert, &preview_source())?;
    let encoder = plan.video.as_ref().and_then(|video| video.pinned_encoder);
    let pass = super::plan::resolve(&plan, encoder);
    let spec = super::pass_spec::pass_spec(&pass);
    let dialect = command::Dialect::for_build(Some(command::FFMPEG_FLOOR), command::Os::Linux)
        .map_err(|refused| super::expert::refused(&refused))?;
    let devices = std::collections::HashMap::new();
    let built = command::translate(
        &spec,
        &dialect,
        &command::PassContext {
            input: command::Input::File(INPUT_PLACEHOLDER),
            devices: &devices,
            filters: command::Filters::Unknown,
            decoders: Default::default(),
            encoders: Default::default(),
            fork: None,
        },
    )
    .map_err(|refused| super::expert::refused(&refused))?;
    Ok(segments(&built))
}

impl AppUseCase {
    /// The ffmpeg command an Expert profile's arguments run in.
    pub async fn transcode_command_preview(
        &self,
        actor: &User,
        video_arguments: Option<&str>,
        audio_arguments: Option<&str>,
    ) -> AppResult<Vec<CommandSegment>> {
        self.ensure_may_write_expert_arguments(actor).await?;
        command_preview(ExpertArguments::from_text(
            video_arguments,
            audio_arguments,
        )?)
    }
}

/// `command`'s shown arguments as pieces, each argument quoted as a POSIX
/// shell reads it and split where the operator's text begins and ends.
pub fn segments(command: &command::Command) -> Vec<CommandSegment> {
    let mut out: Vec<CommandSegment> = Vec::new();
    let mut push = |text: &str, fixed: bool| {
        if text.is_empty() {
            return;
        }
        match out.last_mut() {
            Some(last) if last.fixed == fixed => last.text.push_str(text),
            _ => out.push(CommandSegment {
                text: text.to_string(),
                fixed,
            }),
        }
    };
    push("ffmpeg", true);
    for (index, shown) in command.shown.iter().enumerate() {
        let argument = match shown.as_str() {
            command::SHOWN_SOURCE => INPUT_PLACEHOLDER,
            command::SEGMENT_PATTERN => OUTPUT_PLACEHOLDER,
            other => other,
        };
        let written = command.written.get(index).cloned().unwrap_or_default();
        let pieces: Vec<(&str, bool)> = match written {
            command::Written::None => vec![(argument, true)],
            command::Written::Whole => vec![(argument, false)],
            command::Written::Within(range)
                if range.end <= argument.len()
                    && argument.is_char_boundary(range.start)
                    && argument.is_char_boundary(range.end) =>
            {
                vec![
                    (&argument[..range.start], true),
                    (&argument[range.clone()], false),
                    (&argument[range.end..], true),
                ]
            }
            command::Written::Within(_) => vec![(argument, false)],
        };
        let placeholder = argument == INPUT_PLACEHOLDER || argument == OUTPUT_PLACEHOLDER;
        let quoted = !placeholder && needs_quotes(argument);
        let first_fixed = pieces
            .iter()
            .find(|(text, _)| !text.is_empty())
            .is_none_or(|(_, fixed)| *fixed);
        let last_fixed = pieces
            .iter()
            .rev()
            .find(|(text, _)| !text.is_empty())
            .is_none_or(|(_, fixed)| *fixed);
        push(" ", first_fixed);
        if quoted {
            push("'", first_fixed);
        }
        for (text, fixed) in pieces {
            if quoted {
                push(&text.replace('\'', r"'\''"), fixed);
            } else {
                push(text, fixed);
            }
        }
        if quoted {
            push("'", last_fixed);
        }
    }
    out
}

/// Whether a POSIX shell would read `argument` as anything but itself.
fn needs_quotes(argument: &str) -> bool {
    argument.is_empty()
        || argument.chars().any(|c| {
            !(c.is_ascii_alphanumeric()
                || matches!(c, '-' | '_' | '.' | '/' | ':' | '=' | ',' | '+' | '%' | '@'))
        })
}

/// The profile the preview plans with: only its arguments matter.
fn preview_profile() -> TranscodeProfile {
    TranscodeProfile {
        id: String::new(),
        name: String::new(),
        kind: TranscodeProfileKind::Encode,
        encoder: TranscodeEncoder::RemoteWorker,
        level: Some(TranscodeLevel::Expert),
        video: None,
        audio: None,
        expert: None,
        revision: 1,
        created_at: chrono::DateTime::UNIX_EPOCH,
        updated_at: chrono::DateTime::UNIX_EPOCH,
    }
}

/// The source the preview plans for.
fn preview_source() -> AnalysisDetails {
    let mut video = StreamDetail {
        kind: StreamKind::Video,
        codec: Some("hevc".into()),
        width: Some(1920),
        height: Some(1080),
        ..Default::default()
    };
    video.metadata.bit_depth = Some(10);
    video.metadata.field_order = Some("progressive".into());
    AnalysisDetails {
        container_format: Some("matroska".into()),
        duration_seconds: Some(3600.0),
        streams: vec![
            video,
            StreamDetail {
                kind: StreamKind::Audio,
                codec: Some("aac".into()),
                channels: Some(2),
                language: Some("eng".into()),
                ..Default::default()
            },
            StreamDetail {
                kind: StreamKind::Subtitle,
                codec: Some("subrip".into()),
                language: Some("eng".into()),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn preview(video: &str, audio: &str) -> AppResult<Vec<CommandSegment>> {
        command_preview(ExpertArguments::from_text(Some(video), Some(audio))?)
    }

    fn operator(segments: &[CommandSegment]) -> Vec<&str> {
        segments
            .iter()
            .filter(|segment| !segment.fixed)
            .map(|segment| segment.text.as_str())
            .collect()
    }

    #[test]
    fn the_preview_marks_the_operators_arguments_among_the_pass_own() {
        let segments = preview(
            "-c:v libx265 -crf 18 -x265-params 'aq-mode=3:psy-rd=2.0'",
            "-c:a libopus -b:a 96k",
        )
        .unwrap();
        let line: String = segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect();
        assert!(line.starts_with("ffmpeg -nostdin -n "), "{line}");
        assert!(line.contains(" -i {input} "), "{line}");
        assert!(line.contains(" {output}"), "{line}");
        assert_eq!(
            operator(&segments),
            vec![
                " -c:v libx265 -crf 18 -x265-params aq-mode=3:psy-rd=2.0",
                " -c:a libopus -b:a 96k",
            ]
        );
        // The pass's bound and segments come after the operator's options.
        let video_at = line.find("-x265-params").unwrap();
        assert!(line[video_at..].contains(" -t 3646.000000 "), "{line}");
        assert!(line[video_at..].contains(" -f segment "), "{line}");
        // Fixed and operator pieces alternate.
        assert!(
            segments
                .windows(2)
                .all(|pair| pair[0].fixed != pair[1].fixed)
        );
    }

    #[test]
    fn an_operator_filter_chain_is_marked_within_the_pass_own() {
        let segments = preview("-vf 'hqdn3d=2,unsharp' -c:v hevc_vaapi -qp 24", "").unwrap();
        let line: String = segments
            .iter()
            .map(|segment| segment.text.as_str())
            .collect();
        // The chain holds `|`, so the whole argument is quoted.
        assert!(
            line.contains(" -vf 'hqdn3d=2,unsharp,format=pix_fmts=nv12|p010le,hwupload'"),
            "{line}"
        );
        assert_eq!(
            operator(&segments),
            vec![" 'hqdn3d=2,unsharp", " -c:v hevc_vaapi -qp 24"]
        );
    }

    #[test]
    fn the_preview_refuses_what_a_job_refuses() {
        let error = preview("-c:v libx265 -ss 30", "").unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(command::codes::EXPERT_OPTION)
        );
        let error = preview("-c:v libx264", "").unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(super::super::refusal::EXPERT_ENCODER_UNKNOWN)
        );
    }
}
