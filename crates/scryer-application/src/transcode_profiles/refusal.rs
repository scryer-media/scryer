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
/// A rate-control buffer was given without a maximum bit rate for it to
/// serve.
pub const BUFFER_WITHOUT_RATE_CAP: &str = "TRANSCODE_PROFILE_BUFFER_WITHOUT_RATE_CAP";
/// The profile's encoder cannot keep the maximum bit rate, or its buffer,
/// as the profile sets them.
pub const RATE_CAP_NOT_HONOURED: &str = "TRANSCODE_PROFILE_RATE_CAP_NOT_HONOURED";
/// The profile names an encoder that runs on Scryer's own hardware, and
/// this host is too small to transcode on: its transcodes run remotely.
pub const ENCODER_NOT_AVAILABLE_ON_HOST: &str = "TRANSCODE_PROFILE_ENCODER_NOT_AVAILABLE_ON_HOST";
/// A setting holds a value no transcode carries out yet
/// ([`super::not_carried_out`]); the setting travels as the `field` fact.
pub const SETTING_NOT_CARRIED_OUT: &str = "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT";

/// Every reason owned by transcode profiles.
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
    BUFFER_WITHOUT_RATE_CAP,
    RATE_CAP_NOT_HONOURED,
    ENCODER_NOT_AVAILABLE_ON_HOST,
    SETTING_NOT_CARRIED_OUT,
];

/// The setting a refusal is about, as its path in the profile input.
pub const FIELD_FACT: &str = "field";
/// The number of quality profiles that still use a transcode profile.
pub const QUALITY_PROFILE_COUNT_FACT: &str = "qualityProfileCount";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[FIELD_FACT, QUALITY_PROFILE_COUNT_FACT];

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
