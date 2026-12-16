//! Profile settings no transcode carries out yet.
//!
//! One list serves both sides: a profile is refused when it is saved with
//! one of these set ([`super::refusal::SETTING_NOT_CARRIED_OUT`]), and the
//! planner refuses a job that would need one
//! ([`crate::transcoding::jobs::refusal::SETTING_UNSUPPORTED`]). A setting
//! leaves the list when passes carry it out, which opens it to both at once.
//!
//! The web editor keeps the same list in
//! `apps/scryer-web/lib/utils/transcode-profile-form.ts`
//! (`TRANSCODE_SETTINGS_NOT_CARRIED_OUT`); a test here reads it.

use super::{TranscodeAudio, TranscodeAudioFormat, TranscodeHdr, TranscodeVideo};

/// Converting HDR to SDR: tone mapping is not carried out.
pub const HDR: &str = "video.hdr";

type VideoCheck = fn(&TranscodeVideo) -> bool;
type AudioCheck = fn(&TranscodeAudio) -> bool;

/// The video settings, by their path in the profile input, and whether a
/// profile's video holds a value of it that is not carried out.
const VIDEO: &[(&str, VideoCheck)] = &[(HDR, |video| video.hdr == TranscodeHdr::ToSdr)];

/// The audio settings, as [`VIDEO`] lists the video ones.
const AUDIO: &[(&str, AudioCheck)] = &[("audio.format", |audio| {
    audio.format == TranscodeAudioFormat::Aac
})];

/// Every setting on the list, video first, by its path in the profile input.
pub fn all() -> impl Iterator<Item = &'static str> {
    VIDEO
        .iter()
        .map(|(field, _)| *field)
        .chain(AUDIO.iter().map(|(field, _)| *field))
}

/// The settings `video` holds a value of that is not carried out, in the
/// list's order.
pub fn in_video(video: &TranscodeVideo) -> impl Iterator<Item = &'static str> + '_ {
    VIDEO
        .iter()
        .filter(move |(_, holds)| holds(video))
        .map(|(field, _)| *field)
}

/// The settings `audio` holds a value of that is not carried out, in the
/// list's order.
pub fn in_audio(audio: &TranscodeAudio) -> impl Iterator<Item = &'static str> + '_ {
    AUDIO
        .iter()
        .filter(move |(_, holds)| holds(audio))
        .map(|(field, _)| *field)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The web editor's copy of the list, read from its source.
    fn web_list() -> Vec<String> {
        let source =
            include_str!("../../../../apps/scryer-web/lib/utils/transcode-profile-form.ts");
        let start = source
            .find("export const TRANSCODE_SETTINGS_NOT_CARRIED_OUT = [")
            .expect("the web editor keeps the list");
        let rest = &source[start..];
        let end = rest.find("] as const;").expect("the list ends");
        rest[..end]
            .lines()
            .skip(1)
            .filter_map(|line| {
                let line = line.trim().trim_end_matches(',');
                line.strip_prefix('"')?
                    .strip_suffix('"')
                    .map(ToOwned::to_owned)
            })
            .collect()
    }

    #[test]
    fn the_web_editor_keeps_the_same_list() {
        assert_eq!(web_list(), all().collect::<Vec<_>>());
    }

    #[test]
    fn each_setting_is_listed_once() {
        let mut seen = std::collections::BTreeSet::new();
        for field in all() {
            assert!(seen.insert(field), "{field} is listed twice");
        }
    }
}
