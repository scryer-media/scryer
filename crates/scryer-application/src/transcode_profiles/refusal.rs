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

/// A condition a transcode profile request is refused on: one variant per condition, each with its stable wire code.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TranscodeProfileReason {
    /// The profile has no name.
    NameRequired,
    /// The profile's name is longer than a name may be.
    NameTooLong,
    /// Another transcode profile already has this name.
    NameTaken,
    /// No transcode profile has the given id.
    NotFound,
    /// A setting was given that the profile's level does not offer.
    SettingNotAtLevel,
    /// A setting the profile's level asks for was not given.
    SettingRequired,
    /// The video quality is outside the 1 to 10 scale.
    QualityOutOfRange,
    /// The audio bitrate per channel is not one of the offered values.
    AudioBitrateNotOffered,
    /// A quality profile still uses the transcode profile.
    InUse,
    /// No quality profile has the given id.
    QualityProfileNotFound,
    /// The quality profile is a built-in default that has not been saved, so a
    /// choice for it has nowhere to be kept.
    QualityProfileNotSaved,
    /// A transcode profile was named for a quality profile without choosing
    /// whether the original is kept or deleted. There is no default.
    OriginalNotChosen,
    /// A setting holds a value no transcode carries out yet
    /// ([`super::not_carried_out`]); the setting travels as the `field` fact.
    SettingNotCarriedOut,
    /// A setting was given that the profile's kind does not take: a Remux
    /// profile takes no level, video, audio or Expert arguments.
    SettingNotForKind,
    /// An Encode profile converts nothing: it copies the video and every audio
    /// track, or at Expert gives no arguments for either.
    NothingToEncode,
    /// The actor may not write Expert ffmpeg arguments: that takes the system
    /// settings permission as well as the catalog settings one.
    ExpertNotPermitted,
    /// The video format writes 8-bit SDR only (H.264), and the profile asks
    /// for another dynamic range or bit depth; `field` names the setting.
    SdrOnlyFormat,
}

impl TranscodeProfileReason {
    /// Every variant, in the order the codes are listed.
    pub const ALL: [Self; 17] = [
        Self::NameRequired,
        Self::NameTooLong,
        Self::NameTaken,
        Self::NotFound,
        Self::SettingNotAtLevel,
        Self::SettingRequired,
        Self::QualityOutOfRange,
        Self::AudioBitrateNotOffered,
        Self::InUse,
        Self::QualityProfileNotFound,
        Self::QualityProfileNotSaved,
        Self::OriginalNotChosen,
        Self::SettingNotCarriedOut,
        Self::SettingNotForKind,
        Self::NothingToEncode,
        Self::ExpertNotPermitted,
        Self::SdrOnlyFormat,
    ];

    /// The stable wire code.
    pub const fn code(self) -> &'static str {
        match self {
            Self::NameRequired => "TRANSCODE_PROFILE_NAME_REQUIRED",
            Self::NameTooLong => "TRANSCODE_PROFILE_NAME_TOO_LONG",
            Self::NameTaken => "TRANSCODE_PROFILE_NAME_TAKEN",
            Self::NotFound => "TRANSCODE_PROFILE_NOT_FOUND",
            Self::SettingNotAtLevel => "TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL",
            Self::SettingRequired => "TRANSCODE_PROFILE_SETTING_REQUIRED",
            Self::QualityOutOfRange => "TRANSCODE_PROFILE_QUALITY_OUT_OF_RANGE",
            Self::AudioBitrateNotOffered => "TRANSCODE_PROFILE_AUDIO_BITRATE_NOT_OFFERED",
            Self::InUse => "TRANSCODE_PROFILE_IN_USE",
            Self::QualityProfileNotFound => "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_FOUND",
            Self::QualityProfileNotSaved => "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_SAVED",
            Self::OriginalNotChosen => "TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN",
            Self::SettingNotCarriedOut => "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT",
            Self::SettingNotForKind => "TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND",
            Self::NothingToEncode => "TRANSCODE_PROFILE_NOTHING_TO_ENCODE",
            Self::ExpertNotPermitted => "TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED",
            Self::SdrOnlyFormat => "TRANSCODE_PROFILE_SDR_ONLY_FORMAT",
        }
    }

    /// The variant a code names; `None` for a code this build does not know.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|variant| variant.code() == code)
    }
}

/// The code of [`TranscodeProfileReason::NameRequired`].
pub const NAME_REQUIRED: &str = TranscodeProfileReason::NameRequired.code();
/// The code of [`TranscodeProfileReason::NameTooLong`].
pub const NAME_TOO_LONG: &str = TranscodeProfileReason::NameTooLong.code();
/// The code of [`TranscodeProfileReason::NameTaken`].
pub const NAME_TAKEN: &str = TranscodeProfileReason::NameTaken.code();
/// The code of [`TranscodeProfileReason::NotFound`].
pub const NOT_FOUND: &str = TranscodeProfileReason::NotFound.code();
/// The code of [`TranscodeProfileReason::SettingNotAtLevel`].
pub const SETTING_NOT_AT_LEVEL: &str = TranscodeProfileReason::SettingNotAtLevel.code();
/// The code of [`TranscodeProfileReason::SettingRequired`].
pub const SETTING_REQUIRED: &str = TranscodeProfileReason::SettingRequired.code();
/// The code of [`TranscodeProfileReason::QualityOutOfRange`].
pub const QUALITY_OUT_OF_RANGE: &str = TranscodeProfileReason::QualityOutOfRange.code();
/// The code of [`TranscodeProfileReason::AudioBitrateNotOffered`].
pub const AUDIO_BITRATE_NOT_OFFERED: &str = TranscodeProfileReason::AudioBitrateNotOffered.code();
/// The code of [`TranscodeProfileReason::InUse`].
pub const IN_USE: &str = TranscodeProfileReason::InUse.code();
/// The code of [`TranscodeProfileReason::QualityProfileNotFound`].
pub const QUALITY_PROFILE_NOT_FOUND: &str = TranscodeProfileReason::QualityProfileNotFound.code();
/// The code of [`TranscodeProfileReason::QualityProfileNotSaved`].
pub const QUALITY_PROFILE_NOT_SAVED: &str = TranscodeProfileReason::QualityProfileNotSaved.code();
/// The code of [`TranscodeProfileReason::OriginalNotChosen`].
pub const ORIGINAL_NOT_CHOSEN: &str = TranscodeProfileReason::OriginalNotChosen.code();
/// The code of [`TranscodeProfileReason::SettingNotCarriedOut`].
pub const SETTING_NOT_CARRIED_OUT: &str = TranscodeProfileReason::SettingNotCarriedOut.code();
/// The code of [`TranscodeProfileReason::SettingNotForKind`].
pub const SETTING_NOT_FOR_KIND: &str = TranscodeProfileReason::SettingNotForKind.code();
/// The code of [`TranscodeProfileReason::NothingToEncode`].
pub const NOTHING_TO_ENCODE: &str = TranscodeProfileReason::NothingToEncode.code();
/// The code of [`TranscodeProfileReason::ExpertNotPermitted`].
pub const EXPERT_NOT_PERMITTED: &str = TranscodeProfileReason::ExpertNotPermitted.code();
/// The code of [`TranscodeProfileReason::SdrOnlyFormat`].
pub const SDR_ONLY_FORMAT: &str = TranscodeProfileReason::SdrOnlyFormat.code();

/// Every reason owned by transcode profiles. Expert argument text is
/// refused with the transcode command's own `GUARD_EXPERT_*` codes.
pub const ALL: &[&str] = &[
    NAME_REQUIRED,
    NAME_TOO_LONG,
    NAME_TAKEN,
    NOT_FOUND,
    SETTING_NOT_AT_LEVEL,
    SETTING_REQUIRED,
    QUALITY_OUT_OF_RANGE,
    AUDIO_BITRATE_NOT_OFFERED,
    IN_USE,
    QUALITY_PROFILE_NOT_FOUND,
    QUALITY_PROFILE_NOT_SAVED,
    ORIGINAL_NOT_CHOSEN,
    SETTING_NOT_CARRIED_OUT,
    SETTING_NOT_FOR_KIND,
    NOTHING_TO_ENCODE,
    EXPERT_NOT_PERMITTED,
    SDR_ONLY_FORMAT,
];

/// The setting a refusal is about, as its path in the profile input.
pub const FIELD_FACT: &str = "field";
/// The number of quality profiles that still use a transcode profile.
pub const QUALITY_PROFILE_COUNT_FACT: &str = "qualityProfileCount";
/// The Expert argument a refusal of argument text was made at, as written.
pub const ARGUMENT_FACT: &str = "argument";
/// With a spelling refusal of Expert argument text: the spelling the
/// arguments must use.
pub const ACCEPTED_FACT: &str = "accepted";

/// Every refusal fact key this area publishes.
pub const ALL_FACTS: &[&str] = &[
    FIELD_FACT,
    QUALITY_PROFILE_COUNT_FACT,
    ARGUMENT_FACT,
    ACCEPTED_FACT,
];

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
    fn every_reason_has_one_listed_code_that_reads_back() {
        assert_eq!(TranscodeProfileReason::ALL.len(), ALL.len());
        for (reason, code) in TranscodeProfileReason::ALL.into_iter().zip(ALL) {
            assert_eq!(reason.code(), *code);
            assert_eq!(TranscodeProfileReason::from_code(code), Some(reason));
        }
        assert_eq!(
            TranscodeProfileReason::from_code("TRANSCODE_PROFILE_SYNTHETIC"),
            None
        );
    }

    #[test]
    fn released_codes_are_unchanged() {
        let codes: Vec<&str> = TranscodeProfileReason::ALL
            .into_iter()
            .map(TranscodeProfileReason::code)
            .collect();
        assert_eq!(
            codes,
            [
                "TRANSCODE_PROFILE_NAME_REQUIRED",
                "TRANSCODE_PROFILE_NAME_TOO_LONG",
                "TRANSCODE_PROFILE_NAME_TAKEN",
                "TRANSCODE_PROFILE_NOT_FOUND",
                "TRANSCODE_PROFILE_SETTING_NOT_AT_LEVEL",
                "TRANSCODE_PROFILE_SETTING_REQUIRED",
                "TRANSCODE_PROFILE_QUALITY_OUT_OF_RANGE",
                "TRANSCODE_PROFILE_AUDIO_BITRATE_NOT_OFFERED",
                "TRANSCODE_PROFILE_IN_USE",
                "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_FOUND",
                "TRANSCODE_PROFILE_QUALITY_PROFILE_NOT_SAVED",
                "TRANSCODE_PROFILE_ORIGINAL_NOT_CHOSEN",
                "TRANSCODE_PROFILE_SETTING_NOT_CARRIED_OUT",
                "TRANSCODE_PROFILE_SETTING_NOT_FOR_KIND",
                "TRANSCODE_PROFILE_NOTHING_TO_ENCODE",
                "TRANSCODE_PROFILE_EXPERT_NOT_PERMITTED",
                "TRANSCODE_PROFILE_SDR_ONLY_FORMAT",
            ]
        );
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
