//! The reference bundle: scene numbering per TVDB series, the known
//! release-group list and the names that mean one season of a series, fetched from the metadata gateway as one file and
//! normalised into the database.
//!
//! The gateway names each bundle by the BLAKE3 hash of its unpacked document. Scryer
//! remembers the hash it applied and sends it with every check, so a check
//! that finds the same bundle downloads nothing and writes nothing.

use std::collections::HashSet;
use std::time::Duration;

use async_trait::async_trait;
use serde::Deserialize;

use crate::{AppError, AppResult, AppUseCase, MetadataGateway};

/// The bundle layout this build reads. A bundle of another format is refused
/// whole and the applied one stays in place.
pub const REFERENCE_BUNDLE_FORMAT: i64 = 1;

// Bounds sit far above any real bundle (about 2,000 series and 4,500 groups
// when this was written); they only stop a corrupt file from being applied.
const MAX_SHOWS: usize = 2_000_000;
const MAX_GROUPS: usize = 2_000_000;
const MAX_ROWS_PER_SHOW: usize = 100_000;
const MAX_TEXT_BYTES: usize = 1024;

/// What a check against the gateway returned.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceBundleFetch {
    /// The gateway's current bundle is the one whose hash was sent.
    Unchanged,
    /// The gateway serves no bundle to this instance: it is not enrolled, or
    /// the gateway in use (a development mock) has none.
    NotAvailable,
    /// A bundle with another hash. `json` is the unpacked document; the
    /// fetcher has already checked that it hashes to `blake3`.
    Bundle { blake3: String, json: Vec<u8> },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppliedReferenceBundle {
    pub blake3: String,
    pub format: i64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseGroupTier {
    /// Seen as the group on labelled names.
    Labelled,
    /// Seen closing scene-style names.
    Scene,
}

impl ReleaseGroupTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Labelled => "labelled",
            Self::Scene => "scene",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "labelled" => Some(Self::Labelled),
            "scene" => Some(Self::Scene),
            _ => None,
        }
    }
}

/// Where a group usually sits in a release name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReleaseGroupPlace {
    Lead,
    AfterLastDash,
    Tail,
    Inside,
}

impl ReleaseGroupPlace {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lead => "lead",
            Self::AfterLastDash => "after_last_dash",
            Self::Tail => "tail",
            Self::Inside => "inside",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "lead" => Some(Self::Lead),
            "after_last_dash" => Some(Self::AfterLastDash),
            "tail" => Some(Self::Tail),
            "inside" => Some(Self::Inside),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct KnownReleaseGroup {
    /// The group as written, NFKC-normalised and case-folded.
    pub key: String,
    pub display: String,
    pub tier: ReleaseGroupTier,
    pub place: ReleaseGroupPlace,
    /// How many names the group was seen on.
    pub names: i64,
    /// Share of names where the same text is an ordinary word, not the group.
    #[serde(default)]
    pub word_risk: Option<f64>,
    /// A joint credit of two or more groups.
    #[serde(default)]
    pub joint: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SceneName {
    pub name: String,
    /// `None` applies to every season.
    #[serde(default)]
    pub scene_season: Option<i32>,
}

/// TVDB episodes `tvdb_episode_start..=tvdb_episode_end` of `tvdb_season` are
/// scene episodes `scene_episode_start..` of `scene_season`, in step. The scene
/// absolute number, when the scene uses one, steps from `scene_absolute_start`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(from = "(i32, i32, i32, i32, i32, Option<i32>)")]
pub struct SceneRange {
    pub tvdb_season: i32,
    pub tvdb_episode_start: i32,
    pub tvdb_episode_end: i32,
    pub scene_season: i32,
    pub scene_episode_start: i32,
    pub scene_absolute_start: Option<i32>,
}

impl From<(i32, i32, i32, i32, i32, Option<i32>)> for SceneRange {
    fn from(row: (i32, i32, i32, i32, i32, Option<i32>)) -> Self {
        Self {
            tvdb_season: row.0,
            tvdb_episode_start: row.1,
            tvdb_episode_end: row.2,
            scene_season: row.3,
            scene_episode_start: row.4,
            scene_absolute_start: row.5,
        }
    }
}

impl SceneRange {
    /// The scene `(season, episode, absolute)` of one TVDB episode, when this
    /// range covers it.
    pub fn scene_for(
        &self,
        tvdb_season: i32,
        tvdb_episode: i32,
    ) -> Option<(i32, i32, Option<i32>)> {
        if tvdb_season != self.tvdb_season
            || tvdb_episode < self.tvdb_episode_start
            || tvdb_episode > self.tvdb_episode_end
        {
            return None;
        }
        let step = tvdb_episode - self.tvdb_episode_start;
        Some((
            self.scene_season,
            self.scene_episode_start + step,
            self.scene_absolute_start.map(|start| start + step),
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SceneNumberingShow {
    pub tvdb_id: i64,
    /// The scene numbers this series exactly as TVDB does; the ranges then
    /// carry only the absolute numbers.
    pub follows_tvdb: bool,
    #[serde(default)]
    pub names: Vec<SceneName>,
    #[serde(default)]
    pub ranges: Vec<SceneRange>,
}

/// A name that means one TVDB season of a series, such as a sequel's own
/// title.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SeasonName {
    pub name: String,
    pub season: i32,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct SeasonNameShow {
    pub tvdb_id: i64,
    #[serde(default)]
    pub names: Vec<SeasonName>,
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct ReferenceBundle {
    pub format: i64,
    #[serde(default)]
    pub scene_numbering: Vec<SceneNumberingShow>,
    #[serde(default)]
    pub release_groups: Vec<KnownReleaseGroup>,
    #[serde(default)]
    pub season_names: Vec<SeasonNameShow>,
}

/// Reads and checks a bundle document. Anything out of shape refuses the whole
/// bundle: the tables are replaced whole, so a half-good bundle must not land.
pub fn parse_reference_bundle(json: &[u8]) -> AppResult<ReferenceBundle> {
    #[derive(Deserialize)]
    struct FormatOnly {
        format: i64,
    }
    let invalid = |what: &str| AppError::Repository(format!("invalid reference bundle: {what}"));

    let unsupported = |format: i64| {
        AppError::Repository(format!(
            "reference bundle format {format} is not supported (this build reads format {REFERENCE_BUNDLE_FORMAT})"
        ))
    };
    // One pass for a good bundle. Only a bundle that fails to decode is read
    // again for its format, so a newer format is named rather than reported
    // as a shape error.
    let bundle: ReferenceBundle = match scryer_codec::json::from_slice(json) {
        Ok(bundle) => bundle,
        Err(error) => {
            let format = scryer_codec::json::from_slice::<FormatOnly>(json)
                .map_err(|error| invalid(&error.to_string()))?
                .format;
            if format != REFERENCE_BUNDLE_FORMAT {
                return Err(unsupported(format));
            }
            return Err(invalid(&error.to_string()));
        }
    };
    if bundle.format != REFERENCE_BUNDLE_FORMAT {
        return Err(unsupported(bundle.format));
    }

    if bundle.scene_numbering.len() > MAX_SHOWS
        || bundle.release_groups.len() > MAX_GROUPS
        || bundle.season_names.len() > MAX_SHOWS
    {
        return Err(invalid("too many entries"));
    }
    let mut shows = HashSet::with_capacity(bundle.scene_numbering.len());
    for show in &bundle.scene_numbering {
        if show.tvdb_id <= 0 || !shows.insert(show.tvdb_id) {
            return Err(invalid("a series id is missing or repeated"));
        }
        if show.names.len() > MAX_ROWS_PER_SHOW || show.ranges.len() > MAX_ROWS_PER_SHOW {
            return Err(invalid("a series has too many rows"));
        }
        if show.names.iter().any(|name| {
            name.name.trim().is_empty()
                || name.name.len() > MAX_TEXT_BYTES
                || name.scene_season.is_some_and(|season| season < 0)
        }) {
            return Err(invalid("a scene name is out of shape"));
        }
        let mut starts = HashSet::with_capacity(show.ranges.len());
        for range in &show.ranges {
            if range.tvdb_season < 0
                || range.tvdb_episode_start < 0
                || range.tvdb_episode_end < range.tvdb_episode_start
                || range.scene_season < 0
                || range.scene_episode_start < 0
                || range.scene_absolute_start.is_some_and(|start| start <= 0)
                || !starts.insert((range.tvdb_season, range.tvdb_episode_start))
            {
                return Err(invalid("a scene range is out of shape"));
            }
        }
    }
    let mut keys = HashSet::with_capacity(bundle.release_groups.len());
    for group in &bundle.release_groups {
        if group.key.is_empty()
            || group.key.len() > MAX_TEXT_BYTES
            || group.display.is_empty()
            || group.display.len() > MAX_TEXT_BYTES
            || group.names < 0
            || group
                .word_risk
                .is_some_and(|risk| !(0.0..=1.0).contains(&risk))
            || !keys.insert(group.key.as_str())
        {
            return Err(invalid("a release group is out of shape"));
        }
    }
    let mut season_shows = HashSet::with_capacity(bundle.season_names.len());
    for show in &bundle.season_names {
        if show.tvdb_id <= 0 || !season_shows.insert(show.tvdb_id) {
            return Err(invalid("a season-name series id is missing or repeated"));
        }
        if show.names.len() > MAX_ROWS_PER_SHOW {
            return Err(invalid("a series has too many rows"));
        }
        let mut names = HashSet::with_capacity(show.names.len());
        for name in &show.names {
            if name.name.trim().is_empty()
                || name.name.len() > MAX_TEXT_BYTES
                || name.season < 1
                || !names.insert(name.name.as_str())
            {
                return Err(invalid("a season name is out of shape"));
            }
        }
    }
    Ok(bundle)
}

/// Storage for the applied bundle.
#[async_trait]
pub trait ReferenceBundleRepository: Send + Sync {
    /// The bundle the tables were last filled from, if any.
    async fn applied_reference_bundle(&self) -> AppResult<Option<AppliedReferenceBundle>>;

    /// Replaces every reference table with `bundle` and records `blake3`, in
    /// one transaction.
    async fn replace_reference_bundle(
        &self,
        blake3: &str,
        bundle: &ReferenceBundle,
    ) -> AppResult<()>;

    /// The whole known release-group list, ordered by key.
    async fn known_release_groups(&self) -> AppResult<Vec<KnownReleaseGroup>>;

    /// Scene numbering of one series, when the bundle carries it.
    async fn scene_numbering(&self, tvdb_id: i64) -> AppResult<Option<SceneNumberingShow>>;

    /// The names that mean one season of a series, ordered by season and name.
    async fn season_names(&self, tvdb_id: i64) -> AppResult<Vec<SeasonName>>;

    /// Scene numbering and season names of each listed series the bundle
    /// carries, read for the whole list at once. A store without a bundle
    /// answers none.
    async fn series_reference_names(
        &self,
        _tvdb_ids: &[i64],
    ) -> AppResult<Vec<crate::SeriesReferenceNames>> {
        Ok(Vec::new())
    }
}

/// The store of an assembly without one: nothing applied, nothing kept.
pub struct NullReferenceBundleRepository;

#[async_trait]
impl ReferenceBundleRepository for NullReferenceBundleRepository {
    async fn applied_reference_bundle(&self) -> AppResult<Option<AppliedReferenceBundle>> {
        Ok(None)
    }

    async fn replace_reference_bundle(
        &self,
        _blake3: &str,
        _bundle: &ReferenceBundle,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn known_release_groups(&self) -> AppResult<Vec<KnownReleaseGroup>> {
        Ok(Vec::new())
    }

    async fn scene_numbering(&self, _tvdb_id: i64) -> AppResult<Option<SceneNumberingShow>> {
        Ok(None)
    }

    async fn season_names(&self, _tvdb_id: i64) -> AppResult<Vec<SeasonName>> {
        Ok(Vec::new())
    }
}

/// What one refresh did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReferenceBundleRefresh {
    Unchanged,
    NotAvailable,
    Applied {
        blake3: String,
        shows: usize,
        release_groups: usize,
    },
}

/// Checks the gateway for a newer reference bundle and applies it. A check
/// that finds the applied bundle still current performs no write.
pub async fn refresh_reference_bundle(
    store: &dyn ReferenceBundleRepository,
    gateway: &dyn MetadataGateway,
) -> AppResult<ReferenceBundleRefresh> {
    // A bundle applied by a build that read another format is fetched again.
    let known = store
        .applied_reference_bundle()
        .await?
        .filter(|applied| applied.format == REFERENCE_BUNDLE_FORMAT)
        .map(|applied| applied.blake3);
    let (blake3, json) = match gateway.reference_bundle(known.as_deref()).await? {
        ReferenceBundleFetch::Unchanged => return Ok(ReferenceBundleRefresh::Unchanged),
        ReferenceBundleFetch::NotAvailable => return Ok(ReferenceBundleRefresh::NotAvailable),
        ReferenceBundleFetch::Bundle { blake3, json } => (blake3, json),
    };
    if known.as_deref() == Some(blake3.as_str()) {
        return Ok(ReferenceBundleRefresh::Unchanged);
    }
    // Nothing is written until the whole document has been read and checked.
    let bundle = tokio::task::spawn_blocking(move || parse_reference_bundle(&json))
        .await
        .map_err(|error| {
            AppError::Repository(format!("reference bundle parse failed: {error}"))
        })??;
    store.replace_reference_bundle(&blake3, &bundle).await?;
    install_known_release_groups(&bundle.release_groups);
    Ok(ReferenceBundleRefresh::Applied {
        blake3,
        shows: bundle.scene_numbering.len(),
        release_groups: bundle.release_groups.len(),
    })
}

/// Hands the known release-group list to the release parser, replacing the
/// list it had. The parser weighs a listed group against its general reading
/// of where the group sits in a name.
pub fn install_known_release_groups(groups: &[KnownReleaseGroup]) {
    use scryer_release_parser::{KnownReleaseGroupEntry, KnownReleaseGroupPlace};
    scryer_release_parser::set_known_release_groups(groups.iter().map(|group| {
        KnownReleaseGroupEntry {
            key: &group.key,
            place: match group.place {
                ReleaseGroupPlace::Lead => KnownReleaseGroupPlace::Lead,
                ReleaseGroupPlace::AfterLastDash => KnownReleaseGroupPlace::AfterLastDash,
                ReleaseGroupPlace::Tail => KnownReleaseGroupPlace::Tail,
                ReleaseGroupPlace::Inside => KnownReleaseGroupPlace::Inside,
            },
            word_risk: group.word_risk,
        }
    }));
}

impl AppUseCase {
    /// Hands the applied known release-group list to the release parser. Run
    /// once at start; each refresh that applies a bundle hands over its own
    /// list.
    pub async fn install_known_release_groups(&self) -> AppResult<usize> {
        let groups = self.known_release_groups().await?;
        install_known_release_groups(&groups);
        Ok(groups.len())
    }

    pub async fn refresh_reference_bundle(&self) -> AppResult<ReferenceBundleRefresh> {
        refresh_reference_bundle(
            self.services.library.reference_bundle.as_ref(),
            self.services.library.metadata_gateway.as_ref(),
        )
        .await
    }

    /// The known release-group list as last applied.
    pub async fn known_release_groups(&self) -> AppResult<Vec<KnownReleaseGroup>> {
        self.services
            .library
            .reference_bundle
            .known_release_groups()
            .await
    }

    /// Scene numbering of one TVDB series as last applied.
    pub async fn scene_numbering(&self, tvdb_id: i64) -> AppResult<Option<SceneNumberingShow>> {
        self.services
            .library
            .reference_bundle
            .scene_numbering(tvdb_id)
            .await
    }

    /// The names that mean one season of a TVDB series, as last applied.
    pub async fn season_names(&self, tvdb_id: i64) -> AppResult<Vec<SeasonName>> {
        self.services
            .library
            .reference_bundle
            .season_names(tvdb_id)
            .await
    }
}

const REFRESH_STARTUP_DELAY: Duration = Duration::from_mins(2);
const REFRESH_INTERVAL: Duration = Duration::from_hours(24);
const REFRESH_RETRY_DELAY: Duration = Duration::from_hours(1);
const REFRESH_MAX_JITTER_SECONDS: u64 = 6 * 60 * 60;

/// Checks for a newer bundle shortly after start and about once a day after
/// that, for as long as it is polled. The daily check is one small signed
/// request; while the bundle is unchanged it downloads and writes nothing.
pub async fn run_reference_bundle_refresh(app: &AppUseCase) {
    // Fixed for the life of the process, so instances started together do not
    // all ask at the same moment each day.
    let jitter = Duration::from_secs(
        scryer_domain::Id::new().0.bytes().fold(0u64, |hash, byte| {
            hash.wrapping_mul(31).wrapping_add(u64::from(byte))
        }) % (REFRESH_MAX_JITTER_SECONDS + 1),
    );
    // The parser reads the list applied before this start until a refresh
    // applies a newer one.
    match app.install_known_release_groups().await {
        Ok(groups) => tracing::debug!(groups, "known release groups handed to the parser"),
        Err(error) => tracing::warn!(error = %error, "could not read the known release groups"),
    }
    tokio::time::sleep(REFRESH_STARTUP_DELAY).await;
    loop {
        let delay = match app.refresh_reference_bundle().await {
            Ok(ReferenceBundleRefresh::Applied {
                blake3,
                shows,
                release_groups,
            }) => {
                tracing::info!(
                    blake3 = %blake3,
                    shows,
                    release_groups,
                    "applied a new reference bundle"
                );
                REFRESH_INTERVAL + jitter
            }
            Ok(outcome) => {
                tracing::debug!(?outcome, "reference bundle check found nothing to apply");
                REFRESH_INTERVAL + jitter
            }
            Err(error) => {
                tracing::warn!(error = %error, "reference bundle refresh failed");
                REFRESH_RETRY_DELAY
            }
        };
        tokio::time::sleep(delay).await;
    }
}

#[cfg(all(test, unit_test_group = "4"))]
#[path = "reference_bundle_tests.rs"]
mod tests;
