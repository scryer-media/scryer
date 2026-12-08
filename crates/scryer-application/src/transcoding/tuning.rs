//! Encoder settings chosen by a title's content type, on top of the
//! high-quality, efficient encode every profile gets.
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
pub const TABLE_VERSION: u32 = 1;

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

    /// Every reason.
    pub const ALL: &[&str] = &[
        EXPERT_PROFILE,
        NONE_FOR_ENCODER,
        NONE_FOR_CONTENT,
        BY_CONTENT_OFF,
        NO_VIDEO_ENCODE,
        CONTENT_UNKNOWN,
    ];
}

/// The value x265's `--tune` takes from the table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum X265TuneValue {
    Animation,
}

/// A setting the table sets on the pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "setting", rename_all = "snake_case")]
pub enum TunedSetting {
    /// x265 `--tune`.
    X265Tune { value: X265TuneValue },
    /// SVT-AV1 `variance-boost-strength`, 1 to 4.
    SvtAv1VarianceBoostStrength { value: u8 },
}

impl TunedSetting {
    /// The setting's stable name.
    pub fn name(self) -> &'static str {
        match self {
            Self::X265Tune { .. } => "x265.tune",
            Self::SvtAv1VarianceBoostStrength { .. } => "svtav1.variance-boost-strength",
        }
    }

    /// The pass field an executor must read for the setting to reach the
    /// encoder, by the names in [`scryer_transcode_command::fields`];
    /// `None` for a setting every executor reads.
    pub fn pass_field(self) -> Option<&'static str> {
        use scryer_transcode_command::fields;
        match self {
            Self::X265Tune { .. } => None,
            Self::SvtAv1VarianceBoostStrength { .. } => Some(fields::VARIANCE_BOOST),
        }
    }

    /// Whether an executor with `choices` reads the setting.
    fn read_with(self, choices: RunChoices) -> bool {
        match self {
            Self::X265Tune { .. } => true,
            Self::SvtAv1VarianceBoostStrength { .. } => choices.variance_boost,
        }
    }

    /// The value as the encoder spells it.
    pub fn value(self) -> String {
        match self {
            Self::X265Tune {
                value: X265TuneValue::Animation,
            } => "animation".to_string(),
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

/// One cell: what the table sets for an encoder and content type.
struct Cell {
    encoder: TableEncoder,
    content_type: ContentType,
    setting: TunedSetting,
}

/// The tuning table, version [`TABLE_VERSION`]. Each row cites its source.
///
/// SVT-AV1 rows: SVT-AV1-HDR v4.3.1 (421c659). Its defaults (tune PSNR,
/// variance boost strength 2 at octile 5, quantisation matrices on, AC
/// bias 1.0) are documented as tuned for animation and live action alike,
/// so only anime differs: `Docs/Appendix-Variance-Boost.md` says strength
/// 1 "tends to be best for simple, untextured, or smooth animation". No
/// tune and no curve are sent; for a PQ source the encoder picks the PQ
/// curve itself.
///
/// x265 rows: x265 4.2 (e444744), `doc/reST/presets.rst`, "Animation":
/// `--tune animation` "adjusts encoder settings to optimize the encode
/// quality for animation content without impacting the encode speed".
const TABLE: &[Cell] = &[
    Cell {
        encoder: TableEncoder::SvtAv1,
        content_type: ContentType::Anime,
        setting: TunedSetting::SvtAv1VarianceBoostStrength { value: 1 },
    },
    Cell {
        encoder: TableEncoder::X265,
        content_type: ContentType::Anime,
        setting: TunedSetting::X265Tune {
            value: X265TuneValue::Animation,
        },
    },
    Cell {
        encoder: TableEncoder::X265,
        content_type: ContentType::Animation,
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
    /// The table's settings left out because the run's executor does not
    /// read them, by name.
    pub skipped: Vec<String>,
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
/// own. `None` content means the profile does not choose by content type.
pub fn tune(input: &TuningInput, encoder: PlannedEncoder) -> Tuning {
    if input.expert {
        return Tuning::none(reason::EXPERT_PROFILE);
    }
    let Some(table) = TableEncoder::of(encoder).filter(|_| has_cells_for(encoder)) else {
        return Tuning::none(reason::NONE_FOR_ENCODER);
    };
    if input.content_unknown {
        return Tuning::none(reason::CONTENT_UNKNOWN);
    }
    let Some(content) = input.content.as_ref().map(|content| content.content_type) else {
        return Tuning::none(reason::BY_CONTENT_OFF);
    };
    let mut tuning = Tuning::default();
    for cell in TABLE
        .iter()
        .filter(|cell| cell.encoder == table && cell.content_type == content)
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
        return Tuning::none(reason::NONE_FOR_CONTENT);
    }
    tuning
}

/// The table's settings for a pass of `plan` on `encoder`, keeping only
/// those the run's executor reads ([`RunChoices`]); the rest are named in
/// [`Tuning::skipped`].
pub fn for_pass(plan: &TranscodePlan, encoder: PlannedEncoder, choices: RunChoices) -> Tuning {
    if plan.video.is_none() {
        return Tuning::none(reason::NO_VIDEO_ENCODE);
    }
    let mut tuning = tune(&TuningInput::of(plan), encoder);
    let (kept, left): (Vec<TunedSetting>, Vec<TunedSetting>) = std::mem::take(&mut tuning.settings)
        .into_iter()
        .partition(|setting| setting.read_with(choices));
    tuning.settings = kept;
    if !left.is_empty() {
        tuning.skipped = left
            .iter()
            .map(|setting| setting.name().to_string())
            .collect();
        tuning
            .changes
            .retain(|change| !tuning.skipped.contains(&change.setting));
    }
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

    #[test]
    fn x265_tunes_for_anime_and_animation_only() {
        for content in ContentType::ALL {
            let tuning = tune(&input(content), PlannedEncoder::X265);
            let animated = matches!(content, ContentType::Anime | ContentType::Animation);
            if animated {
                assert_eq!(
                    tuning.settings,
                    vec![TunedSetting::X265Tune {
                        value: X265TuneValue::Animation
                    }],
                    "{content:?}"
                );
                assert_eq!(
                    tuning.changes,
                    vec![TuningChange {
                        setting: "x265.tune".to_string(),
                        before: None,
                        after: "animation".to_string(),
                        table_version: TABLE_VERSION,
                    }]
                );
                assert_eq!(tuning.none_reason, None);
            } else {
                assert!(tuning.settings.is_empty(), "{content:?}");
                assert_eq!(
                    tuning.none_reason.as_deref(),
                    Some(reason::NONE_FOR_CONTENT)
                );
            }
        }
    }

    #[test]
    fn svt_av1_eases_variance_boost_for_anime_only() {
        for content in ContentType::ALL {
            let tuning = tune(&input(content), PlannedEncoder::SvtAv1);
            if content == ContentType::Anime {
                assert_eq!(
                    tuning.changes,
                    vec![TuningChange {
                        setting: "svtav1.variance-boost-strength".to_string(),
                        before: None,
                        after: "1".to_string(),
                        table_version: TABLE_VERSION,
                    }]
                );
            } else {
                assert!(tuning.settings.is_empty(), "{content:?}");
                assert_eq!(
                    tuning.none_reason.as_deref(),
                    Some(reason::NONE_FOR_CONTENT)
                );
            }
        }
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
    fn without_content_type_nothing_is_tuned() {
        let tuning = tune(&TuningInput::default(), PlannedEncoder::X265);
        assert!(tuning.changes.is_empty());
        assert_eq!(tuning.none_reason.as_deref(), Some(reason::BY_CONTENT_OFF));
    }
}
