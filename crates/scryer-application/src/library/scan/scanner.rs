use async_trait::async_trait;
use scryer_domain::{CanonicalMediaTag, ExternalId, Title};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;

use crate::{AppError, AppResult, TitleExternalRating, TitleTrailer, TitleWatchProvider};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryFile {
    pub path: String,
    pub display_name: String,
    /// Absolute path to the companion `.nfo` sidecar file, if one was found
    /// alongside this video file during scanning.
    pub nfo_path: Option<String>,
    pub size_bytes: Option<i64>,
    pub source_signature_scheme: Option<String>,
    pub source_signature_value: Option<String>,
}

pub type LibraryFileBatch = Vec<LibraryFile>;
pub type LibraryFileBatchReceiver = mpsc::Receiver<AppResult<LibraryFileBatch>>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryDirectoryScanResult {
    pub files: Vec<LibraryFile>,
    pub walk_ms: u64,
    pub stat_ms: u64,
    pub elapsed_ms: u64,
    /// The linked folders the walk listed below the folder it walked,
    /// outermost only, from the listings the walk read anyway.
    pub linked_folders: Vec<std::path::PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LibraryScanSummary {
    pub scanned: usize,
    pub matched: usize,
    pub imported: usize,
    pub skipped: usize,
    pub unmatched: usize,
    /// Tracked files whose episode links a scan replaced because a confident
    /// fresh parse of the filename contradicted the stored links.
    pub relinked: usize,
    pub arr_files_direct: usize,
    pub arr_files_from_history: usize,
    pub arr_files_conflicted: usize,
    /// Changes a refresh made that none of the counts above names: a title's
    /// folder or root set right, metadata brought up to date, a linked folder
    /// converted, a file analysed again, or a part of the refresh that failed.
    /// Internal: it only decides whether an unattended refresh did anything.
    pub other_changes: usize,
}

impl LibraryScanSummary {
    /// Whether the scan changed the library, as opposed to finding it as it
    /// was. Unmatched and skipped items are met again on every scan, so they
    /// are not changes.
    pub(crate) fn changed_library(&self) -> bool {
        self.matched > 0 || self.imported > 0 || self.relinked > 0 || self.other_changes > 0
    }

    pub fn absorb(&mut self, delta: &LibraryScanSummary) {
        self.scanned = self.scanned.saturating_add(delta.scanned);
        self.matched = self.matched.saturating_add(delta.matched);
        self.imported = self.imported.saturating_add(delta.imported);
        self.skipped = self.skipped.saturating_add(delta.skipped);
        self.unmatched = self.unmatched.saturating_add(delta.unmatched);
        self.relinked = self.relinked.saturating_add(delta.relinked);
        self.arr_files_direct = self.arr_files_direct.saturating_add(delta.arr_files_direct);
        self.arr_files_from_history = self
            .arr_files_from_history
            .saturating_add(delta.arr_files_from_history);
        self.arr_files_conflicted = self
            .arr_files_conflicted
            .saturating_add(delta.arr_files_conflicted);
        self.other_changes = self.other_changes.saturating_add(delta.other_changes);
    }
}

#[derive(Debug, Clone)]
pub struct MetadataSearchItem {
    /// The gateway marks the title as adult.
    pub is_adult: bool,
    pub tvdb_id: String,
    pub smg_id: Option<i64>,
    pub primary_source: Option<String>,
    pub external_ids: Vec<ExternalId>,
    pub name: String,
    pub year: Option<i32>,
    pub auto_match_safe: bool,
    pub auto_match_signals: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MetadataSearchQuery {
    pub query: String,
    pub type_hint: String,
    pub year: Option<i32>,
    pub imdb_id: Option<String>,
    pub tmdb_id: Option<String>,
    pub tvdb_id: Option<String>,
    /// Ids of the other providers the gateway's search takes: AniDB, AniList
    /// and MyAnimeList.
    pub other_ids: Vec<crate::ExternalIdHint>,
}

impl MetadataSearchQuery {
    #[must_use]
    pub fn has_external_id(&self) -> bool {
        self.imdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.tvdb_id.is_some()
            || !self.other_ids.is_empty()
    }
}

#[derive(Debug, Clone)]
pub struct RichMetadataSearchItem {
    /// The gateway marks the title as adult.
    pub is_adult: bool,
    pub tvdb_id: String,
    pub smg_id: Option<i64>,
    pub primary_source: Option<String>,
    pub external_ids: Vec<ExternalId>,
    pub name: String,
    pub imdb_id: Option<String>,
    pub slug: Option<String>,
    pub type_hint: Option<String>,
    pub year: Option<i32>,
    pub status: Option<String>,
    pub overview: Option<String>,
    pub popularity: Option<f64>,
    pub poster_url: Option<String>,
    pub language: Option<String>,
    pub runtime_minutes: Option<i32>,
    pub sort_title: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MovieTitleRef {
    pub smg_id: Option<i64>,
    pub tvdb_id: Option<i64>,
    pub tmdb_id: Option<i64>,
    pub imdb_id: Option<String>,
}

impl MovieTitleRef {
    pub fn from_title(title: &Title) -> Option<Self> {
        if crate::facet_definition(&title.facet).metadata_entity != crate::MetadataEntity::Movie {
            return None;
        }

        let external_id = |source: &str| {
            title
                .external_ids
                .iter()
                .find(|external_id| external_id.source.trim().eq_ignore_ascii_case(source))
                .map(|external_id| external_id.value.trim())
                .filter(|value| !value.is_empty())
        };
        let reference = Self {
            smg_id: external_id("smg").and_then(|value| value.parse().ok()),
            tvdb_id: external_id("tvdb").and_then(|value| value.parse().ok()),
            tmdb_id: external_id("tmdb").and_then(|value| value.parse().ok()),
            imdb_id: external_id("imdb").map(str::to_string).or_else(|| {
                title
                    .imdb_id
                    .clone()
                    .filter(|value| !value.trim().is_empty())
            }),
        };

        (reference.smg_id.is_some()
            || reference.tvdb_id.is_some()
            || reference.tmdb_id.is_some()
            || reference.imdb_id.is_some())
        .then_some(reference)
    }
}

/// A series named by the ids SMG's title surface accepts: its own title id,
/// and the provider ids it can resolve when the title id is not known yet.
///
/// Mirrors [`MovieTitleRef`]. A TMDB-primary series has no TVDB id, so SMG's
/// title id (`smg` external id) is the only handle hydration can rely on. An
/// anime-primary series has neither a TVDB nor a TMDB id; until SMG has given
/// it a title id, its AniDB, MyAnimeList or AniList id is all that names it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeriesTitleRef {
    pub smg_id: Option<i64>,
    pub tvdb_id: Option<i64>,
    pub tmdb_id: Option<i64>,
    pub imdb_id: Option<String>,
    pub anidb_id: Option<i64>,
    pub mal_id: Option<i64>,
    pub anilist_id: Option<i64>,
}

impl SeriesTitleRef {
    /// Whether the ref names any series at all.
    pub fn has_identity(&self) -> bool {
        self.smg_id.is_some()
            || self.tvdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.imdb_id.is_some()
            || self.anidb_id.is_some()
            || self.mal_id.is_some()
            || self.anilist_id.is_some()
    }

    /// Whether SMG may create the series this ref names when no title has it.
    ///
    /// Only a series with no TVDB or TMDB id is created on demand, and only
    /// from an AniDB or MyAnimeList id; an AniList id can find a series but
    /// not start one.
    pub fn is_anime_creatable(&self) -> bool {
        self.tvdb_id.is_none()
            && self.tmdb_id.is_none()
            && (self.anidb_id.is_some() || self.mal_id.is_some())
    }

    /// Whether SMG may answer that it is still filling the series this ref
    /// names: an anime-sourced series, which has no TVDB or TMDB id.
    pub fn may_await_gateway(&self) -> bool {
        self.tvdb_id.is_none()
            && self.tmdb_id.is_none()
            && (self.anidb_id.is_some() || self.mal_id.is_some() || self.anilist_id.is_some())
    }

    pub fn from_title(title: &Title) -> Option<Self> {
        if crate::facet_definition(&title.facet).metadata_entity != crate::MetadataEntity::Series {
            return None;
        }

        let mut reference = Self::from_external_ids(&title.external_ids);
        if reference.imdb_id.is_none() {
            reference.imdb_id = title
                .imdb_id
                .clone()
                .filter(|value| !value.trim().is_empty());
        }
        reference.has_identity().then_some(reference)
    }

    /// The series identity a list of external ids names. It is empty when
    /// none of them names a series; see [`Self::has_identity`].
    pub fn from_external_ids(external_ids: &[scryer_domain::ExternalId]) -> Self {
        // The SMG and TVDB ids are read exactly as hydration always read them
        // (first id of that source), so a TVDB-backed series keeps addressing
        // the same entity. TMDB and IMDb ids are only trusted when they are
        // not kinded as something other than a series: an anime title also
        // carries its mapped movies' ids. The anime providers kind a series'
        // own ids as `anime` too.
        let external_id = |source: &str| {
            let anime_provider = matches!(source, "anidb" | "mal" | "anilist");
            let series_only = anime_provider || matches!(source, "tmdb" | "imdb");
            external_ids
                .iter()
                .find(|external_id| {
                    external_id.source.trim().eq_ignore_ascii_case(source)
                        && (!series_only
                            || external_id.kind.as_deref().is_none_or(|kind| {
                                let kind = kind.trim();
                                kind.is_empty()
                                    || kind.eq_ignore_ascii_case(
                                        crate::MetadataEntity::Series.as_str(),
                                    )
                                    || (anime_provider
                                        && kind.eq_ignore_ascii_case(
                                            scryer_domain::ExternalId::ANIME_KIND,
                                        ))
                            }))
                })
                .map(|external_id| external_id.value.trim())
                .filter(|value| !value.is_empty())
        };
        // A stored id that is not a positive number names nothing SMG could
        // answer, so it is read as absent rather than sent.
        let numeric_id = |source: &str| {
            external_id(source)
                .and_then(|value| value.parse::<i64>().ok())
                .filter(|id| *id > 0)
        };
        let mut reference = Self {
            smg_id: numeric_id("smg"),
            tvdb_id: numeric_id("tvdb"),
            tmdb_id: numeric_id("tmdb"),
            imdb_id: external_id("imdb").map(str::to_string),
            ..Self::default()
        };
        // A TVDB or TMDB series can span several anime entries, so there the
        // first anime id is not the series' identity.
        if reference.tvdb_id.is_none() && reference.tmdb_id.is_none() {
            reference.anidb_id = numeric_id("anidb");
            reference.mal_id = numeric_id("mal");
            reference.anilist_id = numeric_id("anilist");
        }

        reference
    }
}

#[derive(Debug, Clone, Default)]
pub struct MultiMetadataSearchResult {
    pub movies: Vec<RichMetadataSearchItem>,
    pub series: Vec<RichMetadataSearchItem>,
    pub anime: Vec<RichMetadataSearchItem>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryExternalIdInput {
    pub source: String,
    pub value: String,
}

/// The embedding space the gateway builds a library graph in.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LibraryGraphAxis {
    Semantic,
    Narrative,
    Experience,
}

impl LibraryGraphAxis {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "SEMANTIC",
            Self::Narrative => "NARRATIVE",
            Self::Experience => "EXPERIENCE",
        }
    }
}

/// The gateway's `LibraryGraphInput`: one facet's owned subjects.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryGraphGatewayInput {
    pub subjects: Vec<DiscoverySubjectInput>,
    pub axis: LibraryGraphAxis,
    pub neighbors_per_node: i32,
    pub min_cosine: f64,
}

/// The gateway's `LibraryGraphResult`, field for field.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LibraryGraphGatewayResult {
    pub generated_at: String,
    #[serde(default)]
    pub nodes: Vec<LibraryGraphGatewayNode>,
    #[serde(default)]
    pub edges: Vec<LibraryGraphGatewayEdge>,
    #[serde(default)]
    pub clusters: Vec<LibraryGraphGatewayCluster>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryGraphGatewayNode {
    pub subject_key: String,
    pub target_key: String,
    pub cluster_id: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct LibraryGraphGatewayEdge {
    pub from: String,
    pub to: String,
    pub weight: f64,
    #[serde(default)]
    pub kinds: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct LibraryGraphGatewayCluster {
    pub id: i64,
    pub label_key: Option<String>,
    pub label: String,
    pub medoid: String,
    pub size: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoverySubjectInput {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tvdb_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tmdb_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mal_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anidb_id: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facet: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub external_ids: Vec<DiscoveryExternalIdInput>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryPublicFeedInput {
    pub region: String,
    pub language: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub section_types: Vec<String>,
    pub limit_per_section: i32,
    pub include_unresolved: bool,
    /// Opt-in to un-deduplicated sections (the client owns cross-rail
    /// presentation). Serialized even when false so the submit-json audit trail
    /// records the choice; old gateways reject unknown fields, so this ships
    /// only after the gateway supports it (server-before-client, SaaS order).
    #[serde(default)]
    pub full_sections: bool,
}

/// How many owned titles the library holds of each medium.
///
/// Medium is an axis, not a genre: live action, (western) animation and anime
/// are three nearly disjoint universes, and a zero count is the strongest
/// negative signal a library can send. SMG hard-excludes a medium whose count
/// is zero from retrieval and rerank, and applies a prior above zero. Scryer
/// always sends the mix and keeps its own composition gate as the guarantee.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryContextMediumMixInput {
    pub live_action: i32,
    pub animation: i32,
    pub anime: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryContextSnapshotSubmitInput {
    #[serde(default)]
    pub subjects: Vec<DiscoverySubjectInput>,
    pub region: String,
    pub language: String,
    pub max_items: i32,
    pub include_owned: bool,
    pub include_unresolved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_fingerprint: Option<String>,
    /// Always sent. The gateway treats an absent mix as "no medium prior",
    /// which is exactly the behaviour this plan removes.
    pub medium_mix: DiscoveryContextMediumMixInput,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum DiscoveryContextChangeType {
    Added,
    Updated,
    Removed,
    Rematched,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryContextChangedSubjectInput {
    pub subject: DiscoverySubjectInput,
    pub change_type: DiscoveryContextChangeType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_subject: Option<DiscoverySubjectInput>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DiscoveryContextChangesInput {
    #[serde(default)]
    pub context_subject_keys: Vec<String>,
    #[serde(default)]
    pub changed_subjects: Vec<DiscoveryContextChangedSubjectInput>,
    pub region: String,
    pub language: String,
    pub max_items: i32,
    pub include_owned: bool,
    pub include_unresolved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context_fingerprint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous_context_fingerprint: Option<String>,
    /// Always sent, same contract as the snapshot submit input.
    pub medium_mix: DiscoveryContextMediumMixInput,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryDashboardResult {
    #[serde(default)]
    pub subject_keys: Vec<String>,
    pub generated_at: String,
    #[serde(default)]
    pub sections: Vec<DiscoveryDashboardSection>,
}

/// A relation recommendations can be narrowed to, spelled as the gateway
/// names relation types.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum TitleRecommendationRelation {
    /// Members of the movie collection the subject belongs to.
    Collection,
}

/// The most titles one recommendations request to the gateway carries. The
/// gateway accepts ten discovery root fields in an operation, and each title is
/// one. Its complexity limit of 10,000 is far off: a title selects about 86
/// fields.
pub const TITLE_RECOMMENDATIONS_BATCH_SIZE: usize = 10;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TitleRecommendationsInput {
    pub subject: DiscoverySubjectInput,
    #[serde(default)]
    pub query: String,
    pub limit: i32,
    pub language: String,
    pub include_unresolved: bool,
    /// Ask only for titles related this way, ungrouped. The gateway may still
    /// mix in others, so a caller checks each result's own relations. `None`
    /// asks for every kind of related title, grouped.
    #[serde(default)]
    pub relation: Option<TitleRecommendationRelation>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryRelatedResult {
    pub subject_key: String,
    pub query: String,
    pub generated_at: String,
    #[serde(default)]
    pub results: Vec<DiscoveryTitle>,
    /// Neighbourhoods the gateway found among `results`; each result names
    /// its group in [`DiscoveryTitle::group_id`]. Empty when the gateway
    /// skipped grouping.
    #[serde(default)]
    pub groups: Vec<DiscoveryRelatedGroup>,
}

/// One neighbourhood among a title's related results, as the gateway grouped
/// them from the semantic and relation links between the results.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryRelatedGroup {
    /// Group id, matching [`DiscoveryTitle::group_id`].
    pub id: i64,
    /// Canonical genre or theme tag key that names the group, or `None` when
    /// the group is named after its medoid.
    #[serde(default)]
    pub label_key: Option<String>,
    /// Display label of the group.
    pub label: String,
    /// Target key of the result that best represents the group.
    pub medoid: String,
    /// Number of results in the group.
    pub size: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryDashboardSection {
    pub section_id: String,
    pub section_type: String,
    pub title: String,
    #[serde(default)]
    pub source_signals: Vec<String>,
    #[serde(default)]
    pub facets: Vec<DiscoveryFacet>,
    #[serde(default)]
    pub items: Vec<DiscoveryTitle>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryFacet {
    pub name: String,
    #[serde(default)]
    pub values: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoverySnapshotFacetGroup {
    pub name: String,
    #[serde(default)]
    pub values: Vec<DiscoverySnapshotFacetValue>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoverySnapshotFacetValue {
    pub value: String,
    pub count: i32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryContextSnapshotSubmitResult {
    pub request_id: Option<String>,
    pub status: String,
    pub subject_count: i32,
    pub retry_after_seconds: i32,
    pub expires_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryContextSnapshotStatusResult {
    pub request_id: String,
    pub status: String,
    pub phase: String,
    pub subject_count: i32,
    pub item_count: i32,
    pub page_count: i32,
    pub facet_count: i32,
    pub lazy_hydration_queued_count: i32,
    #[serde(default)]
    pub lazy_hydration_sources: Vec<String>,
    pub discovery_index_watermark: String,
    pub retry_after_seconds: i32,
    pub created_at: String,
    pub started_at: String,
    pub completed_at: String,
    pub expires_at: String,
    pub last_error: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryContextSnapshotPageResult {
    pub request_id: String,
    pub page: i32,
    pub page_count: i32,
    pub generated_at: String,
    pub discovery_index_watermark: String,
    #[serde(default)]
    pub facets: Vec<DiscoverySnapshotFacetGroup>,
    #[serde(default)]
    pub items: Vec<DiscoveryTitle>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryContextSnapshotAckResult {
    pub request_id: String,
    pub status: String,
    pub acknowledged_at: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryContextChangesResult {
    pub status: String,
    pub retry_after_seconds: i32,
    pub generated_at: String,
    pub context_fingerprint: String,
    pub previous_context_fingerprint: String,
    pub discovery_index_watermark: String,
    pub context_subject_count: i32,
    pub changed_subject_count: i32,
    #[serde(default)]
    pub resolved_changed_subject_keys: Vec<String>,
    #[serde(default)]
    pub removed_subject_keys: Vec<String>,
    #[serde(default)]
    pub affected_target_keys: Vec<String>,
    #[serde(default)]
    pub items: Vec<DiscoveryTitle>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryExternalId {
    pub source: String,
    pub kind: String,
    pub id: String,
    pub key: String,
}

/// Discovery's content-rating shape is the same one the catalog and the request metadata
/// snapshot carry, so both names resolve to one definition in [`crate::types`] rather than to
/// two structs that have to be kept in step by hand.
pub type DiscoveryContentCertification = crate::types::ContentCertification;
pub type DiscoveryContentRating = crate::types::ContentRating;

/// One provider tag on a discovery title: SMG's `DiscoverySourceTag`.
///
/// The discovery documents select only the fields kept here. `category` is
/// the provider's own vocabulary (`genre`, `keyword`, `tag` and so on), which
/// Scryer stores and shows but never decides on, so it stays text.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoverySourceTag {
    pub source: String,
    pub category: String,
    pub key: String,
    pub name: String,
}

/// One chart a discovery title appears on: SMG's `DiscoveryChartSignal`,
/// reduced to the chart's identity, which is all Scryer keeps.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryChartSignal {
    pub chart_key: String,
}

/// One watch provider offering a discovery title: SMG's
/// `DiscoveryProviderSignal`, reduced to the provider's identity.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct DiscoveryProviderSignal {
    pub key: String,
}

pub use crate::discovery_rank::DiscoveryRankComponent;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryTitle {
    pub target_key: String,
    pub target_kind: String,
    pub resolved: bool,
    pub display_title: String,
    pub original_title: String,
    /// The target's original language as SMG reports it. Only the public
    /// feed, context snapshot and context changes documents request it; the
    /// other documents sharing this struct leave it absent.
    #[serde(default)]
    pub original_language: Option<String>,
    /// The target's origin country (ISO 3166-1 alpha-2). Same contract and
    /// same absence rule as `original_language`.
    #[serde(default)]
    pub origin_country: Option<String>,
    pub year: Option<i32>,
    pub poster_path: String,
    pub poster_url: String,
    pub overview: String,
    pub content_type: String,
    pub rating: Option<f64>,
    #[serde(default)]
    pub rating_sources: Vec<String>,
    #[serde(default)]
    pub external_ratings: Vec<TitleExternalRating>,
    #[serde(default)]
    pub external_ids: Vec<DiscoveryExternalId>,
    #[serde(default, skip_serializing)]
    pub rating_provenance: Vec<DiscoveryRatingProvenance>,
    #[serde(default)]
    pub status_tags: Vec<String>,
    pub background_url: String,
    #[serde(default)]
    pub source_tags: Vec<DiscoverySourceTag>,
    #[serde(default)]
    pub canonical_tags: Vec<CanonicalMediaTag>,
    #[serde(default)]
    pub affinity_signals: Vec<crate::ports::DiscoveryAffinitySignalRecord>,
    #[serde(default)]
    pub is_adult: bool,
    #[serde(default)]
    pub content_ratings: Vec<DiscoveryContentRating>,
    #[serde(default)]
    pub sources: Vec<String>,
    #[serde(default)]
    pub relation_types: Vec<String>,
    #[serde(default)]
    pub relation_subtypes: Vec<String>,
    #[serde(default)]
    pub chart_signals: Vec<DiscoveryChartSignal>,
    #[serde(default)]
    pub provider_signals: Vec<DiscoveryProviderSignal>,
    #[serde(default)]
    pub rank_components: Vec<DiscoveryRankComponent>,
    pub source_count: i32,
    pub edge_count: i32,
    pub relation_count: i32,
    pub source_subject_count: i32,
    /// Strength of the single strongest relation edge that reached this target
    /// from any library subject, with the edge's provider tier baked in. It is
    /// **not** relevance and **not** popularity: a semantic-only candidate sits
    /// at ~1.0 and an affiliation-key-only candidate at 0. Order by
    /// [`DiscoveryTitle::recommendation_score`] and reason about
    /// recognisability with [`DiscoveryTitle::base_rank`].
    pub rank_score: f64,
    /// SMG's blended relevance score for this target against the submitted
    /// library context (0 when the target was never reranked).
    ///
    /// Only the context snapshot and context changes documents request this
    /// field; the public feed, More Like This and collection completion
    /// documents share this struct and do not, so it must tolerate absence.
    /// That does not weaken the minimum-gateway contract: the snapshot and
    /// changes fragments request it unconditionally, and a gateway that does
    /// not export it rejects the whole query at validation, which fails the
    /// sync loudly before any row could silently degrade to edge strength.
    #[serde(default)]
    pub recommendation_score: Option<f64>,
    /// The target's own popularity base rank (0 when unknown). Same contract
    /// and same absence rule as `recommendation_score`.
    #[serde(default)]
    pub base_rank: Option<f64>,
    pub best_source: String,
    #[serde(default)]
    pub matched_subject_keys: Vec<String>,
    #[serde(default)]
    pub matched_subject_titles: Vec<String>,
    #[serde(default)]
    pub matched_subject_count: i32,
    /// How close this title is to each title of `matched_subject_keys`, by
    /// position, from 0 to 1. Only the context snapshot and context changes
    /// documents request it. Null when the gateway did not measure it.
    #[serde(default)]
    pub matched_subject_closeness: Option<Vec<f64>>,
    pub tmdb_collection_id: Option<i32>,
    #[serde(default)]
    pub tmdb_collection_name: String,
    #[serde(default)]
    pub owned_in_input: bool,
    #[serde(default)]
    pub studio_slug: Option<String>,
    #[serde(default)]
    pub person_ids: Vec<i32>,
    #[serde(default)]
    pub facet_terms: Vec<String>,
    #[serde(default)]
    pub context_terms: Vec<String>,
    #[serde(default)]
    pub change_subject_keys: Vec<String>,
    #[serde(default)]
    pub removed_subject_keys: Vec<String>,
    /// The [`DiscoveryRelatedGroup`] this related result belongs to. Only the
    /// title recommendations document requests it; every other document
    /// leaves it absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<i64>,
}

impl DiscoveryTitle {
    pub fn apply_rating_provenance(&mut self) {
        self.external_ratings = self
            .rating_provenance
            .iter()
            .filter_map(DiscoveryRatingProvenance::to_external_rating)
            .collect();
        self.rating_provenance.clear();
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct DiscoveryRatingProvenance {
    #[serde(default)]
    pub metadata_source: String,
    #[serde(default)]
    pub rating_source: String,
    pub value: Option<f64>,
    pub score: Option<f64>,
    #[serde(default)]
    pub normalized: f64,
    pub votes: Option<i32>,
    #[serde(default)]
    pub url: String,
}

impl DiscoveryRatingProvenance {
    fn to_external_rating(&self) -> Option<TitleExternalRating> {
        let source = self.rating_source.trim();
        let source = if source.is_empty() {
            self.metadata_source.trim()
        } else {
            source
        };
        if source.is_empty() {
            return None;
        }
        let rating = TitleExternalRating {
            source: source.to_string(),
            value: self.value,
            score: self.score,
            normalized: self.normalized,
            votes: self.votes,
            url: self.url.clone(),
        };
        rating.is_rated().then_some(rating)
    }
}

#[derive(Debug, Clone, Default)]
pub struct MovieMetadata {
    /// All title-level external identities supplied by the metadata gateway.
    pub external_ids: Vec<ExternalId>,
    pub target_key: Option<String>,
    pub smg_id: Option<i64>,
    pub primary_source: String,
    pub tvdb_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub year: Option<i32>,
    pub content_status: String,
    pub overview: String,
    pub poster_url: String,
    pub background_url: Option<String>,
    /// Every poster and background SMG lists, in its order.
    pub artworks: Vec<crate::TitleArtworkListing>,
    pub language: String,
    pub original_language: Option<String>,
    pub runtime_minutes: i32,
    pub sort_title: String,
    pub imdb_id: String,
    pub tmdb_id: Option<i64>,
    pub popularity: Option<f64>,
    pub anidb_id: Option<i64>,
    /// The gateway's own answer for the title, never derived from its tags.
    pub is_adult: bool,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub studio: String,
    /// TMDB's production companies, in its order, as SMG serves them. Empty
    /// when TMDB lists none or SMG has not fetched them yet.
    pub production_companies: Vec<String>,
    pub tmdb_release_date: Option<String>,
    pub movie_release_dates: Option<scryer_domain::MovieReleaseDates>,
    pub ratings: crate::TitleRatingSummary,
    pub credits: Vec<crate::TitleCredit>,
    pub genres: Vec<String>,
    pub content_ratings: Vec<crate::types::ContentRating>,
    pub mdblist: Option<crate::types::MdblistSummary>,
    pub awards: Vec<crate::types::TitleAward>,
    pub tmdb_vote_average: Option<f64>,
    pub tmdb_vote_count: Option<i64>,
}

#[derive(Debug, Clone)]
pub struct TitleResolution {
    pub ref_index: usize,
    pub resolved: bool,
    pub smg_id: Option<i64>,
    pub kind: String,
    pub primary_source: String,
    pub redirected_from: Option<i64>,
    pub created: bool,
    pub external_ids: Vec<ExternalId>,
    pub reason: TitleResolutionReason,
}

/// Why SMG answered a title ref the way it did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum TitleResolutionReason {
    /// Matched by its title id.
    Id,
    /// Matched by a provider id.
    ExternalId,
    /// Created for this request.
    Created,
    /// No title has any of the ids.
    NotFound,
    /// The ids name a title of another kind.
    KindMismatch,
    /// The request has used up its title creations.
    CreateLimit,
    /// Title creation is switched off.
    CreateDisabled,
    /// TMDB has no such title.
    TmdbNotFound,
    /// The lookup could not be finished; ask again later.
    TemporarilyUnavailable,
    /// The anime series exists but SMG has not filled it yet; ask again later.
    AnimePending,
    /// AniDB serves no record for the id now. SMG looks again in about 30 days.
    AniDbRecordUnavailable,
    /// AniDB has no such id.
    AniDbUnknown,
    /// MyAnimeList has no such id.
    MalUnknown,
    /// Creating anime series is switched off.
    AnimeCreateDisabled,
    /// No reason, or one this release does not know.
    #[default]
    Unknown,
}

impl TitleResolutionReason {
    const ALL: [Self; 14] = [
        Self::Id,
        Self::ExternalId,
        Self::Created,
        Self::NotFound,
        Self::KindMismatch,
        Self::CreateLimit,
        Self::CreateDisabled,
        Self::TmdbNotFound,
        Self::TemporarilyUnavailable,
        Self::AnimePending,
        Self::AniDbRecordUnavailable,
        Self::AniDbUnknown,
        Self::MalUnknown,
        Self::AnimeCreateDisabled,
    ];

    /// The gateway's wire value; empty for [`Self::Unknown`].
    pub const fn as_wire(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::ExternalId => "external_id",
            Self::Created => "created",
            Self::NotFound => "not_found",
            Self::KindMismatch => "kind_mismatch",
            Self::CreateLimit => "create_limit",
            Self::CreateDisabled => "create_disabled",
            Self::TmdbNotFound => "tmdb_not_found",
            Self::TemporarilyUnavailable => "temporarily_unavailable",
            Self::AnimePending => "anime_pending",
            Self::AniDbRecordUnavailable => "anidb_record_unavailable",
            Self::AniDbUnknown => "anidb_unknown",
            Self::MalUnknown => "mal_unknown",
            Self::AnimeCreateDisabled => "anime_create_disabled",
            Self::Unknown => "",
        }
    }

    pub fn from_wire(value: &str) -> Self {
        let value = value.trim();
        Self::ALL
            .into_iter()
            .find(|reason| reason.as_wire() == value)
            .unwrap_or_default()
    }
}

/// A title named by whatever external ids a caller holds, for any kind.
///
/// Unlike [`MovieTitleRef`] this carries ids verbatim, including sources the
/// gateway maps itself (Plex GUIDs, Trakt, Simkl, Kitsu, MAL, AniList), so a
/// list item resolves by exactly the ids its provider sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TitleExternalRef {
    pub smg_id: Option<i64>,
    pub external_ids: Vec<ExternalId>,
}

#[derive(Debug, Clone, Default)]
pub struct MovieTitleBulkResult {
    pub by_ref_index: HashMap<usize, MovieMetadata>,
    pub redirects: Vec<(i64, i64)>,
    pub missing_ref_indexes: Vec<usize>,
}

/// SMG's answer to a `titles` request for series, keyed like
/// [`MovieTitleBulkResult`].
#[derive(Debug, Clone, Default)]
pub struct SeriesTitleBulkResult {
    pub by_ref_index: HashMap<usize, SeriesMetadata>,
    pub redirects: Vec<(i64, i64)>,
    pub missing_ref_indexes: Vec<usize>,
    /// Why a missing ref resolved to no title, by ref index. A ref asked for
    /// by a title id that SMG did not serve has no entry.
    pub unresolved_reasons: HashMap<usize, TitleResolutionReason>,
}

#[derive(Debug, Clone, Default)]
pub struct SeriesMetadata {
    /// All title-level external identities supplied by the metadata gateway.
    pub external_ids: Vec<ExternalId>,
    pub target_key: Option<String>,
    /// SMG's title id. Set only when the series came from the title surface.
    pub smg_id: Option<i64>,
    /// `tvdb`, `tmdb` or `anime`; empty when a TVDB-keyed document supplied it.
    pub primary_source: String,
    /// The series' TVDB id, or `0` for a TMDB- or anime-primary series.
    pub tvdb_id: i64,
    /// The series' TMDB id, when SMG knows one.
    pub tmdb_id: Option<i64>,
    pub name: String,
    pub sort_name: String,
    pub slug: String,
    pub year: Option<i32>,
    pub content_status: String,
    pub first_aired: String,
    pub overview: String,
    pub network: String,
    pub runtime_minutes: i32,
    pub poster_url: String,
    pub background_url: Option<String>,
    /// Every poster and background SMG lists, in its order.
    pub artworks: Vec<crate::TitleArtworkListing>,
    pub original_language: Option<String>,
    pub country: String,
    /// The gateway's own answer for the title, never derived from its tags.
    pub is_adult: bool,
    pub canonical_tags: Vec<CanonicalMediaTag>,
    pub aliases: Vec<String>,
    pub tagged_aliases: Vec<scryer_domain::TaggedAlias>,
    pub seasons: Vec<SeasonMetadata>,
    pub episodes: Vec<EpisodeMetadata>,
    pub anime_mappings: Vec<AnimeMapping>,
    pub anime_movies: Vec<AnimeMovie>,
    /// Community (AniDB/AniList/MAL) season layout for this series, when SMG
    /// could build one. `None` for non-anime and for anime whose community
    /// numbering matches TVDB's.
    pub anime_numbering_bridge: Option<scryer_domain::AnimeNumberingBridge>,
    /// TVDB's published episode orders for this series, when the caller asked
    /// for them. Single-series hydration does; bulk hydration cannot, because
    /// SMG's `metadataBulk` has no argument for them.
    pub episode_orders: Vec<scryer_domain::EpisodeOrderSet>,
    pub ratings: crate::TitleRatingSummary,
    pub credits: Vec<crate::TitleCredit>,
    pub genres: Vec<String>,
    pub content_ratings: Vec<crate::types::ContentRating>,
    pub mdblist: Option<crate::types::MdblistSummary>,
    pub awards: Vec<crate::types::TitleAward>,
}

#[derive(Debug, Clone)]
pub struct AnimeMapping {
    pub mal_id: Option<i64>,
    pub mal_dub_id: Option<i64>,
    pub anilist_id: Option<i64>,
    pub anidb_id: Option<i64>,
    pub kitsu_id: Option<i64>,
    pub simkl_id: Option<i64>,
    pub thetvdb_id: Option<i64>,
    pub themoviedb_id: Option<i64>,
    pub imdb_id: Option<i64>,
    pub trakt_id: Option<i64>,
    pub alt_tvdb_id: Option<i64>,
    pub thetvdb_season: Option<i32>,
    pub thetvdb_part: Option<i32>,
    pub score: Option<f64>,
    pub anime_media_type: String,
    pub global_media_type: String,
    pub status: String,
    pub mapping_type: String,
    pub episode_mappings: Vec<AnimeEpisodeMapping>,
}

#[derive(Debug, Clone)]
pub struct AnimeEpisodeMapping {
    pub tvdb_season: i32,
    pub episode_start: i32,
    pub episode_end: i32,
}

#[derive(Debug, Clone)]
pub struct AnimeMovie {
    pub movie_tvdb_id: Option<i64>,
    pub movie_tmdb_id: Option<i64>,
    pub movie_imdb_id: Option<String>,
    pub movie_mal_id: Option<i64>,
    pub movie_anidb_id: Option<i64>,
    pub name: String,
    pub slug: String,
    pub year: Option<i32>,
    pub content_status: String,
    pub overview: String,
    pub poster_url: String,
    pub language: String,
    pub runtime_minutes: i32,
    pub sort_title: String,
    pub imdb_id: String,
    pub studio: String,
    pub digital_release_date: Option<String>,
    pub association_confidence: String,
    pub continuity_status: String,
    pub movie_form: String,
    pub placement: String,
    pub confidence: String,
    pub signal_summary: String,
}

#[derive(Debug, Clone)]
pub struct SeasonMetadata {
    /// The season's TVDB id, or `0` when it has none (a TMDB- or anime-primary
    /// series).
    pub tvdb_id: i64,
    /// The season's TMDB id; set for a TMDB-primary series' seasons.
    pub tmdb_id: Option<i64>,
    pub number: i32,
    pub label: String,
    pub episode_type: String,
    /// The season's poster address; `None` when the gateway has none.
    pub poster_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct EpisodeMetadata {
    /// The episode's TVDB id, or `0` when it has none (a TMDB- or anime-primary
    /// series).
    pub tvdb_id: i64,
    /// The episode's TMDB id; set for a TMDB-primary series' episodes.
    pub tmdb_id: Option<i64>,
    pub episode_number: i32,
    pub name: String,
    pub aired: String,
    pub runtime_minutes: i32,
    pub is_filler: bool,
    pub is_recap: bool,
    pub overview: String,
    pub absolute_number: String,
    /// SMG's contiguous absolute number; see [`scryer_domain::AbsoluteScale`].
    pub contiguous_absolute_number: Option<i32>,
    pub season_number: i32,
    pub image_url: String,
}

/// Whether one answer may hold adult titles. For a user it comes from
/// [`AppUseCase::adult_titles_for`](crate::AppUseCase) and nowhere else.
///
/// Leaving them out is the default, so an answer nobody asked the question for
/// holds none.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AdultTitles {
    Include,
    #[default]
    LeaveOut,
}

impl AdultTitles {
    pub const fn included(self) -> bool {
        match self {
            Self::Include => true,
            Self::LeaveOut => false,
        }
    }

    /// Whether a title whose adult mark is `is_adult` may be in the answer.
    pub const fn shows(self, is_adult: bool) -> bool {
        self.included() || !is_adult
    }
}

#[async_trait]
pub trait MetadataGateway: Send + Sync {
    async fn canonical_tag_vocabulary(
        &self,
        _known_version: Option<&str>,
    ) -> AppResult<crate::lists::vocabulary::VocabularyReply> {
        Err(crate::AppError::Repository(
            "canonical vocabulary is not configured".into(),
        ))
    }

    /// The gateway's current reference bundle, unless it is the one named by
    /// `known_blake3`.
    async fn reference_bundle(
        &self,
        _known_blake3: Option<&str>,
    ) -> AppResult<crate::reference_bundle::ReferenceBundleFetch> {
        Ok(crate::reference_bundle::ReferenceBundleFetch::NotAvailable)
    }

    async fn search_tvdb(
        &self,
        query: &str,
        type_hint: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>>;

    async fn search_tvdb_batch(
        &self,
        queries: &[MetadataSearchQuery],
        language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>>;

    async fn search_tvdb_rich(
        &self,
        query: &str,
        type_hint: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>>;

    async fn search_tvdb_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<MultiMetadataSearchResult>;

    /// Search every facet, including movies without a TVDB identity, in one request.
    async fn search_titles_multi(
        &self,
        query: &str,
        limit: i32,
        language: &str,
        adult_titles: AdultTitles,
    ) -> AppResult<MultiMetadataSearchResult> {
        let _ = (query, limit, language, adult_titles);
        Err(AppError::Repository(
            "metadata gateway combined search is not implemented".into(),
        ))
    }

    async fn get_movie(&self, tvdb_id: i64, language: &str) -> AppResult<MovieMetadata>;

    /// Fetch metadata for movies and series in a single GraphQL round-trip.
    /// Returns resolved results; IDs that fail to resolve are omitted from the maps.
    async fn get_metadata_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        language: &str,
    ) -> AppResult<BulkMetadataResult>;

    async fn get_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        let _ = (refs, language);
        Err(AppError::Repository(
            "metadata gateway titles is not implemented".into(),
        ))
    }

    async fn get_movie_titles_for_release_market(
        &self,
        refs: &[MovieTitleRef],
        language: &str,
        release_market: &str,
    ) -> AppResult<MovieTitleBulkResult> {
        let _ = release_market;
        self.get_movie_titles(refs, language).await
    }

    /// Fetch series by SMG title id through the `titles` operation. Refs
    /// without an SMG id are resolved from their provider ids first. The
    /// result's `by_ref_index` is keyed by the index into `refs`. A ref known
    /// only by an AniDB or MyAnimeList id is created by SMG when no title has
    /// it; until SMG has filled it, the ref is missing with its reason.
    async fn get_series_titles(
        &self,
        refs: &[SeriesTitleRef],
        language: &str,
        include_episodes: bool,
        include_episode_orders: bool,
    ) -> AppResult<SeriesTitleBulkResult> {
        let _ = (refs, language, include_episodes, include_episode_orders);
        Err(AppError::Repository(
            "metadata gateway titles is not implemented".into(),
        ))
    }

    async fn resolve_movie_titles(
        &self,
        refs: &[MovieTitleRef],
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        let _ = (refs, create_missing);
        Err(AppError::Repository(
            "metadata gateway resolveTitles is not implemented".into(),
        ))
    }

    /// Resolve refs of one `kind` (`movie`, `series`, or `anime`) to gateway
    /// titles. Results carry `ref_index` into `refs`.
    async fn resolve_titles(
        &self,
        refs: &[TitleExternalRef],
        kind: &str,
        create_missing: bool,
    ) -> AppResult<Vec<TitleResolution>> {
        let _ = (refs, kind, create_missing);
        Err(AppError::Repository(
            "metadata gateway resolveTitles is not implemented".into(),
        ))
    }

    async fn list_movie_targets(
        &self,
        _ids: &[i64],
    ) -> AppResult<Vec<crate::lists::gateway::ListMovieTarget>> {
        Err(AppError::Repository(
            "metadata gateway listMovieTargets is not implemented".into(),
        ))
    }

    /// The public charts an import list may follow.
    async fn list_chart_catalog(
        &self,
        language: &str,
    ) -> AppResult<Vec<crate::lists::gateway::ListChartCatalogEntry>> {
        let _ = language;
        Err(AppError::Repository(
            "metadata gateway listChartCatalog is not implemented".into(),
        ))
    }

    /// One chart's resolved items in chart order.
    async fn list_chart_items(
        &self,
        provider: &str,
        chart_key: &str,
        scope: &str,
        limit: i32,
        language: &str,
    ) -> AppResult<Vec<crate::lists::gateway::ListChartItem>> {
        let _ = (provider, chart_key, scope, limit, language);
        Err(AppError::Repository(
            "metadata gateway listChartItems is not implemented".into(),
        ))
    }

    async fn search_titles(
        &self,
        query: &str,
        kind: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
        adult_titles: AdultTitles,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        let _ = (query, kind, limit, language, year, adult_titles);
        Err(AppError::Repository(
            "metadata gateway searchTitles is not implemented".into(),
        ))
    }

    async fn search_titles_batch(
        &self,
        queries: &[MetadataSearchQuery],
        kind: &str,
        language: &str,
        create_missing: bool,
        adult_titles: AdultTitles,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        let _ = (queries, kind, language, create_missing, adult_titles);
        Err(AppError::Repository(
            "metadata gateway searchTitlesBatch is not implemented".into(),
        ))
    }

    async fn title_recommendations(
        &self,
        input: &TitleRecommendationsInput,
    ) -> AppResult<DiscoveryRelatedResult> {
        let _ = input;
        Err(AppError::Repository(
            "metadata gateway titleRecommendations is not implemented".into(),
        ))
    }

    /// The recommendations of several titles, one answer per input in order.
    /// The inputs differ only in their subject. One title the gateway cannot
    /// answer fails the whole call.
    async fn title_recommendations_batch(
        &self,
        inputs: &[TitleRecommendationsInput],
    ) -> AppResult<Vec<DiscoveryRelatedResult>> {
        let mut answers = Vec::with_capacity(inputs.len());
        for input in inputs {
            answers.push(self.title_recommendations(input).await?);
        }
        Ok(answers)
    }

    /// What a title panel shows of one title, in one answer; `None` when the
    /// gateway does not know the title. An id the gateway merged into another
    /// answers with that title.
    async fn title_panel(
        &self,
        request: &crate::TitlePanelRequest<'_>,
    ) -> AppResult<Option<crate::TitlePanel>> {
        let _ = request;
        Err(AppError::Repository(
            "metadata gateway title panel is not implemented".into(),
        ))
    }

    /// The trailers of one title by its gateway title id, in the gateway's
    /// order. A title the gateway does not know has none.
    async fn title_trailers(
        &self,
        smg_title_id: i64,
        language: &str,
    ) -> AppResult<Vec<TitleTrailer>> {
        let _ = (smg_title_id, language);
        Err(AppError::Repository(
            "metadata gateway title trailers is not implemented".into(),
        ))
    }

    /// The services offering one title in `region` (an ISO 3166-1 alpha-2
    /// country code), by its gateway title id, in the gateway's order. A title
    /// the gateway does not know has none.
    async fn title_watch_providers(
        &self,
        smg_title_id: i64,
        language: &str,
        region: &str,
    ) -> AppResult<Vec<TitleWatchProvider>> {
        let _ = (smg_title_id, language, region);
        Err(AppError::Repository(
            "metadata gateway title watch providers is not implemented".into(),
        ))
    }

    async fn discover_public_feed(
        &self,
        input: &DiscoveryPublicFeedInput,
    ) -> AppResult<DiscoveryDashboardResult> {
        let _ = input;
        Err(AppError::Repository(
            "metadata gateway discoverPublicFeed is not implemented".into(),
        ))
    }

    async fn library_graph(
        &self,
        input: &LibraryGraphGatewayInput,
    ) -> AppResult<LibraryGraphGatewayResult> {
        let _ = input;
        Err(AppError::Repository(
            "metadata gateway libraryGraph is not implemented".into(),
        ))
    }

    async fn submit_discovery_context_snapshot(
        &self,
        input: &DiscoveryContextSnapshotSubmitInput,
    ) -> AppResult<DiscoveryContextSnapshotSubmitResult> {
        let _ = input;
        Err(AppError::Repository(
            "metadata gateway submitDiscoveryContextSnapshot is not implemented".into(),
        ))
    }

    async fn discovery_context_snapshot_status(
        &self,
        request_id: &str,
    ) -> AppResult<DiscoveryContextSnapshotStatusResult> {
        let _ = request_id;
        Err(AppError::Repository(
            "metadata gateway discoveryContextSnapshotStatus is not implemented".into(),
        ))
    }

    async fn discovery_context_snapshot_page(
        &self,
        request_id: &str,
        page: i32,
    ) -> AppResult<DiscoveryContextSnapshotPageResult> {
        let _ = (request_id, page);
        Err(AppError::Repository(
            "metadata gateway discoveryContextSnapshotPage is not implemented".into(),
        ))
    }

    async fn discovery_context_changes(
        &self,
        input: &DiscoveryContextChangesInput,
    ) -> AppResult<DiscoveryContextChangesResult> {
        let _ = input;
        Err(AppError::Repository(
            "metadata gateway discoveryContextChanges is not implemented".into(),
        ))
    }

    async fn acknowledge_discovery_context_snapshot(
        &self,
        request_id: &str,
    ) -> AppResult<DiscoveryContextSnapshotAckResult> {
        let _ = request_id;
        Err(AppError::Repository(
            "metadata gateway acknowledgeDiscoveryContextSnapshot is not implemented".into(),
        ))
    }

    async fn get_artwork_urls_bulk(
        &self,
        movie_tvdb_ids: &[i64],
        series_tvdb_ids: &[i64],
        language: &str,
    ) -> AppResult<BulkArtworkUrlResult> {
        let _ = (movie_tvdb_ids, series_tvdb_ids, language);
        Ok(BulkArtworkUrlResult::default())
    }
}

#[derive(Debug, Clone, Default)]
pub struct BulkMetadataResult {
    pub movies: std::collections::HashMap<i64, MovieMetadata>,
    pub series: std::collections::HashMap<i64, SeriesMetadata>,
}

#[derive(Debug, Clone, Default)]
pub struct BulkArtworkUrlResult {
    pub movies: std::collections::HashMap<i64, TitleArtworkUrls>,
    pub series: std::collections::HashMap<i64, SeriesArtworkUrls>,
}

#[derive(Debug, Clone)]
pub struct TitleArtworkUrls {
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SeriesArtworkUrls {
    pub poster_url: Option<String>,
    pub background_url: Option<String>,
    pub episodes: Vec<EpisodeArtworkUrls>,
}

#[derive(Debug, Clone)]
pub struct EpisodeArtworkUrls {
    pub tvdb_id: i64,
    pub season_number: i32,
    pub episode_number: i32,
    pub image_url: Option<String>,
}

#[async_trait]
pub trait LibraryScanner: Send + Sync {
    async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>>;

    async fn scan_directory(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        self.scan_library(root).await
    }

    /// Direct-child media files of `root` only — the shallow evidence pass
    /// used by the streaming scan pipeline for movie title candidates. The
    /// default derives from `scan_directory` so existing implementations and
    /// test doubles keep working; the filesystem scanner overrides this with
    /// a true single-readdir listing.
    async fn scan_directory_children(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
        let root_path = std::path::Path::new(root).to_path_buf();
        let mut files = self.scan_directory(root).await?;
        files.retain(|file| {
            std::path::Path::new(&file.path)
                .parent()
                .is_some_and(|parent| parent == root_path.as_path())
        });
        Ok(files)
    }

    async fn scan_library_batched(
        &self,
        root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver>;

    async fn scan_directory_batched(
        &self,
        root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver>;

    async fn scan_directory_with_metrics(
        &self,
        root: &str,
    ) -> AppResult<LibraryDirectoryScanResult> {
        Ok(LibraryDirectoryScanResult {
            files: self.scan_directory(root).await?,
            ..Default::default()
        })
    }

    /// [`Self::scan_library`], with the linked folders the walk listed.
    async fn scan_library_with_metrics(&self, root: &str) -> AppResult<LibraryDirectoryScanResult> {
        Ok(LibraryDirectoryScanResult {
            files: self.scan_library(root).await?,
            ..Default::default()
        })
    }

    async fn scan_directory_for_progress_with_metrics(
        &self,
        root: &str,
    ) -> AppResult<LibraryDirectoryScanResult> {
        let mut result = self.scan_directory_with_metrics(root).await?;
        for file in &mut result.files {
            file.size_bytes = None;
            file.source_signature_scheme = None;
            file.source_signature_value = None;
        }
        Ok(result)
    }
}

#[derive(Default)]
pub struct NullLibraryScanner;

#[async_trait]
impl LibraryScanner for NullLibraryScanner {
    async fn scan_library(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
        Err(AppError::Repository(
            "library scanner is not configured".into(),
        ))
    }

    async fn scan_library_batched(
        &self,
        _root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        if batch_size == 0 {
            return Err(AppError::validation_refused(
                crate::LibraryReason::BatchSizeOutOfRange,
                "batch size must be greater than 0",
            ));
        }

        Err(AppError::Repository(
            "library scanner is not configured".into(),
        ))
    }

    async fn scan_directory_batched(
        &self,
        _root: &str,
        batch_size: usize,
    ) -> AppResult<LibraryFileBatchReceiver> {
        if batch_size == 0 {
            return Err(AppError::validation_refused(
                crate::LibraryReason::BatchSizeOutOfRange,
                "batch size must be greater than 0",
            ));
        }

        Err(AppError::Repository(
            "library scanner is not configured".into(),
        ))
    }
}

#[derive(Default)]
pub struct NullMetadataGateway;

#[async_trait]
impl MetadataGateway for NullMetadataGateway {
    async fn search_tvdb(
        &self,
        _query: &str,
        _type_hint: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<MetadataSearchItem>> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }

    async fn search_tvdb_batch(
        &self,
        _queries: &[MetadataSearchQuery],
        _language: &str,
    ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }

    async fn search_tvdb_rich(
        &self,
        _query: &str,
        _type_hint: &str,
        _limit: i32,
        _language: &str,
        _year: Option<i32>,
    ) -> AppResult<Vec<RichMetadataSearchItem>> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }

    async fn search_tvdb_multi(
        &self,
        _query: &str,
        _limit: i32,
        _language: &str,
    ) -> AppResult<MultiMetadataSearchResult> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }

    async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }

    async fn get_metadata_bulk(
        &self,
        _movie_tvdb_ids: &[i64],
        _series_tvdb_ids: &[i64],
        _language: &str,
    ) -> AppResult<BulkMetadataResult> {
        Err(AppError::Repository(
            "metadata gateway is not configured".into(),
        ))
    }
}
