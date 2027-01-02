//! The explanation a release decision records.
//!
//! Stored compressed in `release_decisions.explanation_json` and returned as
//! `ReleaseDecision.explanationJson`. Two document shapes exist:
//!
//! - an object explaining one candidate, which every decision writes;
//! - an array holding a parked release's scoring log alone. A pending release
//!   saved that before it kept a full explanation, and a decision about such a
//!   release copies what the pending row holds.
//!
//! Members are declared in the order the documents have always been written
//! in, so a stored document reads and writes back byte for byte. A value the
//! writer records as a name (download source kind, decision code, deciding
//! step, scoring entry kind, release source, parse disposition and family,
//! external id kind) is read into its enum; a name this release does not know
//! is kept as written. Members a later release added (`decided_by`, a scoring
//! entry's `kind`, `external_id_conflicts`, `external_announcement`) stay
//! absent when a document lacks them, and so do the sections of a document
//! that has only an announcement. A member no release wrote is refused, so
//! a document either reads back as stored or does not read.

use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{DownloadSourceKind, ReleaseDecidingStep, ScoringEntryKind};

use super::release_search::ReleaseAutoDecisionCode;

/// A closed set of names an explanation records for a value.
pub trait RecordedName: Sized + Copy {
    /// The name the writer records.
    fn recorded_name(self) -> &'static str;

    /// The value whose [`Self::recorded_name`] is exactly `name`.
    fn from_recorded_name(name: &str) -> Option<Self>;
}

/// A value an explanation records by name: the value, or the name as written
/// when this release does not know it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recorded<T> {
    Known(T),
    Unrecognized(String),
}

impl<T: RecordedName> Recorded<T> {
    /// The value named exactly `name`, or the name kept as written.
    pub fn from_name(name: &str) -> Self {
        match T::from_recorded_name(name) {
            Some(value) => Self::Known(value),
            None => Self::Unrecognized(name.to_owned()),
        }
    }

    /// The known value; `None` for a name this release does not know.
    pub fn known(&self) -> Option<T> {
        match self {
            Self::Known(value) => Some(*value),
            Self::Unrecognized(_) => None,
        }
    }
}

impl<T: RecordedName> From<T> for Recorded<T> {
    fn from(value: T) -> Self {
        Self::Known(value)
    }
}

impl<T: RecordedName> Serialize for Recorded<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Known(value) => serializer.serialize_str(value.recorded_name()),
            Self::Unrecognized(name) => serializer.serialize_str(name),
        }
    }
}

impl<'de, T: RecordedName> Deserialize<'de> for Recorded<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = std::borrow::Cow::<'de, str>::deserialize(deserializer)?;
        Ok(Self::from_name(&name))
    }
}

/// The explanation of one release decision.
#[derive(Clone, Debug, PartialEq)]
pub enum ReleaseDecisionExplanation {
    /// The explanation of one candidate.
    Release(Box<ReleaseExplanation>),
    /// A parked release's scoring log alone.
    ScoringLog(Vec<RecordedScoringEntry>),
}

impl ReleaseDecisionExplanation {
    /// The step that decided an automatic comparison, when the explanation
    /// records one. A recorded name is read the way it always was: trimmed
    /// and without regard to case.
    pub fn decided_by(&self) -> Option<ReleaseDecidingStep> {
        let Self::Release(explanation) = self else {
            return None;
        };
        match explanation
            .auto_decision
            .as_ref()?
            .decided_by
            .as_ref()?
            .as_ref()?
        {
            Recorded::Known(step) => Some(*step),
            Recorded::Unrecognized(name) => ReleaseDecidingStep::parse(name),
        }
    }

    /// This explanation with `announcement` recorded on it. A scoring log
    /// alone has nowhere to keep one and is returned unchanged.
    pub(crate) fn with_announcement(self, announcement: RecordedAnnouncement) -> Self {
        match self {
            Self::Release(mut explanation) => {
                explanation.external_announcement = Some(Some(announcement));
                Self::Release(explanation)
            }
            Self::ScoringLog(log) => Self::ScoringLog(log),
        }
    }
}

impl Serialize for ReleaseDecisionExplanation {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Release(explanation) => explanation.serialize(serializer),
            Self::ScoringLog(log) => log.serialize(serializer),
        }
    }
}

impl<'de> Deserialize<'de> for ReleaseDecisionExplanation {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ShapeVisitor;

        impl<'de> Visitor<'de> for ShapeVisitor {
            type Value = ReleaseDecisionExplanation;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a release explanation object or a scoring log array")
            }

            fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
                ReleaseExplanation::deserialize(serde::de::value::MapAccessDeserializer::new(map))
                    .map(|explanation| ReleaseDecisionExplanation::Release(Box::new(explanation)))
            }

            fn visit_seq<A: SeqAccess<'de>>(self, seq: A) -> Result<Self::Value, A::Error> {
                Vec::<RecordedScoringEntry>::deserialize(
                    serde::de::value::SeqAccessDeserializer::new(seq),
                )
                .map(ReleaseDecisionExplanation::ScoringLog)
            }
        }

        deserializer.deserialize_any(ShapeVisitor)
    }
}

/// A member the writer records as a value or `null`: absent when a document
/// lacks it, `Some(None)` for `null`.
pub type Nullable<T> = Option<Option<T>>;

/// The explanation of one candidate.
///
/// Every member is optional so that a document holding only some of them
/// reads and writes back as it is: the writer always records all of them,
/// except those a later release added.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseExplanation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) candidate: Option<RecordedCandidate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) auto_decision: Option<RecordedAutoDecision>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) quality_profile_decision: Option<RecordedQualityDecision>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) parsed: Nullable<RecordedParse>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) external_announcement: Nullable<RecordedAnnouncement>,
}

/// Where the candidate came from.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedCandidate {
    /// The indexer's name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) source: Option<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) source_kind: Nullable<Recorded<DownloadSourceKind>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) guid: Nullable<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) download_url_present: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) link_present: Option<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) external_id_conflicts: Nullable<Vec<RecordedExternalIdConflict>>,
}

/// An id the indexer reported that disagrees with the title's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedExternalIdConflict {
    pub(crate) kind: Recorded<ExternalIdKind>,
    pub(crate) expected: String,
    pub(crate) actual: String,
}

/// The kind of id an external id conflict compares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalIdKind {
    Tvdb,
    Tmdb,
    Imdb,
}

impl RecordedName for ExternalIdKind {
    fn recorded_name(self) -> &'static str {
        match self {
            Self::Tvdb => "tvdb",
            Self::Tmdb => "tmdb",
            Self::Imdb => "imdb",
        }
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        match name {
            "tvdb" => Some(Self::Tvdb),
            "tmdb" => Some(Self::Tmdb),
            "imdb" => Some(Self::Imdb),
            _ => None,
        }
    }
}

/// The automatic decision the candidate was annotated with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedAutoDecision {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) eligible: Nullable<bool>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) code: Nullable<Recorded<ReleaseAutoDecisionCode>>,
    /// The sentence the code had when the decision was recorded.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) summary: Nullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) decided_by: Nullable<Recorded<ReleaseDecidingStep>>,
}

/// The quality profile's verdict on the candidate.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedQualityDecision {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) allowed: Nullable<bool>,
    /// Codes of the rules that rejected the release, as the rules name them.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) block_codes: Nullable<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) release_score: Nullable<i32>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) preference_score: Nullable<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) scoring_log: Option<Vec<RecordedScoringEntry>>,
}

/// One step of a scoring log.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedScoringEntry {
    /// The scoring rule's code, as the rule names it.
    pub(crate) code: String,
    pub(crate) delta: i32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) kind: Option<Recorded<ScoringEntryKind>>,
}

/// What the release name parsed to.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedParse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) raw_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) normalized_title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) normalized_title_variants: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) year: Nullable<i32>,
    /// The quality the parser read, as it names it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) quality: Nullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) source: Nullable<Recorded<scryer_release_parser::ReleaseSource>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) release_group: Nullable<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) disposition: Option<Recorded<scryer_release_parser::ParseDisposition>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parse_family: Option<Recorded<scryer_release_parser::ParseFamily>>,
    /// Written as the parser's `f32` widened to `f64`, and kept that way.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parse_confidence: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) is_ambiguous: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) parse_hints: Option<Vec<String>>,
}

/// The announcement an external release arrived with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecordedAnnouncement {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) flags: Option<Vec<String>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) tvdb_id: Nullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) tmdb_id: Nullable<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::present_or_null"
    )]
    pub(crate) imdb_id: Nullable<String>,
}

impl RecordedName for DownloadSourceKind {
    fn recorded_name(self) -> &'static str {
        self.as_str()
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        Self::parse(name).filter(|kind| kind.as_str() == name)
    }
}

impl RecordedName for ReleaseAutoDecisionCode {
    fn recorded_name(self) -> &'static str {
        self.as_str()
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        Self::parse(name).filter(|code| code.as_str() == name)
    }
}

impl RecordedName for ReleaseDecidingStep {
    fn recorded_name(self) -> &'static str {
        self.as_str()
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        Self::parse(name).filter(|step| step.as_str() == name)
    }
}

impl RecordedName for ScoringEntryKind {
    fn recorded_name(self) -> &'static str {
        self.as_str()
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        match name {
            "score_contribution" => Some(Self::ScoreContribution),
            "mandatory_rejection" => Some(Self::MandatoryRejection),
            "final_score_rejection" => Some(Self::FinalScoreRejection),
            _ => None,
        }
    }
}

/// The parser enums are recorded by their Rust variant names.
impl RecordedName for scryer_release_parser::ReleaseSource {
    fn recorded_name(self) -> &'static str {
        use scryer_release_parser::ReleaseSource as Source;
        match self {
            Source::WebDl => "WebDl",
            Source::WebRip => "WebRip",
            Source::BluRay => "BluRay",
            Source::BrDisk => "BrDisk",
            Source::Dvd => "Dvd",
            Source::Hdtv => "Hdtv",
            Source::Cam => "Cam",
            Source::Telesync => "Telesync",
            Source::Telecine => "Telecine",
            Source::DvdScr => "DvdScr",
            Source::Workprint => "Workprint",
        }
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        use scryer_release_parser::ReleaseSource as Source;
        match name {
            "WebDl" => Some(Source::WebDl),
            "WebRip" => Some(Source::WebRip),
            "BluRay" => Some(Source::BluRay),
            "BrDisk" => Some(Source::BrDisk),
            "Dvd" => Some(Source::Dvd),
            "Hdtv" => Some(Source::Hdtv),
            "Cam" => Some(Source::Cam),
            "Telesync" => Some(Source::Telesync),
            "Telecine" => Some(Source::Telecine),
            "DvdScr" => Some(Source::DvdScr),
            "Workprint" => Some(Source::Workprint),
            _ => None,
        }
    }
}

impl RecordedName for scryer_release_parser::ParseDisposition {
    fn recorded_name(self) -> &'static str {
        use scryer_release_parser::ParseDisposition as Disposition;
        match self {
            Disposition::Parsed => "Parsed",
            Disposition::Ambiguous => "Ambiguous",
            Disposition::Unparseable => "Unparseable",
        }
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        use scryer_release_parser::ParseDisposition as Disposition;
        match name {
            "Parsed" => Some(Disposition::Parsed),
            "Ambiguous" => Some(Disposition::Ambiguous),
            "Unparseable" => Some(Disposition::Unparseable),
            _ => None,
        }
    }
}

impl RecordedName for scryer_release_parser::ParseFamily {
    fn recorded_name(self) -> &'static str {
        use scryer_release_parser::ParseFamily as Family;
        match self {
            Family::Movie => "Movie",
            Family::StandardEpisode => "StandardEpisode",
            Family::DailyEpisode => "DailyEpisode",
            Family::AnimeAbsolute => "AnimeAbsolute",
            Family::SeasonPack => "SeasonPack",
            Family::EpisodeRangePack => "EpisodeRangePack",
            Family::Special => "Special",
            Family::Unknown => "Unknown",
        }
    }

    fn from_recorded_name(name: &str) -> Option<Self> {
        use scryer_release_parser::ParseFamily as Family;
        match name {
            "Movie" => Some(Family::Movie),
            "StandardEpisode" => Some(Family::StandardEpisode),
            "DailyEpisode" => Some(Family::DailyEpisode),
            "AnimeAbsolute" => Some(Family::AnimeAbsolute),
            "SeasonPack" => Some(Family::SeasonPack),
            "EpisodeRangePack" => Some(Family::EpisodeRangePack),
            "Special" => Some(Family::Special),
            "Unknown" => Some(Family::Unknown),
            _ => None,
        }
    }
}

impl RecordedAnnouncement {
    /// The announcement a candidate carries in its `external_announcement`
    /// extra, as the external release intake wrote it: its flags and ids.
    pub(crate) fn from_extra(value: &serde_json::Value) -> Self {
        let id = |key: &str| {
            Some(
                value
                    .get(key)
                    .and_then(serde_json::Value::as_str)
                    .map(str::to_owned),
            )
        };
        Self {
            flags: Some(
                value
                    .get("flags")
                    .and_then(serde_json::Value::as_array)
                    .map(|flags| {
                        flags
                            .iter()
                            .filter_map(serde_json::Value::as_str)
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default(),
            ),
            tvdb_id: id("tvdb_id"),
            tmdb_id: id("tmdb_id"),
            imdb_id: id("imdb_id"),
        }
    }
}

impl RecordedScoringEntry {
    /// The entry the scoring log of a quality decision records.
    pub(crate) fn of(entry: &crate::ScoringEntry) -> Self {
        Self {
            code: entry.code.clone(),
            delta: entry.delta,
            kind: Some(Recorded::Known(entry.kind)),
        }
    }
}

impl RecordedExternalIdConflict {
    /// The conflicts a candidate carries in its external id conflicts extra,
    /// as release search wrote them.
    pub(crate) fn list_from_extra(value: &serde_json::Value) -> Vec<Self> {
        value
            .as_array()
            .map(|conflicts| {
                conflicts
                    .iter()
                    .filter_map(|conflict| {
                        let text = |key: &str| {
                            conflict
                                .get(key)
                                .and_then(serde_json::Value::as_str)
                                .map(str::to_owned)
                        };
                        Some(Self {
                            kind: Recorded::from_name(conflict.get("kind")?.as_str()?),
                            expected: text("expected")?,
                            actual: text("actual")?,
                        })
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[cfg(all(test, unit_test_group = "5"))]
#[path = "decision_explanation_tests.rs"]
mod tests;
