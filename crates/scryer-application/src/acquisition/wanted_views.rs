//! Derived wanted/upgrades views. The Missing and Upgrades tabs
//! read the SAME derived target set the convergence cursor rotates over
//! (`derive_missing_targets_for_search` / `compute_cutoff_unmet_items`), and
//! the Waiting tab the movies held behind their availability gate
//! (`derive_held_movies`), each joined to the
//! activity-driven state row when one exists and enriched with the per-scope
//! convergence progress the UI shows instead of a search cadence. Convergence is
//! derived for a whole page in ONE coverage round-trip (#12): resolve each scope's
//! `(fingerprint, routed indexers)` once per title, fetch all coverage rows for the
//! page's scope keys together, then compute covered/routed counts in memory and
//! fold in the scheduler availability snapshot for the `Deferred` state.

use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Instant,
};

use chrono::Utc;
use scryer_domain::{
    DomainEventPayload, Id, JobRunCompletedEventData, JobRunFailedEventData,
    JobRunStartedEventData, MediaFacet,
};

use super::*;
use crate::TitleCatalogFilter;
use crate::acquisition::convergence::convergence_scope_key;
use crate::acquisition::targets::{AcquisitionTarget, HeldMovie};
use crate::contracts::{QueueDownloadOutcome, SubmissionConflictPolicy, SubmissionScope};
use crate::ports::LifecycleSearchJobRunCreation;

/// Convergence state of a scope for the UI. Mirrors the GraphQL
/// `ConvergenceStateValue`; the interface maps this 1:1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WantedConvergenceState {
    /// No routed indexer searched yet under the current fingerprint.
    Queued,
    /// Some but not all routed indexers covered — sweep in progress.
    Searching,
    /// Every routed indexer covered — watching RSS.
    Converged,
    /// Not converged, and every still-uncovered indexer is currently unavailable.
    Deferred,
}

/// Per-scope convergence progress carried on a wanted view.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WantedViewConvergence {
    pub state: WantedConvergenceState,
    pub indexers_covered: i32,
    pub indexers_routed: i32,
}

/// What the Wanted page can be narrowed to beyond its kind, facet, libraries
/// and title search. A read-side view only: the wanted walk and searches
/// never read it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WantedViewFilter {
    /// Conditions on each item's title, the ones the catalog takes.
    pub title: TitleCatalogFilter,
    /// Item types to keep, any-of. Empty keeps every type.
    pub item_types: Vec<WantedItemType>,
    /// Item types to drop.
    pub exclude_item_types: Vec<WantedItemType>,
}

impl WantedViewFilter {
    fn keeps_item_type(&self, item_type: WantedItemType) -> bool {
        (self.item_types.is_empty() || self.item_types.contains(&item_type))
            && !self.exclude_item_types.contains(&item_type)
    }
}

/// What a wanted item is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WantedItemType {
    /// A movie, including a movie that belongs to a series.
    Movie,
    /// An episode of a numbered season.
    Episode,
    /// An episode of season 0.
    Special,
}

impl WantedItemType {
    fn of(view: &WantedScopeView) -> Self {
        Self::classify(&view.media_type, view.season_number.as_deref())
    }

    /// An episode whose season is stored as 0 is a special; one whose
    /// season is missing or unreadable counts as an episode.
    fn classify(media_type: &str, season_number: Option<&str>) -> Self {
        if media_type != "episode" {
            return Self::Movie;
        }
        let season = season_number.and_then(|season| season.trim().parse::<i64>().ok());
        if season == Some(0) {
            Self::Special
        } else {
            Self::Episode
        }
    }
}

/// One derived wanted/upgrades row: the target coordinates, the
/// joined activity-state row (when one exists), title/library enrichment, the
/// recency lane, and the batched convergence progress. `id`-identity is decided by
/// the interface mapper (state-row id, else scope key).
#[derive(Clone, Debug)]
pub struct WantedScopeView {
    pub scope_key: String,
    pub title_id: String,
    pub library_id: String,
    pub facet: MediaFacet,
    /// "movie" | "episode" | "series_movie".
    pub media_type: String,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    /// The quality profile the scope belongs to.
    pub profile_slot: scryer_domain::ProfileSlot,
    pub season_number: Option<String>,
    pub episode_number: Option<String>,
    pub title_name: Option<String>,
    pub title_slug: Option<String>,
    pub library_name: Option<String>,
    pub library_slug: Option<String>,
    /// Recency lane (`true` = hot). Upgrades are always cold.
    pub is_hot: bool,
    /// The activity-driven acquisition-state row, when one exists for this scope.
    pub state: Option<AcquisitionScopeState>,
    /// The re-derived canonical bar of the file occupying this scope, or `None`
    /// when nothing does.
    ///
    /// It lives on the **view**, not on `state`, because the Wanted page's rows
    /// come from the projection: a scope that was never searched or grabbed has
    /// no `acquisition_scope_states` row, and an occupied cutoff-unmet scope
    /// produced by a library scan is exactly that shape. Decorating only the
    /// rows showed `currentScore: null` for the common case.
    pub landed_bar: Option<i32>,
    /// Number of saved fallback candidates keyed to this scope.
    pub standby_count: i64,
    pub convergence: WantedViewConvergence,
    /// Why automatic search is waiting on this movie, when it is: the
    /// availability gate has not opened. Set on every row of the Waiting view
    /// and `None` on every scope search acts on: a held movie is not a target.
    pub availability_hold: Option<crate::types::MovieAvailabilityProjection>,
}

/// Resolved `(fingerprint, routed indexers)` for one [`ConvergenceContextKey`]:
/// identical across the scopes that share it (same quality profile, routing
/// and match identity), so it is resolved once per key and reused.
#[derive(Clone)]
struct TitleConvergenceContext {
    fingerprint: String,
    routed_indexer_ids: Vec<String>,
}

/// One scope a page shows convergence for.
#[derive(Clone, Debug)]
pub struct PageConvergenceScope {
    pub title_id: String,
    pub scope_key: String,
    /// The quality profile the scope is searched under; an added profile's
    /// coverage is recorded under its own fingerprint.
    pub profile_slot: scryer_domain::ProfileSlot,
    /// The episode the scope covers, whose search phase (before or after its
    /// air date settles) is part of the walk's fingerprint.
    pub episode_id: Option<String>,
}

/// What the walk's fingerprint for a scope depends on beyond the title:
/// the quality profile slot and whether the search is pre-release.
type ConvergenceContextKey = (String, scryer_domain::ProfileSlot, bool);

fn wanted_projection_time_bucket(kind: WantedKind, now: chrono::DateTime<Utc>) -> Option<i64> {
    match kind {
        // Both sides of the availability gate move with the clock.
        WantedKind::Missing | WantedKind::AwaitingAvailability => {
            Some(now.timestamp().div_euclid(60))
        }
        WantedKind::CutoffUpgrade => None,
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod wanted_projection_time_bucket_tests {
    use super::{Utc, WantedKind, wanted_projection_time_bucket};
    use chrono::TimeZone;

    #[test]
    fn missing_rolls_at_the_next_utc_minute_while_cutoff_does_not() {
        let before = Utc.timestamp_opt(119, 999_999_999).single().unwrap();
        let after = Utc.timestamp_opt(120, 0).single().unwrap();
        assert_eq!(
            wanted_projection_time_bucket(WantedKind::Missing, before),
            Some(1)
        );
        assert_eq!(
            wanted_projection_time_bucket(WantedKind::Missing, after),
            Some(2)
        );
        assert_eq!(
            wanted_projection_time_bucket(WantedKind::AwaitingAvailability, after),
            Some(2)
        );
        assert_eq!(
            wanted_projection_time_bucket(WantedKind::CutoffUpgrade, after),
            None
        );
    }
}

impl AppUseCase {
    /// One page of the derived Missing/Upgrades view. Mirrors the
    /// cutoff-unmet authorization: results are limited to the actor's authorized
    /// libraries. `MISSING` derives from the same fileless-scope query the cursor
    /// uses; `CUTOFF_UPGRADE` reuses the cutoff-unmet compute;
    /// `AWAITING_AVAILABILITY` lists the movies held behind their availability
    /// gate, from the same query but only when asked for. All join the state
    /// row (excluding paused/grabbed-active scopes), enrich title/library names,
    /// sort deterministically, then slice — the convergence progress for the sliced
    /// page is derived in one batched coverage round-trip.
    #[expect(
        clippy::too_many_arguments,
        reason = "the derived wanted view is parameterized by kind, facet, library scope, search, and paging"
    )]
    pub async fn list_wanted_scope_views(
        &self,
        actor: &User,
        kind: WantedKind,
        facet: Option<MediaFacet>,
        library_ids: Vec<String>,
        title_search: Option<String>,
        mut filter: WantedViewFilter,
        limit: i64,
        offset: i64,
        explanation: crate::ExplanationRead,
    ) -> AppResult<(Vec<WantedScopeView>, i64)> {
        let mut authorized_ids: HashSet<String> = self
            .require_privileged_library_ids(actor, facet.clone())
            .await?
            .into_iter()
            .collect();
        let requested: HashSet<String> = library_ids
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .collect();
        if !requested.is_empty() {
            authorized_ids.retain(|id| requested.contains(id));
        }
        if authorized_ids.is_empty() {
            return Ok((Vec::new(), 0));
        }
        let facet_str = facet.as_ref().map(|facet| facet.as_str().to_string());
        let title_needle = title_search
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_ascii_lowercase);
        let cached = self.current_wanted_projection(kind).await?;
        let excluded_scope_keys = self.non_wanted_state_scope_keys().await?;
        let filtered = cached
            .iter()
            .filter(|view| !excluded_scope_keys.contains(&view.scope_key))
            .filter(|view| authorized_ids.contains(&view.library_id))
            .filter(|view| {
                facet_str
                    .as_deref()
                    .is_none_or(|facet| view.facet.as_str() == facet)
            })
            .filter(|view| {
                title_needle.as_deref().is_none_or(|needle| {
                    view.title_name
                        .as_deref()
                        .is_some_and(|name| name.to_ascii_lowercase().contains(needle))
                })
            })
            .filter(|view| filter.keeps_item_type(WantedItemType::of(view)))
            .collect::<Vec<_>>();
        let filtered = if filter.title == TitleCatalogFilter::default() {
            filtered
        } else {
            let mut library_ids = authorized_ids.iter().cloned().collect::<Vec<_>>();
            library_ids.sort_unstable();
            self.prepare_title_catalog_filter(&mut filter.title, &library_ids)
                .await?;
            let matching = self
                .wanted_titles_matching(facet, &library_ids, &filtered, filter.title)
                .await?;
            filtered
                .into_iter()
                .filter(|view| matching.contains(&view.title_id))
                .collect()
        };

        let total = filtered.len() as i64;
        let offset = offset.max(0) as usize;
        let limit = limit.max(0) as usize;
        let mut page: Vec<WantedScopeView> = filtered
            .into_iter()
            .skip(offset)
            .take(limit)
            .cloned()
            .collect();

        // Join the state row + derive convergence for the sliced page only.
        self.attach_state_rows(&mut page, explanation).await?;
        self.attach_page_convergence(&mut page).await?;

        Ok((page, total))
    }

    /// The titles among `views` that pass the catalog conditions in `filter`.
    /// The store splits the candidates across statements by its bind limit.
    async fn wanted_titles_matching(
        &self,
        facet: Option<MediaFacet>,
        library_ids: &[String],
        views: &[&WantedScopeView],
        filter: TitleCatalogFilter,
    ) -> AppResult<HashSet<String>> {
        let mut candidates = views
            .iter()
            .map(|view| view.title_id.clone())
            .collect::<Vec<_>>();
        candidates.sort_unstable();
        candidates.dedup();
        // No candidates would read as no id narrowing at all.
        if candidates.is_empty() {
            return Ok(HashSet::new());
        }
        Ok(self
            .services
            .catalog
            .titles
            .list_title_ids_matching_catalog_filter(
                facet,
                library_ids,
                TitleCatalogFilter {
                    title_ids: candidates,
                    ..filter
                },
            )
            .await?
            .into_iter()
            .collect())
    }

    async fn current_wanted_projection(
        &self,
        kind: WantedKind,
    ) -> AppResult<Arc<[WantedScopeView]>> {
        use std::sync::atomic::Ordering;

        let generation = self
            .runtime
            .acquisition
            .wanted_projection_generation
            .load(Ordering::Acquire);
        let time_bucket = wanted_projection_time_bucket(kind, Utc::now());
        if let Some(cached) = self
            .runtime
            .acquisition
            .wanted_projection_cache
            .read()
            .await
            .get(&kind)
            .filter(|cached| cached.generation == generation && cached.time_bucket == time_bucket)
        {
            metrics::counter!("scryer_wanted_projection_cache_total", "result" => "hit")
                .increment(1);
            return Ok(cached.rows.clone());
        }

        metrics::counter!("scryer_wanted_projection_cache_total", "result" => "miss").increment(1);
        let _build_guard = self
            .runtime
            .acquisition
            .wanted_projection_build_lock
            .lock()
            .await;
        for attempt in 0..2 {
            let generation = self
                .runtime
                .acquisition
                .wanted_projection_generation
                .load(Ordering::Acquire);
            let now = Utc::now();
            let time_bucket = wanted_projection_time_bucket(kind, now);
            if let Some(cached) = self
                .runtime
                .acquisition
                .wanted_projection_cache
                .read()
                .await
                .get(&kind)
                .filter(|cached| {
                    cached.generation == generation && cached.time_bucket == time_bucket
                })
            {
                return Ok(cached.rows.clone());
            }

            let started_at = Instant::now();
            let mut rows = match kind {
                WantedKind::Missing => self
                    .derive_missing_targets_for_search(&now, None, true)
                    .await?
                    .into_iter()
                    .map(missing_target_to_view)
                    .collect::<Vec<_>>(),
                WantedKind::AwaitingAvailability => self
                    .derive_held_movies(&now)
                    .await?
                    .into_iter()
                    .map(held_movie_to_view)
                    .collect::<Vec<_>>(),
                WantedKind::CutoffUpgrade => self
                    .cutoff_unmet_items_under_build_lock()
                    .await?
                    .iter()
                    .cloned()
                    .filter_map(cutoff_item_to_view)
                    .collect::<Vec<_>>(),
            };
            self.enrich_view_titles(&mut rows).await;
            let libraries = self.services.catalog.libraries.list(None).await?;
            let library_presentation = libraries
                .into_iter()
                .map(|library| (library.id, (library.name, library.slug)))
                .collect::<HashMap<_, _>>();
            for view in &mut rows {
                if let Some((name, slug)) = library_presentation.get(&view.library_id) {
                    view.library_name = Some(name.clone());
                    view.library_slug = Some(slug.clone());
                }
            }
            sort_wanted_views(&mut rows);

            let generation_changed = self
                .runtime
                .acquisition
                .wanted_projection_generation
                .load(Ordering::Acquire)
                != generation;
            let time_bucket_changed =
                wanted_projection_time_bucket(kind, Utc::now()) != time_bucket;
            if generation_changed || time_bucket_changed {
                if attempt == 0 {
                    continue;
                }
                return Err(AppError::Repository(
                    "wanted projection changed while it was being rebuilt; retry the request"
                        .to_string(),
                ));
            }
            let rows: Arc<[WantedScopeView]> = Arc::from(rows);
            self.runtime
                .acquisition
                .wanted_projection_cache
                .write()
                .await
                .insert(
                    kind,
                    crate::services::CachedWantedProjection {
                        generation,
                        time_bucket,
                        rows: rows.clone(),
                    },
                );
            metrics::histogram!("scryer_wanted_projection_rebuild_duration_seconds", "kind" => kind.as_str())
                .record(started_at.elapsed().as_secs_f64());
            metrics::gauge!("scryer_wanted_projection_items", "kind" => kind.as_str())
                .set(rows.len() as f64);
            return Ok(rows);
        }
        unreachable!("wanted projection rebuild attempts are bounded")
    }

    /// Every cutoff-unmet item of the instance, across all libraries and
    /// facets, in the order [`Self::compute_cutoff_unmet_items`] returns them.
    /// Rebuilt only when the wanted projection generation moves, so a request
    /// that finds it warm reads nothing that grows with the library. Callers
    /// apply the actor's library scope and their own filters to the rows.
    pub(crate) async fn current_cutoff_unmet_items(&self) -> AppResult<Arc<[CutoffUnmetItem]>> {
        use std::sync::atomic::Ordering;

        let generation = self
            .runtime
            .acquisition
            .wanted_projection_generation
            .load(Ordering::Acquire);
        if let Some(cached) = self
            .runtime
            .acquisition
            .cutoff_unmet_items_cache
            .read()
            .await
            .as_ref()
            .filter(|cached| cached.generation == generation)
        {
            return Ok(cached.items.clone());
        }
        let _build_guard = self
            .runtime
            .acquisition
            .wanted_projection_build_lock
            .lock()
            .await;
        self.cutoff_unmet_items_under_build_lock().await
    }

    /// [`Self::current_cutoff_unmet_items`] for a caller that already holds
    /// `wanted_projection_build_lock`. A set computed while the generation
    /// moved is returned without being kept: it is as fresh as an uncached
    /// compute, and the next request rebuilds.
    async fn cutoff_unmet_items_under_build_lock(&self) -> AppResult<Arc<[CutoffUnmetItem]>> {
        use std::sync::atomic::Ordering;

        let generation = self
            .runtime
            .acquisition
            .wanted_projection_generation
            .load(Ordering::Acquire);
        if let Some(cached) = self
            .runtime
            .acquisition
            .cutoff_unmet_items_cache
            .read()
            .await
            .as_ref()
            .filter(|cached| cached.generation == generation)
        {
            return Ok(cached.items.clone());
        }
        let items: Arc<[CutoffUnmetItem]> =
            Arc::from(self.compute_cutoff_unmet_items(None, None).await?);
        let unchanged = self
            .runtime
            .acquisition
            .wanted_projection_generation
            .load(Ordering::Acquire)
            == generation;
        if unchanged {
            *self
                .runtime
                .acquisition
                .cutoff_unmet_items_cache
                .write()
                .await = Some(crate::services::CachedCutoffUnmetItems {
                generation,
                items: items.clone(),
            });
        }
        Ok(items)
    }

    /// Scope keys whose state row is paused or grabbed — excluded from the active
    /// derived view. One list query, keyed by the same scope identity the cursor
    /// uses.
    pub(crate) async fn non_wanted_state_scope_keys(&self) -> AppResult<HashSet<String>> {
        let mut excluded = HashSet::new();
        // Only the coordinates are read: the key is derived from them alone.
        let scopes = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_coordinates_for_statuses(&[
                AcquisitionScopeStatus::Paused,
                AcquisitionScopeStatus::Grabbed,
            ])
            .await?;
        for item in scopes {
            let scope = SubmissionScope::from_persisted(
                &item.title_id,
                item.episode_id,
                item.collection_id,
                item.series_movie_link_id,
                None,
            );
            // Keyed the way the projection keys each quality profile's view.
            if let Some(scope_key) = convergence_scope_key(&scope, &item.title_id) {
                excluded.insert(item.profile_slot.scope_key(&scope_key));
            }
        }
        Ok(excluded)
    }

    /// Fill in `title_name`/`title_slug` for the derived rows with one batch read.
    async fn enrich_view_titles(&self, rows: &mut [WantedScopeView]) {
        let unique_title_ids = rows
            .iter()
            .map(|view| view.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        // Only the name and the slug are read, so the tag and external-id
        // queries and the rest of the row are skipped.
        let names = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(
                &unique_title_ids,
                crate::TitleListProjection {
                    include_external_ids: false,
                    include_canonical_tags: false,
                    row: VIEW_TITLE_ROW,
                },
            )
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|title| (title.id, (Some(title.name), title.slug)))
            .collect::<HashMap<_, _>>();
        for view in rows.iter_mut() {
            if view.title_name.is_some() {
                continue;
            }
            if let Some((name, slug)) = names.get(&view.title_id) {
                view.title_name = name.clone();
                view.title_slug = slug.clone();
            }
        }
    }

    /// Attach the activity-driven state rows with one repository read for the page.
    async fn attach_state_rows(
        &self,
        page: &mut [WantedScopeView],
        explanation: crate::ExplanationRead,
    ) -> AppResult<()> {
        if page.is_empty() {
            return Ok(());
        }
        let wanted_scope_keys = page
            .iter()
            .map(|view| view.scope_key.clone())
            .collect::<HashSet<_>>();
        let title_ids = page
            .iter()
            .map(|view| view.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        // A title's rows are every scope it has (each episode of a series), so
        // they are read without their decisions; only the page's own rows get
        // their latest decision, in one read below.
        let states = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids_without_decisions(&title_ids)
            .await?;
        let mut states_by_scope: HashMap<String, AcquisitionScopeState> = HashMap::new();
        for state in states {
            let scope = SubmissionScope::from_persisted(
                &state.title_id,
                state.episode_id.clone(),
                state.collection_id.clone(),
                state.series_movie_link_id.clone(),
                None,
            );
            let Some(scope_key) = convergence_scope_key(&scope, &state.title_id)
                .map(|base| state.profile_slot.scope_key(&base))
            else {
                continue;
            };
            if wanted_scope_keys.contains(scope_key.as_str()) {
                states_by_scope.insert(scope_key, state);
            }
        }
        let kept_ids = states_by_scope
            .values()
            .map(|state| state.id.clone())
            .collect::<Vec<_>>();
        let mut latest_decisions = self
            .services
            .workflow
            .acquisition_scope_states
            .list_latest_release_decisions_for_acquisition_scope_states(&kept_ids, explanation)
            .await?;
        for state in states_by_scope.values_mut() {
            state.latest_release_decision = latest_decisions.remove(&state.id);
        }
        // Each row moves to the last view of its scope; an earlier view of the
        // same scope, if the page ever repeats one, gets a copy.
        let mut remaining_views = HashMap::<String, usize>::new();
        for view in page.iter() {
            *remaining_views.entry(view.scope_key.clone()).or_default() += 1;
        }
        for view in page.iter_mut() {
            let remaining = remaining_views.entry(view.scope_key.clone()).or_default();
            *remaining = remaining.saturating_sub(1);
            view.state = if *remaining == 0 {
                states_by_scope.remove(&view.scope_key)
            } else {
                states_by_scope.get(&view.scope_key).cloned()
            };
        }
        // One grouped query for the page's items — never a read of the whole
        // standby table, which is uncapped by design.
        let wanted_item_ids = page
            .iter()
            .filter_map(|view| view.state.as_ref().map(|state| state.id.clone()))
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if !wanted_item_ids.is_empty() {
            let standby_counts = self
                .services
                .workflow
                .pending_releases
                .count_standby_pending_releases_for_wanted_items(&wanted_item_ids)
                .await?;
            for view in page.iter_mut() {
                view.standby_count = view
                    .state
                    .as_ref()
                    .and_then(|state| standby_counts.get(&state.id))
                    .copied()
                    .unwrap_or_default();
            }
        }
        // `landed_bar` is resolved on read, never stored, so neither the
        // projection nor the state row carries it. Decorated per **view** so a
        // scope with no state row still reports a number (D10).
        let scopes: Vec<crate::acquisition_workflow::LandedBarScope> = page
            .iter()
            .map(|view| crate::acquisition_workflow::LandedBarScope {
                title_id: view.title_id.clone(),
                episode_id: view.episode_id.clone(),
                collection_id: view.collection_id.clone(),
                series_movie_link_id: view.series_movie_link_id.clone(),
                profile_slot: view.profile_slot.clone(),
            })
            .collect();
        let bars = self.landed_bars_for_scopes(&scopes).await;
        for (view, bar) in page.iter_mut().zip(bars) {
            view.landed_bar = bar;
            if let Some(state) = view.state.as_mut() {
                state.landed_bar = bar;
            }
        }
        Ok(())
    }

    /// Derive per-scope convergence progress for a page in ONE coverage round-trip
    /// and attach it to each view.
    async fn attach_page_convergence(&self, page: &mut [WantedScopeView]) -> AppResult<()> {
        if page.is_empty() {
            return Ok(());
        }
        // A held movie is not searched, so it has no coverage to derive.
        let scopes: Vec<PageConvergenceScope> = page
            .iter()
            .filter(|view| view.availability_hold.is_none())
            .map(|view| PageConvergenceScope {
                title_id: view.title_id.clone(),
                scope_key: view.scope_key.clone(),
                profile_slot: view.profile_slot.clone(),
                episode_id: view.episode_id.clone(),
            })
            .collect();
        let by_scope = self.page_convergence_by_scope_key(&scopes).await;
        for view in page.iter_mut() {
            if let Some(convergence) = by_scope.get(&view.scope_key) {
                view.convergence = *convergence;
            }
        }
        Ok(())
    }

    /// Batched per-scope convergence progress for a page, keyed by
    /// scope key. Resolves `(fingerprint, routed indexers)` once per title,
    /// quality profile slot and search phase, the inputs the walk's
    /// fingerprint depends on, reads the page's episodes once, fetches
    /// all coverage rows for the page's scope keys in one round-trip, computes
    /// covered/routed counts in memory, and folds in the scheduler availability
    /// snapshot to distinguish `Deferred` from `Queued`. Shared by the Missing /
    /// Upgrades views and the cutoff-unmet page so both show identical convergence.
    pub async fn page_convergence_by_scope_key(
        &self,
        scopes: &[PageConvergenceScope],
    ) -> HashMap<String, WantedViewConvergence> {
        let mut result = HashMap::new();
        if scopes.is_empty() {
            return result;
        }

        let title_ids = scopes
            .iter()
            .map(|scope| scope.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let titles: HashMap<String, scryer_domain::Title> = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect();
        // An episode's search phase comes from its air date, as in the walk:
        // one read for the page's episodes.
        let episode_ids = scopes
            .iter()
            .filter_map(|scope| scope.episode_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let now = Utc::now();
        let pre_release_episodes: HashSet<String> = if episode_ids.is_empty() {
            HashSet::new()
        } else {
            self.services
                .catalog
                .shows
                .get_episodes_by_ids(&episode_ids)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|episode| {
                    crate::acquisition::release_search::episode_is_pre_release(
                        episode.air_date.as_deref(),
                        &now,
                    )
                })
                .map(|episode| episode.id)
                .collect()
        };
        let context_key = |scope: &PageConvergenceScope| -> ConvergenceContextKey {
            (
                scope.title_id.clone(),
                scope.profile_slot.clone(),
                scope
                    .episode_id
                    .as_ref()
                    .is_some_and(|id| pre_release_episodes.contains(id)),
            )
        };
        // One (fingerprint, routed) resolution per distinct key. Titles of
        // one page mostly share their routing inputs, so the routed indexer
        // set is resolved once per distinct input, not once per title.
        let memo = crate::acquisition::convergence::ConvergenceInputMemo::default();
        // The quality profiles of every title with a scope under an added
        // profile, in one read for the page. A failed read seeds nothing,
        // and each title then reads its own.
        let added_profile_title_ids = scopes
            .iter()
            .filter(|scope| !scope.profile_slot.is_main() && titles.contains_key(&scope.title_id))
            .map(|scope| scope.title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if !added_profile_title_ids.is_empty() {
            match self
                .services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(&added_profile_title_ids)
                .await
            {
                Ok(mut slots_by_title) => {
                    for title_id in &added_profile_title_ids {
                        memo.seed_profile_slots(
                            title_id,
                            slots_by_title.remove(title_id).unwrap_or_default(),
                        );
                    }
                }
                Err(error) => tracing::debug!(
                    error = %error,
                    "convergence: page quality profiles unavailable; titles read their own"
                ),
            }
        }
        let mut title_context: HashMap<ConvergenceContextKey, Option<TitleConvergenceContext>> =
            HashMap::new();
        for scope in scopes {
            let key = context_key(scope);
            if title_context.contains_key(&key) {
                continue;
            }
            let context = match titles.get(&scope.title_id) {
                Some(title) => {
                    self.resolve_title_convergence_context_for_title(
                        title,
                        &scope.profile_slot,
                        key.2,
                        &memo,
                    )
                    .await
                }
                None => None,
            };
            title_context.insert(key, context);
        }

        // One coverage fetch for the whole page.
        let scope_keys: Vec<String> = scopes.iter().map(|scope| scope.scope_key.clone()).collect();
        let coverage_rows = self
            .services
            .integrations
            .scope_indexer_coverage
            .list_coverage_for_scope_keys(&scope_keys)
            .await
            .unwrap_or_default();
        let mut coverage_by_scope: HashMap<String, Vec<crate::ScopeCoverageRow>> = HashMap::new();
        for row in coverage_rows {
            coverage_by_scope
                .entry(row.scope_key.clone())
                .or_default()
                .push(row);
        }

        // A coverage row holds its indexer's own coverage fingerprint, so the
        // page counts coverage with the walk's decision: the same per-indexer
        // fingerprints and the same long-tail staleness window.
        let configs = self.walk_indexer_configs(&memo).await.unwrap_or_default();
        let stale_before = self
            .convergence_settings()
            .await
            .ok()
            .and_then(|settings| settings.long_tail_reconverge)
            .map(|window| chrono::Utc::now() - window);

        let availability = self.scheduler_availability().await;
        let destination_keys = self.indexer_scheduler_destination_keys().await;

        for scope in scopes {
            let scope_key = &scope.scope_key;
            let Some(Some(context)) = title_context.get(&context_key(scope)) else {
                // No routing/profile resolvable — nothing to converge; present as
                // converged (0/0) so the UI does not show a perpetual sweep.
                result.insert(
                    scope_key.clone(),
                    WantedViewConvergence {
                        state: WantedConvergenceState::Converged,
                        indexers_covered: 0,
                        indexers_routed: 0,
                    },
                );
                continue;
            };
            let routed = &context.routed_indexer_ids;
            let uncovered = self.uncovered_among(
                &context.fingerprint,
                routed,
                coverage_by_scope
                    .get(scope_key)
                    .map_or(&[][..], Vec::as_slice),
                &configs,
                stale_before,
            );
            let routed_count = routed.len();
            let covered_count = routed_count - uncovered.len();

            let state = if uncovered.is_empty() {
                WantedConvergenceState::Converged
            } else if uncovered.iter().all(|id| {
                !availability
                    .indexer_available(destination_keys.get(id.as_str()).map(String::as_str), id)
            }) {
                WantedConvergenceState::Deferred
            } else if covered_count == 0 {
                WantedConvergenceState::Queued
            } else {
                WantedConvergenceState::Searching
            };

            result.insert(
                scope_key.clone(),
                WantedViewConvergence {
                    state,
                    indexers_covered: covered_count as i32,
                    indexers_routed: routed_count as i32,
                },
            );
        }

        result
    }

    /// Resolve `(fingerprint, routed indexers)` for a title's scopes under
    /// `profile_slot`, via its title-level search subject in that slot and
    /// search phase: the values the walk's own subject for each of those
    /// scopes gives. `None` when nothing is routed.
    async fn resolve_title_convergence_context_for_title(
        &self,
        title: &scryer_domain::Title,
        profile_slot: &scryer_domain::ProfileSlot,
        episode_pre_release: bool,
        memo: &crate::acquisition::convergence::ConvergenceInputMemo,
    ) -> Option<TitleConvergenceContext> {
        let mut subject = self
            .resolve_release_search_subject_for_title(title)
            .await
            .ok()?;
        subject.profile_slot = profile_slot.clone();
        subject.pre_release |= episode_pre_release;
        let convergence = self
            .resolve_scope_convergence_memoized(title, &subject, memo)
            .await?;
        Some(TitleConvergenceContext {
            fingerprint: convergence.fingerprint,
            routed_indexer_ids: convergence.routed_indexer_ids,
        })
    }
}

/// The title columns a derived view row shows.
const VIEW_TITLE_ROW: crate::TitleRowProjection = crate::TitleRowProjection {
    name: true,
    slug: true,
    monitored: false,
    tags: false,
    root_folder_id: false,
    created_by: false,
    created_at: false,
    year: false,
    overview: false,
    poster: false,
    background: false,
    sort_title: false,
    catalog_sort_key: false,
    imdb_id: false,
    runtime_minutes: false,
    popularity: false,
    content_status: false,
    language: false,
    first_aired: false,
    network: false,
    studio: false,
    country: false,
    aliases: false,
    tagged_aliases: false,
    metadata_language: false,
    metadata_fetched_at: false,
    min_availability: false,
    digital_release_date: false,
    movie_release_dates: false,
    folder_path: false,
};

/// A missing target's coordinates as a view row (state/enrichment/convergence
/// filled in later).
fn missing_target_to_view(target: AcquisitionTarget) -> WantedScopeView {
    WantedScopeView {
        scope_key: target.scope_key,
        title_id: target.title_id,
        library_id: target.library_id,
        facet: target.facet,
        media_type: target.media_type,
        episode_id: target.episode_id,
        collection_id: target.collection_id,
        series_movie_link_id: target.series_movie_link_id,
        profile_slot: target.profile_slot,
        season_number: target.season_number,
        episode_number: target.episode_number,
        title_name: None,
        title_slug: None,
        library_name: None,
        library_slug: None,
        is_hot: target.is_hot,
        state: None,
        landed_bar: None,
        standby_count: 0,
        convergence: pending_convergence(),
        availability_hold: None,
    }
}

/// A movie held behind its availability gate as a view row. It is cold, and
/// its convergence stays at the placeholder: nothing searches it.
fn held_movie_to_view(movie: HeldMovie) -> WantedScopeView {
    WantedScopeView {
        scope_key: movie.scope_key,
        title_id: movie.title_id,
        library_id: movie.library_id,
        facet: movie.facet,
        media_type: "movie".to_string(),
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        profile_slot: scryer_domain::ProfileSlot::main(),
        season_number: None,
        episode_number: None,
        title_name: None,
        title_slug: None,
        library_name: None,
        library_slug: None,
        is_hot: false,
        state: None,
        landed_bar: None,
        standby_count: 0,
        convergence: pending_convergence(),
        availability_hold: Some(movie.availability),
    }
}

/// A cutoff-unmet item as a view row. Upgrades are always cold. `None` when the
/// item's scope has no derivable convergence key.
fn cutoff_item_to_view(item: CutoffUnmetItem) -> Option<WantedScopeView> {
    let scope =
        SubmissionScope::from_persisted(&item.title_id, item.episode_id.clone(), None, None, None);
    let scope_key = item
        .profile_slot
        .scope_key(&convergence_scope_key(&scope, &item.title_id)?);
    let media_type = if item.episode_id.is_some() {
        "episode"
    } else {
        "movie"
    };
    Some(WantedScopeView {
        scope_key,
        title_id: item.title_id,
        library_id: item.library_id,
        facet: item.title_facet,
        media_type: media_type.to_string(),
        episode_id: item.episode_id,
        collection_id: None,
        series_movie_link_id: None,
        profile_slot: item.profile_slot,
        season_number: item.season_number,
        episode_number: item.episode_number,
        title_name: Some(item.title_name),
        title_slug: item.title_slug,
        library_name: item.library_name,
        library_slug: item.library_slug,
        is_hot: false,
        state: None,
        landed_bar: None,
        standby_count: 0,
        convergence: pending_convergence(),
        availability_hold: None,
    })
}

/// Placeholder convergence used before the batched per-page derivation fills it in.
fn pending_convergence() -> WantedViewConvergence {
    WantedViewConvergence {
        state: WantedConvergenceState::Queued,
        indexers_covered: 0,
        indexers_routed: 0,
    }
}

/// Digits of `value`, or `i64::MAX` when absent — matches the cutoff-unmet sort so
/// Missing and Upgrades order identically.
fn parse_sort_number(value: Option<&str>) -> i64 {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| {
            let digits: String = value.chars().filter(char::is_ascii_digit).collect();
            (!digits.is_empty())
                .then(|| digits.parse::<i64>().ok())
                .flatten()
        })
        .unwrap_or(i64::MAX)
}

// ── Interactive acquisition-search job ─────────────

/// One scope to search in an interactive acquisition-search job.
#[derive(Clone, Debug)]
pub(crate) struct AcquisitionSearchScope {
    title_id: String,
    scope: SubmissionScope,
    /// The convergence scope key this row resolved to, so a plan that runs the
    /// staged walk can restrict the walk to exactly the scopes the request
    /// narrowed to.
    pub(crate) scope_key: String,
    /// The quality profile the scope is searched and grabbed for.
    pub(crate) profile_slot: scryer_domain::ProfileSlot,
    /// Human label for the progress `currentTitle` field.
    label: String,
}

/// A wanted identifier resolved to its title, scope and quality profile.
struct ResolvedScopeIdentifier {
    title_id: String,
    scope: SubmissionScope,
    profile_slot: scryer_domain::ProfileSlot,
    /// Whether the identifier itself names its quality profile, rather than
    /// falling to the main one for want of a suffix.
    names_profile: bool,
}

/// What an acquisition-search job will actually run.
#[derive(Clone, Debug)]
pub(crate) enum AcquisitionSearchPlan {
    /// A title-scoped request for an episodic title: the same staged walk the
    /// convergence cycle runs, under interactive intent, so the pack stages
    /// exist before any episode scope grabs.
    TitleWalk {
        title_id: String,
        /// Restrict the walk to one season, when the request named one.
        season_number: Option<u32>,
        /// The scopes the request resolved to. The walk derives the title's
        /// acquisition targets and keeps only these, because the request
        /// narrowed by wanted kind, facet and library and the derivation does
        /// not: a cutoff-unmet request must not go on to search the title's
        /// missing scopes. The pack stages are then derived from what is left.
        scope_keys: HashSet<String>,
    },
    /// Row-anchored requests and facet/library-wide sweeps: one
    /// `queue_best_release` per scope, unchanged.
    Scopes(Vec<AcquisitionSearchScope>),
}

/// What a title walk contributed to the job's terminal status.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct AcquisitionSearchWalkOutcome {
    total: usize,
    processed: usize,
    grabbed: usize,
    failed: usize,
    /// A work item could not submit because its download client was
    /// unavailable. `acquisition_search_job_status` fails the job on that even
    /// when other work items merely found nothing.
    submit_unavailable: bool,
}

impl AcquisitionSearchPlan {
    /// The job's starting `total`. A walk replaces it with its own work-item
    /// count (pack stages included) on the first progress step.
    fn scope_count(&self) -> usize {
        match self {
            Self::TitleWalk { scope_keys, .. } => scope_keys.len(),
            Self::Scopes(scopes) => scopes.len(),
        }
    }
}

/// Request for the interactive acquisition-search job. A bare
/// request searches every derived target of `wanted_kind`; the narrowing fields
/// filter that set, and `wanted_item_id` (a state-row id or a scope key) selects a
/// single scope.
#[derive(Clone, Debug, Default)]
pub struct AcquisitionSearchRequest {
    /// Explicit title/season search: missing and upgrades, overriding title monitoring.
    pub automatic: bool,
    pub wanted_kind: WantedKind,
    pub facet: Option<MediaFacet>,
    pub library_ids: Vec<String>,
    pub title_id: Option<String>,
    pub season_number: Option<i32>,
    pub wanted_item_id: Option<String>,
    /// The quality profile an automatic search acts for; `None` is the main
    /// quality profile.
    pub profile_slot: Option<scryer_domain::ProfileSlot>,
}

/// `Missing` is the default target set for the interactive search request — matching the `wantedItems` query default. Defined here because that's
/// the only consumer of a defaulted `WantedKind`.
impl Default for WantedKind {
    fn default() -> Self {
        Self::Missing
    }
}

/// Progress snapshot persisted in the job run's `progress_json`,
/// read back by the `acquisitionSearchJob` query and pushed via `jobRunEvents`.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AcquisitionSearchProgress {
    /// One of the `AcquisitionSearchJobStateValue` snake_case names.
    pub state: String,
    pub total: usize,
    pub processed: usize,
    pub grabbed_count: usize,
    pub failed_count: usize,
    pub current_title: Option<String>,
}

/// App-side view of the interactive acquisition-search job for the GraphQL query
///. Built from the persisted run record + its progress json.
#[derive(Clone, Debug)]
pub struct AcquisitionSearchJobView {
    pub id: String,
    /// Snake_case `AcquisitionSearchJobStateValue` name.
    pub state: String,
    pub total: i32,
    pub processed: i32,
    pub grabbed_count: i32,
    pub failed_count: i32,
    pub current_title: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
}

/// Map a terminal/running job-run status onto the acquisition-search job state
/// vocabulary. Partial failures use `Warning` internally but are still a
/// completed search; only the explicit cancellation signal is cancelled.
/// Whether a scope's search error counts against the job. A search that finds
/// nothing grabbable — nothing at all, or nothing auto-eligible — is a completed
/// search, not a failure: the typed `NoAutoEligibleRelease` expresses the same
/// outcome the old `Validation("no auto-eligible release found")` did.
pub(crate) fn scope_search_error_is_failure(error: &AppError) -> bool {
    !matches!(error, AppError::NoAutoEligibleRelease { .. })
}
/// The job's terminal status. It completes when no scope failed; it fails when
/// nothing was grabbed and either every scope failed or a scope could not submit
/// because its download client was unavailable (a mapped client that is
/// disabled fails the job, even though the release itself is only parked —
/// `Pending`, never blocklisted — for convergence); otherwise it carries a
/// warning for the partial result.
fn acquisition_search_job_status(
    grabbed: usize,
    processed: usize,
    failed: usize,
    submit_unavailable: bool,
    cancelled: bool,
) -> JobRunStatus {
    if cancelled {
        JobRunStatus::Warning
    } else if failed == 0 {
        JobRunStatus::Completed
    } else if grabbed == 0 && (processed == failed || submit_unavailable) {
        JobRunStatus::Failed
    } else {
        JobRunStatus::Warning
    }
}
/// The single item a waiting or running search was started for, when it was
/// started for one.
fn acquisition_search_run_scope_key(run: &JobRun) -> Option<String> {
    let progress: serde_json::Value =
        scryer_codec::json::from_str(run.progress_json.as_deref()?).ok()?;
    progress["search"]["scopeKey"].as_str().map(str::to_string)
}
impl AppUseCase {
    /// The waiting or running search of the single item `scope_key`, if any.
    async fn active_acquisition_search_for_scope(&self, scope_key: Option<&str>) -> Option<JobRun> {
        let scope_key = scope_key?;
        self.runtime
            .jobs
            .job_run_tracker
            .list_active()
            .await
            .into_iter()
            .find(|run| {
                run.job_key == JobKey::AcquisitionSearch
                    && acquisition_search_run_scope_key(run).as_deref() == Some(scope_key)
            })
    }
}
fn progress_with_search_context(
    progress: &AcquisitionSearchProgress,
    previous: Option<&str>,
) -> Option<String> {
    let mut value = serde_json::to_value(progress).ok()?;
    let previous =
        previous.and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok());
    value["revision"] = serde_json::json!(
        previous
            .as_ref()
            .and_then(|value| value["revision"].as_u64())
            .unwrap_or(0)
            .saturating_add(1)
    );
    if let Some(search) = previous.and_then(|value| value.get("search").cloned()) {
        value["search"] = search;
    }
    scryer_codec::json::to_string(&value).ok()
}

fn summary_with_search_progress(previous: Option<&str>, progress: &serde_json::Value) -> String {
    let mut summary = previous
        .and_then(|json| {
            scryer_codec::json::from_str::<serde_json::Map<String, serde_json::Value>>(json).ok()
        })
        .unwrap_or_default();
    if let Some(fields) = progress.as_object() {
        summary.extend(fields.clone());
    }
    serde_json::Value::Object(summary).to_string()
}

fn acquisition_search_state_for_status(status: JobRunStatus, cancelled: bool) -> &'static str {
    if cancelled {
        return "cancelled";
    }
    match status {
        JobRunStatus::Completed => "completed",
        JobRunStatus::Failed => "failed",
        JobRunStatus::Warning => "completed",
        JobRunStatus::Cancelled => "cancelled",
        _ => "running",
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod acquisition_search_state_tests {
    use super::*;
    #[test]
    fn completion_preserves_lifecycle_request_metadata() {
        let original = serde_json::json!({
            "schema_version": 1,
            "maintenance_action_request": {"wanted_kind": "missing", "title_id": "title"},
        });
        let progress = serde_json::json!({"outcome": "no_eligible_work", "processed": 0});
        let summary: serde_json::Value = scryer_codec::json::from_str(
            &summary_with_search_progress(Some(&original.to_string()), &progress),
        )
        .unwrap();
        assert_eq!(
            summary["maintenance_action_request"],
            original["maintenance_action_request"]
        );
        assert_eq!(summary["schema_version"], 1);
        assert_eq!(summary["outcome"], "no_eligible_work");
    }

    #[test]
    fn search_context_survives_progress_updates_and_legacy_progress_is_readable() {
        let progress = AcquisitionSearchProgress {
            state: "running".into(),
            total: 2,
            processed: 1,
            grabbed_count: 0,
            failed_count: 0,
            current_title: None,
        };
        let old = serde_json::json!({"search": {"titleId": "t", "seasonNumber": 0, "intent": "AUTOMATIC"}, "revision": 4});
        let next = progress_with_search_context(&progress, Some(&old.to_string())).unwrap();
        let value: serde_json::Value = scryer_codec::json::from_str(&next).unwrap();
        assert_eq!(value["search"], old["search"]);
        assert_eq!(value["revision"], 5);
        assert_eq!(
            scryer_codec::json::from_str::<AcquisitionSearchProgress>(&next)
                .unwrap()
                .processed,
            1
        );
        let legacy = serde_json::to_string(&progress).unwrap();
        assert_eq!(
            scryer_codec::json::from_str::<AcquisitionSearchProgress>(&legacy)
                .unwrap()
                .total,
            2
        );
    }

    #[test]
    fn a_search_that_finds_nothing_grabbable_is_not_a_failed_scope() {
        assert!(scope_search_error_is_failure(&AppError::Validation(
            "no auto-eligible release found".into()
        )));
        assert!(!scope_search_error_is_failure(
            &AppError::NoAutoEligibleRelease {
                candidate_count: 3,
                reasons: Vec::new(),
            }
        ));
        assert!(scope_search_error_is_failure(&AppError::Repository(
            "indexer exploded".into()
        )));
        assert!(
            scope_search_error_is_failure(&AppError::Validation(
                "title is locked by a move".into()
            )),
            "a blocked scope is not a successful empty search"
        );
        assert!(scope_search_error_is_failure(
            &AppError::download_submit_unavailable("mapped download client is globally disabled")
        ));
    }
    #[test]
    fn an_all_empty_search_completes_and_a_disabled_mapped_client_fails_it() {
        // 98 scopes, none grabbable: completed, not failed.
        assert_eq!(
            acquisition_search_job_status(0, 98, 0, false, false),
            JobRunStatus::Completed
        );
        // One scope could not submit (mapped client disabled), the rest found
        // nothing: the job fails even though only one scope counted against it.
        assert_eq!(
            acquisition_search_job_status(0, 98, 1, true, false),
            JobRunStatus::Failed
        );
        // A definitive failure on one scope among many is a warning.
        assert_eq!(
            acquisition_search_job_status(0, 98, 1, false, false),
            JobRunStatus::Warning
        );
        // Every scope failed: failed.
        assert_eq!(
            acquisition_search_job_status(0, 2, 2, false, false),
            JobRunStatus::Failed
        );
        // Something was grabbed elsewhere: a partial result, not a failure.
        assert_eq!(
            acquisition_search_job_status(1, 98, 1, true, false),
            JobRunStatus::Warning
        );
        assert_eq!(
            acquisition_search_job_status(0, 98, 1, true, true),
            JobRunStatus::Warning
        );
    }

    #[test]
    fn warning_is_completed_unless_the_search_was_cancelled() {
        assert_eq!(
            acquisition_search_state_for_status(JobRunStatus::Warning, false),
            "completed"
        );
        assert_eq!(
            acquisition_search_state_for_status(JobRunStatus::Warning, true),
            "cancelled"
        );
        assert_eq!(
            acquisition_search_state_for_status(JobRunStatus::Completed, true),
            "cancelled"
        );
    }
}

impl AppUseCase {
    /// Start the interactive acquisition-search job:
    /// single-flight guarded, permission-checked (ManageTitles for a title-scoped
    /// request, ManageCatalogSettings for a facet/library-wide one — mirroring
    /// `scanLibrary`), then runs the per-scope best-release search+grab off a
    /// spawned task under a cancellation token. Returns the started run for the
    /// payload; progress is polled via `acquisition_search_job` and pushed via
    /// `jobRunEvents`.
    pub async fn start_acquisition_search_job(
        &self,
        actor: &User,
        request: AcquisitionSearchRequest,
    ) -> AppResult<JobRun> {
        if request.automatic
            && (request
                .title_id
                .as_deref()
                .is_none_or(|id| id.trim().is_empty())
                || request.wanted_item_id.is_some())
        {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::AutomaticSearchRequiresTitleCannotSelectWantedItem,
                "Automatic search requires a title and cannot select a Wanted item",
            ));
        }
        // A search of one item the operator picked waits its turn behind the
        // running search instead of being refused: searches take as long as
        // the indexers do, and an operator picks several items in a row.
        // Broader searches keep single admission.
        let single_item = !request.automatic
            && request
                .wanted_item_id
                .as_deref()
                .is_some_and(|id| !id.trim().is_empty());
        let another_search_running = || {
            AppError::validation_refused(
                crate::AcquisitionReason::AnotherSearchRunning,
                "Another search is running. Wait for it to finish or cancel it before starting this search.",
            )
        };
        let search_guard = self
            .runtime
            .jobs
            .acquisition_search_lock
            .clone()
            .try_lock_owned()
            .ok();
        if search_guard.is_none() && !single_item {
            return Err(another_search_running());
        }
        let search_guard = if self
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::AcquisitionSearch)
            .await
        {
            if !single_item {
                return Err(another_search_running());
            }
            // Searches are already waiting: join the line behind them.
            None
        } else {
            search_guard
        };

        self.authorize_acquisition_search(actor, &request).await?;
        let scopes = self
            .resolve_acquisition_search_scopes(actor, &request)
            .await?;
        let queued_scope_key = if single_item {
            scopes
                .first()
                .map(|scope| scope.scope_key.clone())
                .filter(|key| !key.is_empty())
        } else {
            None
        };
        // Asking again for an item whose search is waiting or running returns
        // that search; it is not searched twice.
        if let Some(existing) = self
            .active_acquisition_search_for_scope(queued_scope_key.as_deref())
            .await
        {
            return Ok(existing);
        }
        let plan = self.acquisition_search_plan(&request, scopes).await?;

        let now = chrono::Utc::now();
        let mut run = JobRunRecord {
            activity: Default::default(),
            id: Id::new().0,
            job_key: JobKey::AcquisitionSearch,
            operation_type: format!(
                "acquisition_search:{}:{}",
                request.wanted_kind.as_str(),
                plan.scope_count()
            ),
            status: if search_guard.is_some() {
                JobRunStatus::Running
            } else {
                JobRunStatus::Queued
            },
            trigger_source: JobTriggerSource::Manual,
            actor_user_id: Some(actor.id.clone()),
            progress_json: scryer_codec::json::to_string(&AcquisitionSearchProgress {
                state: "running".to_string(),
                total: plan.scope_count(),
                processed: 0,
                grabbed_count: 0,
                failed_count: 0,
                current_title: None,
            })
            .ok(),
            summary_json: None,
            summary_text: None,
            error_text: None,
            started_at: now,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };
        let mut progress: serde_json::Value =
            scryer_codec::json::from_str(run.progress_json.as_deref().unwrap_or("{}"))
                .map_err(|error| AppError::Repository(error.to_string()))?;
        progress["search"] = serde_json::json!({
            "titleId": request.title_id,
            "seasonNumber": request.season_number,
            "intent": if request.automatic { "AUTOMATIC" } else { "WANTED" },
            "scopeKey": queued_scope_key,
        });
        run.progress_json = Some(progress.to_string());
        // The same-item check and the new run's entry among the active runs
        // are one step, so two requests for one item cannot both start a
        // search of it. The step holds only the check and the row insert.
        let start_guard = match queued_scope_key {
            Some(_) => Some(
                self.runtime
                    .jobs
                    .acquisition_search_start_lock
                    .clone()
                    .lock_owned()
                    .await,
            ),
            None => None,
        };
        if let Some(existing) = self
            .active_acquisition_search_for_scope(queued_scope_key.as_deref())
            .await
        {
            return Ok(existing);
        }
        run = self.services.events.job_runs.create_job_run(&run).await?;
        let handle = self
            .attach_job_run(
                run.clone(),
                crate::AttachedControls::new(DomainEventActor::from(actor)).cancellable(),
                false,
            )
            .await;
        drop(start_guard);
        let run_payload = self.registered_run_payload(&handle).await;
        let cancellation = handle.cancellation();

        let actor_event = DomainEventActor::from(actor);
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor_event.clone(),
                run.id.clone(),
                DomainEventPayload::JobRunStarted(JobRunStartedEventData {
                    run_id: run.id.clone(),
                    job_key: run.job_key.as_str().to_string(),
                    operation_type: run.operation_type.clone(),
                    trigger_source: run.trigger_source.as_str().to_string(),
                }),
            ))
            .await;

        let app = self.clone();
        let actor = actor.clone();
        // Tracked by the restore coordinator so a restore waits for the
        // search instead of replacing the database under it.
        self.restore_coordinator().spawn_task(async move {
            let run_handle = handle;
            // A panic inside the search is caught here, so it still ends the
            // job run and releases its cancellation entry instead of leaving
            // the run listed as running.
            let panic_run = run.clone();
            let panic_actor = actor_event.clone();
            let panic_total = plan.scope_count();
            let worker = app.clone();
            let search = std::panic::AssertUnwindSafe(async move {
                let app = worker;
                let mut run = run;
                let search_guard = match search_guard {
                    Some(guard) => guard,
                    None => {
                        let admission = app.runtime.jobs.acquisition_search_lock.clone();
                        let guard = tokio::select! {
                            guard = admission.lock_owned() => guard,
                            _ = cancellation.cancelled() => {
                                let total = plan.scope_count();
                                app.finish_acquisition_search_job(
                                    run,
                                    actor_event,
                                    total,
                                    0,
                                    0,
                                    0,
                                    false,
                                    true,
                                )
                                .await;
                                return;
                            }
                        };
                        run.status = JobRunStatus::Running;
                        guard
                    }
                };
                app.run_acquisition_search_job(
                    run,
                    actor,
                    actor_event,
                    plan,
                    cancellation,
                    search_guard,
                )
                .await;
            });
            if futures_util::FutureExt::catch_unwind(search).await.is_err() {
                app.finish_acquisition_search_job(
                    panic_run,
                    panic_actor,
                    panic_total,
                    1,
                    0,
                    1,
                    false,
                    false,
                )
                .await;
            }
            // The search stored its own end.
            run_handle.release();
        });

        Ok(run_payload)
    }

    /// Dispatch a policy-owned Search through the same acquisition worker as an
    /// interactive search. The accepted receipt and the job row commit together
    /// before this method returns or spawns; an existing receipt deliberately
    /// returns without starting another worker.
    pub async fn start_lifecycle_acquisition_search_job(
        &self,
        actor: &User,
        request: AcquisitionSearchRequest,
        receipt: scryer_domain::LifecycleActionJobReceipt,
    ) -> AppResult<scryer_domain::LifecycleActionJobReceipt> {
        receipt
            .validate_schema()
            .map_err(|error| AppError::Validation(error.to_string()))?;
        let Some(job_run_id) = receipt.job_run_id.clone() else {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::LifecycleSearchDispatchRequiresPreallocatedJobRunId,
                "lifecycle Search dispatch requires a preallocated job run id",
            ));
        };
        if receipt.state != scryer_domain::LifecycleActionJobReceiptState::Accepted {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::LifecycleSearchDispatchRequiresAcceptedReceiptIntent,
                "lifecycle Search dispatch requires an accepted receipt intent",
            ));
        }

        if let Some(existing) = self
            .services
            .customization
            .lifecycle_evaluation
            .list_action_job_receipts(&receipt.key)
            .await?
            .into_iter()
            .find(|existing| {
                existing.request_hash == receipt.request_hash
                    && existing.logical_request_key == receipt.logical_request_key
                    && matches!(
                        existing.state,
                        scryer_domain::LifecycleActionJobReceiptState::Accepted
                            | scryer_domain::LifecycleActionJobReceiptState::Completed
                    )
            })
        {
            return Ok(existing);
        }

        self.authorize_acquisition_search(actor, &request).await?;
        let scopes = self
            .resolve_acquisition_search_scopes(actor, &request)
            .await?;
        let plan = self.acquisition_search_plan(&request, scopes).await?;
        let search_guard = match self
            .runtime
            .jobs
            .acquisition_search_lock
            .clone()
            .try_lock_owned()
        {
            Ok(guard) => guard,
            Err(_) => {
                if let Some(existing) = self
                    .services
                    .customization
                    .lifecycle_evaluation
                    .list_action_job_receipts(&receipt.key)
                    .await?
                    .into_iter()
                    .find(|existing| {
                        existing.request_hash == receipt.request_hash
                            && existing.logical_request_key == receipt.logical_request_key
                            && matches!(
                                existing.state,
                                scryer_domain::LifecycleActionJobReceiptState::Accepted
                                    | scryer_domain::LifecycleActionJobReceiptState::Completed
                            )
                    })
                {
                    return Ok(existing);
                }
                return Err(AppError::validation_refused(
                    crate::AcquisitionReason::SearchRunning,
                    "an acquisition search job is already running",
                ));
            }
        };
        if self
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::AcquisitionSearch)
            .await
        {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::SearchRunning,
                "an acquisition search job is already running",
            ));
        }

        let now = chrono::Utc::now();
        let run = JobRunRecord {
            activity: Default::default(),
            id: job_run_id,
            job_key: JobKey::AcquisitionSearch,
            operation_type: format!(
                "maintenance_acquisition_search:{}:{}",
                request.wanted_kind.as_str(),
                plan.scope_count()
            ),
            status: JobRunStatus::Running,
            trigger_source: JobTriggerSource::SystemInternal,
            // The synthetic system actor has no `users` row, and the job's
            // actor column references one. The summary records it instead.
            actor_user_id: crate::WorkOwner::of(actor).user_id().map(str::to_string),
            progress_json: scryer_codec::json::to_string(&AcquisitionSearchProgress {
                state: "running".to_string(),
                total: plan.scope_count(),
                processed: 0,
                grabbed_count: 0,
                failed_count: 0,
                current_title: None,
            })
            .ok(),
            summary_json: Some({
                let mut summary = serde_json::json!({
                    "schema_version": 1,
                    "system_actor": crate::WorkOwner::of(actor).is_scryer(),
                    "permission_limit": crate::WorkOwner::of(actor).limit(),
                    "maintenance_action_request": {
                        "automatic": request.automatic,
                        "wanted_kind": request.wanted_kind.as_str(),
                        "facet": request.facet.map(|facet| facet.as_str()),
                        "library_ids": request.library_ids,
                        "title_id": request.title_id,
                        "season_number": request.season_number,
                        "wanted_item_id": request.wanted_item_id,
                    }
                });
                if let Some(profile_slot) = request
                    .profile_slot
                    .as_ref()
                    .filter(|profile_slot| !profile_slot.is_main())
                {
                    summary["maintenance_action_request"]["profile_slot"] =
                        serde_json::Value::String(profile_slot.as_str().to_string());
                }
                summary.to_string()
            }),
            summary_text: None,
            error_text: None,
            started_at: now,
            completed_at: None,
            created_at: now,
            updated_at: now,
        };
        let (run, receipt) = match self
            .services
            .events
            .job_runs
            .create_lifecycle_search_job_run(&run, &receipt)
            .await?
        {
            LifecycleSearchJobRunCreation::Existing { receipt } => return Ok(receipt),
            LifecycleSearchJobRunCreation::Created { run, receipt } => (*run, receipt),
        };

        let actor_event = DomainEventActor::from(actor);
        // The row was created with its receipt in one step, so the run is
        // attached rather than registered.
        let handle = self
            .attach_job_run(
                run.clone(),
                crate::AttachedControls::new(actor_event.clone()).cancellable(),
                true,
            )
            .await;
        let cancellation = handle.cancellation();
        let app = self.clone();
        let actor = actor.clone();
        tokio::spawn(async move {
            app.run_acquisition_search_job(
                run,
                actor,
                actor_event,
                plan,
                cancellation,
                search_guard,
            )
            .await;
            // The search stored its own end.
            handle.release();
        });
        Ok(receipt)
    }

    /// Reserve and resume durable lifecycle searches before startup marks
    /// other abandoned jobs failed. Reuse their receipt and job identities.
    pub async fn resume_interrupted_lifecycle_searches(&self) -> AppResult<Vec<String>> {
        let runs = self.services.events.job_runs.list_active_job_runs().await?;
        let mut reserved = Vec::new();
        for run in runs {
            if run.job_key == JobKey::AcquisitionSearch
                && run
                    .operation_type
                    .starts_with("maintenance_acquisition_search:")
                && !run.status.is_terminal()
            {
                // The run's controls reserve it: a run that already has them
                // is being searched, and a cancel during recovery reaches it.
                let cancellation = tokio_util::sync::CancellationToken::new();
                let entry = crate::jobs::definitions::JobRunControlEntry::cancellable(
                    run.actor_user_id.clone(),
                    cancellation.clone(),
                );
                if self
                    .runtime
                    .jobs
                    .job_run_tracker
                    .reserve_controls(&run.id, entry)
                    .await
                {
                    reserved.push((run, cancellation));
                }
            }
        }
        let ids = reserved.iter().map(|(run, _)| run.id.clone()).collect();
        if reserved.is_empty() {
            return Ok(ids);
        }
        let app = self.clone();
        self.restore_coordinator().clone().spawn_worker(async move {
            // One worker at a time, sharing admission with live searches.
            for (mut run, cancellation) in reserved {
                let guard = app
                    .runtime
                    .jobs
                    .acquisition_search_lock
                    .clone()
                    .lock_owned()
                    .await;
                let prepared = async {
                    let persisted = app
                        .services
                        .events
                        .job_runs
                        .get_job_run(&run.id)
                        .await?
                        .ok_or_else(|| AppError::not_found_reason(crate::AcquisitionReason::RecoverySearchJobNotFound, "recovery search job"))?;
                    if persisted.status.is_terminal() {
                        return Ok(None);
                    }
                    #[derive(serde::Deserialize)]
                    struct SavedRequest {
                        #[serde(default)]
                        automatic: bool,
                        wanted_kind: String,
                        facet: Option<String>,
                        library_ids: Vec<String>,
                        title_id: Option<String>,
                        season_number: Option<i32>,
                        wanted_item_id: Option<String>,
                        #[serde(default)]
                        profile_slot: Option<String>,
                    }
                    let summary: serde_json::Value =
                        scryer_codec::json::from_str(persisted.summary_json.as_deref().unwrap_or(""))
                            .map_err(|e| {
                                AppError::Repository(format!("invalid saved search: {e}"))
                            })?;
                    if summary["schema_version"].as_u64() != Some(1) {
                        return Err(AppError::validation_refused(crate::AcquisitionReason::SearchVersionUnsupported, "unsupported saved search version"));
                    }
                    let saved: SavedRequest =
                        <SavedRequest as serde::Deserialize>::deserialize(&summary["maintenance_action_request"])
                            .map_err(|e| {
                                AppError::Repository(format!("invalid saved search request: {e}"))
                            })?;
                    let request = AcquisitionSearchRequest {
                        automatic: saved.automatic,
                        wanted_kind: WantedKind::parse(&saved.wanted_kind).ok_or_else(|| {
                            AppError::validation_refused(crate::AcquisitionReason::WantedKindInvalid, "invalid saved wanted kind")
                        })?,
                        facet: saved
                            .facet
                            .map(|facet| {
                                MediaFacet::parse(&facet).ok_or_else(|| {
                                    AppError::validation_refused(crate::AcquisitionReason::SearchFacetInvalid, "invalid saved search facet")
                                })
                            })
                            .transpose()?,
                        library_ids: saved.library_ids,
                        title_id: saved.title_id,
                        season_number: saved.season_number,
                        wanted_item_id: saved.wanted_item_id,
                        profile_slot: saved
                            .profile_slot
                            .as_deref()
                            .map(crate::library::profile_slots::parse_quality_profile_key)
                            .transpose()?,
                    };
                    // A lifecycle sequence dispatches its Search step as the
                    // synthetic system actor, which has no persisted user row.
                    // Reconstructing it is what makes those steps recoverable
                    // at all; `UserStore` would answer "no such user" forever.
                    // The job records it as `system_actor` in its summary with
                    // no actor id, because the actor column references
                    // `users`; the id form is still read for older rows.
                    let system_actor = summary["system_actor"].as_bool() == Some(true)
                        || persisted.actor_user_id.as_deref() == Some(User::SYSTEM_EXECUTION_ID);
                    let owner = if system_actor {
                        crate::WorkOwner::Scryer
                    } else {
                        let actor_id = persisted.actor_user_id.as_deref().ok_or_else(|| {
                            AppError::validation_refused(crate::AcquisitionReason::SearchActorUnavailable, "search actor is unavailable")
                        })?;
                        // A search an API key queued keeps that key's limit.
                        let stored_limit = summary
                            .get("permission_limit")
                            .map(<Option<scryer_domain::PermissionSet> as serde::Deserialize>::deserialize)
                            .transpose()
                            .map_err(|error| AppError::Repository(error.to_string()))?
                            .flatten();
                        crate::WorkOwner::from_stored_user_id(Some(actor_id)).with_limit(stored_limit)
                    };
                    let actor = app.caller_for_work(&owner).await?.ok_or_else(|| {
                        AppError::validation_refused(crate::AcquisitionReason::SearchActorNoLongerExists, "search actor no longer exists")
                    })?;
                    if !owner.is_scryer() && !actor.login_status().is_enabled() {
                        return Err(AppError::unauthorized_reason(crate::AcquisitionReason::SearchActorDisabled, "search actor is disabled"));
                    }
                    app.authorize_acquisition_search(&actor, &request).await?;
                    let scopes = app
                        .resolve_acquisition_search_scopes(&actor, &request)
                        .await?;
                    let plan = app.acquisition_search_plan(&request, scopes).await?;
                    Ok::<_, AppError>(Some((persisted, actor, plan)))
                }
                .await;
                match prepared {
                    Ok(Some((persisted, actor, plan))) => {
                        app.runtime
                            .jobs
                            .job_run_tracker
                            .upsert_active_run(JobRun::from_record(&persisted, None))
                            .await;
                        if cancellation.is_cancelled() {
                            app.finish_acquisition_search_job(
                                persisted,
                                DomainEventActor::from(&actor),
                                0,
                                0,
                                0,
                                0,
                                false,
                                true,
                            )
                            .await;
                            continue;
                        }
                        app.run_acquisition_search_job(
                            persisted,
                            actor.clone(),
                            DomainEventActor::from(&actor),
                            plan,
                            cancellation,
                            guard,
                        )
                        .await;
                    }
                    Ok(None) => {
                        app.runtime
                            .jobs
                            .job_run_tracker
                            .release_controls(&run.id)
                            .await;
                    }
                    Err(error) => {
                        run.status = JobRunStatus::Failed;
                        run.completed_at = Some(chrono::Utc::now());
                        run.updated_at = chrono::Utc::now();
                        run.error_text = Some(format!("Automatic search recovery failed: {error}"));
                        if let Err(write_error) =
                            app.services.events.job_runs.update_job_run(&run).await
                        {
                            tracing::warn!(job_id = %run.id, error = %write_error, "could not persist search recovery failure");
                        }
                        app.runtime
                            .jobs
                            .job_run_tracker
                            .upsert_active_run(JobRun::from_record(&run, None))
                            .await;
                        app.runtime
                            .jobs
                            .job_run_tracker
                            .release_controls(&run.id)
                            .await;
                    }
                }
            }
        });
        Ok(ids)
    }

    /// Which of the two shapes an acquisition-search request runs as.
    ///
    /// A title-scoped request for an episodic title runs the staged walk: the
    /// pack stages have to exist before any episode scope grabs, and expanding
    /// the title to one episode-subject `queue_best_release` per scope cannot
    /// produce them. Everything else keeps `queue_best_release`: a row-anchored
    /// request names one scope the operator picked, and a facet- or
    /// library-wide sweep is not a walk over one title.
    pub(crate) async fn acquisition_search_plan(
        &self,
        request: &AcquisitionSearchRequest,
        scopes: Vec<AcquisitionSearchScope>,
    ) -> AppResult<AcquisitionSearchPlan> {
        let row_anchored = request
            .wanted_item_id
            .as_deref()
            .map(str::trim)
            .is_some_and(|value| !value.is_empty());
        let Some(title_id) = request
            .title_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return Ok(AcquisitionSearchPlan::Scopes(scopes));
        };
        if row_anchored {
            return Ok(AcquisitionSearchPlan::Scopes(scopes));
        }
        let Some(title) = self.services.catalog.titles.get_by_id(title_id).await? else {
            return Ok(AcquisitionSearchPlan::Scopes(scopes));
        };
        if !self
            .facet_registry
            .get(&title.facet)
            .is_some_and(|handler| handler.has_episodes())
        {
            return Ok(AcquisitionSearchPlan::Scopes(scopes));
        }
        Ok(AcquisitionSearchPlan::TitleWalk {
            title_id: title_id.to_string(),
            season_number: request
                .season_number
                .and_then(|value| u32::try_from(value).ok()),
            scope_keys: scopes
                .into_iter()
                .map(|scope| scope.scope_key)
                .filter(|key| !key.is_empty())
                .collect(),
        })
    }

    /// Permission split: a title-scoped
    /// request (an explicit `title_id`, or a `wanted_item_id` resolving to one
    /// title) requires `ManageTitles` on that title's library; a facet- or
    /// library-wide request requires `ManageCatalogSettings`.
    async fn authorize_acquisition_search(
        &self,
        actor: &User,
        request: &AcquisitionSearchRequest,
    ) -> AppResult<()> {
        if let Some(title_id) = self.acquisition_search_scoped_title(request).await? {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(&title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {title_id}"),
                    )
                })?;
            return self
                .require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await;
        }
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await
    }

    /// The single title a request is scoped to, if any — the explicit `title_id` or
    /// the title behind a `wanted_item_id`. `None` for a facet/library-wide request.
    async fn acquisition_search_scoped_title(
        &self,
        request: &AcquisitionSearchRequest,
    ) -> AppResult<Option<String>> {
        if let Some(title_id) = request
            .title_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return Ok(Some(title_id.to_string()));
        }
        if let Some(identifier) = request
            .wanted_item_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            return Ok(self
                .resolve_scope_identifier(identifier)
                .await?
                .map(|(title_id, _, _)| title_id));
        }
        Ok(None)
    }

    /// The set of scopes an acquisition-search request targets. `wanted_item_id`
    /// yields exactly one scope; otherwise the derived target set of the requested
    /// kind is filtered by facet/library/title/season.
    pub(crate) async fn resolve_acquisition_search_scopes(
        &self,
        actor: &User,
        request: &AcquisitionSearchRequest,
    ) -> AppResult<Vec<AcquisitionSearchScope>> {
        if request.automatic {
            let title_id = request
                .title_id
                .as_deref()
                .filter(|id| !id.trim().is_empty())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::AcquisitionReason::AutomaticSearchRequiresTitle,
                        "Automatic search requires a title",
                    )
                })?;
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::AcquisitionReason::TitleNoLongerExistsNotFound,
                        "The selected title no longer exists",
                    )
                })?;
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            if self.location_owned_title_ids().await?.contains(title_id) {
                return Err(AppError::validation_refused(
                    crate::AcquisitionReason::TitleBeingMovedSearchUnavailable,
                    "This title is being moved. Search is available when the move finishes.",
                ));
            }
            if let Some(season) = request.season_number {
                let collections = self
                    .services
                    .catalog
                    .shows
                    .list_collections_for_title(title_id)
                    .await?;
                if season < 0
                    || !collections.iter().any(|collection| {
                        collection.collection_index.trim().parse::<i32>().ok() == Some(season)
                    })
                {
                    return Err(AppError::validation_refused(
                        crate::AcquisitionReason::SelectedSeasonNoLongerMatchesTitle,
                        "The selected season no longer matches this title. Refresh the title and try again.",
                    ));
                }
            }
            // No quality profile named searches every one the title keeps
            // files for; a named one limits the search to it.
            if let Some(profile_slot) = request.profile_slot.as_ref() {
                self.ensure_title_profile_slot_exists(&title, profile_slot)
                    .await?;
            }
            let targets = self
                .derive_acquisition_candidates_for_search(
                    &chrono::Utc::now(),
                    Some(title_id),
                    false,
                )
                .await?;
            let excluded = self.non_wanted_state_scope_keys().await?;
            let mut skipped = 0;
            let scopes: Vec<_> = targets
                .into_iter()
                .filter(|target| {
                    request
                        .profile_slot
                        .as_ref()
                        .is_none_or(|profile_slot| &target.profile_slot == profile_slot)
                })
                .filter(|target| {
                    request.season_number.is_none_or(|season| {
                        target
                            .season_number
                            .as_deref()
                            .and_then(|value| value.parse::<i32>().ok())
                            == Some(season)
                    })
                })
                .filter(|target| {
                    if excluded.contains(&target.scope_key) {
                        skipped += 1;
                        false
                    } else {
                        true
                    }
                })
                .map(|target| AcquisitionSearchScope {
                    label: title.name.clone(),
                    title_id: target.title_id.clone(),
                    scope: SubmissionScope::from_persisted(
                        &target.title_id,
                        target.episode_id,
                        target.collection_id,
                        target.series_movie_link_id,
                        None,
                    ),
                    scope_key: target.scope_key,
                    profile_slot: target.profile_slot,
                })
                .collect();
            if scopes.is_empty() && skipped > 0 {
                return Err(AppError::validation_refused(
                    crate::AcquisitionReason::MatchingEpisodesPausedAlreadyDownloading,
                    "The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.",
                ));
            }
            return Ok(scopes);
        }
        if let Some(identifier) = request
            .wanted_item_id
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let ResolvedScopeIdentifier {
                title_id,
                scope,
                mut profile_slot,
                names_profile,
            } = self
                .resolve_scope_identifier_naming_profile(identifier)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::AcquisitionReason::ScopeNotFound,
                        format!("no acquisition scope for '{identifier}'"),
                    )
                })?;
            // The request was authorized for the title it names, so the
            // wanted item has to be that title's.
            if request
                .title_id
                .as_deref()
                .map(str::trim)
                .is_some_and(|requested| !requested.is_empty() && requested != title_id)
            {
                return Err(AppError::validation_refused(
                    crate::AcquisitionReason::WantedItemOtherTitle,
                    "That wanted item belongs to another title.",
                ));
            }
            // An episode the series' order has no number for cannot be searched;
            // say so before a job starts.
            if let SubmissionScope::Episode { episode_id } = &scope {
                let episode = self
                    .services
                    .catalog
                    .shows
                    .get_episode_by_id(episode_id)
                    .await?;
                if episode.is_some_and(|episode| episode.is_outside_episode_order()) {
                    return Err(AppError::validation_refused(
                        crate::CatalogReason::EpisodeMissingEpisodeNumber,
                        "episode is missing episode number",
                    ));
                }
            }
            // A scope named without its quality profile searches for the one
            // the request names; a scope that names its own keeps it, and a
            // request naming any other is refused.
            if let Some(requested) = request
                .profile_slot
                .as_ref()
                .filter(|requested| **requested != profile_slot)
            {
                if names_profile {
                    return Err(AppError::validation_refused(
                        crate::error_reasons::profile_slots::ProfileSlotsReason::KeyMismatch,
                        "That wanted item belongs to another quality profile of this title.",
                    ));
                }
                let title = self
                    .services
                    .catalog
                    .titles
                    .get_by_id(&title_id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::AcquisitionReason::TitleNoLongerExistsNotFound,
                            "This title no longer exists.",
                        )
                    })?;
                self.ensure_title_profile_slot_exists(&title, requested)
                    .await?;
                profile_slot = requested.clone();
            }
            let label = self.acquisition_scope_label(&title_id, &scope).await;
            let scope_key = convergence_scope_key(&scope, &title_id)
                .map(|base| profile_slot.scope_key(&base))
                .unwrap_or_default();
            return Ok(vec![AcquisitionSearchScope {
                title_id,
                scope,
                scope_key,
                profile_slot,
                label,
            }]);
        }

        let authorized = self
            .list_libraries_for_permission(
                actor,
                request.facet.clone(),
                scryer_domain::LibraryPermission::View,
            )
            .await?;
        let mut authorized_ids = authorized
            .into_iter()
            .map(|library| library.id)
            .collect::<HashSet<_>>();
        let requested_ids = request
            .library_ids
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .map(str::to_string)
            .collect::<HashSet<_>>();
        if !requested_ids.is_empty() {
            authorized_ids.retain(|id| requested_ids.contains(id));
        }
        if authorized_ids.is_empty() {
            return Ok(Vec::new());
        }

        let facet_filter = request
            .facet
            .as_ref()
            .map(|facet| facet.as_str().to_string());
        let season_filter = request.season_number.map(|value| value.to_string());
        let current = self.current_wanted_projection(request.wanted_kind).await?;
        let excluded_scope_keys = self.non_wanted_state_scope_keys().await?;
        let scopes = current
            .iter()
            // A movie held behind its availability gate is listed in the
            // Waiting view, never searched by a bulk search over it.
            .filter(|view| view.availability_hold.is_none())
            .filter(|view| !excluded_scope_keys.contains(&view.scope_key))
            .filter(|view| authorized_ids.contains(&view.library_id))
            .filter(|view| {
                facet_filter
                    .as_deref()
                    .is_none_or(|facet| view.facet.as_str() == facet)
            })
            .filter(|view| {
                request
                    .title_id
                    .as_deref()
                    .is_none_or(|title_id| view.title_id == title_id)
            })
            .filter(|view| {
                season_filter
                    .as_deref()
                    .is_none_or(|season| view.season_number.as_deref() == Some(season))
            })
            .filter_map(|view| {
                let scope = submission_scope_for_view(view)?;
                Some(AcquisitionSearchScope {
                    label: view
                        .title_name
                        .clone()
                        .unwrap_or_else(|| view.title_id.clone()),
                    title_id: view.title_id.clone(),
                    scope,
                    scope_key: view.scope_key.clone(),
                    profile_slot: scryer_domain::ProfileSlot::split_scope_key(&view.scope_key).1,
                })
            })
            .collect();
        Ok(scopes)
    }

    /// Resolve a wanted identifier — a state-row id, else a convergence scope key —
    /// into `(title_id, SubmissionScope, quality profile)`. Scope-key prefixes are
    /// parsed directly, after an added profile's `#key` suffix is split off; an
    /// `episode:` key loads the episode to recover its title.
    pub(crate) async fn resolve_scope_identifier(
        &self,
        identifier: &str,
    ) -> AppResult<Option<(String, SubmissionScope, scryer_domain::ProfileSlot)>> {
        Ok(self
            .resolve_scope_identifier_naming_profile(identifier)
            .await?
            .map(|resolved| (resolved.title_id, resolved.scope, resolved.profile_slot)))
    }

    /// [`Self::resolve_scope_identifier`], also saying whether the identifier
    /// itself names its quality profile: a state row always does, as does a
    /// scope key with an added profile's suffix. A bare scope key names none.
    async fn resolve_scope_identifier_naming_profile(
        &self,
        identifier: &str,
    ) -> AppResult<Option<ResolvedScopeIdentifier>> {
        let identifier = identifier.trim();
        if identifier.is_empty() {
            return Ok(None);
        }

        // State-row id first.
        if let Some(item) = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(identifier)
            .await?
        {
            let scope = SubmissionScope::from_persisted(
                &item.title_id,
                item.episode_id.clone(),
                item.collection_id.clone(),
                item.series_movie_link_id.clone(),
                None,
            );
            return Ok(Some(ResolvedScopeIdentifier {
                title_id: item.title_id,
                scope,
                profile_slot: item.profile_slot,
                names_profile: true,
            }));
        }

        // Otherwise a convergence scope key, under the profile its suffix names.
        let (identifier, profile_slot) = scryer_domain::ProfileSlot::split_scope_key(identifier);
        let resolved = self.resolve_base_scope_key(identifier).await?;
        Ok(resolved.map(|(title_id, scope)| ResolvedScopeIdentifier {
            title_id,
            scope,
            names_profile: !profile_slot.is_main(),
            profile_slot,
        }))
    }

    /// A convergence scope key without a profile suffix, as
    /// `(title_id, SubmissionScope)`.
    async fn resolve_base_scope_key(
        &self,
        identifier: &str,
    ) -> AppResult<Option<(String, SubmissionScope)>> {
        if let Some(episode_id) = identifier.strip_prefix("episode:") {
            let Some(episode) = self
                .services
                .catalog
                .shows
                .get_episode_by_id(episode_id)
                .await?
            else {
                return Ok(None);
            };
            return Ok(Some((
                episode.title_id,
                SubmissionScope::Episode {
                    episode_id: episode_id.to_string(),
                },
            )));
        }
        if let Some(title_id) = identifier.strip_prefix("title:") {
            return Ok(Some((title_id.to_string(), SubmissionScope::Title)));
        }
        if let Some(link_id) = identifier.strip_prefix("series_movie:") {
            let Some(link) = self
                .services
                .catalog
                .shows
                .get_series_movie_link_by_id(link_id)
                .await?
            else {
                return Ok(None);
            };
            return Ok(Some((
                link.series_title_id,
                SubmissionScope::SeriesMovie {
                    series_movie_link_id: link_id.to_string(),
                },
            )));
        }
        if let Some(collection_id) = identifier.strip_prefix("collection:") {
            let Some(collection) = self
                .services
                .catalog
                .shows
                .get_collection_by_id(collection_id)
                .await?
            else {
                return Ok(None);
            };
            return Ok(Some((
                collection.title_id,
                SubmissionScope::Collection {
                    collection_id: collection_id.to_string(),
                },
            )));
        }
        Ok(None)
    }

    /// Resolve a wanted identifier (state-row id, else convergence scope key) to a
    /// persisted acquisition-state row, creating one if the scope has none yet
    ///.
    /// Returns the loaded row so callers see its real id/status.
    pub(crate) async fn resolve_or_create_wanted_state_row(
        &self,
        identifier: &str,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        // An existing state-row id resolves directly.
        if let Some(item) = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(identifier.trim())
            .await?
        {
            return Ok(Some(item));
        }

        let Some((title_id, scope, profile_slot)) =
            self.resolve_scope_identifier(identifier).await?
        else {
            return Ok(None);
        };
        // Already a row for this scope? (e.g. an episode key whose row exists.)
        let (episode_id, collection_id, series_movie_link_id) = match &scope {
            SubmissionScope::Episode { episode_id } => (Some(episode_id.clone()), None, None),
            SubmissionScope::Collection { collection_id } => {
                (None, Some(collection_id.clone()), None)
            }
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => (None, None, Some(series_movie_link_id.clone())),
            _ => (None, None, None),
        };
        if let Some(existing) = self
            .find_wanted_state_for_scope_in_slot(
                &title_id,
                episode_id.as_deref(),
                collection_id.as_deref(),
                series_movie_link_id.as_deref(),
                &profile_slot,
            )
            .await?
        {
            return Ok(Some(existing));
        }

        let Some(title) = self.services.catalog.titles.get_by_id(&title_id).await? else {
            return Ok(None);
        };
        // A row is created only under a profile the title still keeps.
        self.ensure_title_profile_slot_exists(&title, &profile_slot)
            .await?;
        let (media_type, season_number) = match &scope {
            SubmissionScope::Episode { episode_id } => {
                let episode = self
                    .services
                    .catalog
                    .shows
                    .get_episode_by_id(episode_id)
                    .await?;
                ("episode", episode.and_then(|episode| episode.season_number))
            }
            SubmissionScope::SeriesMovie { .. } => ("series_movie", Some("0".to_string())),
            SubmissionScope::Collection { .. } => ("episode", None),
            _ => ("movie", None),
        };
        let mut view = self.new_wanted_state_view(
            &title,
            media_type,
            episode_id,
            collection_id,
            series_movie_link_id,
            season_number,
        );
        view.profile_slot = profile_slot;
        let row_id = self
            .services
            .workflow
            .acquisition_scope_states
            .ensure_acquisition_scope_state(&view)
            .await?;
        self.services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(&row_id)
            .await
    }

    async fn acquisition_scope_label(&self, title_id: &str, _scope: &SubmissionScope) -> String {
        self.services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .ok()
            .flatten()
            .map(|title| title.name)
            .unwrap_or_else(|| title_id.to_string())
    }

    async fn run_acquisition_search_job(
        &self,
        mut run: JobRunRecord,
        actor: User,
        actor_event: DomainEventActor,
        plan: AcquisitionSearchPlan,
        cancellation: tokio_util::sync::CancellationToken,
        _search_guard: tokio::sync::OwnedMutexGuard<()>,
    ) {
        let scopes = match plan {
            AcquisitionSearchPlan::TitleWalk {
                title_id,
                season_number,
                scope_keys,
            } => {
                let outcome = self
                    .run_acquisition_search_title_walk(
                        &mut run,
                        &title_id,
                        season_number,
                        &scope_keys,
                        &actor_event,
                        &cancellation,
                    )
                    .await;
                self.finish_acquisition_search_job(
                    run,
                    actor_event,
                    outcome.total,
                    outcome.processed,
                    outcome.grabbed,
                    outcome.failed,
                    outcome.submit_unavailable,
                    cancellation.is_cancelled(),
                )
                .await;
                return;
            }
            AcquisitionSearchPlan::Scopes(scopes) => scopes,
        };

        let total = scopes.len();
        let mut processed = 0usize;
        let mut grabbed = 0usize;
        let mut failed = 0usize;
        let mut submit_unavailable = false;
        let mut cancelled = false;

        for scope in scopes {
            if cancellation.is_cancelled() {
                cancelled = true;
                break;
            }
            let _ = self
                .update_acquisition_search_progress(
                    &mut run,
                    AcquisitionSearchProgress {
                        state: "running".to_string(),
                        total,
                        processed,
                        grabbed_count: grabbed,
                        failed_count: failed,
                        current_title: Some(scope.label.clone()),
                    },
                )
                .await;

            // Interactive intent: `queue_best_release` runs the Auto search+grab
            // path (bypasses the background convergence read-gate) and records
            // coverage via the search hook. A search that finds nothing grabbable is
            // a completed search, not a failure.
            match self
                .queue_best_release_in_slot(
                    &actor,
                    &scope.title_id,
                    scope.scope.clone(),
                    SubmissionConflictPolicy::Skip,
                    &scope.profile_slot,
                )
                .await
            {
                Ok(QueueDownloadOutcome::Queued(_)) => grabbed += 1,
                Ok(QueueDownloadOutcome::Conflict(_)) => {}
                Err(error) if !scope_search_error_is_failure(&error) => {}
                Err(error) => {
                    failed += 1;
                    if error.is_retryable_download_submit_failure() {
                        submit_unavailable = true;
                    }
                    tracing::warn!(
                        title_id = scope.title_id.as_str(),
                        error = %error,
                        "acquisition search job: scope search failed"
                    );
                }
            }
            processed += 1;
        }

        self.finish_acquisition_search_job(
            run,
            actor_event,
            total,
            processed,
            grabbed,
            failed,
            submit_unavailable,
            cancelled,
        )
        .await;
    }

    /// Run a title-scoped request as the staged acquisition walk and report the
    /// counts the job's terminal status is computed from.
    ///
    /// The walk's progress callback is synchronous — it runs inside the walk,
    /// which cannot await a database write mid-stage — so steps arrive over a
    /// channel and are written out by a task of their own. That keeps progress
    /// at stage-and-scope granularity without the walk having to know what a
    /// job run is.
    ///
    /// The writer has to be a separate *task*, not another branch of a
    /// `select!` over the walk: on sqlite every write takes the process-wide
    /// writer gate and holds it across the whole transaction. A walk that
    /// yields while holding that gate — the end-of-walk arbitration starts a
    /// transaction in the very poll that emitted the final progress step —
    /// would never be polled again if this task were sitting in the progress
    /// write, and the gate would never be released: every sqlite write in the
    /// process deadlocks. Spawning the writer keeps the walk polled by the
    /// runtime no matter how long a progress write waits for the gate.
    async fn run_acquisition_search_title_walk(
        &self,
        run: &mut JobRunRecord,
        title_id: &str,
        season_number: Option<u32>,
        scope_keys: &HashSet<String>,
        initiated_by: &DomainEventActor,
        cancellation: &tokio_util::sync::CancellationToken,
    ) -> AcquisitionSearchWalkOutcome {
        let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel::<
            crate::acquisition_workflow::AcquisitionWalkProgress,
        >();
        let automatic = run
            .progress_json
            .as_deref()
            .and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
            .is_some_and(|value| value["search"]["intent"] == "AUTOMATIC");
        // The writer owns its own copy of the run row while it is running; the
        // record it hands back at the end is what the caller keeps.
        let writer_app = self.clone();
        let mut writer_run = run.clone();
        let initial_total = scope_keys.len();
        let writer = tokio::spawn(async move {
            let mut total = initial_total;
            let mut processed = 0usize;
            // Ends when the walk drops its sender, after draining the steps it
            // emitted in its final poll.
            while let Some(progress) = progress_rx.recv().await {
                total = progress.total.max(progress.processed);
                processed = progress.processed;
                let _ = writer_app
                    .update_acquisition_search_progress(
                        &mut writer_run,
                        AcquisitionSearchProgress {
                            state: "running".to_string(),
                            total,
                            processed,
                            grabbed_count: 0,
                            failed_count: 0,
                            current_title: Some(progress.stage_label),
                        },
                    )
                    .await;
            }
            (writer_run, total, processed)
        });

        let result =
            crate::acquisition_workflow::run_interactive_title_acquisition_walk_with_monitoring(
                self,
                title_id,
                season_number,
                Some(scope_keys),
                !automatic,
                initiated_by.clone(),
                cancellation.clone(),
                move |progress| {
                    // A closed receiver only means the job stopped reading progress;
                    // the walk itself carries on.
                    let _ = progress_tx.send(progress);
                },
            )
            .await;

        // The walk has returned, so its callback — and with it the sender — is
        // dropped: the writer sees the channel close and finishes.
        let mut total = initial_total;
        let mut processed = 0usize;
        if let Ok((record, writer_total, writer_processed)) = writer.await {
            *run = record;
            total = writer_total;
            processed = writer_processed;
        }

        match result {
            Ok(stats) => AcquisitionSearchWalkOutcome {
                total: total.max(stats.stages),
                processed: stats.stages,
                // Both halves count: the grabs the walk committed inline and the
                // proposals the end-of-walk arbitration committed.
                grabbed: stats.inline_grabs + stats.committed,
                // Work items whose submissions all failed. Without this a job
                // whose every submission was refused — a mapped download client
                // that is globally disabled, say — would terminate `completed`
                // with nothing grabbed, which is exactly what the old per-scope
                // path reported as failed.
                failed: stats.failed,
                submit_unavailable: stats.submit_unavailable,
            },
            Err(error) => {
                let is_failure = scope_search_error_is_failure(&error);
                if is_failure {
                    if let AppError::Validation(message)
                    | AppError::ValidationRefused { message, .. }
                    | AppError::ValidationRefusedWithCount { message, .. } = &error
                    {
                        run.error_text = Some(message.clone());
                    }
                    tracing::warn!(
                        title_id,
                        error = %error,
                        "acquisition search job: title walk failed"
                    );
                }
                AcquisitionSearchWalkOutcome {
                    total: total.max(1),
                    // A walk that failed outright reports one processed unit so
                    // an all-failed job still reads as failed rather than as a
                    // job that did nothing.
                    processed: processed.max(1),
                    grabbed: 0,
                    failed: usize::from(is_failure),
                    submit_unavailable: error.is_retryable_download_submit_failure(),
                }
            }
        }
    }

    async fn update_acquisition_search_progress(
        &self,
        run: &mut JobRunRecord,
        progress: AcquisitionSearchProgress,
    ) -> AppResult<()> {
        run.progress_json = progress_with_search_context(&progress, run.progress_json.as_deref());
        run.updated_at = chrono::Utc::now();
        let updated = self.services.events.job_runs.update_job_run(run).await?;
        *run = updated.clone();
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        Ok(())
    }

    #[allow(clippy::too_many_arguments)]
    async fn finish_acquisition_search_job(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        total: usize,
        processed: usize,
        grabbed: usize,
        failed: usize,
        submit_unavailable: bool,
        cancelled: bool,
    ) {
        let status = acquisition_search_job_status(
            grabbed,
            processed,
            failed,
            submit_unavailable,
            cancelled,
        );
        let state = acquisition_search_state_for_status(status, cancelled);
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = progress_with_search_context(
            &AcquisitionSearchProgress {
                state: state.to_string(),
                total,
                processed,
                grabbed_count: grabbed,
                failed_count: failed,
                current_title: None,
            },
            run.progress_json.as_deref(),
        );
        if let Some(mut progress) = run
            .progress_json
            .as_deref()
            .and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
        {
            progress["outcome"] = serde_json::json!(if cancelled {
                "cancelled"
            } else if failed > 0 {
                "failed"
            } else if grabbed > 0 {
                "downloads_submitted"
            } else if processed == 0 {
                "no_eligible_work"
            } else {
                "no_acceptable_releases"
            });
            run.summary_json = Some(summary_with_search_progress(
                run.summary_json.as_deref(),
                &progress,
            ));
            run.progress_json = Some(progress.to_string());
        }
        run.summary_text = Some(if cancelled {
            format!("Acquisition search cancelled after {processed} scope(s); grabbed {grabbed}")
        } else if processed == 0 && failed == 0 {
            "No monitored items need downloading or upgrading.".to_string()
        } else if grabbed == 0 && failed == 0 {
            "Search completed; no acceptable releases found.".to_string()
        } else {
            format!("Searched {processed} scope(s); grabbed {grabbed}, failed {failed}")
        });
        if status == JobRunStatus::Failed && run.error_text.is_none() {
            run.error_text =
                Some("The search could not finish. Check Activity for details.".to_string());
        }
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;

        match self.services.events.job_runs.update_job_run(&run).await {
            Ok(updated) => {
                self.runtime
                    .jobs
                    .job_run_tracker
                    .upsert_active_run(JobRun::from_record(&updated, None))
                    .await;
                let payload = if status == JobRunStatus::Failed {
                    DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                        run_id: updated.id.clone(),
                        job_key: updated.job_key.as_str().to_string(),
                        error_text: updated.error_text.clone(),
                    })
                } else {
                    DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                        run_id: updated.id.clone(),
                        job_key: updated.job_key.as_str().to_string(),
                        summary_text: updated.summary_text.clone(),
                    })
                };
                let _ = self
                    .append_domain_event(crate::domain_events::new_job_run_domain_event(
                        actor,
                        updated.id.clone(),
                        payload,
                    ))
                    .await;
            }
            Err(error) => {
                tracing::warn!(error = %error, "failed to finish acquisition search job");
            }
        }

        // Also when the end could not be stored: the run no longer runs.
        self.runtime
            .jobs
            .job_run_tracker
            .release_controls(&run.id)
            .await;
    }

    /// The current state of an interactive acquisition-search job,
    /// for the `acquisitionSearchJob` query. Visible to any actor who may read job
    /// runs (`ManageSystemSettings`, matching the jobs surface).
    pub async fn acquisition_search_job(
        &self,
        actor: &User,
        run_id: &str,
    ) -> AppResult<Option<AcquisitionSearchJobView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let Some(run) = self.services.events.job_runs.get_job_run(run_id).await? else {
            return Ok(None);
        };
        if run.job_key != JobKey::AcquisitionSearch {
            return Ok(None);
        }
        Ok(Some(self.acquisition_search_job_view(&run)))
    }

    fn acquisition_search_job_view(&self, run: &JobRunRecord) -> AcquisitionSearchJobView {
        let progress = run
            .progress_json
            .as_deref()
            .and_then(|json| scryer_codec::json::from_str::<AcquisitionSearchProgress>(json).ok());
        let state = progress
            .as_ref()
            .map(|progress| progress.state.clone())
            .unwrap_or_else(|| acquisition_search_state_for_status(run.status, false).to_string());
        AcquisitionSearchJobView {
            id: run.id.clone(),
            state,
            total: progress.as_ref().map_or_default(|p| p.total as i32),
            processed: progress.as_ref().map_or_default(|p| p.processed as i32),
            grabbed_count: progress.as_ref().map_or_default(|p| p.grabbed_count as i32),
            failed_count: progress.as_ref().map_or_default(|p| p.failed_count as i32),
            current_title: progress.and_then(|p| p.current_title),
            started_at: run.started_at.to_rfc3339(),
            finished_at: run.completed_at.map(|at| at.to_rfc3339()),
        }
    }

    /// Cancel a running interactive acquisition-search job. Requires
    /// `ManageSystemSettings` (the jobs surface); cancels the run the way
    /// `cancelJobRun` does, so it stops between scopes. Returns whether a
    /// running job was signalled.
    pub async fn cancel_acquisition_search(&self, actor: &User, run_id: &str) -> AppResult<bool> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        self.request_job_run_cancel(run_id).await
    }
}

/// The best-release search scope for a derived view row. Episodes/movies/series
/// movies map to their single-scope submission target; collection/pack rows are
/// not individually searchable by this job (handled by the cursor), so they are
/// skipped.
fn submission_scope_for_view(view: &WantedScopeView) -> Option<SubmissionScope> {
    match view.media_type.as_str() {
        "episode" => view
            .episode_id
            .clone()
            .map(|episode_id| SubmissionScope::Episode { episode_id }),
        "series_movie" => view
            .series_movie_link_id
            .clone()
            .map(|series_movie_link_id| SubmissionScope::SeriesMovie {
                series_movie_link_id,
            }),
        "movie" => Some(SubmissionScope::Title),
        _ => None,
    }
}

/// Deterministic order: title name, then numeric season, then numeric episode —
/// the same ordering the cutoff-unmet view uses.
fn sort_wanted_views(rows: &mut [WantedScopeView]) {
    rows.sort_by(|left, right| {
        left.title_name
            .as_deref()
            .unwrap_or_default()
            .to_ascii_lowercase()
            .cmp(
                &right
                    .title_name
                    .as_deref()
                    .unwrap_or_default()
                    .to_ascii_lowercase(),
            )
            .then_with(|| {
                parse_sort_number(left.season_number.as_deref())
                    .cmp(&parse_sort_number(right.season_number.as_deref()))
            })
            .then_with(|| {
                parse_sort_number(left.episode_number.as_deref())
                    .cmp(&parse_sort_number(right.episode_number.as_deref()))
            })
            .then_with(|| left.scope_key.cmp(&right.scope_key))
    });
}

#[cfg(all(test, unit_test_group = "5"))]
mod wanted_item_type_tests {
    use super::{WantedItemType, WantedViewFilter};

    #[test]
    fn item_type_reads_media_type_and_stored_season() {
        use WantedItemType::*;
        for (media_type, season, expected) in [
            ("movie", None, Movie),
            ("movie", Some("0"), Movie),
            ("episode", Some("0"), Special),
            ("episode", Some(" 0 "), Special),
            ("episode", Some("00"), Special),
            ("episode", Some("1"), Episode),
            ("episode", None, Episode),
            ("episode", Some("x"), Episode),
        ] {
            assert_eq!(
                WantedItemType::classify(media_type, season),
                expected,
                "{media_type} {season:?}"
            );
        }
    }

    #[test]
    fn item_types_include_then_exclude() {
        use WantedItemType::*;
        let filter = |item_types: Vec<WantedItemType>, exclude_item_types| WantedViewFilter {
            item_types,
            exclude_item_types,
            ..WantedViewFilter::default()
        };
        assert!(filter(vec![], vec![]).keeps_item_type(Special));
        assert!(filter(vec![Episode], vec![]).keeps_item_type(Episode));
        assert!(!filter(vec![Episode], vec![]).keeps_item_type(Special));
        assert!(!filter(vec![], vec![Special]).keeps_item_type(Special));
        assert!(filter(vec![], vec![Special]).keeps_item_type(Movie));
        assert!(!filter(vec![Episode], vec![Episode]).keeps_item_type(Episode));
    }
}
