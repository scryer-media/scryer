//! Stable names for the conditions a transcode profile request is refused on.
//!
//! Each one travels beside the English sentence as `extensions.reason` on a
//! `VALIDATION_ERROR` or `NOT_FOUND`, so a client can say the same thing in
//! its own language instead of showing or matching the sentence. A name
//! states the condition, never the wording, and is API once released: reword
//! a sentence freely, but do not rename or reuse its reason.
//!
//! A refusal about one setting names it in the `field` extension, as the
//! setting's path in the profile input (`video.qualityScale`, say).

/// The profile has no name.
pub const NAME_REQUIRED: &str = "TRANSCODE_PROFILE_NAME_REQUIRED";
/// The profile's name is longer than a name may be.
pub const NAME_TOO_LONG: &str = "TRANSCODE_PROFILE_NAME_TOO_LONG";
/// Another transcode profile already has this name.
pub const NAME_TAKEN: &str = "TRANSCODE_PROFILE_NAME_TAKEN";
/// No transcode profile has the given id.
pub const NOT_FOUND: &str = "TRANSCODE_PROFILE_NOT_FOUND";
/// The chosen encoder does not offer the chosen video format.
pub const FORMAT_NOT_OFFERED_BY_ENCODER: &str = "TRANSCODE_PROFILE_FORMAT_NOT_OFFERED_BY_ENCODER";
/// A hardware choice was made for an encoder that runs in Scryer.
pub const HARDWARE_NOT_OFFERED_BY_ENCODER: &str =
    "TRANSCODE_PROFILE_HARDWARE_NOT_OFFERED_BY_ENCODER";
/// A setting was given that the profile's level does not offer.
pub const SETTING_NOT_AT_LEVEL: &str = "TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL";
/// A setting the profile's level asks for was not given.
pub const SETTING_REQUIRED: &str = "TRANSCODE_PROFILE_SETTING_REQUIRED";
/// The video quality is outside the 1 to 10 scale.
pub const QUALITY_OUT_OF_RANGE: &str = "TRANSCODE_PROFILE_QUALITY_OUT_OF_RANGE";
/// The audio bitrate per channel is not one of the offered values.
pub const AUDIO_BITRATE_NOT_OFFERED: &str = "TRANSCODE_PROFILE_AUDIO_BITRATE_NOT_OFFERED";
/// Expert settings were given for an encoder other than the profile's.
pub const EXPERT_SETTINGS_FOR_OTHER_ENCODER: &str =
    "TRANSCODE_PROFILE_EXPERT_SETTINGS_FOR_OTHER_ENCODER";
/// An expert setting's value is outside what the setting accepts.
pub const EXPERT_VALUE_INVALID: &str = "TRANSCODE_PROFILE_EXPERT_VALUE_INVALID";
/// A quality profile still uses the transcode profile.
pub const IN_USE: &str = "TRANSCODE_PROFILE_IN_USE";
/// No quality profile has the given id.
pub const QUALITY_PROFILE_NOT_FOUND: &str = "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_FOUND";
/// The quality profile is a built-in default that has not been saved, so a
/// choice for it has nowhere to be kept.
pub const QUALITY_PROFILE_NOT_SAVED: &str = "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_SAVED";
/// A transcode profile was named for a quality profile without choosing
/// whether the original is kept or deleted. There is no default.
pub const ORIGINAL_NOT_CHOSEN: &str = "TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN";
/// The profile names an encoder that runs on Scryer's own hardware, and
/// this host is too small to transcode on: its transcodes run remotely.
pub const ENCODER_NOT_AVAILABLE_ON_HOST: &str = "TRANSCODE_PROFILE_ENCODER_NOT_AVAILABLE_ON_HOST";
/// A setting holds a value no transcode carries out yet
/// ([`super::not_carried_out`]); the setting travels as the `field` fact.
pub const SETTING_NOT_CARRIED_OUT: &str = "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT";
/// A setting was given that the profile's kind does not take: a Remux
/// profile takes no level, video, audio or Expert arguments.
pub const SETTING_NOT_FOR_KIND: &str = "TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND";
/// An Encode profile converts nothing: it copies the video and every audio
/// track, or at Expert gives no arguments for either.
pub const NOTHING_TO_ENCODE: &str = "TRANSCODE_PROFILE_NOTHING_TO_ENCODE";
/// An Expert argument text is longer than one may be.
pub const ARGUMENTS_TOO_LONG: &str = "TRANSCODE_PROFILE_ARGUMENTS_TOO_LONG";
/// An Expert argument text leaves a quote unclosed, or ends in a lone
/// backslash.
pub const ARGUMENTS_UNCLOSED_QUOTE: &str = "TRANSCODE_PROFILE_ARGUMENTS_UNCLOSED_QUOTE";
/// An Expert argument text holds a control character other than
/// whitespace.
pub const ARGUMENTS_INVALID_CHARACTER: &str = "TRANSCODE_PROFILE_ARGUMENTS_INVALID_CHARACTER";
/// An Expert argument text names a second input (`-i`).
pub const ARGUMENTS_SECOND_INPUT: &str = "TRANSCODE_PROFILE_ARGUMENTS_SECOND_INPUT";
/// An Expert argument text names an output: an argument that is neither an
/// option nor an option's value.
pub const ARGUMENTS_OUTPUT_PATH: &str = "TRANSCODE_PROFILE_ARGUMENTS_OUTPUT_PATH";
/// An Expert argument text chooses the container (`-f`).
pub const ARGUMENTS_CONTAINER_OVERRIDE: &str = "TRANSCODE_PROFILE_ARGUMENTS_CONTAINER_OVERRIDE";

/// Every reason owned by transcode profiles.
/// The actor may not write Expert ffmpeg arguments: that takes the system
/// settings permission as well as the catalog settings one.
pub const EXPERT_NOT_PERMITTED: &str = "TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED";

pub const ALL: &[&str] = &[
    NAME_REQUIRED,
    NAME_TOO_LONG,
    NAME_TAKEN,
    NOT_FOUND,
    FORMAT_NOT_OFFERED_BY_ENCODER,
    HARDWARE_NOT_OFFERED_BY_ENCODER,
    SETTING_NOT_AT_LEVEL,
    SETTING_REQUIRED,
    QUALITY_OUT_OF_RANGE,
    AUDIO_BITRATE_NOT_OFFERED,
    EXPERT_SETTINGS_FOR_OTHER_ENCODER,
    EXPERT_VALUE_INVALID,
    IN_USE,
    QUALITY_PROFILE_NOT_FOUND,
    QUALITY_PROFILE_NOT_SAVED,
    ORIGINAL_NOT_CHOSEN,
    ENCODER_NOT_AVAILABLE_ON_HOST,
    SETTING_NOT_CARRIED_OUT,
    SETTING_NOT_FOR_KIND,
    NOTHING_TO_ENCODE,
    ARGUMENTS_TOO_LONG,
    ARGUMENTS_UNCLOSED_QUOTE,
    ARGUMENTS_INVALID_CHARACTER,
    ARGUMENTS_SECOND_INPUT,
    ARGUMENTS_OUTPUT_PATH,
    ARGUMENTS_CONTAINER_OVERRIDE,
];

/// The setting a refusal is about, as its path in the profile input.
pub const FIELD_FACT: &str = "field";
/// The number of quality profiles that still use a transcode profile.
pub const QUALITY_PROFILE_COUNT_FACT: &str = "qualityProfileCount";
/// The Expert argument a refusal of argument text was made at, as split.
pub const ARGUMENT_FACT: &str = "argument";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[FIELD_FACT, QUALITY_PROFILE_COUNT_FACT, ARGUMENT_FACT];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn reasons_are_distinct_prefixed_and_screaming_snake_case() {
        let mut unique = BTreeSet::new();
        for reason in ALL {
            assert!(reason.starts_with("TRANSCODE_PROFILE_"), "{reason}");
            assert!(
                reason
                    .bytes()
                    .all(|byte| byte.is_ascii_uppercase() || byte == b'_'),
                "{reason}"
            );
            assert!(unique.insert(reason), "{reason} is listed twice");
        }
    }

    #[test]
    fn every_fact_key_is_a_distinct_camel_case_extension_name() {
        let distinct = ALL_FACTS.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            ALL_FACTS.len(),
            "a fact key is listed twice"
        );
        for key in ALL_FACTS {
            assert!(key.chars().all(|c| c.is_ascii_alphanumeric()), "{key}");
            assert!(
                key.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                "{key}"
            );
            assert!(!matches!(*key, "code" | "reason"), "{key}");
        }
    }
}
