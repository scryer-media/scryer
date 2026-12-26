//! Titles a viewer marked as not interested, and what that leaves out.
//!
//! A dismissal is one user's own choice. It is stored here and never leaves
//! the instance. It hides a title from everything discovery suggests; a title
//! the viewer asks for by name (its detail, a title search) or put on their
//! own watchlist still shows.
//!
//! What the viewer already watched is left out of fewer places: only out of
//! what is picked for them, never out of a public list or browse.

use super::*;
use crate::media_server_signals::{WatchedDiscoveryIdentities, WatchedIdentityKey};
use std::borrow::Cow;

/// Titles one call may dismiss or restore.
pub const DISCOVERY_DISMISSAL_BATCH_LIMIT: usize = 200;
/// Dismissals kept per user; past this the oldest go first.
pub const DISCOVERY_DISMISSALS_PER_USER: i64 = 5_000;
const DISCOVERY_DISMISSAL_PAGE_DEFAULT: i64 = 50;
const DISCOVERY_DISMISSAL_PAGE_MAX: i64 = 200;
/// Ids of watched movies one composition leaves out, newest plays first.
const DISCOVERY_WATCHED_MOVIE_LIMIT: usize = 20_000;
/// Finished episodes from which a series counts as one the viewer knows.
const DISCOVERY_LOWERED_SERIES_MIN_EPISODES: i64 = 3;
/// Ids of such series one composition reads, newest plays first.
const DISCOVERY_LOWERED_SERIES_LIMIT: usize = 5_000;
/// Newest dismissals whose likeness to other cards ranks those lower.
const DISCOVERY_DISMISSED_LIKENESS_LOOKBACK: usize = 100;

/// Why a dismissal call was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiscoveryDismissalRefusal {
    /// A named title is not one the caller's discovery shows.
    TargetUnknown,
    /// The call names more titles than one call may.
    BatchTooLarge,
}

impl DiscoveryDismissalRefusal {
    pub const ALL: &'static [Self] = &[Self::TargetUnknown, Self::BatchTooLarge];

    /// The stable code clients read.
    pub const fn code(self) -> &'static str {
        match self {
            Self::TargetUnknown => "DISCOVERY_DISMISSAL_TARGET_UNKNOWN",
            Self::BatchTooLarge => "DISCOVERY_DISMISSAL_BATCH_TOO_LARGE",
        }
    }

    /// The refusal a code names, or `None` for a code this build does not know.
    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|refusal| refusal.code() == code)
    }

    fn into_app_error(self) -> AppError {
        let message = match self {
            Self::TargetUnknown => "a title in the request is not in discovery".to_string(),
            Self::BatchTooLarge => {
                format!("a request can name at most {DISCOVERY_DISMISSAL_BATCH_LIMIT} titles")
            }
        };
        AppError::validation_refused(self.code(), message)
    }
}

/// One title a user dismissed, as it read when they did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveryDismissalRecord {
    /// The discovery target key, trimmed and in lower case.
    pub target_key: String,
    pub facet: MediaFacet,
    pub display_title: String,
    pub year: Option<i32>,
    pub dismissed_at: chrono::DateTime<Utc>,
}

/// A page of a user's dismissed titles, newest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryDismissalPage {
    pub total_count: i64,
    pub items: Vec<DiscoveryDismissalRecord>,
}

/// What a dismissal call did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveryDismissalOutcome {
    /// The titles now dismissed, by target key.
    pub dismissed_target_keys: Vec<String>,
    /// The titles left alone because the caller's discovery does not show
    /// them. Empty unless the caller asked to skip those.
    pub unknown_target_keys: Vec<String>,
}

/// Storage for dismissed titles. Every method reads or writes one user's rows.
#[async_trait::async_trait]
pub trait DiscoveryDismissalRepository: Send + Sync {
    /// Stores `dismissals` and then keeps only the user's newest `keep`.
    async fn dismiss_discovery_titles(
        &self,
        user_id: &str,
        dismissals: &[DiscoveryDismissalRecord],
        keep: i64,
    ) -> AppResult<()>;
    /// Removes the named dismissals; returns how many there were.
    async fn restore_discovery_titles(
        &self,
        user_id: &str,
        target_keys: &[String],
    ) -> AppResult<u64>;
    async fn restore_all_discovery_titles(&self, user_id: &str) -> AppResult<u64>;
    async fn list_dismissed_discovery_titles(
        &self,
        user_id: &str,
        limit: i64,
        offset: i64,
    ) -> AppResult<DiscoveryDismissalPage>;
    /// The newest `limit` dismissed target keys.
    async fn dismissed_discovery_target_keys(
        &self,
        user_id: &str,
        limit: i64,
    ) -> AppResult<Vec<String>>;
}

/// The titles one viewer's suggestions leave out. Kept apart from what the
/// library owns: asking to see owned titles never brings these back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct DiscoveryViewerExclusions {
    /// Lower-case identity keys of dismissed titles.
    dismissed: BTreeSet<String>,
    /// The first [`DISCOVERY_DISMISSED_LIKENESS_LOOKBACK`] of them in the
    /// order they were given, which storage makes newest first.
    newest_dismissed: Vec<String>,
    /// Identity keys of movies the viewer watched.
    watched_movies: BTreeSet<String>,
    /// Identity keys of series the viewer finished several episodes of. How
    /// much is left of one that is not in the library is unknown, so it is
    /// never left out, only ranked lower.
    pub(super) lowered_series: BTreeSet<String>,
}

impl DiscoveryViewerExclusions {
    /// `dismissed` is read newest first.
    pub(super) fn new(dismissed: impl IntoIterator<Item = String>) -> Self {
        let mut newest_dismissed = Vec::new();
        let dismissed = dismissed
            .into_iter()
            .inspect(|key| {
                if newest_dismissed.len() < DISCOVERY_DISMISSED_LIKENESS_LOOKBACK {
                    newest_dismissed.push(key.clone());
                }
            })
            .collect();
        Self {
            dismissed,
            newest_dismissed,
            ..Self::default()
        }
    }

    /// Identity keys of series outside the library the viewer partly watched.
    pub(super) fn partly_watched_series(&self) -> HashSet<String> {
        self.lowered_series.iter().cloned().collect()
    }

    fn with_watched(mut self, watched: &WatchedDiscoveryIdentities) -> Self {
        let keys = |identities: &[WatchedIdentityKey]| {
            identities
                .iter()
                .map(WatchedIdentityKey::discovery_key)
                .collect()
        };
        self.watched_movies = keys(&watched.movies);
        self.lowered_series = keys(&watched.series);
        self
    }

    /// Identity keys left out of what is picked for the viewer: the dismissed
    /// ones and the watched movies.
    pub(super) fn suggestion_keys(&self) -> Vec<String> {
        self.suggestion_keys_with(Vec::new())
    }

    /// `owned` and [`Self::suggestion_keys`] together.
    pub(super) fn suggestion_keys_with(&self, owned: Vec<String>) -> Vec<String> {
        merged_identity_keys(owned, &[&self.dismissed, &self.watched_movies])
    }

    /// `sections` with no watched movie in them, for a pick made from public
    /// lists that themselves keep it.
    pub(super) fn sections_without_watched<'a>(
        &self,
        sections: &'a [DiscoverySectionResult],
    ) -> Cow<'a, [DiscoverySectionResult]> {
        let watched = |item: &DiscoveryItemRecord| {
            self.watched_movies
                .contains(&normalized_dismissal_key(discovery_item_identity_key(item)))
        };
        if self.watched_movies.is_empty()
            || !sections
                .iter()
                .any(|section| section.items.iter().any(watched))
        {
            return Cow::Borrowed(sections);
        }
        let mut kept = sections.to_vec();
        for section in &mut kept {
            section.items.retain(|item| !watched(item));
        }
        Cow::Owned(kept)
    }

    /// Identity keys left out of every surface that suggests titles.
    pub(super) fn dismissed_keys(&self) -> Vec<String> {
        self.dismissed.iter().cloned().collect()
    }

    /// `owned` and [`Self::dismissed_keys`] together, for a read that takes
    /// one exclusion list.
    pub(super) fn dismissed_keys_with(&self, owned: Vec<String>) -> Vec<String> {
        merged_identity_keys(owned, &[&self.dismissed])
    }

    pub(super) fn item_is_dismissed(&self, item: &DiscoveryItemRecord) -> bool {
        self.key_is_dismissed(discovery_item_identity_key(item))
    }

    fn key_is_dismissed(&self, target_key: &str) -> bool {
        !self.dismissed.is_empty()
            && self
                .dismissed
                .contains(&normalized_dismissal_key(target_key))
    }

    /// A value that changes whenever the exclusions do, for a cache of
    /// something composed from them.
    pub(super) fn revision(&self) -> String {
        let mut hasher = blake3::Hasher::new();
        for set in [&self.dismissed, &self.watched_movies, &self.lowered_series] {
            hasher.update(&(set.len() as u64).to_le_bytes());
            for key in set {
                hasher.update(&(key.len() as u64).to_le_bytes());
                hasher.update(key.as_bytes());
            }
        }
        hasher.finalize().to_hex().to_string()
    }
}

/// `keys` and every set, sorted, each key once.
fn merged_identity_keys(keys: Vec<String>, sets: &[&BTreeSet<String>]) -> Vec<String> {
    if sets.iter().all(|set| set.is_empty()) {
        return keys;
    }
    keys.into_iter()
        .chain(sets.iter().flat_map(|set| set.iter().cloned()))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

fn normalized_dismissal_key(target_key: &str) -> String {
    target_key.trim().to_ascii_lowercase()
}

/// The request's keys, normalized, each once, in the caller's order.
fn requested_dismissal_keys(target_keys: &[String]) -> AppResult<Vec<String>> {
    if target_keys.len() > DISCOVERY_DISMISSAL_BATCH_LIMIT {
        return Err(DiscoveryDismissalRefusal::BatchTooLarge.into_app_error());
    }
    let mut seen = HashSet::new();
    Ok(target_keys
        .iter()
        .map(|key| normalized_dismissal_key(key))
        .filter(|key| seen.insert(key.clone()))
        .collect())
}

impl AppUseCase {
    /// The titles `actor` dismissed, for a surface that shows watched ones.
    pub(super) async fn discovery_viewer_exclusions(
        &self,
        actor: &User,
    ) -> AppResult<DiscoveryViewerExclusions> {
        Ok(DiscoveryViewerExclusions::new(
            self.services
                .library
                .discovery_dismissals
                .dismissed_discovery_target_keys(&actor.id, DISCOVERY_DISMISSALS_PER_USER)
                .await?,
        ))
    }

    /// Everything `actor`'s suggestions leave out or rank lower, read once per
    /// composition. `hide_watched` is the viewer's own display setting.
    ///
    /// An unreadable watch history leaves watched titles in and never fails
    /// the page around them.
    pub(super) async fn discovery_suggestion_exclusions(
        &self,
        actor: &User,
        hide_watched: bool,
    ) -> AppResult<DiscoveryViewerExclusions> {
        let exclusions = self.discovery_viewer_exclusions(actor).await?;
        if !hide_watched {
            return Ok(exclusions);
        }
        match self
            .services
            .integrations
            .media_server_signals
            .watched_discovery_identities(
                &actor.id,
                DISCOVERY_WATCHED_MOVIE_LIMIT,
                DISCOVERY_LOWERED_SERIES_MIN_EPISODES,
                DISCOVERY_LOWERED_SERIES_LIMIT,
            )
            .await
        {
            Ok(watched) => Ok(exclusions.with_watched(&watched)),
            Err(error) => {
                warn!(%error, "watched titles unreadable, discovery may suggest them");
                Ok(exclusions)
            }
        }
    }

    /// What the newest dismissals in `exclusions` are, so that cards like them
    /// rank lower. A dismissed title the current runs no longer hold, or one
    /// the viewer's discovery does not show, is left out, so a dismissal stops
    /// counting once discovery stops suggesting the title.
    ///
    /// One bounded read by key. It only improves the order, so an unreadable
    /// one counts as no dismissals and never fails the page around it.
    pub(super) async fn discovery_dismissed_titles(
        &self,
        exclusions: &DiscoveryViewerExclusions,
        visibility: &DiscoveryVisibility,
        context_run_id: Option<&str>,
        public_run_id: Option<&str>,
        settings: DiscoveryRailCompositionSettings,
    ) -> Vec<DiscoveryDismissedTitle> {
        let target_keys = &exclusions.newest_dismissed;
        if !settings.viewer_weighting || target_keys.is_empty() {
            return Vec::new();
        }
        let items = match self
            .services
            .library
            .discovery
            .query_discovery_items_uncounted(&DiscoveryItemsStorageQuery {
                context_run_id: context_run_id.map(str::to_string),
                public_run_id: public_run_id.map(str::to_string),
                readable_library_ids: sorted_discovery_library_ids(
                    &visibility.readable_library_ids,
                ),
                allowed_media_kinds: visibility.sorted_allowed_media_kinds(),
                filters: DiscoveryItemsQuery {
                    target_keys: target_keys.clone(),
                    include_owned: true,
                    include_unresolved: true,
                    include_public: true,
                    limit: target_keys.len(),
                    offset: 0,
                    ..DiscoveryItemsQuery::default()
                },
                limit: target_keys.len(),
                offset: 0,
                ..DiscoveryItemsStorageQuery::default()
            })
            .await
        {
            Ok(items) => items,
            Err(error) => {
                warn!(%error, "dismissed titles unreadable, discovery ranks without them");
                return Vec::new();
            }
        };
        items
            .iter()
            .filter(|item| visibility.allows_item(item))
            .filter_map(|item| {
                Some(DiscoveryDismissedTitle {
                    facet: discovery_item_media_kind(item).and_then(MediaFacet::parse)?,
                    collection_id: item.tmdb_collection_id.clone(),
                    themes: discovery_item_canonical_facet_labels(item, "theme"),
                    genres: discovery_item_canonical_facet_labels(item, "genre"),
                })
            })
            .collect()
    }

    /// Marks titles as not interested for `actor`. Each must be one the
    /// caller's discovery shows. One it does not, whether missing or not
    /// theirs to see, refuses the call, or is skipped with `skip_unknown`.
    pub async fn dismiss_my_discovery_items(
        &self,
        actor: &User,
        target_keys: &[String],
        skip_unknown: bool,
    ) -> AppResult<DiscoveryDismissalOutcome> {
        let requested = requested_dismissal_keys(target_keys)?;
        if requested.is_empty() {
            return Ok(DiscoveryDismissalOutcome::default());
        }
        let mut stored = self.dismissable_discovery_titles(actor, &requested).await?;
        let mut dismissals = Vec::with_capacity(requested.len());
        let mut unknown_target_keys = Vec::new();
        for key in requested {
            match stored.remove(&key) {
                Some(dismissal) => dismissals.push(dismissal),
                None => unknown_target_keys.push(key),
            }
        }
        if !skip_unknown && !unknown_target_keys.is_empty() {
            return Err(DiscoveryDismissalRefusal::TargetUnknown.into_app_error());
        }
        if !dismissals.is_empty() {
            self.services
                .library
                .discovery_dismissals
                .dismiss_discovery_titles(&actor.id, &dismissals, DISCOVERY_DISMISSALS_PER_USER)
                .await?;
        }
        Ok(DiscoveryDismissalOutcome {
            dismissed_target_keys: dismissals
                .into_iter()
                .map(|dismissal| dismissal.target_key)
                .collect(),
            unknown_target_keys,
        })
    }

    /// The stored titles behind `target_keys` that `actor`'s discovery shows,
    /// by key, under the same gates as a title's detail.
    async fn dismissable_discovery_titles(
        &self,
        actor: &User,
        target_keys: &[String],
    ) -> AppResult<HashMap<String, DiscoveryDismissalRecord>> {
        let mut visibility = self.discovery_visibility(actor).await?;
        self.apply_viewer_presentation(actor, &mut visibility, false)
            .await?;
        let can_view_personalized = !visibility.readable_library_ids.is_empty()
            && self.personalized_discovery_enabled().await?;
        let state = self
            .services
            .library
            .discovery
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await?
            .unwrap_or_default();
        let items = self
            .services
            .library
            .discovery
            .query_discovery_items_uncounted(&DiscoveryItemsStorageQuery {
                context_run_id: can_view_personalized
                    .then_some(state.last_success_generation_id)
                    .flatten(),
                public_run_id: state.last_public_feed_generation_id,
                readable_library_ids: sorted_discovery_library_ids(
                    &visibility.readable_library_ids,
                ),
                allowed_media_kinds: visibility.sorted_allowed_media_kinds(),
                filters: DiscoveryItemsQuery {
                    target_keys: target_keys.to_vec(),
                    include_owned: true,
                    include_unresolved: true,
                    include_public: true,
                    limit: target_keys.len(),
                    offset: 0,
                    ..DiscoveryItemsQuery::default()
                },
                limit: target_keys.len(),
                offset: 0,
                ..DiscoveryItemsStorageQuery::default()
            })
            .await?;
        let dismissed_at = self.runtime.environment.now();
        Ok(items
            .into_iter()
            .filter(|item| visibility.allows_item(item))
            .filter_map(|item| {
                let facet = visibility.presentation.item_facet(&item)?;
                let target_key = normalized_dismissal_key(&item.target_key);
                Some((
                    target_key.clone(),
                    DiscoveryDismissalRecord {
                        target_key,
                        facet,
                        display_title: item.display_title,
                        year: item.year,
                        dismissed_at,
                    },
                ))
            })
            .collect())
    }

    /// Shows titles `actor` dismissed again; returns how many were dismissed.
    /// A key they never dismissed is left alone.
    pub async fn restore_my_discovery_items(
        &self,
        actor: &User,
        target_keys: &[String],
    ) -> AppResult<u64> {
        let requested = requested_dismissal_keys(target_keys)?;
        if requested.is_empty() {
            return Ok(0);
        }
        self.services
            .library
            .discovery_dismissals
            .restore_discovery_titles(&actor.id, &requested)
            .await
    }

    /// Shows everything `actor` dismissed again; returns how many there were.
    pub async fn restore_all_my_discovery_items(&self, actor: &User) -> AppResult<u64> {
        self.services
            .library
            .discovery_dismissals
            .restore_all_discovery_titles(&actor.id)
            .await
    }

    /// The titles `actor` dismissed, newest first.
    pub async fn my_dismissed_discovery_items(
        &self,
        actor: &User,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> AppResult<DiscoveryDismissalPage> {
        self.services
            .library
            .discovery_dismissals
            .list_dismissed_discovery_titles(
                &actor.id,
                limit
                    .unwrap_or(DISCOVERY_DISMISSAL_PAGE_DEFAULT)
                    .clamp(1, DISCOVERY_DISMISSAL_PAGE_MAX),
                offset.unwrap_or_default().max(0),
            )
            .await
    }
}

#[cfg(test)]
#[path = "dismissals_tests.rs"]
mod tests;
