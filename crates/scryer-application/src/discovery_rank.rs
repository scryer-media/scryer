//! Typed discovery rank components and the top reason derived from them.
//!
//! SMG explains each discovery item's rank with a list of components. Each
//! component carries a [`DiscoveryRankComponentKind`], an optional
//! [`DiscoveryRankComponentSource`] and a value. Scryer keeps that list only
//! as a packed blob read one item at a time; the live item row keeps one
//! [`DiscoveryTopReason`] derived from it when the run is stored.
//!
//! # Codes
//!
//! Every enum here has one conversion to and from SMG's wire value and one to
//! and from its stored code. Stored codes are persisted and never reused:
//! a new variant takes the next free code.
//!
//! # Top reason rule
//!
//! [`derive_discovery_top_reason`] reads the components in four tiers and
//! answers from the first tier that has a reason. Values in different tiers
//! are on different scales, so they are never compared across tiers.
//!
//! 1. **Related-title evidence lanes**, each on 0 to 1: `RELATED_EDGE`
//!    ([`DiscoveryTopReason::DirectRelation`]), `RELATED_STRUCTURAL`
//!    ([`DiscoveryTopReason::SharedCollectionOrCreators`]), `RELATED_TASTE`
//!    ([`DiscoveryTopReason::SimilarTaste`]), `RELATED_OVERLAP`
//!    ([`DiscoveryTopReason::SharedGenresAndTags`]) and `RELATED_SEMANTIC`
//!    ([`DiscoveryTopReason::SimilarStory`]). The popularity tilt and the
//!    combined evidence are not reasons.
//! 2. **Library relations**, by presence in this order, most specific
//!    statement first: `COLLECTION_MEMBER_RANK`
//!    ([`DiscoveryTopReason::SameCollection`]), `ASSERTION` from any source
//!    but Trakt ([`DiscoveryTopReason::DirectRelation`]), then `ASSERTION`
//!    from Trakt ([`DiscoveryTopReason::AudienceOverlap`]). Their values are
//!    on unrelated scales (SMG's collection member rank is 100 or more, an
//!    assertion is its tier times its confidence), so they are not compared.
//! 3. **Feed membership**, by presence in this order: `CURATED`
//!    ([`DiscoveryTopReason::Curated`]), `RELEASE_WINDOW`
//!    ([`DiscoveryTopReason::NewRelease`]), then any of `CHART_HEAT`,
//!    `MAL_STATISTICS_TOTAL` or `MAL_STATISTICS_PLAN_TO_WATCH`
//!    ([`DiscoveryTopReason::Charting`]).
//! 4. **Popularity**: `BASE_RANK` ([`DiscoveryTopReason::Popular`]).
//!
//! In tier 1 the lane with the largest value wins. Tiers 2 and 3 go by the
//! order above, whatever the values. A tie goes to the lower kind code, then
//! to the lower source code (no source first).
//! In every tier a component counts only when its value is finite and above
//! zero. No counting component in any tier gives no reason.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// What one SMG rank component measures. SMG's `DiscoveryRankComponentKind`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DiscoveryRankComponentKind {
    /// Final blended score of a related-title candidate.
    RelatedScore,
    /// Related-title lane: a provider relation edge to the subject.
    RelatedEdge,
    /// Related-title lane: shared collection, creators or studio.
    RelatedStructural,
    /// Related-title lane: calibrated taste similarity.
    RelatedTaste,
    /// Related-title lane: shared tags and genres.
    RelatedOverlap,
    /// Related-title lane: semantic similarity of the descriptions.
    RelatedSemantic,
    /// Related-title popularity tilt; not evidence of relation.
    RelatedPopularity,
    /// Combined related-title evidence before the popularity tilt.
    RelatedEvidence,
    /// Narrative-axis taste score.
    TasteNarrative,
    /// Experience-axis taste score.
    TasteExperience,
    /// Taste grade.
    TasteGrade,
    /// Taste tier multiplier.
    TasteTierWeight,
    /// Slot the diversification pass placed the candidate in.
    DiversifySlot,
    /// Objective value the candidate won its slot with.
    DiversifyObjective,
    /// Largest redundancy with an already-placed candidate.
    DiversifyMaxRedundancy,
    /// Redundancy with one already-placed title.
    DiversifyRedundantWith,
    /// The target's own popularity base rank.
    BaseRank,
    /// Score of a relation assertion linking the target to a library title.
    Assertion,
    /// Popularity discount applied to a co-watch relation.
    PopularityDiscount,
    /// Rank of the target within a collection a library title belongs to.
    CollectionMemberRank,
    /// Chart heat of a charted title.
    ChartHeat,
    /// MyAnimeList member count.
    MalStatisticsTotal,
    /// MyAnimeList plan-to-watch count.
    MalStatisticsPlanToWatch,
    /// Penalty for a high MyAnimeList dropped ratio.
    MalStatisticsDroppedPenalty,
    /// Confidence of a chart entry's title match.
    MatchConfidence,
    /// Recency score of a newly released title.
    ReleaseWindow,
    /// Editorial position score of a curated list entry.
    Curated,
    /// IMDb rating signal.
    ImdbRating,
    /// Unique-instance demand signal.
    Demand,
    /// Strength of a relation edge.
    RelationStrength,
    /// Agreement bonus for several sources asserting a relation.
    SourceAgreement,
    /// A kind this release does not know, from SMG or from storage.
    Unknown,
}

impl DiscoveryRankComponentKind {
    /// Every kind, in stored-code order.
    pub const ALL: [Self; 32] = [
        Self::RelatedScore,
        Self::RelatedEdge,
        Self::RelatedStructural,
        Self::RelatedTaste,
        Self::RelatedOverlap,
        Self::RelatedSemantic,
        Self::RelatedPopularity,
        Self::RelatedEvidence,
        Self::TasteNarrative,
        Self::TasteExperience,
        Self::TasteGrade,
        Self::TasteTierWeight,
        Self::DiversifySlot,
        Self::DiversifyObjective,
        Self::DiversifyMaxRedundancy,
        Self::DiversifyRedundantWith,
        Self::BaseRank,
        Self::Assertion,
        Self::PopularityDiscount,
        Self::CollectionMemberRank,
        Self::ChartHeat,
        Self::MalStatisticsTotal,
        Self::MalStatisticsPlanToWatch,
        Self::MalStatisticsDroppedPenalty,
        Self::MatchConfidence,
        Self::ReleaseWindow,
        Self::Curated,
        Self::ImdbRating,
        Self::Demand,
        Self::RelationStrength,
        Self::SourceAgreement,
        Self::Unknown,
    ];

    /// Stored code. Never reused.
    pub const fn code(self) -> u8 {
        match self {
            Self::RelatedScore => 1,
            Self::RelatedEdge => 2,
            Self::RelatedStructural => 3,
            Self::RelatedTaste => 4,
            Self::RelatedOverlap => 5,
            Self::RelatedSemantic => 6,
            Self::RelatedPopularity => 7,
            Self::RelatedEvidence => 8,
            Self::TasteNarrative => 9,
            Self::TasteExperience => 10,
            Self::TasteGrade => 11,
            Self::TasteTierWeight => 12,
            Self::DiversifySlot => 13,
            Self::DiversifyObjective => 14,
            Self::DiversifyMaxRedundancy => 15,
            Self::DiversifyRedundantWith => 16,
            Self::BaseRank => 17,
            Self::Assertion => 18,
            Self::PopularityDiscount => 19,
            Self::CollectionMemberRank => 20,
            Self::ChartHeat => 21,
            Self::MalStatisticsTotal => 22,
            Self::MalStatisticsPlanToWatch => 23,
            Self::MalStatisticsDroppedPenalty => 24,
            Self::MatchConfidence => 25,
            Self::ReleaseWindow => 26,
            Self::Curated => 27,
            Self::ImdbRating => 28,
            Self::Demand => 29,
            Self::RelationStrength => 30,
            Self::SourceAgreement => 31,
            Self::Unknown => 255,
        }
    }

    /// Reads a stored code; a code this release does not know is `Unknown`.
    pub fn from_code(code: u8) -> Self {
        Self::ALL
            .into_iter()
            .find(|kind| kind.code() == code)
            .unwrap_or(Self::Unknown)
    }

    /// SMG's wire value.
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::RelatedScore => "RELATED_SCORE",
            Self::RelatedEdge => "RELATED_EDGE",
            Self::RelatedStructural => "RELATED_STRUCTURAL",
            Self::RelatedTaste => "RELATED_TASTE",
            Self::RelatedOverlap => "RELATED_OVERLAP",
            Self::RelatedSemantic => "RELATED_SEMANTIC",
            Self::RelatedPopularity => "RELATED_POPULARITY",
            Self::RelatedEvidence => "RELATED_EVIDENCE",
            Self::TasteNarrative => "TASTE_NARRATIVE",
            Self::TasteExperience => "TASTE_EXPERIENCE",
            Self::TasteGrade => "TASTE_GRADE",
            Self::TasteTierWeight => "TASTE_TIER_WEIGHT",
            Self::DiversifySlot => "DIVERSIFY_SLOT",
            Self::DiversifyObjective => "DIVERSIFY_OBJECTIVE",
            Self::DiversifyMaxRedundancy => "DIVERSIFY_MAX_REDUNDANCY",
            Self::DiversifyRedundantWith => "DIVERSIFY_REDUNDANT_WITH",
            Self::BaseRank => "BASE_RANK",
            Self::Assertion => "ASSERTION",
            Self::PopularityDiscount => "POPULARITY_DISCOUNT",
            Self::CollectionMemberRank => "COLLECTION_MEMBER_RANK",
            Self::ChartHeat => "CHART_HEAT",
            Self::MalStatisticsTotal => "MAL_STATISTICS_TOTAL",
            Self::MalStatisticsPlanToWatch => "MAL_STATISTICS_PLAN_TO_WATCH",
            Self::MalStatisticsDroppedPenalty => "MAL_STATISTICS_DROPPED_PENALTY",
            Self::MatchConfidence => "MATCH_CONFIDENCE",
            Self::ReleaseWindow => "RELEASE_WINDOW",
            Self::Curated => "CURATED",
            Self::ImdbRating => "IMDB_RATING",
            Self::Demand => "DEMAND",
            Self::RelationStrength => "RELATION_STRENGTH",
            Self::SourceAgreement => "SOURCE_AGREEMENT",
            Self::Unknown => "UNKNOWN",
        }
    }

    /// Reads SMG's wire value; a value this release does not know is
    /// `Unknown`.
    pub fn from_wire(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_wire() == value)
            .unwrap_or(Self::Unknown)
    }
}

impl Serialize for DiscoveryRankComponentKind {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_wire())
    }
}

impl<'de> Deserialize<'de> for DiscoveryRankComponentKind {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Ok(Self::from_wire(&value))
    }
}

/// Where the evidence behind a rank component came from. SMG's
/// `DiscoveryRankComponentSource`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DiscoveryRankComponentSource {
    /// The target's own signals.
    Target,
    /// A TMDB collection a library title belongs to.
    TmdbCollection,
    /// AniDB.
    Anidb,
    /// AniList.
    Anilist,
    /// MyAnimeList.
    Mal,
    /// TMDB.
    Tmdb,
    /// TheTVDB.
    Tvdb,
    /// Trakt.
    Trakt,
    /// A source this release does not know, from SMG or from storage.
    Other,
}

impl DiscoveryRankComponentSource {
    /// Every source, in stored-code order.
    pub const ALL: [Self; 9] = [
        Self::Target,
        Self::TmdbCollection,
        Self::Anidb,
        Self::Anilist,
        Self::Mal,
        Self::Tmdb,
        Self::Tvdb,
        Self::Trakt,
        Self::Other,
    ];

    /// Stored code. Zero is reserved for "no source". Never reused.
    pub const fn code(self) -> u8 {
        match self {
            Self::Target => 1,
            Self::TmdbCollection => 2,
            Self::Anidb => 3,
            Self::Anilist => 4,
            Self::Mal => 5,
            Self::Tmdb => 6,
            Self::Tvdb => 7,
            Self::Trakt => 8,
            Self::Other => 255,
        }
    }

    /// Reads a stored code: zero is no source, a code this release does not
    /// know is `Other`.
    pub fn from_code(code: u8) -> Option<Self> {
        if code == 0 {
            return None;
        }
        Some(
            Self::ALL
                .into_iter()
                .find(|source| source.code() == code)
                .unwrap_or(Self::Other),
        )
    }

    /// SMG's wire value.
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::Target => "TARGET",
            Self::TmdbCollection => "TMDB_COLLECTION",
            Self::Anidb => "ANIDB",
            Self::Anilist => "ANILIST",
            Self::Mal => "MAL",
            Self::Tmdb => "TMDB",
            Self::Tvdb => "TVDB",
            Self::Trakt => "TRAKT",
            Self::Other => "OTHER",
        }
    }

    /// Reads SMG's wire value; a value this release does not know is `Other`.
    pub fn from_wire(value: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|source| source.as_wire() == value)
            .unwrap_or(Self::Other)
    }
}

impl Serialize for DiscoveryRankComponentSource {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.as_wire())
    }
}

impl<'de> Deserialize<'de> for DiscoveryRankComponentSource {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = <std::borrow::Cow<'de, str>>::deserialize(deserializer)?;
        Ok(Self::from_wire(&value))
    }
}

/// One contribution to SMG's ranking of a discovery title: SMG's
/// `DiscoveryRankComponent` as Scryer reads it.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryRankComponent {
    pub kind: DiscoveryRankComponentKind,
    #[serde(default)]
    pub source: Option<DiscoveryRankComponentSource>,
    pub value: f64,
}

/// Why a recommended discovery item is there: the strongest reason its rank
/// components give. See the module documentation for the rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiscoveryTopReason {
    /// A provider relates it to a title in the library.
    DirectRelation,
    /// People who watch a library title also watch it.
    AudienceOverlap,
    /// It belongs to a collection a library title belongs to.
    SameCollection,
    /// It shares a collection, creators or studio with the subject.
    SharedCollectionOrCreators,
    /// It matches the library's taste.
    SimilarTaste,
    /// It shares genres and tags with the subject.
    SharedGenresAndTags,
    /// Its story resembles the subject's.
    SimilarStory,
    /// It is popular.
    Popular,
    /// It is on a chart.
    Charting,
    /// It was released recently.
    NewRelease,
    /// An editor picked it.
    Curated,
}

impl DiscoveryTopReason {
    /// Every reason, in stored-code order.
    pub const ALL: [Self; 11] = [
        Self::DirectRelation,
        Self::AudienceOverlap,
        Self::SameCollection,
        Self::SharedCollectionOrCreators,
        Self::SimilarTaste,
        Self::SharedGenresAndTags,
        Self::SimilarStory,
        Self::Popular,
        Self::Charting,
        Self::NewRelease,
        Self::Curated,
    ];

    /// Stored code. Never reused.
    pub const fn code(self) -> i16 {
        match self {
            Self::DirectRelation => 1,
            Self::AudienceOverlap => 2,
            Self::SameCollection => 3,
            Self::SharedCollectionOrCreators => 4,
            Self::SimilarTaste => 5,
            Self::SharedGenresAndTags => 6,
            Self::SimilarStory => 7,
            Self::Popular => 8,
            Self::Charting => 9,
            Self::NewRelease => 10,
            Self::Curated => 11,
        }
    }

    /// Reads a stored code. A code this release does not know reads as no
    /// reason: the item is still shown, without a line explaining it.
    pub fn from_code(code: i16) -> Option<Self> {
        Self::ALL.into_iter().find(|reason| reason.code() == code)
    }

    /// Reads an optional stored column value.
    pub fn from_stored(code: Option<i32>) -> Option<Self> {
        code.and_then(|code| i16::try_from(code).ok())
            .and_then(Self::from_code)
    }
}

/// Serde form of an optional top reason inside cached item payloads: its
/// stored code, with an unknown code read as no reason.
pub mod top_reason_code_serde {
    use super::DiscoveryTopReason;
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(
        value: &Option<DiscoveryTopReason>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(reason) => serializer.serialize_some(&reason.code()),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<DiscoveryTopReason>, D::Error> {
        let code = Option::<i64>::deserialize(deserializer)?;
        Ok(code
            .and_then(|code| i16::try_from(code).ok())
            .and_then(DiscoveryTopReason::from_code))
    }
}

/// The tier of the top reason rule a component belongs to, with the reason it
/// gives. `None` for components that are never a reason.
fn component_reason(component: &DiscoveryRankComponent) -> Option<(u8, DiscoveryTopReason)> {
    use DiscoveryRankComponentKind as Kind;
    match component.kind {
        Kind::RelatedEdge => Some((1, DiscoveryTopReason::DirectRelation)),
        Kind::RelatedStructural => Some((1, DiscoveryTopReason::SharedCollectionOrCreators)),
        Kind::RelatedTaste => Some((1, DiscoveryTopReason::SimilarTaste)),
        Kind::RelatedOverlap => Some((1, DiscoveryTopReason::SharedGenresAndTags)),
        Kind::RelatedSemantic => Some((1, DiscoveryTopReason::SimilarStory)),
        Kind::Assertion => match component.source {
            Some(DiscoveryRankComponentSource::Trakt) => {
                Some((2, DiscoveryTopReason::AudienceOverlap))
            }
            Some(
                DiscoveryRankComponentSource::Target
                | DiscoveryRankComponentSource::TmdbCollection
                | DiscoveryRankComponentSource::Anidb
                | DiscoveryRankComponentSource::Anilist
                | DiscoveryRankComponentSource::Mal
                | DiscoveryRankComponentSource::Tmdb
                | DiscoveryRankComponentSource::Tvdb
                | DiscoveryRankComponentSource::Other,
            )
            | None => Some((2, DiscoveryTopReason::DirectRelation)),
        },
        Kind::CollectionMemberRank => Some((2, DiscoveryTopReason::SameCollection)),
        Kind::Curated => Some((3, DiscoveryTopReason::Curated)),
        Kind::ReleaseWindow => Some((3, DiscoveryTopReason::NewRelease)),
        Kind::ChartHeat | Kind::MalStatisticsTotal | Kind::MalStatisticsPlanToWatch => {
            Some((3, DiscoveryTopReason::Charting))
        }
        Kind::BaseRank => Some((4, DiscoveryTopReason::Popular)),
        Kind::RelatedScore
        | Kind::RelatedPopularity
        | Kind::RelatedEvidence
        | Kind::TasteNarrative
        | Kind::TasteExperience
        | Kind::TasteGrade
        | Kind::TasteTierWeight
        | Kind::DiversifySlot
        | Kind::DiversifyObjective
        | Kind::DiversifyMaxRedundancy
        | Kind::DiversifyRedundantWith
        | Kind::PopularityDiscount
        | Kind::MalStatisticsDroppedPenalty
        | Kind::MatchConfidence
        | Kind::ImdbRating
        | Kind::Demand
        | Kind::RelationStrength
        | Kind::SourceAgreement
        | Kind::Unknown => None,
    }
}

/// Order of the reasons in tiers 2 and 3, which decide by precedence: lower
/// comes first. Tier 1 and tier 4 reasons never use it.
fn reason_precedence(reason: DiscoveryTopReason) -> u8 {
    match reason {
        DiscoveryTopReason::SameCollection | DiscoveryTopReason::Curated => 0,
        DiscoveryTopReason::DirectRelation | DiscoveryTopReason::NewRelease => 1,
        DiscoveryTopReason::AudienceOverlap | DiscoveryTopReason::Charting => 2,
        DiscoveryTopReason::SharedCollectionOrCreators
        | DiscoveryTopReason::SimilarTaste
        | DiscoveryTopReason::SharedGenresAndTags
        | DiscoveryTopReason::SimilarStory
        | DiscoveryTopReason::Popular => u8::MAX,
    }
}

/// Derives an item's top reason from its rank components. See the module
/// documentation for the rule.
pub fn derive_discovery_top_reason(
    components: &[DiscoveryRankComponent],
) -> Option<DiscoveryTopReason> {
    struct Best {
        tier: u8,
        value: f64,
        kind_code: u8,
        source_code: u8,
        reason: DiscoveryTopReason,
    }
    let mut best: Option<Best> = None;
    for component in components {
        if !component.value.is_finite() || component.value <= 0.0 {
            continue;
        }
        let Some((tier, reason)) = component_reason(component) else {
            continue;
        };
        let candidate = Best {
            tier,
            // Tiers 2 and 3 decide by precedence, not value: a smaller key
            // wins there, so the precedence is negated into the value slot.
            value: if tier == 2 || tier == 3 {
                -f64::from(reason_precedence(reason))
            } else {
                component.value
            },
            kind_code: component.kind.code(),
            source_code: component.source.map_or(0, |source| source.code()),
            reason,
        };
        let replace = match &best {
            None => true,
            Some(current) => better_in_tier(&candidate, current),
        };
        if replace {
            best = Some(candidate);
        }
    }

    /// A lower tier wins; within a tier the larger value (the negated
    /// precedence in tiers 2 and 3), then the lower kind
    /// code, then the lower source code. Values are finite here.
    fn better_in_tier(candidate: &Best, current: &Best) -> bool {
        if candidate.tier != current.tier {
            return candidate.tier < current.tier;
        }
        match candidate.value.partial_cmp(&current.value) {
            Some(std::cmp::Ordering::Greater) => true,
            Some(std::cmp::Ordering::Less) => false,
            Some(std::cmp::Ordering::Equal) | None => {
                (candidate.kind_code, candidate.source_code)
                    < (current.kind_code, current.source_code)
            }
        }
    }

    best.map(|best| best.reason)
}

#[cfg(test)]
mod tests {
    use super::*;
    use DiscoveryRankComponentKind as Kind;
    use DiscoveryRankComponentSource as Source;

    fn component(kind: Kind, source: Option<Source>, value: f64) -> DiscoveryRankComponent {
        DiscoveryRankComponent {
            kind,
            source,
            value,
        }
    }

    #[test]
    fn kind_codes_and_wire_values_are_distinct_and_round_trip() {
        let mut codes = std::collections::HashSet::new();
        let mut wires = std::collections::HashSet::new();
        for kind in Kind::ALL {
            assert!(codes.insert(kind.code()), "duplicate code {:?}", kind);
            assert!(wires.insert(kind.as_wire()), "duplicate wire {:?}", kind);
            assert_eq!(Kind::from_code(kind.code()), kind);
            assert_eq!(Kind::from_wire(kind.as_wire()), kind);
        }
        assert_eq!(Kind::from_code(0), Kind::Unknown);
        assert_eq!(Kind::from_code(200), Kind::Unknown);
        assert_eq!(Kind::from_wire("FIXTURE_FUTURE_KIND"), Kind::Unknown);
        assert_eq!(Kind::RelatedScore.code(), 1);
        assert_eq!(Kind::SourceAgreement.code(), 31);
        assert_eq!(Kind::Unknown.code(), 255);
    }

    #[test]
    fn source_codes_and_wire_values_are_distinct_and_round_trip() {
        let mut codes = std::collections::HashSet::new();
        for source in Source::ALL {
            assert_ne!(source.code(), 0);
            assert!(codes.insert(source.code()));
            assert_eq!(Source::from_code(source.code()), Some(source));
            assert_eq!(Source::from_wire(source.as_wire()), source);
        }
        assert_eq!(Source::from_code(0), None);
        assert_eq!(Source::from_code(77), Some(Source::Other));
        assert_eq!(Source::from_wire("FIXTURE_FUTURE_SOURCE"), Source::Other);
    }

    #[test]
    fn top_reason_codes_round_trip_and_unknown_reads_as_none() {
        let mut codes = std::collections::HashSet::new();
        for reason in DiscoveryTopReason::ALL {
            assert!(codes.insert(reason.code()));
            assert_eq!(DiscoveryTopReason::from_code(reason.code()), Some(reason));
        }
        assert_eq!(DiscoveryTopReason::from_code(0), None);
        assert_eq!(DiscoveryTopReason::from_code(99), None);
        assert_eq!(DiscoveryTopReason::from_stored(None), None);
        assert_eq!(DiscoveryTopReason::from_stored(Some(70_000)), None);
        assert_eq!(
            DiscoveryTopReason::from_stored(Some(9)),
            Some(DiscoveryTopReason::Charting)
        );
    }

    #[test]
    fn wire_component_reads_unknown_kind_and_source() {
        let read: DiscoveryRankComponent = serde_json::from_str(
            r#"{"kind":"FIXTURE_FUTURE_KIND","source":"FIXTURE_FUTURE_SOURCE","value":0.5}"#,
        )
        .expect("component");
        assert_eq!(read, component(Kind::Unknown, Some(Source::Other), 0.5));
        let read: DiscoveryRankComponent =
            serde_json::from_str(r#"{"kind":"RELATED_EDGE","source":null,"value":0.25}"#)
                .expect("component");
        assert_eq!(read, component(Kind::RelatedEdge, None, 0.25));
        let read: DiscoveryRankComponent =
            serde_json::from_str(r#"{"kind":"CURATED","value":3}"#).expect("component");
        assert_eq!(read, component(Kind::Curated, None, 3.0));
    }

    #[test]
    fn related_lanes_pick_the_largest_lane() {
        let components = [
            component(Kind::RelatedScore, None, 4.0),
            component(Kind::RelatedEdge, None, 0.2),
            component(Kind::RelatedStructural, None, 0.7),
            component(Kind::RelatedTaste, None, 0.5),
            component(Kind::RelatedOverlap, None, 0.1),
            component(Kind::RelatedSemantic, None, 0.6),
            component(Kind::RelatedPopularity, None, 0.95),
            component(Kind::RelatedEvidence, None, 0.9),
            component(Kind::Assertion, Some(Source::Tmdb), 9.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::SharedCollectionOrCreators)
        );
    }

    #[test]
    fn a_lane_tie_goes_to_the_lower_kind_code() {
        let components = [
            component(Kind::RelatedSemantic, None, 0.5),
            component(Kind::RelatedTaste, None, 0.5),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::SimilarTaste)
        );
    }

    #[test]
    fn library_relations_go_by_precedence_not_value() {
        // SMG-range values: a member rank of 100 or more against assertions
        // of tier times confidence.
        let components = [
            component(Kind::BaseRank, Some(Source::Target), 50.0),
            component(Kind::Assertion, Some(Source::Tmdb), 76.0),
            component(Kind::CollectionMemberRank, Some(Source::TmdbCollection), 101.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::SameCollection)
        );
        // The collection still comes first when its rank is the smaller value.
        let components = [
            component(Kind::Assertion, Some(Source::Tmdb), 176.0),
            component(Kind::CollectionMemberRank, Some(Source::TmdbCollection), 101.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::SameCollection)
        );
        // A Trakt assertion yields to any other source, however large it is.
        let components = [
            component(Kind::Assertion, Some(Source::Trakt), 90.0),
            component(Kind::Assertion, Some(Source::Tmdb), 60.0),
            component(Kind::PopularityDiscount, Some(Source::Trakt), 0.9),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::DirectRelation)
        );
    }

    #[test]
    fn an_assertion_alone_names_its_source() {
        assert_eq!(
            derive_discovery_top_reason(&[component(Kind::Assertion, Some(Source::Trakt), 76.0)]),
            Some(DiscoveryTopReason::AudienceOverlap)
        );
        assert_eq!(
            derive_discovery_top_reason(&[component(Kind::Assertion, Some(Source::Anilist), 76.0)]),
            Some(DiscoveryTopReason::DirectRelation)
        );
        assert_eq!(
            derive_discovery_top_reason(&[component(Kind::Assertion, None, 76.0)]),
            Some(DiscoveryTopReason::DirectRelation)
        );
    }

    #[test]
    fn an_assertion_tie_goes_to_the_lower_source_code() {
        let components = [
            component(Kind::Assertion, Some(Source::Trakt), 0.5),
            component(Kind::Assertion, Some(Source::Tmdb), 0.5),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::DirectRelation)
        );
    }

    #[test]
    fn feed_membership_goes_by_precedence_not_value() {
        let components = [
            component(Kind::ChartHeat, Some(Source::Target), 900.0),
            component(Kind::ReleaseWindow, Some(Source::Target), 0.1),
            component(Kind::BaseRank, Some(Source::Target), 50.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::NewRelease)
        );
        let components = [
            component(Kind::ReleaseWindow, None, 0.9),
            component(Kind::Curated, None, 0.01),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::Curated)
        );
        let components = [
            component(Kind::MalStatisticsPlanToWatch, None, 12.0),
            component(Kind::MatchConfidence, None, 1.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::Charting)
        );
    }

    #[test]
    fn base_rank_alone_is_popular() {
        let components = [
            component(Kind::BaseRank, Some(Source::Target), 12.0),
            component(Kind::MalStatisticsDroppedPenalty, None, 3.0),
        ];
        assert_eq!(
            derive_discovery_top_reason(&components),
            Some(DiscoveryTopReason::Popular)
        );
    }

    #[test]
    fn non_positive_and_non_finite_values_and_non_reasons_give_no_reason() {
        assert_eq!(derive_discovery_top_reason(&[]), None);
        let components = [
            component(Kind::RelatedEdge, None, 0.0),
            component(Kind::RelatedTaste, None, -0.4),
            component(Kind::RelatedSemantic, None, f64::NAN),
            component(Kind::Assertion, Some(Source::Tmdb), f64::INFINITY),
            component(Kind::RelatedScore, None, 3.0),
            component(Kind::TasteGrade, None, 4.0),
            component(Kind::Unknown, None, 7.0),
        ];
        assert_eq!(derive_discovery_top_reason(&components), None);
    }

    #[test]
    fn a_lower_tier_never_outranks_a_higher_one_whatever_the_order() {
        let forward = [
            component(Kind::BaseRank, Some(Source::Target), 99.0),
            component(Kind::Curated, None, 5.0),
            component(Kind::Assertion, Some(Source::Mal), 0.1),
            component(Kind::RelatedOverlap, None, 0.05),
        ];
        let mut backward = forward;
        backward.reverse();
        assert_eq!(
            derive_discovery_top_reason(&forward),
            Some(DiscoveryTopReason::SharedGenresAndTags)
        );
        assert_eq!(
            derive_discovery_top_reason(&backward),
            Some(DiscoveryTopReason::SharedGenresAndTags)
        );
    }

    #[test]
    fn top_reason_payload_form_is_the_stored_code() {
        #[derive(Serialize, Deserialize, PartialEq, Debug)]
        struct Payload {
            #[serde(default, with = "top_reason_code_serde")]
            top_reason: Option<DiscoveryTopReason>,
        }
        let json = serde_json::to_string(&Payload {
            top_reason: Some(DiscoveryTopReason::SimilarStory),
        })
        .expect("json");
        assert_eq!(json, r#"{"top_reason":7}"#);
        let read: Payload = serde_json::from_str(r#"{"top_reason":500}"#).expect("payload");
        assert_eq!(read.top_reason, None);
        let read: Payload = serde_json::from_str("{}").expect("payload");
        assert_eq!(read.top_reason, None);
    }
}
