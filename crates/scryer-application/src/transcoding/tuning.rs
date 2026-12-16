//! Encoder settings for a Simple or Intermediate profile: a base every
//! title gets, and settings chosen by a title's content type.
//!
//! The table never touches rate control, the quality value or the speed
//! preset, and never applies to an Expert profile.

use serde::{Deserialize, Serialize};

use crate::transcode_profiles::TranscodeLevel;
use crate::transcoding::content::{ContentClassification, ContentType};
use crate::transcoding::jobs::TranscodePlan;
use crate::transcoding::jobs::plan::{PlannedEncoder, RunChoices};

/// The version of [`TABLE`]. Bump it whenever a cell changes, so a record
/// says which table its changes came from.
pub const TABLE_VERSION: u32 = 2;

/// Why the table changed nothing for a pass.
pub mod reason {
    /// The profile is Expert: its own settings are used as they are.
    pub const EXPERT_PROFILE: &str = "TRANSCODE_TUNING_EXPERT_PROFILE";
    /// The table has no adjustment for this encoder.
    pub const NONE_FOR_ENCODER: &str = "TRANSCODE_TUNING_NONE_FOR_ENCODER";
    /// The table has no adjustment for this encoder and content type.
    pub const NONE_FOR_CONTENT: &str = "TRANSCODE_TUNING_NONE_FOR_CONTENT";
    /// The profile does not choose encoder settings by content type.
    pub const BY_CONTENT_OFF: &str = "TRANSCODE_TUNING_BY_CONTENT_OFF";
    /// The profile copies the video, so there is no encode to tune.
    pub const NO_VIDEO_ENCODE: &str = "TRANSCODE_TUNING_NO_VIDEO_ENCODE";
    /// The file's title was not found when the job was queued, so its
    /// content type is not known.
    pub const CONTENT_UNKNOWN: &str = "TRANSCODE_TUNING_CONTENT_UNKNOWN";
    /// A setting was left out: the run's ffmpeg is not Scryer's build, and
    /// the setting's value is chosen for that build's encoder.
    pub const NOT_SCRYER_FFMPEG: &str = "TRANSCODE_TUNING_NOT_SCRYER_FFMPEG";
    /// A setting was left out: the run's executor does not read the pass
    /// field that carries it.
    pub const FIELD_NOT_READ: &str = "TRANSCODE_TUNING_FIELD_NOT_READ";

    /// Every reason.
    pub const ALL: &[&str] = &[
        EXPERT_PROFILE,
        NONE_FOR_ENCODER,
        NONE_FOR_CONTENT,
        BY_CONTENT_OFF,
        NO_VIDEO_ENCODE,
        CONTENT_UNKNOWN,
        NOT_SCRYER_FFMPEG,
        FIELD_NOT_READ,
    ];
}

/// The value x265's `--tune` takes from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum X265TuneValue {
    Animation,
}

/// The value SVT-AV1's `tune` takes from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SvtAv1TuneValue {
    /// Tune 0, subjective quality.
    VisualQuality,
}

/// A setting the table sets on the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "setting", rename_all = "snake_case")]
pub enum TunedSetting {
    /// x265 `--tune`.
    X265Tune { value: X265TuneValue },
    /// x265 sample adaptive offset, on or off.
    X265Sao { on: bool },
    /// SVT-AV1 `tune`.
    SvtAv1Tune { value: SvtAv1TuneValue },
    /// SVT-AV1 `variance-boost-strength`, 1 to 4.
    SvtAv1VarianceBoostStrength { value: u8 },
}

impl TunedSetting {
    /// The setting's stable name.
    pub fn name(self) -> &'static str {
        match self {
            Self::X265Tune { .. } => "x265.tune",
            Self::X265Sao { .. } => "x265.sao",
            Self::SvtAv1Tune { .. } => "svtav1.tune",
            Self::SvtAv1VarianceBoostStrength { .. } => "svtav1.variance-boost-strength",
        }
    }

    /// The pass field an executor must read for the setting to reach the
    /// encoder, by the names in [`scryer_transcode_command::fields`];
    /// `None` for a setting every executor reads.
    pub fn pass_field(self) -> Option<&'static str> {
        use scryer_transcode_command::fields;
        match self {
            Self::X265Tune { .. } | Self::SvtAv1Tune { .. } => None,
            Self::X265Sao { .. } => Some(fields::SAO),
            Self::SvtAv1VarianceBoostStrength { .. } => Some(fields::VARIANCE_BOOST),
        }
    }

    /// Why a run with `choices` leaves the setting out, `None` when the
    /// setting reaches the encoder. SVT-AV1 values are chosen for the
    /// SVT-AV1-HDR encoder in Scryer's ffmpeg build, so they apply only on
    /// that build.
    fn skip_reason(self, choices: RunChoices) -> Option<&'static str> {
        match self {
            Self::X265Tune { .. } => None,
            Self::X265Sao { .. } if !choices.x265_sao => Some(reason::FIELD_NOT_READ),
            Self::X265Sao { .. } => None,
            Self::SvtAv1Tune { .. } | Self::SvtAv1VarianceBoostStrength { .. }
                if !choices.scryer_ffmpeg =>
            {
                Some(reason::NOT_SCRYER_FFMPEG)
            }
            Self::SvtAv1Tune { .. } => None,
            Self::SvtAv1VarianceBoostStrength { .. } if !choices.variance_boost => {
                Some(reason::FIELD_NOT_READ)
            }
            Self::SvtAv1VarianceBoostStrength { .. } => None,
        }
    }

    /// The value as the encoder spells it.
    pub fn value(self) -> String {
        match self {
            Self::X265Tune {
                value: X265TuneValue::Animation,
            } => "animation".to_string(),
            Self::X265Sao { on } => if on { "on" } else { "off" }.to_string(),
            Self::SvtAv1Tune {
                value: SvtAv1TuneValue::VisualQuality,
            } => "visual_quality".to_string(),
            Self::SvtAv1VarianceBoostStrength { value } => value.to_string(),
        }
    }
}

/// The encoders the table has cells for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum TableEncoder {
    SvtAv1,
    X265,
}

impl TableEncoder {
    fn of(encoder: PlannedEncoder) -> Option<Self> {
        match encoder {
            PlannedEncoder::SvtAv1 => Some(Self::SvtAv1),
            PlannedEncoder::X265 => Some(Self::X265),
            _ => None,
        }
    }
}

/// Which titles a cell applies to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Titles {
    /// Every title except those of the listed content types; also a title
    /// whose content type is not known, or a profile that does not choose
    /// by content type.
    AllExcept(&'static [ContentType]),
    /// Titles of one content type, when the profile chooses by it.
    Of(ContentType),
}

impl Titles {
    fn include(self, content: Option<ContentType>) -> bool {
        match (self, content) {
            (Self::AllExcept(except), Some(content)) => !except.contains(&content),
            (Self::AllExcept(_), None) => true,
            (Self::Of(of), content) => content == Some(of),
        }
    }
}

/// One cell: what the table sets for an encoder and the titles it covers.
struct Cell {
    encoder: TableEncoder,
    titles: Titles,
    setting: TunedSetting,
}

/// The tuning table, version [`TABLE_VERSION`]. Each row cites its source.
///
/// SVT-AV1 rows: SVT-AV1-HDR v4.3.1 (421c659). Its default tune is 1,
/// which weighs PSNR, SSIM and VMAF; `README.md` gives tune 0, visual
/// quality, to "prioritize even further detail retention", and that tune
/// turns on the encoder's sharpness controls (`derive_vq_params` in
/// `Source/Lib/Globals/enc_handle.c`) and a sharper key frame loop filter
/// (`Source/Lib/Codec/deblocking_filter.c`). Every title but anime gets
/// it. Anime keeps the default tune, whose artifact prevention suits flat
/// areas, and eases variance boost: `Docs/Appendix-Variance-Boost.md` says
/// strength 1 "tends to be best for simple, untextured, or smooth
/// animation". No curve is sent; for a PQ source the encoder picks the PQ
/// curve itself.
///
/// x265 rows: x265 4.2 (e444744). `doc/reST/cli.rst` turns sample
/// adaptive offset on by default; it smooths fine texture and grain, and
/// the grain tune in `doc/reST/presets.rst` turns it off. Every title but
/// anime gets it off. Anime gets `--tune animation`, which "adjusts
/// encoder settings to optimize the encode quality for animation content";
/// other animation, much of it rendered in 3D with texture and grain, gets
/// the live action settings. Strong intra smoothing stays on: the same
/// page gives it to "prevent blocking or banding artifacts".
const TABLE: &[Cell] = &[
    Cell {
        encoder: TableEncoder::SvtAv1,
        titles: Titles::AllExcept(&[ContentType::Anime]),
        setting: TunedSetting::SvtAv1Tune {
            value: SvtAv1TuneValue::VisualQuality,
        },
    },
    Cell {
        encoder: TableEncoder::SvtAv1,
        titles: Titles::Of(ContentType::Anime),
        setting: TunedSetting::SvtAv1VarianceBoostStrength { value: 1 },
    },
    Cell {
        encoder: TableEncoder::X265,
        titles: Titles::AllExcept(&[ContentType::Anime]),
        setting: TunedSetting::X265Sao { on: false },
    },
    Cell {
        encoder: TableEncoder::X265,
        titles: Titles::Of(ContentType::Anime),
        setting: TunedSetting::X265Tune {
            value: X265TuneValue::Animation,
        },
    },
];

/// Whether the table has any cell for an encoder.
pub fn has_cells_for(encoder: PlannedEncoder) -> bool {
    TableEncoder::of(encoder).is_some_and(|table| TABLE.iter().any(|cell| cell.encoder == table))
}

/// What the table reads for one plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TuningInput {
    /// The title's content type when the profile chooses by it.
    pub content: Option<ContentClassification>,
    /// The profile is Expert: nothing applies.
    pub expert: bool,
    /// The profile chooses by content type but the title's is not known.
    pub content_unknown: bool,
}

impl TuningInput {
    /// The table input of a plan: its profile's level and setting, and the
    /// title's content type read when the job was queued.
    pub fn of(plan: &TranscodePlan) -> Self {
        if plan.profile.level == TranscodeLevel::Expert {
            return Self {
                expert: true,
                ..Self::default()
            };
        }
        let by_content = plan
            .profile
            .video
            .as_ref()
            .is_some_and(|video| video.by_content);
        Self {
            content: plan.content.clone().filter(|_| by_content),
            expert: false,
            content_unknown: by_content && plan.content.is_none(),
        }
    }
}

/// One change the table made to a pass.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TuningChange {
    /// The setting's stable name, as `x265.tune`.
    pub setting: String,
    /// Its value before the table, `None` when the pass left it unset.
    pub before: Option<String>,
    pub after: String,
    pub table_version: u32,
}

/// What the table did for one pass.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tuning {
    /// The settings to apply, in table order.
    pub settings: Vec<TunedSetting>,
    /// The record of each.
    pub changes: Vec<TuningChange>,
    /// Why nothing applies, when nothing does.
    pub none_reason: Option<String>,
    /// The table's settings the run leaves out, each with why.
    pub skipped: Vec<TuningSkip>,
}

/// A table setting a run leaves out.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TuningSkip {
    /// The setting's stable name, as [`TunedSetting::name`].
    pub setting: String,
    /// Why, one of [`reason::NOT_SCRYER_FFMPEG`] and
    /// [`reason::FIELD_NOT_READ`].
    pub reason: String,
}

impl TuningChange {
    /// The record of the table setting `setting` on a pass that left it
    /// unset: the table never overrides a value a profile gave.
    pub fn of(setting: TunedSetting) -> Self {
        Self {
            setting: setting.name().to_string(),
            before: None,
            after: setting.value(),
            table_version: TABLE_VERSION,
        }
    }
}

impl Tuning {
    fn none(reason: &str) -> Self {
        Self {
            none_reason: Some(reason.to_string()),
            ..Self::default()
        }
    }
}

/// The table's settings for `encoder`, for a pass that sets no tune of its
/// own. `None` content means the profile does not choose by content type,
/// or the title's is not known: such a title gets the cells for every
/// title.
pub fn tune(input: &TuningInput, encoder: PlannedEncoder) -> Tuning {
    if input.expert {
        return Tuning::none(reason::EXPERT_PROFILE);
    }
    let Some(table) = TableEncoder::of(encoder).filter(|_| has_cells_for(encoder)) else {
        return Tuning::none(if input.content.is_none() && !input.content_unknown {
            reason::BY_CONTENT_OFF
        } else {
            reason::NONE_FOR_ENCODER
        });
    };
    let content = input.content.as_ref().map(|content| content.content_type);
    let mut tuning = Tuning::default();
    for cell in TABLE
        .iter()
        .filter(|cell| cell.encoder == table && cell.titles.include(content))
    {
        if tuning
            .settings
            .iter()
            .any(|set| set.name() == cell.setting.name())
        {
            continue;
        }
        tuning.settings.push(cell.setting);
        tuning.changes.push(TuningChange::of(cell.setting));
    }
    if tuning.settings.is_empty() {
        return Tuning::none(if content.is_some() {
            reason::NONE_FOR_CONTENT
        } else if input.content_unknown {
            reason::CONTENT_UNKNOWN
        } else {
            reason::BY_CONTENT_OFF
        });
    }
    tuning
}

/// The table's settings for a pass of `plan` on `encoder`, keeping only
/// those the run applies ([`RunChoices`]); the rest are named in
/// [`Tuning::skipped`] with why.
pub fn for_pass(plan: &TranscodePlan, encoder: PlannedEncoder, choices: RunChoices) -> Tuning {
    if plan.video.is_none() {
        return Tuning::none(reason::NO_VIDEO_ENCODE);
    }
    let mut tuning = tune(&TuningInput::of(plan), encoder);
    for setting in std::mem::take(&mut tuning.settings) {
        match setting.skip_reason(choices) {
            None => tuning.settings.push(setting),
            Some(why) => tuning.skipped.push(TuningSkip {
                setting: setting.name().to_string(),
                reason: why.to_string(),
            }),
        }
    }
    let skipped = &tuning.skipped;
    tuning
        .changes
        .retain(|change| !skipped.iter().any(|skip| skip.setting == change.setting));
    tuning
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn input(content: ContentType) -> TuningInput {
        TuningInput {
            content: Some(ContentClassification {
                content_type: content,
                evidence: Vec::new(),
            }),
            ..TuningInput::default()
        }
    }

    #[test]
    fn reasons_are_distinct_and_prefixed() {
        let set: HashSet<_> = reason::ALL.iter().collect();
        assert_eq!(set.len(), reason::ALL.len());
        for code in reason::ALL {
            assert!(code.starts_with("TRANSCODE_TUNING_"), "{code}");
        }
    }

    fn x265_for_anime() -> Vec<TunedSetting> {
        vec![TunedSetting::X265Tune {
            value: X265TuneValue::Animation,
        }]
    }

    fn x265_for_every_other_title() -> Vec<TunedSetting> {
        vec![TunedSetting::X265Sao { on: false }]
    }

    fn svt_av1_for_anime() -> Vec<TunedSetting> {
        vec![TunedSetting::SvtAv1VarianceBoostStrength { value: 1 }]
    }

    fn svt_av1_for_every_other_title() -> Vec<TunedSetting> {
        vec![TunedSetting::SvtAv1Tune {
            value: SvtAv1TuneValue::VisualQuality,
        }]
    }

    #[test]
    fn x265_tunes_anime_for_animation_and_turns_sao_off_for_the_rest() {
        for content in ContentType::ALL {
            let tuning = tune(&input(content), PlannedEncoder::X265);
            let expected = if content == ContentType::Anime {
                x265_for_anime()
            } else {
                x265_for_every_other_title()
            };
            assert_eq!(tuning.settings, expected, "{content:?}");
            assert_eq!(tuning.none_reason, None);
        }
        assert_eq!(
            tune(&input(ContentType::Anime), PlannedEncoder::X265).changes,
            vec![TuningChange {
                setting: "x265.tune".to_string(),
                before: None,
                after: "animation".to_string(),
                table_version: TABLE_VERSION,
            }]
        );
        assert_eq!(
            tune(&input(ContentType::Animation), PlannedEncoder::X265).changes,
            vec![TuningChange {
                setting: "x265.sao".to_string(),
                before: None,
                after: "off".to_string(),
                table_version: TABLE_VERSION,
            }]
        );
    }

    #[test]
    fn svt_av1_eases_variance_boost_for_anime_and_tunes_the_rest_for_visual_quality() {
        for content in ContentType::ALL {
            let tuning = tune(&input(content), PlannedEncoder::SvtAv1);
            let expected = if content == ContentType::Anime {
                svt_av1_for_anime()
            } else {
                svt_av1_for_every_other_title()
            };
            assert_eq!(tuning.settings, expected, "{content:?}");
        }
        assert_eq!(
            tune(&input(ContentType::Anime), PlannedEncoder::SvtAv1).changes,
            vec![TuningChange {
                setting: "svtav1.variance-boost-strength".to_string(),
                before: None,
                after: "1".to_string(),
                table_version: TABLE_VERSION,
            }]
        );
        assert_eq!(
            tune(&input(ContentType::Standard), PlannedEncoder::SvtAv1).changes,
            vec![TuningChange {
                setting: "svtav1.tune".to_string(),
                before: None,
                after: "visual_quality".to_string(),
                table_version: TABLE_VERSION,
            }]
        );
    }

    #[test]
    fn encoders_without_cells_say_none_applies() {
        for encoder in PlannedEncoder::ALL {
            if has_cells_for(encoder) {
                continue;
            }
            for content in ContentType::ALL {
                let tuning = tune(&input(content), encoder);
                assert!(tuning.settings.is_empty(), "{encoder:?}");
                assert_eq!(
                    tuning.none_reason.as_deref(),
                    Some(reason::NONE_FOR_ENCODER)
                );
            }
        }
    }

    #[test]
    fn an_expert_profile_gets_nothing() {
        let expert = TuningInput {
            expert: true,
            ..TuningInput::default()
        };
        let tuning = tune(&expert, PlannedEncoder::X265);
        assert!(tuning.settings.is_empty());
        assert_eq!(tuning.none_reason.as_deref(), Some(reason::EXPERT_PROFILE));
    }

    #[test]
    fn without_a_content_type_every_title_gets_the_base() {
        let unknown = TuningInput {
            content_unknown: true,
            ..TuningInput::default()
        };
        for input in [TuningInput::default(), unknown] {
            assert_eq!(
                tune(&input, PlannedEncoder::X265).settings,
                x265_for_every_other_title()
            );
            assert_eq!(
                tune(&input, PlannedEncoder::SvtAv1).settings,
                svt_av1_for_every_other_title()
            );
        }
    }

    #[test]
    fn an_encoder_without_cells_names_why_nothing_applies() {
        let unknown = TuningInput {
            content_unknown: true,
            ..TuningInput::default()
        };
        for encoder in PlannedEncoder::ALL {
            if has_cells_for(encoder) {
                continue;
            }
            assert_eq!(
                tune(&TuningInput::default(), encoder)
                    .none_reason
                    .as_deref(),
                Some(reason::BY_CONTENT_OFF),
                "{encoder:?}"
            );
            assert_eq!(
                tune(&unknown, encoder).none_reason.as_deref(),
                Some(reason::NONE_FOR_ENCODER),
                "{encoder:?}"
            );
        }
    }

    #[test]
    fn svt_av1_settings_need_scryer_ffmpeg_and_the_field() {
        let anime = TunedSetting::SvtAv1VarianceBoostStrength { value: 1 };
        let cases = [
            (false, false, Some(reason::NOT_SCRYER_FFMPEG)),
            (false, true, Some(reason::NOT_SCRYER_FFMPEG)),
            (true, false, Some(reason::FIELD_NOT_READ)),
            (true, true, None),
        ];
        for (scryer_ffmpeg, variance_boost, expected) in cases {
            let choices = RunChoices {
                scryer_ffmpeg,
                variance_boost,
                ..RunChoices::default()
            };
            assert_eq!(anime.skip_reason(choices), expected);
            let tune = TunedSetting::SvtAv1Tune {
                value: SvtAv1TuneValue::VisualQuality,
            };
            assert_eq!(
                tune.skip_reason(choices),
                (!scryer_ffmpeg).then_some(reason::NOT_SCRYER_FFMPEG)
            );
            let x265 = TunedSetting::X265Tune {
                value: X265TuneValue::Animation,
            };
            assert_eq!(x265.skip_reason(choices), None, "x265 needs no gate");
        }
    }

    #[test]
    fn x265_sao_needs_only_the_field() {
        let sao = TunedSetting::X265Sao { on: false };
        for scryer_ffmpeg in [false, true] {
            let choices = |x265_sao| RunChoices {
                scryer_ffmpeg,
                x265_sao,
                ..RunChoices::default()
            };
            assert_eq!(
                sao.skip_reason(choices(false)),
                Some(reason::FIELD_NOT_READ)
            );
            assert_eq!(sao.skip_reason(choices(true)), None);
        }
    }
}
