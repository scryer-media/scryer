use crate::types::settings::*;
use graphql_turbo::ID;

impl From<scryer_application::subtitles::wanted::SubtitleHearingImpaired>
    for SubtitleHearingImpairedModeValue
{
    fn from(mode: scryer_application::subtitles::wanted::SubtitleHearingImpaired) -> Self {
        use scryer_application::subtitles::wanted::SubtitleHearingImpaired as Mode;
        match mode {
            Mode::Exclude => Self::Exclude,
            Mode::Accept => Self::Accept,
            Mode::Require => Self::Require,
        }
    }
}

impl From<SubtitleHearingImpairedModeValue>
    for scryer_application::subtitles::wanted::SubtitleHearingImpaired
{
    fn from(mode: SubtitleHearingImpairedModeValue) -> Self {
        match mode {
            SubtitleHearingImpairedModeValue::Exclude => Self::Exclude,
            SubtitleHearingImpairedModeValue::Accept => Self::Accept,
            SubtitleHearingImpairedModeValue::Require => Self::Require,
        }
    }
}

impl From<scryer_application::subtitles::wanted::SubtitleLanguagePref>
    for SubtitleLanguagePreferencePayload
{
    fn from(language: scryer_application::subtitles::wanted::SubtitleLanguagePref) -> Self {
        Self {
            code: language.code,
            hearing_impaired: language.hearing_impaired
                == scryer_application::subtitles::wanted::SubtitleHearingImpaired::Require,
            hearing_impaired_mode: language.hearing_impaired.into(),
            forced: language.forced,
        }
    }
}

impl From<scryer_application::subtitles::missing::SubtitleOcrState> for SubtitleOcrStateValue {
    fn from(state: scryer_application::subtitles::missing::SubtitleOcrState) -> Self {
        use scryer_application::subtitles::missing::SubtitleOcrState;
        match state {
            SubtitleOcrState::Immediate => Self::Immediate,
            SubtitleOcrState::Backlog => Self::Backlog,
            SubtitleOcrState::Failed => Self::Failed,
        }
    }
}

impl SubtitleMissingOcrFilterValue {
    pub fn into_application(
        self,
    ) -> scryer_application::subtitles::missing::SubtitleMissingOcrFilter {
        use scryer_application::subtitles::missing::{SubtitleMissingOcrFilter, SubtitleOcrState};
        match self {
            Self::Any => SubtitleMissingOcrFilter::Any,
            Self::Immediate => SubtitleMissingOcrFilter::State(SubtitleOcrState::Immediate),
            Self::Backlog => SubtitleMissingOcrFilter::State(SubtitleOcrState::Backlog),
            Self::Failed => SubtitleMissingOcrFilter::State(SubtitleOcrState::Failed),
            Self::None => SubtitleMissingOcrFilter::None,
        }
    }
}

impl From<scryer_application::AcquisitionWalkIntensity> for AcquisitionWalkIntensityValue {
    fn from(value: scryer_application::AcquisitionWalkIntensity) -> Self {
        match value {
            scryer_application::AcquisitionWalkIntensity::Quiet => Self::Quiet,
            scryer_application::AcquisitionWalkIntensity::Normal => Self::Normal,
            scryer_application::AcquisitionWalkIntensity::Eager => Self::Eager,
        }
    }
}

impl From<AcquisitionWalkIntensityValue> for scryer_application::AcquisitionWalkIntensity {
    fn from(value: AcquisitionWalkIntensityValue) -> Self {
        match value {
            AcquisitionWalkIntensityValue::Quiet => Self::Quiet,
            AcquisitionWalkIntensityValue::Normal => Self::Normal,
            AcquisitionWalkIntensityValue::Eager => Self::Eager,
        }
    }
}

impl BindPinValue {
    pub fn from_application(pin: scryer_application::network_bind::BindPin) -> Self {
        match pin {
            scryer_application::network_bind::BindPin::Environment => Self::Environment,
            scryer_application::network_bind::BindPin::Container => Self::Container,
        }
    }
}

impl ConfigValueSourceValue {
    pub fn from_application(value: scryer_application::public_url::ConfigValueSource) -> Self {
        use scryer_application::public_url::ConfigValueSource;
        match value {
            ConfigValueSource::Environment => Self::Environment,
            ConfigValueSource::Settings => Self::Settings,
            ConfigValueSource::Default => Self::Default,
        }
    }
}

impl PasskeyRelyingPartySourceValue {
    pub fn from_application(
        value: scryer_application::public_url::PasskeyRelyingPartySource,
    ) -> Self {
        use scryer_application::public_url::PasskeyRelyingPartySource;
        match value {
            PasskeyRelyingPartySource::Environment => Self::Environment,
            PasskeyRelyingPartySource::PublicUrl => Self::PublicUrl,
            PasskeyRelyingPartySource::None => Self::None,
        }
    }
}

impl PasskeyImpactValue {
    pub fn from_application(value: scryer_application::public_url::PasskeyImpact) -> Self {
        use scryer_application::public_url::PasskeyImpact;
        match value {
            PasskeyImpact::Unaffected => Self::Unaffected,
            PasskeyImpact::Unchanged => Self::Unchanged,
            PasskeyImpact::Changed => Self::Changed,
            PasskeyImpact::Disabled => Self::Disabled,
        }
    }
}

impl PublicUrlErrorCodeValue {
    pub fn from_application(value: scryer_application::public_url::PublicUrlErrorCode) -> Self {
        use scryer_application::public_url::PublicUrlErrorCode;
        match value {
            PublicUrlErrorCode::InvalidUrl => Self::InvalidUrl,
            PublicUrlErrorCode::WildcardHost => Self::WildcardHost,
            PublicUrlErrorCode::Credentials => Self::Credentials,
            PublicUrlErrorCode::QueryOrFragment => Self::QueryOrFragment,
            PublicUrlErrorCode::PathNotAllowed => Self::PathNotAllowed,
            PublicUrlErrorCode::PathMismatch => Self::PathMismatch,
            PublicUrlErrorCode::EnvironmentLocked => Self::EnvironmentLocked,
            PublicUrlErrorCode::SaveAndReset => Self::SaveAndReset,
            PublicUrlErrorCode::PasskeyAcknowledgementRequired => {
                Self::PasskeyAcknowledgementRequired
            }
        }
    }
}

impl From<SubtitleLanguagePreferenceInput>
    for scryer_application::subtitles::wanted::SubtitleLanguagePref
{
    fn from(language: SubtitleLanguagePreferenceInput) -> Self {
        Self {
            code: language.code,
            hearing_impaired: language.hearing_impaired_mode.map(Into::into).unwrap_or_else(|| {
                scryer_application::subtitles::wanted::SubtitleHearingImpaired::from_legacy_flag(
                    language.hearing_impaired.unwrap_or(false),
                )
            }),
            forced: language.forced.unwrap_or(false),
        }
    }
}

impl From<scryer_application::subtitles::profiles::SubtitleAudioCondition>
    for SubtitleAudioConditionValue
{
    fn from(value: scryer_application::subtitles::profiles::SubtitleAudioCondition) -> Self {
        use scryer_application::subtitles::profiles::SubtitleAudioCondition as App;
        match value {
            App::Any => Self::Any,
            App::SkipWhenAudioMatches => Self::SkipWhenAudioMatches,
            App::OnlyWhenAudioMatches => Self::OnlyWhenAudioMatches,
        }
    }
}

impl From<SubtitleAudioConditionValue>
    for scryer_application::subtitles::profiles::SubtitleAudioCondition
{
    fn from(value: SubtitleAudioConditionValue) -> Self {
        match value {
            SubtitleAudioConditionValue::Any => Self::Any,
            SubtitleAudioConditionValue::SkipWhenAudioMatches => Self::SkipWhenAudioMatches,
            SubtitleAudioConditionValue::OnlyWhenAudioMatches => Self::OnlyWhenAudioMatches,
        }
    }
}

impl SubtitleLanguageProfilePayload {
    pub fn from_profile(
        profile: scryer_application::subtitles::profiles::SubtitleLanguageProfile,
        library_ids: Vec<String>,
    ) -> Self {
        use scryer_application::subtitles::profiles::SubtitleProfileCutoff;
        let (cutoff, cutoff_position) = match profile.cutoff {
            SubtitleProfileCutoff::None => (SubtitleProfileCutoffValue::None, None),
            SubtitleProfileCutoff::Any => (SubtitleProfileCutoffValue::Any, None),
            SubtitleProfileCutoff::Item(position) => (
                SubtitleProfileCutoffValue::Item,
                i32::try_from(position).ok(),
            ),
        };
        Self {
            is_default: profile.is_default(),
            id: ID::from(profile.id),
            name: profile.name,
            items: profile
                .items
                .into_iter()
                .map(|item| SubtitleProfileItemPayload {
                    language: item.language.into(),
                    audio_condition: item.audio.into(),
                })
                .collect(),
            cutoff,
            cutoff_position,
            library_ids: library_ids.into_iter().map(ID::from).collect(),
        }
    }
}

impl From<SubtitleLanguageProfileInput>
    for scryer_application::subtitles::profiles::SubtitleProfileInput
{
    fn from(input: SubtitleLanguageProfileInput) -> Self {
        use scryer_application::subtitles::profiles::{SubtitleProfileCutoff, SubtitleProfileItem};
        let cutoff = match input.cutoff.unwrap_or(SubtitleProfileCutoffValue::None) {
            SubtitleProfileCutoffValue::None => SubtitleProfileCutoff::None,
            SubtitleProfileCutoffValue::Any => SubtitleProfileCutoff::Any,
            // A negative or missing position names no item; validation
            // refuses it as outside the profile.
            SubtitleProfileCutoffValue::Item => SubtitleProfileCutoff::Item(
                input
                    .cutoff_position
                    .and_then(|position| usize::try_from(position).ok())
                    .unwrap_or(usize::MAX),
            ),
        };
        Self {
            name: input.name,
            items: input
                .items
                .into_iter()
                .map(|item| SubtitleProfileItem {
                    language: item.language.into(),
                    audio: item.audio_condition.map(Into::into).unwrap_or_default(),
                })
                .collect(),
            cutoff,
        }
    }
}
