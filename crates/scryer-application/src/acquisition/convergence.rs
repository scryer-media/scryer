//! Convergence model: fingerprinted proof that an indexer's corpus was
//! completely searched for a scope under the current acquisition policy.
//!
//! A scope's *fingerprint* captures what a "correct" search is — the effective
//! quality profile (identity + a version that bumps on edits) and the required
//! audio languages (subtitles are a separate subsystem and never a factor). It
//! is stored on `scope_indexer_coverage` rows; when the live fingerprint differs
//! from a row's, that coverage is stale (the scope re-converges). The
//! fingerprint only governs *coverage staleness* — target membership
//! (missing / below-cutoff / missing-audio) is a separate, prior gate, so a
//! fingerprint change never resurrects a requirements-met scope.

use super::*;
use crate::acquisition_release_search::ResolvedReleaseSearchSubject;
use crate::app_usecase_discovery::QualityProfileLookup;
use crate::quality_profile::QualityProfileCriteria;
use scryer_domain::{IndexerConfig, Title};

/// Per-tick evaluation cost ceiling for the convergence cursor: how many
/// scopes the cursor may *evaluate* per cycle (coverage lookup, routing resolve,
/// fingerprint compute). Sized above the scheduler's realistic per-tick
/// admission capacity so the scheduler's backpressure — never this count — is what
/// paces actual requests.
pub(crate) const ACQUISITION_LONG_TAIL_BACKFILL_MAX_SCOPES_PER_CYCLE_KEY: &str =
    "acquisition.long_tail_backfill_max_scopes_per_cycle";

/// Optional slow re-converge backstop: coverage older than this many days is
/// treated as stale and re-converged (insurance against a lossy RSS feed).
/// `0` remains an explicit opt-out. Missing scopes otherwise revalidate on a
/// slow cadence so a previously complete empty result cannot live forever.
pub(crate) const ACQUISITION_LONG_TAIL_RECONVERGE_DAYS_KEY: &str =
    "acquisition.long_tail_reconverge_days";

pub(crate) const DEFAULT_LONG_TAIL_BACKFILL_MAX_SCOPES_PER_CYCLE: i64 = 500;
pub(crate) const DEFAULT_LONG_TAIL_RECONVERGE_DAYS: i64 = 0;

#[derive(Debug, Clone)]
pub(crate) struct ConvergenceSettings {
    /// `None` when the backstop is off.
    pub long_tail_reconverge: Option<chrono::Duration>,
}

impl AppUseCase {
    pub(crate) async fn convergence_settings(&self) -> AppResult<ConvergenceSettings> {
        let reconverge_days = self
            .read_setting_i64_value(ACQUISITION_LONG_TAIL_RECONVERGE_DAYS_KEY, None)
            .await?
            .unwrap_or(DEFAULT_LONG_TAIL_RECONVERGE_DAYS);
        let long_tail_reconverge = (reconverge_days > 0)
            .then(|| chrono::Duration::days(reconverge_days))
            .filter(|d| *d > chrono::Duration::zero());

        Ok(ConvergenceSettings {
            long_tail_reconverge,
        })
    }
}

/// System-settings key persisting the cold-lane rotation position across
/// cycles and restarts (the cursor is keyed on the last-considered
/// scope_key, not a numeric offset, so it survives target-set changes).
pub(crate) const BACKGROUND_ACQUISITION_RESUME_AFTER_KEY: &str =
    "acquisition.convergence_resume_after";

/// The same, for the hot lane. The lanes rotate independently: a hot lane that
/// fits inside one cycle's cap must not drag the cold cursor along with it, and
/// a hot lane larger than the cap needs its own position to resume from.
pub(crate) const BACKGROUND_ACQUISITION_HOT_RESUME_AFTER_KEY: &str =
    "acquisition.convergence_hot_resume_after";

/// Marker set once the run-once cutover seed has completed.
pub(crate) const ACQUISITION_CONVERGENCE_SEEDED_AT_KEY: &str = "acquisition.convergence_seeded_at";

/// Scopes the legacy scheduler searched within this window start converged at
/// cutover instead of being re-swept on first boot.
const CUTOVER_SEED_RECENT_SEARCH_DAYS: i64 = 14;

impl AppUseCase {
    /// Run-once cutover reconciliation: scopes with a recent
    /// legacy search start *converged* — coverage recorded for every routed
    /// indexer under the current fingerprint — so the first convergence sweep
    /// only covers what the old scheduler had genuinely not searched.
    /// Best-effort and idempotent: imperfect seeding only causes a safe
    /// re-converge, so any failure is logged and skipped.
    pub(crate) async fn seed_convergence_from_legacy_history(&self) {
        let already_seeded = self
            .services
            .config
            .settings
            .get_setting_json_explicit(
                SETTINGS_SCOPE_SYSTEM,
                ACQUISITION_CONVERGENCE_SEEDED_AT_KEY,
                None,
            )
            .await
            .ok()
            .flatten()
            .and_then(|value| scryer_codec::json::from_str::<String>(&value).ok())
            .is_some_and(|value| !value.trim().is_empty());
        if already_seeded {
            return;
        }

        let cutoff = chrono::Utc::now() - chrono::Duration::days(CUTOVER_SEED_RECENT_SEARCH_DAYS);
        let items = match self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states(crate::contracts::AcquisitionScopeStatesQuery {
                limit: i64::MAX,
                ..crate::contracts::AcquisitionScopeStatesQuery::default()
            })
            .await
        {
            Ok(items) => items,
            Err(error) => {
                tracing::warn!(error = %error, "convergence seed: failed to list legacy state rows");
                return;
            }
        };

        let mut seeded_scopes = 0usize;
        for item in items {
            let recently_searched = item
                .last_search_at
                .as_deref()
                .and_then(crate::quality_profile::parse_published_at)
                .is_some_and(|searched_at| searched_at >= cutoff);
            if !recently_searched || item.status != AcquisitionScopeStatus::Wanted {
                continue;
            }
            let Ok(Some(title)) = self.services.catalog.titles.get_by_id(&item.title_id).await
            else {
                continue;
            };
            let episode = match item.episode_id.as_deref() {
                Some(episode_id) => self
                    .services
                    .catalog
                    .shows
                    .get_episode_by_id(episode_id)
                    .await
                    .ok()
                    .flatten(),
                None => None,
            };
            let subject = match self
                .resolve_release_search_subject_for_wanted_item(
                    &title,
                    &title,
                    &item,
                    episode.as_ref(),
                )
                .await
            {
                Ok(subject) => subject,
                Err(error) => {
                    tracing::error!(%error, "convergence seed: title index unavailable");
                    return;
                }
            };
            let Some(convergence) = self.resolve_scope_convergence(&title, &subject).await else {
                continue;
            };
            self.record_search_coverage(&title, &subject, &convergence.routed_indexer_ids, &[])
                .await;
            seeded_scopes += 1;
        }

        let now = chrono::Utc::now().to_rfc3339();
        if let Ok(value_json) = scryer_codec::json::to_string(&now)
            && let Err(error) = self
                .services
                .config
                .settings
                .upsert_setting_json(
                    SETTINGS_SCOPE_SYSTEM,
                    ACQUISITION_CONVERGENCE_SEEDED_AT_KEY,
                    None,
                    value_json,
                    "system",
                    None,
                )
                .await
        {
            tracing::warn!(error = %error, "convergence seed: failed to persist completion marker");
        }
        tracing::info!(
            seeded_scopes,
            "convergence cutover seed complete: recently-searched scopes start converged"
        );
    }
}

/// Account quota at or below this remaining fraction counts as exhausted for
/// the cursor's pre-skip (mirrors the scheduler's own quota gate — the cursor
/// only avoids spending evaluation budget on requests the scheduler would
/// refuse anyway).
const QUOTA_EXHAUSTED_REMAINING_FRACTION: f64 = 0.01;

/// Per-cycle view of which scheduler hosts/accounts can take background work
/// right now, derived from the scheduler snapshot. A stale quota observation
/// counts as available so a wedged probe can never starve the lane. This is a
/// *pre-skip* only — admission stays entirely the scheduler's inside the
/// search; the cursor just declines to spend evaluation budget on scopes whose
/// every routed indexer is currently unreachable.
#[derive(Default)]
pub(crate) struct SchedulerAvailability {
    /// Scheduler destinations under an active cooldown. The scheduler cools
    /// down per destination, not per host, so indexers behind one proxy host
    /// (Prowlarr, Hydra) are judged independently.
    cooled_destinations: std::collections::HashSet<String>,
    exhausted_accounts: std::collections::HashSet<String>,
    /// The soonest a cooling destination comes back, when any is cooling. It is the
    /// only *timed* half of this snapshot — an exhausted quota carries no
    /// recovery instant — so it is a lower bound on when deferred work becomes
    /// runnable, not a promise that it will.
    earliest_cooldown_until: Option<DateTime<Utc>>,
    /// Indexer config ids under a persisted system backoff that has not
    /// expired. The search client would refuse them anyway, so a scope whose
    /// only uncovered indexers are here has no eligible target this cycle.
    backed_off_indexers: std::collections::HashSet<String>,
}

impl SchedulerAvailability {
    /// An indexer can be searched when its scheduler destination is not
    /// cooling down, its account quota (keyed by indexer config id) is not
    /// exhausted, and it is not sitting in a failure backoff.
    pub fn indexer_available(&self, destination_key: Option<&str>, indexer_id: &str) -> bool {
        if let Some(destination) = destination_key
            && self.cooled_destinations.contains(destination)
        {
            return false;
        }
        let indexer_key = indexer_id.trim().to_ascii_lowercase();
        !self.exhausted_accounts.contains(&indexer_key)
            && !self.backed_off_indexers.contains(&indexer_key)
    }

    /// How long until the soonest cooling destination is expected back, if one is.
    pub(crate) fn earliest_recovery_in(&self, now: &DateTime<Utc>) -> Option<std::time::Duration> {
        self.earliest_cooldown_until
            .map(|until| (until - *now).to_std().unwrap_or_default())
    }
}

/// The scheduler destination key for an indexer — the key the search client
/// admits and cools the indexer under, normalized as the snapshot reports it.
pub(crate) fn indexer_scheduler_destination_key(config: &IndexerConfig) -> String {
    scryer_outbound_http::DestinationKey::from(config.rate_limit_domain_key()).to_string()
}

impl AppUseCase {
    pub(crate) async fn scheduler_availability(&self) -> SchedulerAvailability {
        let now = chrono::Utc::now();
        let mut cooled_destinations = std::collections::HashSet::new();
        let mut exhausted_accounts = std::collections::HashSet::new();
        let mut earliest_cooldown_until: Option<DateTime<Utc>> = None;
        match self
            .upstream_scheduler_snapshot(
                crate::upstream_scheduler::SchedulerSnapshotFilter::default(),
            )
            .await
        {
            Ok(snapshot) => {
                for entry in snapshot.entries {
                    if let Some(until) = entry.cooldown_until.filter(|until| *until > now) {
                        cooled_destinations.insert(entry.destination_key.to_string());
                        earliest_cooldown_until = Some(
                            earliest_cooldown_until
                                .map_or(until, |current: DateTime<Utc>| current.min(until)),
                        );
                    }
                    if !entry.quota_stale
                        && entry
                            .api_remaining_fraction
                            .is_some_and(|fraction| fraction <= QUOTA_EXHAUSTED_REMAINING_FRACTION)
                        && let Some(account) = entry.account_quota_key.as_ref()
                    {
                        exhausted_accounts.insert(account.as_str().to_string());
                    }
                }
            }
            Err(error) => {
                tracing::debug!(
                    error = %error,
                    "scheduler snapshot unavailable; cursor pre-skip disabled this cycle"
                );
            }
        }
        let backed_off_indexers = match self
            .services
            .integrations
            .indexer_configs
            .list_system_backoffs()
            .await
        {
            Ok(backoffs) => backoffs
                .into_iter()
                .filter(|(_, backoff)| backoff.disabled_until > now)
                .map(|(indexer_id, _)| indexer_id.trim().to_ascii_lowercase())
                .collect(),
            Err(error) => {
                tracing::debug!(
                    error = %error,
                    "indexer backoffs unavailable; backoff pre-skip disabled this cycle"
                );
                std::collections::HashSet::new()
            }
        };
        SchedulerAvailability {
            cooled_destinations,
            exhausted_accounts,
            earliest_cooldown_until,
            backed_off_indexers,
        }
    }

    /// Indexer config id → scheduler destination key, for the cursor's pre-skip.
    pub(crate) async fn indexer_scheduler_destination_keys(
        &self,
    ) -> std::collections::HashMap<String, String> {
        self.services
            .integrations
            .indexer_configs
            .list(None)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|config| {
                let destination = indexer_scheduler_destination_key(&config);
                (config.id, destination)
            })
            .collect()
    }

    /// The persisted cold-lane rotation position, if any.
    pub(crate) async fn background_acquisition_resume_position(&self) -> Option<String> {
        self.acquisition_cursor_position(BACKGROUND_ACQUISITION_RESUME_AFTER_KEY)
            .await
    }

    /// The persisted hot-lane rotation position, if any.
    pub(crate) async fn background_acquisition_hot_resume_position(&self) -> Option<String> {
        self.acquisition_cursor_position(BACKGROUND_ACQUISITION_HOT_RESUME_AFTER_KEY)
            .await
    }

    async fn acquisition_cursor_position(&self, key: &str) -> Option<String> {
        let value_json = self
            .services
            .config
            .settings
            .get_setting_json_explicit(SETTINGS_SCOPE_SYSTEM, key, None)
            .await
            .ok()
            .flatten()?;
        scryer_codec::json::from_str::<String>(&value_json)
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
    }

    /// Persist the cold-lane rotation position for the next cycle. `read` is
    /// the position this cycle started from; an unchanged position is not
    /// written again.
    pub(crate) async fn store_background_acquisition_resume_position(
        &self,
        read: Option<&str>,
        position: Option<&str>,
    ) {
        self.store_acquisition_cursor_position(
            BACKGROUND_ACQUISITION_RESUME_AFTER_KEY,
            read,
            position,
        )
        .await;
    }

    /// Persist the hot-lane rotation position for the next cycle. `read` is
    /// the position this cycle started from; an unchanged position is not
    /// written again.
    pub(crate) async fn store_background_acquisition_hot_resume_position(
        &self,
        read: Option<&str>,
        position: Option<&str>,
    ) {
        self.store_acquisition_cursor_position(
            BACKGROUND_ACQUISITION_HOT_RESUME_AFTER_KEY,
            read,
            position,
        )
        .await;
    }

    /// `read` is what [`Self::acquisition_cursor_position`] returned for `key`
    /// at the start of this cycle, so it is already trimmed and never empty.
    /// The new position is compared in that same form: a position that reads
    /// back as the one the cycle started from would change nothing, so the
    /// settings row is left alone.
    async fn store_acquisition_cursor_position(
        &self,
        key: &str,
        read: Option<&str>,
        position: Option<&str>,
    ) {
        let value = position.map_or_default(str::trim);
        if read.unwrap_or_default() == value {
            return;
        }
        let Ok(value_json) = scryer_codec::json::to_string(value) else {
            return;
        };
        if let Err(error) = self
            .services
            .config
            .settings
            .upsert_setting_json(SETTINGS_SCOPE_SYSTEM, key, None, value_json, "system", None)
            .await
        {
            tracing::warn!(key, error = %error, "failed to persist convergence cursor position");
        }
    }
}

/// Canonical fingerprint for a scope's effective search criteria. Stable across
/// audio-language ordering. `profile_version` must change whenever the profile's
/// acceptance criteria (cutoff, allowed qualities, scoring) change, and
/// `match_identity` (the scope's SMG match — its resolved external ids) must change
/// on a rematch; either re-opens convergence for still-unsatisfied scopes
///. The profile inputs are the *effective* profile (resolved with
/// library/tag/category scoping), so overrides fold in.
pub(crate) fn compute_search_fingerprint(
    profile_id: &str,
    profile_version: &str,
    required_audio_languages: &[String],
    language_preferences: &crate::AudioLanguagePreferences,
    match_identity: &str,
) -> String {
    let mut langs: Vec<String> = required_audio_languages
        .iter()
        .map(|lang| lang.trim().to_ascii_lowercase())
        .filter(|lang| !lang.is_empty())
        .collect();
    langs.sort();
    langs.dedup();
    let mut canonical = format!(
        "v5;profile={};version={};audio={};match={}",
        profile_id.trim(),
        profile_version.trim(),
        langs.join(","),
        match_identity.trim(),
    );
    // Appended only when set, so scopes without preferences keep the
    // fingerprint they converged under and are not all re-opened by an upgrade.
    // Order is meaningful for the preferred list, so it is not sorted.
    if !language_preferences.is_empty() {
        let mut optional = language_preferences.optional.clone();
        optional.sort();
        canonical.push_str(&format!(
            ";preferred={};optional={};keep_searching={}",
            language_preferences.preferred.join(","),
            optional.join(","),
            language_preferences.optional_keep_searching,
        ));
    }
    crate::helpers::blake3_identity_hex(crate::helpers::HashDomain::ConvergenceScope, canonical)
}

/// Folds a title's custom search aliases into its scope fingerprint. These
/// names change the queries, not just candidate ranking. Their order (fallback
/// priority) is kept and the encoding is structured so delimiters in names
/// cannot collide. Called only when a title has aliases, so unconfigured
/// titles keep the coverage they converged under.
#[expect(
    clippy::disallowed_methods,
    reason = "hashed; the bytes are pinned by a golden test"
)]
pub(crate) fn search_fingerprint_with_aliases(
    fingerprint: &str,
    custom_aliases: &[String],
) -> Result<String, crate::helpers::IdentityEncodeError> {
    // serde_json on purpose: hashed; the bytes are pinned by a golden test.
    let bytes = serde_json::to_string(&(fingerprint, custom_aliases))?;
    Ok(crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::ConvergenceScope,
        bytes,
    ))
}

fn indexer_coverage_fingerprint(
    scope_fingerprint: &str,
    config: &IndexerConfig,
    search_semantics_version: Option<u32>,
) -> String {
    let mut identity = crate::indexer_search_identity(config, search_semantics_version);
    if let Some(identity) = identity.as_object_mut() {
        identity.insert(
            "scope".to_string(),
            serde_json::Value::String(scope_fingerprint.to_string()),
        );
    }
    crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::IndexerCoverage,
        canonical_json_string(&identity),
    )
}

/// Coverage fingerprint for an indexer that could not answer the scope at all
/// ([`crate::IndexerSearchOutcome::Unsupported`]): the normal per-indexer
/// fingerprint plus the capabilities its plugin declares for the provider.
///
/// Whether an indexer can search a facet comes from three places: its config
/// and fetched caps (both already in [`crate::indexer_search_identity`]) and
/// the plugin's static capabilities, which are not. Folding the last in means
/// an edited indexer, refreshed caps, or a plugin update that adds the facet
/// no longer matches the row, so every scope the indexer was recorded as
/// unable to serve, whatever its facet, is searched again.
fn unsupported_indexer_coverage_fingerprint(
    scope_fingerprint: &str,
    config: &IndexerConfig,
    search_semantics_version: Option<u32>,
    provider_capabilities: &scryer_domain::IndexerProviderCapabilities,
) -> String {
    let capabilities = serde_json::to_value(provider_capabilities).unwrap_or_default();
    let mut identity = crate::indexer_search_identity(config, search_semantics_version);
    if let Some(identity) = identity.as_object_mut() {
        identity.insert(
            "scope".to_string(),
            serde_json::Value::String(scope_fingerprint.to_string()),
        );
        identity.insert(
            "unsupported".to_string(),
            serde_json::Value::String(canonical_json_string(&capabilities)),
        );
    }
    crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::IndexerCoverage,
        canonical_json_string(&identity),
    )
}

/// The provider capabilities an unsupported receipt is fingerprinted with.
/// Without a loaded plugin runtime this is the port's default, which is also
/// what the search client resolved against.
fn provider_capabilities(
    provider: Option<&std::sync::Arc<dyn crate::IndexerPluginProvider>>,
    provider_type: &str,
) -> scryer_domain::IndexerProviderCapabilities {
    provider.map_or_default(|provider| provider.capabilities_for_provider(provider_type))
}

/// Canonical identity of a scope's SMG match — its resolved external ids. A rematch
/// re-maps the title to a different canonical subject, changing these ids, so folding
/// them into the fingerprint re-opens convergence. Plain metadata edits
/// that leave the match unchanged do not.
///
/// A pre-release search carries a phase suffix, so its empty answer is kept
/// apart from released coverage and the scope is searched again once the
/// release settles. Released identities carry no suffix.
pub(crate) fn scope_match_identity(subject: &ResolvedReleaseSearchSubject) -> String {
    fn part(label: &str, value: &Option<String>) -> String {
        format!("{label}={}", value.as_deref().map_or_default(str::trim))
    }
    let identity = [
        part("imdb", &subject.imdb_id),
        part("tmdb", &subject.tmdb_id),
        part("tvdb", &subject.tvdb_id),
        part("anidb", &subject.anidb_id),
        part("mal", &subject.mal_id),
    ]
    .join(";");
    if subject.pre_release {
        format!("{identity};phase=pre")
    } else {
        identity
    }
}

impl AppUseCase {
    /// Indexers among `routed_indexer_ids` that still need a convergence search
    /// for `scope_key`/`facet` under `fingerprint` — routed minus current-
    /// fingerprint coverage. The optional slow re-converge backstop treats
    /// coverage older than the configured window as uncovered.
    pub(crate) async fn uncovered_indexers_for_scope(
        &self,
        scope_key: &str,
        _facet: &str,
        fingerprint: &str,
        routed_indexer_ids: &[String],
    ) -> AppResult<Vec<String>> {
        if routed_indexer_ids.is_empty() {
            return Ok(Vec::new());
        }
        let stale_before = self
            .convergence_settings()
            .await?
            .long_tail_reconverge
            .map(|window| chrono::Utc::now() - window);
        let coverage_rows = self
            .services
            .integrations
            .scope_indexer_coverage
            .list_coverage_for_scope_keys(&[scope_key.to_string()])
            .await?;
        let configs = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await?
            .into_iter()
            .map(|config| (config.id.clone(), config))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(self.uncovered_among(
            fingerprint,
            routed_indexer_ids,
            &coverage_rows,
            &configs,
            stale_before,
        ))
    }

    /// [`Self::uncovered_indexers_for_scope`] for a title walk.
    ///
    /// The walk's coverage snapshot and indexer configs answer first. A scope
    /// the snapshot shows as covered is skipped without a read; a receipt
    /// pruned or an indexer edited elsewhere while the walk runs is seen by
    /// the next walk, the same freshness bound as the rest of the memo. Any
    /// other answer is re-asked of the store, so a stage that searches decides
    /// exactly what the unmemoized gate decides, receipts written earlier in
    /// this walk included.
    pub(crate) async fn uncovered_indexers_for_scope_memoized(
        &self,
        convergence: &ScopeConvergence,
        memo: &ConvergenceInputMemo,
    ) -> AppResult<Vec<String>> {
        let snapshot_rows = memo_lock(&memo.coverage_rows)
            .as_ref()
            .and_then(|rows| rows.get(&convergence.scope_key).cloned());
        if !convergence.routed_indexer_ids.is_empty()
            && let Some(rows) = snapshot_rows
            && let Some(configs) = self.walk_indexer_configs(memo).await
        {
            let stale_before = self
                .convergence_settings()
                .await?
                .long_tail_reconverge
                .map(|window| chrono::Utc::now() - window);
            if self
                .uncovered_among(
                    &convergence.fingerprint,
                    &convergence.routed_indexer_ids,
                    &rows,
                    &configs,
                    stale_before,
                )
                .is_empty()
            {
                return Ok(Vec::new());
            }
        }
        self.uncovered_indexers_for_scope(
            &convergence.scope_key,
            &convergence.facet,
            &convergence.fingerprint,
            &convergence.routed_indexer_ids,
        )
        .await
    }

    /// Read the coverage rows of every scope `scope_keys` names into the walk's
    /// memo, in one round-trip per chunk. A failed read leaves the snapshot
    /// empty, and every stage falls back to its own read.
    pub(crate) async fn load_walk_coverage(
        &self,
        memo: &ConvergenceInputMemo,
        scope_keys: Vec<String>,
    ) {
        const CHUNK: usize = 500;
        let mut scope_keys = scope_keys;
        scope_keys.sort();
        scope_keys.dedup();
        let mut snapshot = std::collections::HashMap::<String, Vec<ScopeCoverageRow>>::new();
        for chunk in scope_keys.chunks(CHUNK) {
            match self
                .services
                .integrations
                .scope_indexer_coverage
                .list_coverage_for_scope_keys(chunk)
                .await
            {
                Ok(rows) => {
                    for key in chunk {
                        snapshot.entry(key.clone()).or_default();
                    }
                    for row in rows {
                        snapshot.entry(row.scope_key.clone()).or_default().push(row);
                    }
                }
                Err(error) => {
                    tracing::debug!(
                        error = %error,
                        "convergence: walk coverage snapshot unavailable; stages read their own"
                    );
                    return;
                }
            }
        }
        *memo_lock(&memo.coverage_rows) = Some(snapshot);
    }

    /// The indexer configs keyed by id, read once per walk. A failed read is
    /// not memoized.
    pub(crate) async fn walk_indexer_configs(
        &self,
        memo: &ConvergenceInputMemo,
    ) -> Option<std::sync::Arc<std::collections::HashMap<String, IndexerConfig>>> {
        if let Some(configs) = memo_lock(&memo.indexer_configs).as_ref() {
            return Some(configs.clone());
        }
        let configs = std::sync::Arc::new(
            self.services
                .integrations
                .indexer_configs
                .list(None)
                .await
                .ok()?
                .into_iter()
                .map(|config| (config.id.clone(), config))
                .collect::<std::collections::HashMap<_, _>>(),
        );
        Some(
            memo_lock(&memo.indexer_configs)
                .get_or_insert(configs)
                .clone(),
        )
    }

    /// The routed indexers `coverage_rows` do not cover under `fingerprint`,
    /// counting a receipt older than `stale_before` as missing. An indexer
    /// with no config is uncovered. The wanted views count coverage with this
    /// same decision, so a page and the walk never disagree.
    pub(crate) fn uncovered_among(
        &self,
        fingerprint: &str,
        routed_indexer_ids: &[String],
        coverage_rows: &[ScopeCoverageRow],
        configs: &std::collections::HashMap<String, IndexerConfig>,
        stale_before: Option<chrono::DateTime<chrono::Utc>>,
    ) -> Vec<String> {
        let provider = self.services.integrations.plugin_provider.available();
        routed_indexer_ids
            .iter()
            .filter(|id| {
                let Some(config) = configs.get(id.as_str()) else {
                    return true;
                };
                let semantics = provider.as_ref().and_then(|provider| {
                    provider.search_semantics_version_for_provider(&config.provider_type)
                });
                let expected = indexer_coverage_fingerprint(fingerprint, config, semantics);
                let expected_unsupported = unsupported_indexer_coverage_fingerprint(
                    fingerprint,
                    config,
                    semantics,
                    &provider_capabilities(provider, &config.provider_type),
                );
                !coverage_rows.iter().any(|row| {
                    row.indexer_id == **id
                        && (row.fingerprint == expected || row.fingerprint == expected_unsupported)
                        && stale_before.is_none_or(|cutoff| {
                            chrono::DateTime::parse_from_rfc3339(&row.searched_at).map_or_default(
                                |searched_at| searched_at.with_timezone(&chrono::Utc) >= cutoff,
                            )
                        })
                })
            })
            .cloned()
            .collect()
    }
}

/// A scope's convergence coordinates: its stable coverage key, media facet,
/// current search-criteria fingerprint, and the indexer ids routed to it. The
/// coverage write-hook (after a search) and the convergence read-gate (the
/// RSS-only decision) both derive this from the same resolution, so writer and
/// reader agree on the fingerprint by construction.
#[derive(Debug, Clone)]
pub(crate) struct ScopeConvergence {
    pub scope_key: String,
    pub facet: String,
    pub fingerprint: String,
    pub routed_indexer_ids: Vec<String>,
    /// The resolved profile's multi-season pack threshold. It is not part of
    /// the fingerprint; it rides here because the pack lane reads it after
    /// convergence has already resolved the profile.
    pub min_missing_percent_for_series_pack: u32,
}

/// The title-level inputs of [`ScopeConvergence`], memoized for one title walk.
///
/// A walk resolves convergence for every stage of one title, and most stages
/// are then skipped as covered. The required audio languages and the routed
/// indexer set are the same for every stage that shares their inputs, so they
/// are read once per walk. The quality profile is deliberately *not* memoized:
/// it is resolved per stage through the same helper the grab path uses. Only
/// its pack thresholds are kept, for the pack gates that run before or without
/// a convergence: every memoized convergence records them, so a gate after one
/// reads nothing, and a gate before any reads the profile once.
///
/// Like [`crate::acquisition::title_reads::TitleCatalogReads`], nothing is kept
/// past the walk, so the freshness bound is the walk's own length, and failed
/// reads are not memoized.
///
/// The walk's coverage rows and indexer configs are held here too, for
/// [`AppUseCase::uncovered_indexers_for_scope_memoized`].
#[derive(Default)]
pub(crate) struct ConvergenceInputMemo {
    required_audio_languages:
        std::sync::Mutex<std::collections::HashMap<TitleAudioContextKey, Vec<String>>>,
    language_preferences: std::sync::Mutex<
        std::collections::HashMap<TitleAudioContextKey, crate::AudioLanguagePreferences>,
    >,
    routed_indexer_ids: std::sync::Mutex<std::collections::HashMap<RoutedIndexersKey, Vec<String>>>,
    /// Coverage rows by scope key, read once when the walk starts. A key the
    /// walk did not load is absent, never an empty list.
    coverage_rows:
        std::sync::Mutex<Option<std::collections::HashMap<String, Vec<ScopeCoverageRow>>>>,
    indexer_configs:
        std::sync::Mutex<Option<std::sync::Arc<std::collections::HashMap<String, IndexerConfig>>>>,
    pack_thresholds: std::sync::Mutex<
        std::collections::HashMap<QualityProfileContextKey, AcquisitionThresholds>,
    >,
    /// Pack thresholds of a title's added quality profiles, by title id and
    /// profile key. An added profile does not depend on the category lookup.
    added_pack_thresholds: std::sync::Mutex<
        std::collections::HashMap<(String, scryer_domain::ProfileSlot), AcquisitionThresholds>,
    >,
    /// Each title's quality profiles, read once per walk for its added
    /// profiles' stages.
    profile_slots: std::sync::Mutex<
        std::collections::HashMap<String, std::sync::Arc<Vec<scryer_domain::EffectiveProfileSlot>>>,
    >,
}

impl ConvergenceInputMemo {
    /// Seed a title's quality profiles from a batch read that covers it.
    pub(crate) fn seed_profile_slots(
        &self,
        title_id: &str,
        slots: Vec<scryer_domain::EffectiveProfileSlot>,
    ) {
        memo_lock(&self.profile_slots)
            .entry(title_id.to_string())
            .or_insert_with(|| std::sync::Arc::new(slots));
    }
}

/// Every title field the quality profile lookup reads
/// (`resolve_quality_profile_for_title_with_category`), with the category the
/// lookup resolves, so two stages share an answer only when the lookup would
/// give them the same profile.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct QualityProfileContextKey {
    title_id: String,
    library_id: String,
    quality_profile_id: Option<String>,
    imdb_id: Option<String>,
    tvdb_id: Option<String>,
    category: String,
}

impl QualityProfileContextKey {
    fn for_lookup(title: &Title, category_hint: Option<&str>) -> Self {
        Self {
            title_id: title.id.clone(),
            library_id: title.library_id.clone(),
            quality_profile_id: title.options.quality_profile_id.clone(),
            imdb_id: title.imdb_id.clone(),
            tvdb_id: crate::acquisition_search_queries::tvdb_id_from_external_ids(
                &title.external_ids,
            ),
            category: crate::acquisition_decision_helpers::upgrade_context_category(
                title,
                category_hint,
            )
            .to_string(),
        }
    }
}

/// The routing inputs a walk's routed-indexer answer depends on.
type RoutedIndexersKey = (String, Option<String>);

/// Every title field the audio language resolutions read: required languages
/// (`resolve_required_audio_languages_for_title`) and preferences
/// (`resolve_audio_language_preferences_for_title`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TitleAudioContextKey {
    title_id: String,
    library_id: String,
    facet: String,
    language: Option<String>,
    country: Option<String>,
    tags: Vec<String>,
}

impl TitleAudioContextKey {
    fn for_title(title: &Title) -> Self {
        Self {
            title_id: title.id.clone(),
            library_id: title.library_id.clone(),
            facet: title.facet.as_str().to_string(),
            language: title.language.clone(),
            country: title.country.clone(),
            tags: title.tags.clone(),
        }
    }
}

/// The memo holds plain data, so a poisoned lock is still a consistent map.
fn memo_lock<T>(mutex: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Coverage invalidation policy used when an acquisition scope is re-opened.
///
/// Operator-triggered searches and mismatch recovery use [`Self::All`] to
/// override convergence. Failed grabs and rejected imports use
/// [`Self::Indexer`] to retry only the provider that failed. [`Self::Keep`]
/// resets only the state row, retaining deliberately-valid coverage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CoverageReopen {
    /// Reset the scope's state row only. Every failure path uses this: the
    /// scope's saved search results are tried before any indexer is queried,
    /// and a scope whose results are exhausted stays converged.
    Keep,
    /// Forget every indexer's coverage for the scope (operator triggers:
    /// search-again, queue replacement, search-monitored).
    All,
}

/// Stable coverage key for a submission scope, or `None` for a true `Orphan` (no
/// derivable target identity), which is never a convergence unit. Episode sets /
/// season packs converge as first-class units keyed on their canonical member set
///; a member-set change yields a new key (re-converges).
pub(crate) fn convergence_scope_key(scope: &SubmissionScope, title_id: &str) -> Option<String> {
    match scope {
        SubmissionScope::Episode { episode_id } => Some(format!("episode:{episode_id}")),
        SubmissionScope::SeriesMovie {
            series_movie_link_id,
        } => Some(format!("series_movie:{series_movie_link_id}")),
        SubmissionScope::Collection { collection_id } => {
            Some(format!("collection:{collection_id}"))
        }
        SubmissionScope::Title => {
            let title_id = title_id.trim();
            (!title_id.is_empty()).then(|| format!("title:{title_id}"))
        }
        SubmissionScope::EpisodeSet { episode_ids } => {
            let mut ids: Vec<&str> = episode_ids
                .iter()
                .map(|id| id.trim())
                .filter(|id| !id.is_empty())
                .collect();
            ids.sort_unstable();
            ids.dedup();
            (!ids.is_empty()).then(|| {
                format!(
                    "episode_set:b3:{}",
                    crate::helpers::blake3_identity_hex(
                        crate::helpers::HashDomain::EpisodeSetScope,
                        ids.join(","),
                    )
                )
            })
        }
        SubmissionScope::Orphan => None,
    }
}

/// Stable title-lane key for series-pack discovery. It deliberately has no
/// title id: eligibility changes when its canonical collection membership does.
pub(crate) fn series_pack_set_scope_key(collection_ids: &[String]) -> Option<String> {
    let mut ids = collection_ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| !id.is_empty())
        .collect::<Vec<_>>();
    ids.sort_unstable();
    ids.dedup();
    (!ids.is_empty()).then(|| {
        format!(
            "series_pack_set:b3:{}",
            crate::helpers::blake3_identity_hex(
                crate::helpers::HashDomain::SeriesPackSetScope,
                ids.join(","),
            )
        )
    })
}

/// Stable per-collection receipt for a qualifying series pack. This is kept
/// distinct from ordinary `collection:` coverage so it cannot suppress the
/// established season search lane.
pub(crate) fn series_pack_collection_scope_key(collection_id: &str) -> Option<String> {
    let collection_id = collection_id.trim();
    (!collection_id.is_empty()).then(|| format!("series_pack_collection:{collection_id}"))
}

/// Stable convergence key derived from a persisted acquisition scope state.
/// Returns `None` only when the state has no derivable target identity.
pub(crate) fn convergence_scope_key_for_state(item: &AcquisitionScopeState) -> Option<String> {
    convergence_scope_key(
        &SubmissionScope::from_persisted(
            &item.title_id,
            item.episode_id.clone(),
            item.collection_id.clone(),
            item.series_movie_link_id.clone(),
            None,
        ),
        &item.title_id,
    )
}

/// Deterministic version string for a quality profile's acceptance criteria. Any
/// edit that changes acceptance (cutoff, tiers, codecs, required audio) changes
/// this, so the fingerprint changes and still-unsatisfied scopes re-open for
/// convergence. Canonical (recursively sorted-key) JSON keeps the hash stable
/// regardless of map iteration order.
///
/// Hashes [`AcceptanceCriteria`], not the whole profile: a ranking-only edit
/// (persona, score overrides, preference flags) re-orders the results a scope
/// already has and needs no new indexer data, so it must not invalidate
/// convergence coverage for every scope inheriting the profile and trigger a
/// library-wide re-search. That projection is where a new criteria field gets
/// classified acceptance-vs-ranking.
pub(crate) fn profile_criteria_version(criteria: &QualityProfileCriteria) -> String {
    let acceptance = crate::quality_profile::AcceptanceCriteria::from(criteria);
    let value = serde_json::to_value(&acceptance).unwrap_or(serde_json::Value::Null);
    crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::QualityProfileCriteria,
        canonical_json_string(&value),
    )
}

#[expect(clippy::disallowed_methods, reason = "canonical text, hashed")]
fn canonical_json_string(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let mut out = String::from("{");
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                // serde_json on purpose: canonical text, hashed.
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push(':');
                out.push_str(&canonical_json_string(&map[key]));
            }
            out.push('}');
            out
        }
        serde_json::Value::Array(items) => {
            let mut out = String::from("[");
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&canonical_json_string(item));
            }
            out.push(']');
            out
        }
        other => other.to_string(),
    }
}

impl AppUseCase {
    /// Convergence coordinates for an active background search of `subject` under
    /// `title`, or `None` when the scope is not a single convergence unit or no
    /// indexers are routed to it.
    pub(crate) async fn resolve_scope_convergence(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
    ) -> Option<ScopeConvergence> {
        let scope_key = subject.profile_slot.scope_key(&convergence_scope_key(
            &subject.submission_scope,
            &subject.title_id,
        )?);
        self.resolve_scope_convergence_for_key(title, subject, scope_key, None)
            .await
    }

    /// [`Self::resolve_scope_convergence`] for a title walk, reusing the walk's
    /// memo of the title-level inputs (required audio languages, routed
    /// indexers). The answer is the one the unmemoized call gives for the same
    /// stored state; only repeated reads within the walk are saved.
    pub(crate) async fn resolve_scope_convergence_memoized(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        memo: &ConvergenceInputMemo,
    ) -> Option<ScopeConvergence> {
        let scope_key = subject.profile_slot.scope_key(&convergence_scope_key(
            &subject.submission_scope,
            &subject.title_id,
        )?);
        self.resolve_scope_convergence_for_key(title, subject, scope_key, Some(memo))
            .await
    }

    /// Convergence coordinates for the series-pack title lane. The set key is
    /// based on eligible collection membership, never `title:<id>`. An added
    /// quality profile converges under its own key.
    pub(crate) async fn resolve_series_pack_convergence(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        collection_ids: &[String],
    ) -> Option<ScopeConvergence> {
        let scope_key = subject
            .profile_slot
            .scope_key(&series_pack_set_scope_key(collection_ids)?);
        self.resolve_scope_convergence_for_key(title, subject, scope_key, None)
            .await
    }

    /// The quality profile a convergence stage is fingerprinted under: main
    /// as before, an added profile from the walk's memo of the title's
    /// quality profiles when there is one.
    async fn convergence_quality_profile(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        memo: Option<&ConvergenceInputMemo>,
    ) -> AppResult<crate::QualityProfile> {
        let Some(memo) = memo.filter(|_| !subject.profile_slot.is_main()) else {
            return self
                .resolve_quality_profile_for_title_in_slot(
                    title,
                    Some(subject.category.as_str()),
                    &subject.profile_slot,
                )
                .await;
        };
        self.added_quality_profile_from_memo(title, &subject.profile_slot, memo)
            .await
    }

    /// An added quality profile of the title, through the walk's memo of the
    /// title's quality profiles.
    async fn added_quality_profile_from_memo(
        &self,
        title: &Title,
        profile_slot: &scryer_domain::ProfileSlot,
        memo: &ConvergenceInputMemo,
    ) -> AppResult<crate::QualityProfile> {
        let cached = memo_lock(&memo.profile_slots).get(&title.id).cloned();
        let slots = match cached {
            Some(slots) => slots,
            None => {
                let slots = std::sync::Arc::new(
                    self.services
                        .library
                        .quality_profile_slots
                        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
                        .await?
                        .remove(&title.id)
                        .unwrap_or_default(),
                );
                memo_lock(&memo.profile_slots).insert(title.id.clone(), slots.clone());
                slots
            }
        };
        self.added_quality_profile_from_slots(&slots, profile_slot)
            .await
    }

    /// Only the quality *profile* feeds the fingerprint, so this resolves the
    /// profile alone — through the same helper, category and precedence the
    /// full upgrade context uses — and never the scoring persona or the
    /// acquisition thresholds. A stage the coverage gate then skips has paid
    /// for nothing it does not read.
    async fn resolve_scope_convergence_for_key(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        scope_key: String,
        memo: Option<&ConvergenceInputMemo>,
    ) -> Option<ScopeConvergence> {
        let facet = subject.owner_facet.as_str().to_string();

        let profile = match self.convergence_quality_profile(title, subject, memo).await {
            Ok(profile) => profile,
            Err(error) => {
                tracing::warn!(
                    title_id = subject.title_id.as_str(),
                    error = %error,
                    "convergence: failed to resolve quality profile; leaving scope unresolved"
                );
                return None;
            }
        };
        // The pack gates read these thresholds from the memo: main's under its
        // lookup key, an added quality profile's under its own key.
        if let Some(memo) = memo {
            let thresholds = AcquisitionThresholds::for_profile(&profile.criteria);
            if subject.profile_slot.is_main() {
                memo_lock(&memo.pack_thresholds).insert(
                    QualityProfileContextKey::for_lookup(title, Some(subject.category.as_str())),
                    thresholds,
                );
            } else {
                memo_lock(&memo.added_pack_thresholds)
                    .insert((title.id.clone(), subject.profile_slot.clone()), thresholds);
            }
        }
        let required_audio_languages = match self
            .required_audio_languages_for_convergence(title, memo)
            .await
        {
            Ok(languages) => languages,
            Err(error) => {
                tracing::warn!(
                    title_id = subject.title_id.as_str(),
                    error = %error,
                    "convergence: failed to resolve required audio languages; leaving scope unresolved"
                );
                return None;
            }
        };
        let language_preferences = match self
            .language_preferences_for_convergence(title, memo)
            .await
        {
            Ok(preferences) => preferences,
            Err(error) => {
                tracing::warn!(
                    title_id = subject.title_id.as_str(),
                    error = %error,
                    "convergence: failed to resolve audio language preferences; leaving scope unresolved"
                );
                return None;
            }
        };
        let mut fingerprint = compute_search_fingerprint(
            &profile.id,
            &profile_criteria_version(&profile.criteria),
            &required_audio_languages,
            &language_preferences,
            &scope_match_identity(subject),
        );
        let custom_aliases = title.custom_search_aliases();
        if !custom_aliases.is_empty() {
            fingerprint = match search_fingerprint_with_aliases(&fingerprint, &custom_aliases) {
                Ok(fingerprint) => fingerprint,
                Err(error) => {
                    tracing::warn!(
                        title_id = subject.title_id.as_str(),
                        error = %error,
                        "convergence: failed to fingerprint custom search aliases; leaving scope unresolved"
                    );
                    return None;
                }
            };
        }

        let routed_indexer_ids = self
            .routed_indexer_ids_for_search(title, subject, memo)
            .await;
        if routed_indexer_ids.is_empty() {
            return None;
        }

        Some(ScopeConvergence {
            scope_key,
            facet,
            fingerprint,
            routed_indexer_ids,
            min_missing_percent_for_series_pack: profile
                .criteria
                .min_missing_percent_for_series_pack_or_default(),
        })
    }

    /// The pack thresholds of the quality profile that governs `title` under
    /// `category_hint`, read at most once per walk. A memoized convergence
    /// resolved earlier in the walk for the same lookup has already recorded
    /// them. Failed reads are not memoized. An added quality profile's
    /// thresholds come from that profile, read once per walk.
    pub(crate) async fn pack_thresholds_for_walk(
        &self,
        title: &Title,
        category_hint: Option<&str>,
        profile_slot: &scryer_domain::ProfileSlot,
        memo: &ConvergenceInputMemo,
    ) -> AppResult<AcquisitionThresholds> {
        if !profile_slot.is_main() {
            let key = (title.id.clone(), profile_slot.clone());
            if let Some(hit) = memo_lock(&memo.added_pack_thresholds).get(&key) {
                return Ok(hit.clone());
            }
            let profile = self
                .added_quality_profile_from_memo(title, profile_slot, memo)
                .await?;
            let thresholds = AcquisitionThresholds::for_profile(&profile.criteria);
            memo_lock(&memo.added_pack_thresholds).insert(key, thresholds.clone());
            return Ok(thresholds);
        }
        let key = QualityProfileContextKey::for_lookup(title, category_hint);
        if let Some(hit) = memo_lock(&memo.pack_thresholds).get(&key) {
            return Ok(hit.clone());
        }
        let profile = self
            .resolve_quality_profile_for_title_with_category(title, category_hint)
            .await?;
        let thresholds = AcquisitionThresholds::for_profile(&profile.criteria);
        memo_lock(&memo.pack_thresholds).insert(key, thresholds.clone());
        Ok(thresholds)
    }

    /// `resolve_required_audio_languages_for_title`, answered from the walk's
    /// memo when one is supplied. The memo is keyed on every title field the
    /// resolver reads, so a series-movie stage (searched under a movie-facet
    /// record of the same title) never reuses the series' answer.
    async fn required_audio_languages_for_convergence(
        &self,
        title: &Title,
        memo: Option<&ConvergenceInputMemo>,
    ) -> AppResult<Vec<String>> {
        let Some(memo) = memo else {
            return self.resolve_required_audio_languages_for_title(title).await;
        };
        let key = TitleAudioContextKey::for_title(title);
        if let Some(hit) = memo_lock(&memo.required_audio_languages).get(&key) {
            return Ok(hit.clone());
        }
        // Failed reads are not memoized; the next stage retries the store.
        let languages = self
            .resolve_required_audio_languages_for_title(title)
            .await?;
        memo_lock(&memo.required_audio_languages)
            .entry(key)
            .or_insert_with(|| languages.clone());
        Ok(languages)
    }

    /// `resolve_audio_language_preferences_for_title`, memoized like
    /// [`Self::required_audio_languages_for_convergence`] and on the same key.
    async fn language_preferences_for_convergence(
        &self,
        title: &Title,
        memo: Option<&ConvergenceInputMemo>,
    ) -> AppResult<crate::AudioLanguagePreferences> {
        let Some(memo) = memo else {
            return self
                .resolve_audio_language_preferences_for_title(title)
                .await;
        };
        let key = TitleAudioContextKey::for_title(title);
        if let Some(hit) = memo_lock(&memo.language_preferences).get(&key) {
            return Ok(hit.clone());
        }
        let preferences = self
            .resolve_audio_language_preferences_for_title(title)
            .await?;
        memo_lock(&memo.language_preferences)
            .entry(key)
            .or_insert_with(|| preferences.clone());
        Ok(preferences)
    }

    /// The indexer ids an active search of `subject` targets — the enabled routing
    /// entries for the scope, or every configured indexer when no routing is set.
    /// Mirrors the indexer selection in `search_and_score_releases` so coverage is
    /// recorded for exactly the indexers a search would query.
    ///
    /// The answer depends on the title's library and on the routing scope the
    /// subject's owner facet selects — which a scope row can override — so the
    /// walk memo is keyed on that `(library, routing scope)` pair, never on the
    /// title alone.
    async fn routed_indexer_ids_for_search(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        memo: Option<&ConvergenceInputMemo>,
    ) -> Vec<String> {
        let lookup = QualityProfileLookup {
            title_quality_profile_id: subject.title_quality_profile_id.as_deref(),
            library_id: Some(title.library_id.as_str()),
            imdb_id: subject.imdb_id.as_deref(),
            tvdb_id: subject.tvdb_id.as_deref(),
            category_hint: Some(subject.owner_facet.as_str()),
        };
        let scope_id = self.quality_profile_scope_id(lookup);
        let Some(memo) = memo else {
            return self
                .routed_indexer_ids_for_routing_scope(&title.library_id, scope_id.as_deref())
                .await
                .0;
        };
        let key = (title.library_id.clone(), scope_id);
        if let Some(hit) = memo_lock(&memo.routed_indexer_ids).get(&key) {
            return hit.clone();
        }
        let (routed, complete) = self
            .routed_indexer_ids_for_routing_scope(&title.library_id, key.1.as_deref())
            .await;
        // An answer built on a failed read is a fallback, not the stored
        // routing; keep it for this stage only, as the unmemoized path would.
        if complete {
            memo_lock(&memo.routed_indexer_ids)
                .entry(key)
                .or_insert_with(|| routed.clone());
        }
        routed
    }

    /// The routed indexer ids for `(library_id, scope_id)`, and whether every
    /// read behind them succeeded.
    ///
    /// Only indexers the background search would actually query count: a
    /// disabled indexer, or one with automatic search turned off, never fires
    /// and so never earns a receipt, and routing a scope to it would keep that
    /// scope in the walk forever. A managed child still waiting for its caps
    /// is left out the same way until they arrive, and so is an indexer whose
    /// client the search cannot build: every search reports it as
    /// unavailable without asking it, and that is never coverage.
    async fn routed_indexer_ids_for_routing_scope(
        &self,
        library_id: &str,
        scope_id: Option<&str>,
    ) -> (Vec<String>, bool) {
        let routing = self
            .resolve_indexer_routing_observed(Some(library_id), scope_id)
            .await;
        let searchable = match self.services.integrations.indexer_configs.list(None).await {
            Ok(configs) => {
                let mut proxies = std::collections::HashMap::new();
                let mut searchable = Vec::new();
                for config in configs {
                    if config.is_enabled
                        && config.enable_auto_search
                        && !crate::integration::indexer_caps_cache::awaits_managed_caps(&config)
                        && self.indexer_client_buildable(&config, &mut proxies).await
                    {
                        searchable.push(config.id);
                    }
                }
                Some(searchable)
            }
            Err(_) => None,
        };
        match (routing.plan, searchable) {
            (Some(plan), Some(searchable)) => (
                plan.entries
                    .into_iter()
                    .filter(|(indexer_id, entry)| entry.enabled && searchable.contains(indexer_id))
                    .map(|(indexer_id, _)| indexer_id)
                    .collect(),
                !routing.read_failed,
            ),
            // Without the configs the plan cannot be narrowed; keep it for
            // this stage but do not report the answer as complete.
            (Some(plan), None) => (
                plan.entries
                    .into_iter()
                    .filter(|(_, entry)| entry.enabled)
                    .map(|(indexer_id, _)| indexer_id)
                    .collect(),
                false,
            ),
            (None, Some(searchable)) => (searchable, !routing.read_failed),
            (None, None) => (Vec::new(), false),
        }
    }

    /// Whether the search could build a client for `config`, resolved the way
    /// the search client sets one up: the provider's plugin must be loaded,
    /// and an assigned proxy must exist and be enabled. A proxy that cannot be
    /// read right now proves nothing, so the indexer stays routed. Without a
    /// plugin runtime there is nothing to check against.
    async fn indexer_client_buildable(
        &self,
        config: &IndexerConfig,
        proxies: &mut std::collections::HashMap<String, Option<Option<scryer_domain::ProxyConfig>>>,
    ) -> bool {
        let Some(provider) = self.services.integrations.plugin_provider.available() else {
            return true;
        };
        let proxy = match config.proxy_config_id.as_deref() {
            None => None,
            Some(proxy_id) => {
                if !proxies.contains_key(proxy_id) {
                    let read = self
                        .services
                        .integrations
                        .proxy_configs
                        .get_by_id(proxy_id)
                        .await
                        .ok();
                    proxies.insert(proxy_id.to_string(), read);
                }
                match proxies.get(proxy_id).cloned().flatten() {
                    None => return true,
                    Some(None) => return false,
                    Some(Some(proxy)) if !proxy.is_enabled => return false,
                    // Prowlarr handles challenges for its parent and synced
                    // children; the search builds those without the solver.
                    Some(Some(proxy))
                        if proxy.is_challenge_solver()
                            && (config.is_prowlarr_nab_proxy()
                                || config
                                    .provider_type
                                    .trim()
                                    .eq_ignore_ascii_case("prowlarr")) =>
                    {
                        None
                    }
                    Some(Some(proxy)) => Some(proxy),
                }
            }
        };
        provider
            .client_for_provider_with_proxy(config, proxy.as_ref())
            .is_some()
    }

    /// Record convergence coverage for a search of `subject`. A search is a
    /// search: background, interactive, and season-pack searches all
    /// record coverage, since any of them proves what the indexer's catalog
    /// holds for this scope. Records **only the indexers that actually fired a
    /// query and returned a response** (`fired_indexer_ids`, from the augmented
    /// search return) intersected with the scope's routed set — never a routed
    /// indexer the scheduler deferred/skipped or whose query errored. An
    /// empty response still counts: "no results" is coverage. A no-op when the
    /// scope is not a convergence unit or when nothing fired. Best-effort: a
    /// failed write is logged, never propagated, so it can never break the
    /// acquisition path.
    /// Uncovered indexers whose latest background search for this scope ended
    /// contained and is not yet due, with the instant each becomes due. They
    /// are never covered, but asking them before then repeats the same capped
    /// answer, so the gates leave them out. An indexer that background
    /// searches leave out of `search_facet` (it was learned to carry nothing
    /// for it) is held the same way until it may be asked again; when both
    /// hold, the later instant wins. A failed read holds nothing.
    pub(crate) async fn contained_indexer_holds(
        &self,
        coverage_scope_key: &str,
        search_facet: &str,
        indexer_ids: &[String],
        now: DateTime<Utc>,
    ) -> std::collections::HashMap<String, DateTime<Utc>> {
        let indexer_client = &self.services.integrations.indexer_client;
        let mut holds = match indexer_client
            .contained_search_holds(coverage_scope_key, indexer_ids, now)
            .await
        {
            Ok(holds) => holds,
            Err(error) => {
                tracing::warn!(
                    scope_key = coverage_scope_key,
                    error = %error,
                    "failed to read contained indexer holds; treating every uncovered indexer as due"
                );
                std::collections::HashMap::new()
            }
        };
        match indexer_client
            .facet_suppression_holds(search_facet, indexer_ids, now)
            .await
        {
            Ok(facet_holds) => {
                for (indexer_id, until) in facet_holds {
                    let held = holds.entry(indexer_id).or_insert(until);
                    *held = (*held).max(until);
                }
            }
            Err(error) => {
                tracing::warn!(
                    scope_key = coverage_scope_key,
                    facet = search_facet,
                    error = %error,
                    "failed to read facet suppression holds; treating every uncovered indexer as due"
                );
            }
        }
        holds
    }

    /// Ties a background search session to the convergence scope it searched
    /// for, so the gates can later see which of its indexers ended contained.
    /// Best-effort: a failed write only means the scope is asked again.
    pub(crate) async fn link_search_session_coverage_scope(
        &self,
        search_session_id: &str,
        coverage_scope_key: &str,
    ) {
        if let Err(error) = self
            .services
            .integrations
            .indexer_client
            .link_search_session_coverage_scope(search_session_id, coverage_scope_key)
            .await
        {
            tracing::warn!(
                scope_key = coverage_scope_key,
                search_session_id,
                error = %error,
                "failed to link search session to its convergence scope"
            );
        }
    }

    pub(crate) async fn record_search_coverage(
        &self,
        title: &Title,
        subject: &ResolvedReleaseSearchSubject,
        fired_indexer_ids: &[String],
        unsupported_indexer_ids: &[String],
    ) {
        let Some(convergence) = self.resolve_scope_convergence(title, subject).await else {
            return;
        };
        self.record_convergence_coverage(&convergence, fired_indexer_ids, unsupported_indexer_ids)
            .await;
    }

    /// Write receipts for an already-resolved convergence unit. This lets the
    /// series-pack title lane use its membership and collection keys without
    /// changing the generic search coverage behavior.
    ///
    /// `unsupported_indexer_ids` are routed indexers that could not answer the
    /// scope at all. They are recorded too, under
    /// [`unsupported_indexer_coverage_fingerprint`], so a scope an indexer can
    /// never serve stops re-entering the search walk every cycle, and any
    /// change to that indexer or its plugin opens the scope again.
    pub(crate) async fn record_convergence_coverage(
        &self,
        convergence: &ScopeConvergence,
        fired_indexer_ids: &[String],
        unsupported_indexer_ids: &[String],
    ) {
        // Only routed indexers that actually fired, or that cannot serve the
        // scope, are recorded; a deferred/skipped/errored routed indexer stays
        // uncovered so the cursor retries it.
        let fired: std::collections::HashSet<&str> =
            fired_indexer_ids.iter().map(String::as_str).collect();
        let unsupported: std::collections::HashSet<&str> =
            unsupported_indexer_ids.iter().map(String::as_str).collect();
        let configs = self
            .services
            .integrations
            .indexer_configs
            .list(None)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|config| (config.id.clone(), config))
            .collect::<std::collections::HashMap<_, _>>();
        let provider = self.services.integrations.plugin_provider.available();
        for indexer_id in &convergence.routed_indexer_ids {
            let is_fired = fired.contains(indexer_id.as_str());
            if !is_fired && !unsupported.contains(indexer_id.as_str()) {
                continue;
            }
            let Some(config) = configs.get(indexer_id) else {
                continue;
            };
            let semantics = provider.as_ref().and_then(|provider| {
                provider.search_semantics_version_for_provider(&config.provider_type)
            });
            let fingerprint = if is_fired {
                indexer_coverage_fingerprint(&convergence.fingerprint, config, semantics)
            } else {
                unsupported_indexer_coverage_fingerprint(
                    &convergence.fingerprint,
                    config,
                    semantics,
                    &provider_capabilities(provider, &config.provider_type),
                )
            };
            if let Err(error) = self
                .services
                .integrations
                .scope_indexer_coverage
                .record_coverage(
                    &convergence.scope_key,
                    &convergence.facet,
                    indexer_id,
                    &fingerprint,
                )
                .await
            {
                tracing::warn!(
                    scope_key = convergence.scope_key.as_str(),
                    facet = convergence.facet.as_str(),
                    indexer_id = indexer_id.as_str(),
                    error = %error,
                    "failed to record convergence coverage"
                );
            }
        }
    }

    /// Re-open an acquisition state row and apply its coverage invalidation
    /// policy before waking the convergence cursor. Operator triggers use
    /// [`CoverageReopen::All`]; failures and fingerprint rematches use
    /// [`CoverageReopen::Keep`].
    pub(crate) async fn reopen_wanted_scope_for_acquisition(
        &self,
        item: &AcquisitionScopeState,
        coverage: CoverageReopen,
    ) {
        if let Err(error) = self
            .services
            .workflow
            .acquisition_scope_states
            .transition_acquisition_scope_to_reopened(&item.id)
            .await
        {
            tracing::warn!(
                wanted_item_id = item.id.as_str(),
                error = %error,
                "failed to reset wanted state row while re-opening scope"
            );
        }

        if let Some(scope_key) = convergence_scope_key_for_state(item) {
            match coverage {
                CoverageReopen::Keep => {}
                CoverageReopen::All => self.prune_scope_key_coverage(&scope_key, None).await,
            }
        }
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&item.title_id);
        self.runtime.acquisition.acquisition_wake.notify_one();
    }

    /// Best-effort coverage invalidation for a caller that already has a
    /// convergence scope key. `None` removes the whole scope; `Some` removes
    /// only that indexer's coverage row.
    pub(crate) async fn prune_scope_key_coverage(&self, scope_key: &str, indexer_id: Option<&str>) {
        let result = match indexer_id {
            Some(indexer_id) => {
                self.services
                    .integrations
                    .scope_indexer_coverage
                    .prune_scope_indexer(scope_key, indexer_id)
                    .await
            }
            None => {
                self.services
                    .integrations
                    .scope_indexer_coverage
                    .prune_scope(scope_key)
                    .await
            }
        };
        if let Err(error) = result {
            tracing::warn!(
                scope_key,
                indexer_id = indexer_id.unwrap_or(""),
                error = %error,
                "failed to prune convergence coverage while re-opening acquisition scope"
            );
        }
    }

    /// Best-effort removal of the whole coverage of every scope key in
    /// `scope_keys`, in one write. A failure is logged, not returned.
    pub(crate) async fn prune_scope_keys_coverage(&self, scope_keys: &[String]) {
        if scope_keys.is_empty() {
            return;
        }
        if let Err(error) = self
            .services
            .integrations
            .scope_indexer_coverage
            .prune_scopes(scope_keys)
            .await
        {
            tracing::warn!(
                scope_keys = scope_keys.len(),
                error = %error,
                "failed to prune convergence coverage while re-opening acquisition scopes"
            );
        }
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::{
        SchedulerAvailability, canonical_json_string, compute_search_fingerprint,
        convergence_scope_key, indexer_scheduler_destination_key, profile_criteria_version,
        series_pack_collection_scope_key, series_pack_set_scope_key,
    };
    use crate::contracts::SubmissionScope;
    use crate::media::language_preference::NO_LANGUAGE_PREFERENCES;
    use crate::quality_profile::{AcceptanceCriteria, QualityProfileCriteria};

    #[test]
    fn pre_skip_treats_backed_off_indexers_as_unavailable() {
        let availability = SchedulerAvailability {
            cooled_destinations: ["cooled-idx".to_string()].into_iter().collect(),
            exhausted_accounts: ["quota-idx".to_string()].into_iter().collect(),
            backed_off_indexers: ["backoff-idx".to_string()].into_iter().collect(),
            earliest_cooldown_until: None,
        };
        assert!(availability.indexer_available(Some("open-idx"), "healthy-idx"));
        assert!(!availability.indexer_available(Some("cooled-idx"), "healthy-idx"));
        assert!(!availability.indexer_available(Some("open-idx"), "quota-idx"));
        assert!(!availability.indexer_available(Some("open-idx"), "Backoff-Idx"));
        assert!(!availability.indexer_available(None, " backoff-idx "));
    }

    #[test]
    fn pre_skip_cools_one_destination_behind_a_shared_host() {
        // Two children of one proxy share its host but not its destination.
        let indexer = |child: &str| scryer_domain::IndexerConfig {
            id: format!("proxy-{child}"),
            name: format!("Synthetic {child}"),
            provider_type: "newznab".to_string(),
            base_url: "http://proxy.example:9696".to_string(),
            api_key_encrypted: None,
            rate_limit_seconds: None,
            rate_limit_burst: None,
            max_queries_per_minute: None,
            max_requests_per_month: None,
            max_grabs_per_month: None,
            max_requests_per_day: None,
            max_grabs_per_day: None,
            disabled_until: None,
            is_enabled: true,
            enable_interactive_search: true,
            enable_auto_search: true,
            proxy_config_id: None,
            download_client_id: None,
            seeding_profile_id: None,
            managed_parent_config_id: Some("proxy-parent".to_string()),
            managed_child_key: Some(child.to_string()),
            managed_metadata_json: None,
            caps_snapshot_json: None,
            last_health_status: None,
            last_error_code: None,
            last_error_message: None,
            last_error_at: None,
            config_json: None,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        };
        let cooled = indexer("cooled");
        let open = indexer("open");
        let availability = SchedulerAvailability {
            cooled_destinations: [indexer_scheduler_destination_key(&cooled)]
                .into_iter()
                .collect(),
            ..SchedulerAvailability::default()
        };
        assert!(!availability.indexer_available(
            Some(&indexer_scheduler_destination_key(&cooled)),
            &cooled.id
        ));
        assert!(
            availability
                .indexer_available(Some(&indexer_scheduler_destination_key(&open)), &open.id)
        );
    }

    #[test]
    fn fingerprint_is_stable_and_order_independent_for_audio() {
        let a = compute_search_fingerprint(
            "p1",
            "v1",
            &["en".into(), "ja".into()],
            &NO_LANGUAGE_PREFERENCES,
            "m1",
        );
        let b = compute_search_fingerprint(
            "p1",
            "v1",
            &["JA".into(), " en ".into()],
            &NO_LANGUAGE_PREFERENCES,
            "m1",
        );
        assert_eq!(a, b, "audio-language order/case/whitespace must not matter");
    }

    #[test]
    fn fingerprint_changes_on_profile_version() {
        let a =
            compute_search_fingerprint("p1", "v1", &["en".into()], &NO_LANGUAGE_PREFERENCES, "m1");
        let b =
            compute_search_fingerprint("p1", "v2", &["en".into()], &NO_LANGUAGE_PREFERENCES, "m1");
        assert_ne!(
            a, b,
            "a profile edit (version bump) must change the fingerprint"
        );
    }

    #[test]
    fn fingerprint_changes_on_profile_id_and_audio() {
        let base =
            compute_search_fingerprint("p1", "v1", &["en".into()], &NO_LANGUAGE_PREFERENCES, "m1");
        assert_ne!(
            base,
            compute_search_fingerprint("p2", "v1", &["en".into()], &NO_LANGUAGE_PREFERENCES, "m1")
        );
        assert_ne!(
            base,
            compute_search_fingerprint(
                "p1",
                "v1",
                &["en".into(), "ja".into()],
                &NO_LANGUAGE_PREFERENCES,
                "m1"
            )
        );
        assert_ne!(
            base,
            compute_search_fingerprint("p1", "v1", &[], &NO_LANGUAGE_PREFERENCES, "m1")
        );
        let german = crate::AudioLanguagePreferences {
            preferred: vec!["deu".into()],
            ..Default::default()
        };
        let with_preferences =
            compute_search_fingerprint("p1", "v1", &["en".into()], &german, "m1");
        assert_ne!(
            base, with_preferences,
            "setting preferences re-opens the scope"
        );
    }

    #[test]
    fn fingerprint_changes_when_resolved_original_language_changes() {
        let japanese =
            compute_search_fingerprint("p1", "v1", &["jpn".into()], &NO_LANGUAGE_PREFERENCES, "m1");
        let korean =
            compute_search_fingerprint("p1", "v1", &["kor".into()], &NO_LANGUAGE_PREFERENCES, "m1");

        assert_ne!(japanese, korean);
    }

    #[test]
    fn fingerprint_changes_on_rematch() {
        // A rematch changes the scope's external-id identity → new fingerprint →
        // convergence re-opens.
        let a = compute_search_fingerprint(
            "p1",
            "v1",
            &["en".into()],
            &NO_LANGUAGE_PREFERENCES,
            "imdb=tt1",
        );
        let b = compute_search_fingerprint(
            "p1",
            "v1",
            &["en".into()],
            &NO_LANGUAGE_PREFERENCES,
            "imdb=tt2",
        );
        assert_ne!(
            a, b,
            "a rematch (changed SMG match id) must change the fingerprint"
        );
    }

    #[test]
    fn an_episode_stays_pre_release_until_a_day_after_its_air_date() {
        use crate::acquisition::release_search::episode_is_pre_release;
        let now = chrono::DateTime::parse_from_rfc3339("2026-03-10T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert!(
            episode_is_pre_release(Some("2026-03-11"), &now),
            "airs tomorrow"
        );
        assert!(
            episode_is_pre_release(Some("2026-03-10"), &now),
            "twelve hours after a date-only air date the release has not settled"
        );
        assert!(
            !episode_is_pre_release(Some("2026-03-08"), &now),
            "aired two days ago"
        );
        assert!(!episode_is_pre_release(None, &now), "no air date");
        assert!(
            !episode_is_pre_release(Some("soon"), &now),
            "unreadable air date"
        );
    }

    #[test]
    fn a_movie_without_release_dates_is_never_pre_release() {
        use crate::acquisition::release_search::movie_is_pre_release;
        let now = chrono::DateTime::parse_from_rfc3339("2026-03-10T12:00:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert!(!movie_is_pre_release(None, None, &now));
        assert!(!movie_is_pre_release(Some("tba"), None, &now));
        assert!(movie_is_pre_release(None, Some("2026-03-10"), &now));
        // The legacy TMDB date is theatrical: the home release is estimated
        // 90 days later, so a movie two days into its cinema run is still
        // pre-release and one 129 days past it is not.
        assert!(movie_is_pre_release(None, Some("2026-03-08"), &now));
        assert!(!movie_is_pre_release(None, Some("2025-11-01"), &now));
    }

    fn test_criteria() -> QualityProfileCriteria {
        crate::quality_profile::builtin_4k_profile().criteria
    }

    #[test]
    fn convergence_scope_key_maps_each_scope_kind() {
        assert_eq!(
            convergence_scope_key(
                &SubmissionScope::Episode {
                    episode_id: "e1".into()
                },
                "t1"
            ),
            Some("episode:e1".to_string())
        );
        assert_eq!(
            convergence_scope_key(
                &SubmissionScope::SeriesMovie {
                    series_movie_link_id: "l1".into()
                },
                "t1"
            ),
            Some("series_movie:l1".to_string())
        );
        assert_eq!(
            convergence_scope_key(
                &SubmissionScope::Collection {
                    collection_id: "c1".into()
                },
                "t1"
            ),
            Some("collection:c1".to_string())
        );
        assert_eq!(
            convergence_scope_key(&SubmissionScope::Title, "t1"),
            Some("title:t1".to_string())
        );
        // A true orphan (and an empty title) is never a convergence unit.
        assert_eq!(convergence_scope_key(&SubmissionScope::Title, "   "), None);
        assert_eq!(convergence_scope_key(&SubmissionScope::Orphan, "t1"), None);

        // Episode sets / season packs DO converge, keyed on their canonical member
        // set — order/whitespace/duplicate independent, empty-set excluded.
        let pack_ab = convergence_scope_key(
            &SubmissionScope::EpisodeSet {
                episode_ids: vec!["e1".into(), "e2".into()],
            },
            "t1",
        );
        assert!(
            pack_ab
                .as_deref()
                .is_some_and(|key| key.starts_with("episode_set:"))
        );
        assert_eq!(
            pack_ab,
            convergence_scope_key(
                &SubmissionScope::EpisodeSet {
                    episode_ids: vec![" e2 ".into(), "e1".into(), "e1".into()],
                },
                "t1",
            ),
            "canonical member set is order/whitespace/duplicate independent"
        );
        assert_ne!(
            pack_ab,
            convergence_scope_key(
                &SubmissionScope::EpisodeSet {
                    episode_ids: vec!["e1".into(), "e3".into()],
                },
                "t1",
            ),
            "a different member set is a different pack scope"
        );
        assert_eq!(
            convergence_scope_key(
                &SubmissionScope::EpisodeSet {
                    episode_ids: vec![]
                },
                "t1"
            ),
            None
        );

        let set_ab = series_pack_set_scope_key(&["c1".into(), "c2".into()]);
        assert!(
            set_ab
                .as_deref()
                .is_some_and(|key| key.starts_with("series_pack_set:"))
        );
        assert_eq!(
            set_ab,
            series_pack_set_scope_key(&[" c2 ".into(), "c1".into(), "c1".into()])
        );
        assert_ne!(
            set_ab,
            series_pack_set_scope_key(&["c1".into(), "c3".into()])
        );
        assert_eq!(series_pack_set_scope_key(&[]), None);
        assert_eq!(
            series_pack_collection_scope_key(" c1 "),
            Some("series_pack_collection:c1".to_string())
        );
    }

    #[test]
    fn canonical_json_string_is_key_order_independent() {
        let a = serde_json::json!({ "b": 1, "a": [ { "y": 1, "x": 2 } ] });
        let b = serde_json::json!({ "a": [ { "x": 2, "y": 1 } ], "b": 1 });
        assert_eq!(canonical_json_string(&a), canonical_json_string(&b));
        assert!(canonical_json_string(&a).starts_with("{\"a\":"));
    }

    #[test]
    fn profile_criteria_version_is_stable_and_edit_sensitive() {
        let base = test_criteria();
        assert_eq!(
            profile_criteria_version(&base),
            profile_criteria_version(&base.clone()),
            "the same criteria must hash to the same version"
        );

        let mut edited = base.clone();
        edited.allow_upgrades = !base.allow_upgrades;
        assert_ne!(
            profile_criteria_version(&base),
            profile_criteria_version(&edited),
            "an acceptance-criteria edit must change the version"
        );

        let mut audio_edited = base.clone();
        audio_edited.required_audio_languages.push("ja".to_string());
        assert_ne!(
            profile_criteria_version(&base),
            profile_criteria_version(&audio_edited),
            "a required-audio change must change the version"
        );
    }

    /// A ranking-only profile edit must leave the criteria version alone.
    ///
    /// Re-ordering candidates is decided against results the scope already
    /// holds; it needs no new indexer data. Hashing the persona, the score
    /// overrides or the preference flags would re-open convergence for every
    /// scope inheriting the profile and re-search the whole library to arrive at
    /// the same corpus in a different order.
    #[test]
    fn a_ranking_only_profile_edit_does_not_move_the_criteria_version() {
        let base = test_criteria();
        let mut ranked_differently = base.clone();
        ranked_differently.scoring_persona = crate::scoring_weights::ScoringPersona::Efficient;
        ranked_differently.prefer_remux = !base.prefer_remux;
        ranked_differently.atmos_preferred = !base.atmos_preferred;
        ranked_differently.prefer_dual_audio = !base.prefer_dual_audio;
        ranked_differently.scoring_overrides.prefer_compact_encodes = Some(true);
        ranked_differently.facet_persona_overrides.insert(
            "movie".to_string(),
            crate::scoring_weights::ScoringPersona::Audiophile,
        );

        assert_ne!(
            base.scoring_persona, ranked_differently.scoring_persona,
            "the edit must actually differ, or this test proves nothing"
        );
        assert_eq!(
            profile_criteria_version(&base),
            profile_criteria_version(&ranked_differently),
            "a ranking-only edit must not invalidate convergence coverage"
        );
    }

    /// The pack thresholds decide when a search reaches for a pack and which
    /// multi-season packs are worth taking. Changing either must not re-open
    /// convergence: a covered scope keeps its coverage and the new value
    /// applies to the results that arrive from then on.
    #[test]
    fn pack_threshold_edits_do_not_move_the_criteria_version() {
        let base = test_criteria();
        let baseline = profile_criteria_version(&base);
        let fingerprint = |criteria: &QualityProfileCriteria| {
            compute_search_fingerprint(
                "profile-1",
                &profile_criteria_version(criteria),
                &[],
                &crate::AudioLanguagePreferences::default(),
                "scope-identity",
            )
        };
        let baseline_fingerprint = fingerprint(&base);

        for minimum in [1, 2, 3, 10] {
            let mut edited = base.clone();
            edited.min_missing_episodes_for_pack = Some(minimum);
            assert_eq!(
                baseline,
                profile_criteria_version(&edited),
                "minimum {minimum}"
            );
            assert_eq!(
                baseline_fingerprint,
                fingerprint(&edited),
                "minimum {minimum}"
            );
        }
        for percent in [0, 10, 30, 50, 100] {
            let mut edited = base.clone();
            edited.min_missing_percent_for_series_pack = Some(percent);
            assert_eq!(
                baseline,
                profile_criteria_version(&edited),
                "percent {percent}"
            );
            assert_eq!(
                baseline_fingerprint,
                fingerprint(&edited),
                "percent {percent}"
            );
        }
    }

    #[test]
    fn every_acceptance_edit_moves_the_criteria_version() {
        let base = test_criteria();
        let baseline = profile_criteria_version(&base);

        let mut tiers = base.clone();
        tiers.quality_tiers.push("480p".to_string());

        let mut upgrades = base.clone();
        upgrades.allow_upgrades = !base.allow_upgrades;

        let mut audio = base.clone();
        audio.required_audio_languages.push("ja".to_string());

        let mut cutoff = base.clone();
        assert_eq!(cutoff.cutoff_score, None);
        cutoff.cutoff_score = Some(400);

        let mut unknown = base.clone();
        unknown.allow_unknown_quality = !base.allow_unknown_quality;

        let mut upgrade_delta = base.clone();
        assert_eq!(upgrade_delta.min_upgrade_score_delta, None);
        upgrade_delta.min_upgrade_score_delta = Some(5);

        let mut decision_order = base.clone();
        assert!(decision_order.decision_pipeline.is_default());
        decision_order.set_decision_pipeline(
            crate::DecisionPipeline::try_from_gates([
                crate::DecisionGate::PreferredLanguage,
                crate::DecisionGate::QualityTier,
                crate::DecisionGate::Revision,
                crate::DecisionGate::OptionalLanguages,
            ])
            .unwrap(),
        );

        for (label, edited) in [
            ("quality_tiers", tiers),
            ("allow_upgrades", upgrades),
            ("required_audio_languages", audio),
            ("cutoff_score", cutoff),
            ("allow_unknown_quality", unknown),
            ("min_upgrade_score_delta", upgrade_delta),
            ("decision_pipeline", decision_order),
        ] {
            assert_ne!(
                baseline,
                profile_criteria_version(&edited),
                "an edit to {label} changes which releases are acceptable and must re-open convergence"
            );
        }
    }

    /// **D19.** Adding a field to `QualityProfileCriteria` must not move the
    /// fingerprint of a profile that does not set it.
    ///
    /// This hash feeds `compute_search_fingerprint`, which decides whether a
    /// scope's convergence coverage is still valid. A new key in the
    /// serialization invalidates **every scope in the library** on upgrade and
    /// triggers a full re-search — a library-wide indexer sweep as the side
    /// effect of a settings field nobody set. `cutoff_score` therefore carries
    /// `skip_serializing_if = "Option::is_none"`, and this pins it two ways: the
    /// builtin 4K profile's fingerprint is hard-coded, and the key must be
    /// absent from the serialization entirely — which is what makes the
    /// hard-coded value the same one the profile hashed to before the field
    /// existed. Any future criteria field has to clear both.
    ///
    /// The constant has been re-pinned twice, both times for a deliberate change
    /// to what is hashed: the SHA-256 → BLAKE3 switch, and the
    /// narrowing of the hash input from the whole `QualityProfileCriteria` to the
    /// acceptance-only [`AcceptanceCriteria`] projection. Those are the only
    /// reasons it may ever change: a moved value with the hash input unchanged is
    /// the library-wide re-sweep this test exists to catch.
    #[test]
    fn an_unset_new_criteria_field_does_not_move_the_profile_fingerprint() {
        let base = test_criteria();
        assert_eq!(base.cutoff_score, None);
        assert_eq!(
            profile_criteria_version(&base),
            "5d83bd034035f542fae433da6567546566f520a818aa0f425f309a4e10f1e99f",
            "the fingerprint of a profile that sets no new field must not move"
        );

        // The projection, not the source struct, is what the hash reads.
        let serialized = serde_json::to_value(AcceptanceCriteria::from(&base))
            .expect("criteria serialize for the fingerprint");
        assert!(
            serialized.get("cutoff_score").is_none(),
            "an unset `cutoff_score` must not appear in the fingerprint input at all"
        );
        for key in [
            "min_missing_episodes_for_pack",
            "min_missing_percent_for_series_pack",
        ] {
            assert!(
                serialized.get(key).is_none(),
                "`{key}` is never part of the fingerprint input"
            );
        }
        assert_eq!(base.min_upgrade_score_delta, None);
        assert!(
            serialized.get("min_upgrade_score_delta").is_none(),
            "an unset `min_upgrade_score_delta` must not appear in the fingerprint input at all"
        );
        assert!(
            serialized.get("decision_pipeline").is_none(),
            "a profile on the default order must not carry `decision_pipeline` into the fingerprint input"
        );
        let mut without_revision = base.clone();
        without_revision.set_ignore_proper_repack(true);
        assert!(
            serde_json::to_value(AcceptanceCriteria::from(&without_revision))
                .expect("criteria serialize for the fingerprint")
                .get("decision_pipeline")
                .is_none(),
            "the revision switch alone already records the order it implies"
        );
        for ranking_key in [
            "scoring_persona",
            "scoring_overrides",
            "facet_persona_overrides",
            "atmos_preferred",
            "prefer_remux",
            "prefer_dual_audio",
        ] {
            assert!(
                serialized.get(ranking_key).is_none(),
                "{ranking_key} ranks results the scope already has; it must not reach the fingerprint"
            );
        }

        // …and a profile that *does* set it is genuinely a different profile.
        let mut with_cutoff = base.clone();
        with_cutoff.cutoff_score = Some(400);
        assert_ne!(
            profile_criteria_version(&base),
            profile_criteria_version(&with_cutoff)
        );
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod fingerprint_golden_tests {
    use super::{
        canonical_json_string, compute_search_fingerprint, indexer_coverage_fingerprint,
        search_fingerprint_with_aliases, unsupported_indexer_coverage_fingerprint,
    };
    use crate::media::language_preference::NO_LANGUAGE_PREFERENCES;

    /// Floats, integers past `u64` and below `i64::MIN`, exponents, escapes
    /// and nesting: the values a stored indexer config can hold that two JSON
    /// decoders could read differently. Negative zero is left out: the
    /// decoders read it differently, which `negative_zero_changes_the_coverage_fingerprint`
    /// pins.
    const TRICKY_CONFIG: &str = r#"{"zeta":{"nested":{"deeper":[1,2.5,{"x":null}]}},"float":0.1,"third":0.3333333333333333,"tiny":5e-324,"small":2.2250738585072014e-308,"big":1.7976931348623157e308,"exp":1e20,"exp_neg":1E-7,"u64_max":18446744073709551615,"past_u64":18446744073709551616,"i64_min":-9223372036854775808,"below_i64":-9223372036854775809,"huge":123456789012345678901234567890,"long_fraction":3.14159265358979323846264338327950288,"escaped":"tab\tquote\"slash\/uni\u00e9 pair\ud83d\ude00","alpha":true,"empty_obj":{},"empty_arr":[]}"#;

    const CAPS: &str = r#"{"search":{"available":true},"limits_default":100,"limits_max":1.0e3,"categories":[{"id":5000,"name":"TV"}],"ignored":2.5}"#;

    const MANAGED: &str = r#"{"enable_automatic_search":true,"cosmetic":0.5}"#;

    fn indexer() -> scryer_domain::IndexerConfig {
        scryer_domain::IndexerConfig {
            id: "indexer-1".to_string(),
            name: "Synthetic".to_string(),
            provider_type: " Newznab ".to_string(),
            base_url: "https://indexer.example/api/".to_string(),
            api_key_encrypted: Some("encrypted-secret".to_string()),
            rate_limit_seconds: None,
            rate_limit_burst: None,
            max_queries_per_minute: None,
            max_requests_per_month: None,
            max_grabs_per_month: None,
            max_requests_per_day: None,
            max_grabs_per_day: None,
            disabled_until: None,
            is_enabled: true,
            enable_interactive_search: true,
            enable_auto_search: true,
            proxy_config_id: Some("proxy-1".to_string()),
            download_client_id: None,
            seeding_profile_id: None,
            managed_parent_config_id: None,
            managed_child_key: None,
            managed_metadata_json: Some(MANAGED.to_string()),
            caps_snapshot_json: Some(CAPS.to_string()),
            last_health_status: None,
            last_error_code: None,
            last_error_message: None,
            last_error_at: None,
            config_json: Some(TRICKY_CONFIG.to_string()),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    /// Decoded with `serde_json`, the decoder the stored hashes were taken under.
    fn reference_decode(raw: &str) -> Option<serde_json::Value> {
        serde_json::from_str(raw).ok()
    }

    fn codec_decode(raw: &str) -> Option<serde_json::Value> {
        scryer_codec::json::from_str(raw).ok()
    }

    #[test]
    fn scope_fingerprint_with_custom_aliases_is_pinned() {
        let base = compute_search_fingerprint(
            "profile-1",
            "version-1",
            &["ENG".to_string(), "jpn".to_string(), "eng".to_string()],
            &NO_LANGUAGE_PREFERENCES,
            "tvdb:1",
        );
        assert_eq!(
            base,
            "ee360fbaede16d06f9a2c51de10c424b2cc296a60f5632a2ebb5a732e1bee01a"
        );
        let aliases = vec!["Alias, One".to_string(), "Alias \"Two\"".to_string()];
        assert_eq!(
            serde_json::to_string(&(&base, &aliases)).unwrap(),
            format!(r#"["{base}",["Alias, One","Alias \"Two\""]]"#)
        );
        assert_eq!(
            search_fingerprint_with_aliases(&base, &aliases).unwrap(),
            "6635f1dfc7867d309f4c967d4e1acc09f76d3f49a6fe2ffebfdb406c52f529db"
        );
    }

    /// The coverage fingerprint is taken over the indexer's stored config,
    /// decoded by the codec. It must equal the fingerprint the same documents
    /// give when decoded with `serde_json`, and both must equal the literal.
    #[test]
    fn indexer_coverage_fingerprint_is_pinned_and_decoder_independent() {
        for raw in [TRICKY_CONFIG, CAPS, MANAGED] {
            let reference = reference_decode(raw).expect("serde_json reads the fixture");
            let codec = codec_decode(raw).expect("the codec reads the fixture");
            assert_eq!(
                canonical_json_string(&codec),
                canonical_json_string(&reference),
                "decoders disagree on {raw}"
            );
            assert_eq!(codec, reference, "decoders disagree on {raw}");
        }

        let config = indexer();
        let codec_identity = crate::indexer_search_identity(&config, Some(3));
        let mut reference_identity = codec_identity.clone();
        let object = reference_identity.as_object_mut().unwrap();
        object.insert(
            "config".to_string(),
            reference_decode(TRICKY_CONFIG).unwrap(),
        );
        assert_eq!(codec_identity, reference_identity);
        assert_eq!(
            canonical_json_string(&codec_identity),
            canonical_json_string(&reference_identity)
        );
        assert_eq!(
            canonical_json_string(&codec_identity),
            "{\"caps\":{\"categories\":[{\"id\":5000,\"name\":\"TV\"}],\"limits_default\":100,\"limits_max\":1000.0,\"search\":{\"available\":true}},\"config\":{\"alpha\":true,\"below_i64\":-9.223372036854776e+18,\"big\":1.7976931348623157e+308,\"empty_arr\":[],\"empty_obj\":{},\"escaped\":\"tab\\tquote\\\"slash/unié pair😀\",\"exp\":1e+20,\"exp_neg\":1e-7,\"float\":0.1,\"huge\":1.2345678901234568e+29,\"i64_min\":-9223372036854775808,\"long_fraction\":3.141592653589793,\"past_u64\":1.8446744073709552e+19,\"small\":2.2250738585072014e-308,\"third\":0.3333333333333333,\"tiny\":5e-324,\"u64_max\":18446744073709551615,\"zeta\":{\"nested\":{\"deeper\":[1,2.5,{\"x\":null}]}}},\"endpoint\":\"https://indexer.example/api\",\"provider\":\"newznab\",\"proxy\":\"proxy-1\",\"routing\":{\"enable_automatic_search\":true},\"search_semantics\":3,\"secret_fingerprint\":\"cd7e9eabf71506365c849ab771efa80e6c70b408d5bad22fe95aa272eb0e583d\",\"version\":2}"
        );

        let coverage = indexer_coverage_fingerprint("scope-fingerprint", &config, Some(3));
        assert_eq!(
            coverage,
            "1672560b4d8a5c8ced017fa26138a38c4337449a27e7361b4b1df43411c9bbe4"
        );

        let mut reference_with_scope = reference_identity.clone();
        reference_with_scope.as_object_mut().unwrap().insert(
            "scope".to_string(),
            serde_json::Value::String("scope-fingerprint".to_string()),
        );
        assert_eq!(
            coverage,
            crate::helpers::blake3_identity_hex(
                crate::helpers::HashDomain::IndexerCoverage,
                canonical_json_string(&reference_with_scope),
            )
        );

        let capabilities = scryer_domain::IndexerProviderCapabilities {
            supported_ids: [
                ("series".to_string(), vec!["tvdb_id".to_string()]),
                ("movie".to_string(), vec!["imdb_id".to_string()]),
            ]
            .into_iter()
            .collect(),
            ..scryer_domain::IndexerProviderCapabilities::default()
        };
        assert_eq!(
            unsupported_indexer_coverage_fingerprint(
                "scope-fingerprint",
                &config,
                None,
                &capabilities,
            ),
            "5273cdcd5cbe40e5f2bd7369b3b03164ee95ae3828b2aa132571aa12f33c792c"
        );
    }

    /// Negative zero: `serde_json` reads `-0` and `-0.0` as `-0.0`, the codec
    /// as `0.0`, so a stored config holding one hashes differently under each.
    /// Neither decoder is changed here; this pins the difference so a change
    /// on either side is seen.
    #[test]
    fn negative_zero_changes_the_coverage_fingerprint() {
        let mut config = indexer();
        config.config_json = Some(r#"{"offset":-0.0,"count":-0}"#.to_string());
        let codec_identity = crate::indexer_search_identity(&config, None);
        let mut reference_identity = codec_identity.clone();
        reference_identity.as_object_mut().unwrap().insert(
            "config".to_string(),
            reference_decode(r#"{"offset":-0.0,"count":-0}"#).unwrap(),
        );
        assert_eq!(
            canonical_json_string(&codec_identity["config"]),
            r#"{"count":0.0,"offset":0.0}"#
        );
        assert_eq!(
            canonical_json_string(&reference_identity["config"]),
            r#"{"count":-0.0,"offset":-0.0}"#
        );
        assert_ne!(
            canonical_json_string(&codec_identity),
            canonical_json_string(&reference_identity)
        );
    }

    /// Where the decoders disagree on whether a document is valid, or on what
    /// it holds, a stored config would hash differently than before. Every
    /// input but the known differences must agree; the known ones are pinned
    /// as they stand.
    #[test]
    fn codec_and_serde_json_agree_on_hashed_documents() {
        let nested = |depth: usize| format!("{}{}", "[".repeat(depth), "]".repeat(depth));
        let inputs: Vec<String> = [
            "1e400",
            "-1e400",
            "1e-400",
            "-0",
            "-0.0",
            "0e0",
            "1.0",
            "100000000000000000000",
            "18446744073709551616",
            "-9223372036854775809",
            "123456789012345678901234567890.5",
            "0.30000000000000004",
            "9007199254740993",
            "\"\\ud800\"",
            "\"\\udc00\"",
            "\"\\ud800\\u0041\"",
            "\"\\u0000\"",
            "{\"a\":1,\"a\":2}",
            "{\"b\":1,\"a\":2,\"b\":3}",
            "[1,]",
            "{\"a\":1,}",
            "01",
            "1.",
            ".5",
            "+1",
            "NaN",
            "\"\u{7f}\"",
            " \t\n\r{} ",
        ]
        .into_iter()
        .map(str::to_string)
        .chain([127, 128, 129, 200].map(nested))
        .collect();
        let known: Vec<(String, Option<String>, Option<String>)> = vec![
            ("-0".into(), Some("-0.0".into()), Some("0.0".into())),
            ("-0.0".into(), Some("-0.0".into()), Some("0.0".into())),
            // Nesting 128 deep: past serde_json's recursion limit, within the
            // codec's depth limit.
            (nested(128), None, Some(nested(128))),
        ];
        let mut disagreements = Vec::new();
        for input in &inputs {
            let reference = reference_decode(input).map(|value| canonical_json_string(&value));
            let codec = codec_decode(input).map(|value| canonical_json_string(&value));
            if let Some((_, known_reference, known_codec)) = known
                .iter()
                .find(|(known_input, _, _)| known_input == input)
            {
                assert_eq!(
                    (&reference, &codec),
                    (known_reference, known_codec),
                    "{input}"
                );
                continue;
            }
            if reference != codec {
                disagreements.push(format!(
                    "input {input:?}: serde_json {reference:?}, codec {codec:?}"
                ));
            }
        }
        assert!(
            disagreements.is_empty(),
            "decoders disagree:\n{}",
            disagreements.join("\n")
        );
    }
}
