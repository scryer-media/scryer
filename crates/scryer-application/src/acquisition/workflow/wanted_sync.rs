pub(crate) async fn has_enabled_download_clients(app: &AppUseCase) -> bool {
    app.services
        .integrations
        .download_client_configs
        .list(None)
        .await
        .map_or_default(|configs| configs.into_iter().any(|config| config.is_enabled))
}

/// Whether any indexer is configured and enabled.
///
/// A cycle that would query indexers has nothing to reach without one, so this
/// is the cheapest gate a scheduled poll can put in front of the catalog work
/// it would otherwise assemble and throw away. A repository error is treated as
/// "yes" so a transient read never silently suppresses polling.
pub(crate) async fn has_enabled_indexers(app: &AppUseCase) -> bool {
    app.services
        .integrations
        .indexer_configs
        .list(None)
        .await
        .map(|configs| configs.into_iter().any(|config| config.is_enabled))
        .unwrap_or(true)
}

impl AppUseCase {
    /// Whether an automatic search has any enabled indexer to ask. A failed
    /// read counts as yes, as it does for the search itself.
    pub async fn automatic_search_available(&self) -> bool {
        self.services
            .integrations
            .indexer_configs
            .any_enabled()
            .await
            .unwrap_or(true)
    }

    pub async fn get_wanted_item(
        &self,
        actor: &User,
        id: &str,
        explanation: crate::ExplanationRead,
    ) -> AppResult<Option<AcquisitionScopeState>> {
        let Some(item) = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id_reading(id, explanation)
            .await?
        else {
            return Ok(None);
        };

        let library_id = match item.library_id.clone() {
            Some(library_id) => library_id,
            None => self
                .services
                .catalog
                .titles
                .get_by_id(&item.title_id)
                .await?
                .map(|title| title.library_id)
                .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", item.title_id)))?,
        };
        self.require_privileged_library_access(actor, &library_id)
            .await?;
        Ok(Some(item))
    }

    /// Batch variant of [`Self::get_wanted_item`]: loads wanted items by id and
    /// silently drops those outside the actor's privileged libraries.
    pub async fn get_wanted_items_by_ids(
        &self,
        actor: &User,
        ids: &[String],
    ) -> AppResult<Vec<AcquisitionScopeState>> {
        let items = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_by_ids(ids)
            .await?;
        self.filter_wanted_items_for_privileged_access(actor, items)
            .await
    }
}
impl AppUseCase {
    pub async fn list_acquisition_scope_states(
        &self,
        actor: &User,
        query: AcquisitionScopeStatesQuery,
    ) -> AppResult<(Vec<AcquisitionScopeState>, i64)> {
        let requested_library_ids = query.library_ids.clone();
        let mut library_ids = self.require_privileged_library_ids(actor, None).await?;
        if !requested_library_ids.is_empty() {
            let authorized = library_ids.into_iter().collect::<HashSet<_>>();
            library_ids = requested_library_ids
                .into_iter()
                .filter(|library_id| authorized.contains(library_id))
                .collect();
        }
        let (mut items, total) = self
            .list_wanted_items_for_libraries(query, library_ids)
            .await?;
        let mut rows: Vec<&mut AcquisitionScopeState> = items.iter_mut().collect();
        self.decorate_landed_bars(&mut rows).await;
        Ok((items, total))
    }

    /// Fill in each scope's landed bar from the file occupying it.
    ///
    /// The bar is a fact about the library, so it is resolved on read rather
    /// than carried on the scope row. The column that used to hold it only held
    /// a landed score in one of its five lifecycle states — after a rejected
    /// import it held the score of a release that never landed, which read
    /// *lower* than the incumbent and quietly dropped the bar.
    ///
    /// The number is the **re-derived canonical bar** — the same one admission
    /// compares against and the decision log records — not the persisted
    /// `media_files.acquisition_score`. A stored score is only valid while the
    /// profile, persona, rule packs and algorithm that produced it are all
    /// unchanged, so showing it would put a second, older-scale "current score"
    /// in the UI beside the one every gate actually uses.
    ///
    /// Batched per page: one media-file query, then one profile + scoring
    /// context per distinct title however many scopes that title contributes.
    /// Only the files that actually occupy one of the requested scopes are
    /// scored — a 200-episode series contributing one scope to the page must
    /// not cost 200 parses and term pipelines.
    /// Failures leave the bars unset rather than failing the listing: this is
    /// display, and a missing number beats a blank page.
    pub(crate) async fn landed_bars_for_scopes(
        &self,
        scopes: &[LandedBarScope],
    ) -> Vec<Option<i32>> {
        self.landed_bars_for_scopes_with_memo(scopes, None)
            .await
            .into_iter()
            .map(|bar| bar.map(|bar| bar.score))
            .collect()
    }

    /// [`Self::landed_bars_for_scopes`] for the background cutoff pass, reusing
    /// bars an earlier pass derived from identical inputs. Only that pass reads
    /// the memo: the gate and the Wanted page keep deriving live.
    pub(crate) async fn landed_bars_for_scopes_memoized(
        &self,
        scopes: &[LandedBarScope],
    ) -> Vec<Option<crate::quality::landed_bar_memo::LandedBar>> {
        // Taken before any scoring context (and so before the rules engine) is
        // read: a swap that lands after this point refuses what we fill.
        let ticket = self.runtime.acquisition.landed_bar_memo.ticket();
        self.landed_bars_for_scopes_with_memo(scopes, ticket).await
    }

    async fn landed_bars_for_scopes_with_memo(
        &self,
        scopes: &[LandedBarScope],
        memo_ticket: Option<crate::quality::landed_bar_memo::LandedBarMemoTicket>,
    ) -> Vec<Option<crate::quality::landed_bar_memo::LandedBar>> {
        let bars = vec![None; scopes.len()];
        if scopes.is_empty() {
            return bars;
        }

        let mut title_ids: Vec<String> =
            scopes.iter().map(|scope| scope.title_id.clone()).collect();
        title_ids.sort();
        title_ids.dedup();

        let rows = match self
            .services
            .library
            .media_files
            .list_media_files_for_titles(&title_ids)
            .await
        {
            Ok(rows) => rows,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "failed to resolve landed bars for acquisition scopes"
                );
                return bars;
            }
        };
        if rows.is_empty() {
            return bars;
        }

        // **One entry per file, carrying its whole episode span.** The listing
        // joins the file-episode table, so a two-episode file arrives as two
        // rows with a scalar `episode_id` each. Scoring those rows independently
        // measured a 48-minute file against one 24-minute episode — twice the
        // expected size, a `size_massive` band, and a displayed `currentScore`
        // that was not the number the gate compares against (D10 says it is the
        // re-derived bar, and `admission_subject_for_scope` re-derives it over
        // the file's full span).
        // A file awaiting review counts, as it does for the grab gate.
        let files = LandedBarFile::group(rows);

        // One catalog read per title, shared by the runtime basis and by
        // collection membership. Resolving members with
        // `list_episodes_for_collection` per collection made a 50-row page
        // across 50 seasons 50 extra round-trips for a display number.
        // One batched read for every title on the page: per-title reads made
        // the background cutoff pass one round-trip per title per cycle.
        let mut episodes_by_title: HashMap<&str, Vec<scryer_domain::Episode>> = HashMap::new();
        let mut needs_episodes: Vec<&str> = scopes
            .iter()
            .filter(|scope| {
                LandedBarScope::non_empty(&scope.episode_id).is_some()
                    || LandedBarScope::non_empty(&scope.collection_id).is_some()
            })
            .map(|scope| scope.title_id.as_str())
            .collect();
        needs_episodes.sort_unstable();
        needs_episodes.dedup();
        if !needs_episodes.is_empty() {
            let ids: Vec<String> = needs_episodes.iter().map(|id| (*id).to_owned()).collect();
            let episodes = self
                .services
                .catalog
                .shows
                .list_episodes_for_titles(&ids)
                .await
                .unwrap_or_default();
            for title_id in &needs_episodes {
                episodes_by_title.insert(title_id, Vec::new());
            }
            for episode in episodes {
                if let Some(bucket) = episodes_by_title.get_mut(episode.title_id.as_str()) {
                    bucket.push(episode);
                }
            }
        }
        // Each collection's members, in catalog order, indexed once for the
        // page rather than filtered out of the title's episodes per lookup.
        let mut members_by_collection: MembersByCollection<'_> = HashMap::new();
        for (title_id, episodes) in &episodes_by_title {
            for episode in episodes {
                if let Some(collection_id) = episode.collection_id.as_deref() {
                    members_by_collection
                        .entry(title_id)
                        .or_default()
                        .entry(collection_id)
                        .or_default()
                        .push(episode.id.as_str());
                }
            }
        }
        // Each title's files, in listing order.
        let mut files_by_title: HashMap<&str, Vec<usize>> = HashMap::new();
        for (index, file) in files.iter().enumerate() {
            files_by_title
                .entry(file.file.title_id.as_str())
                .or_default()
                .push(index);
        }
        let title_files = |title_id: &str| indices_of(&files_by_title, title_id);

        // Match scopes to files *before* scoring anything: only files that
        // occupy one of the scopes on this page are worth a scoring pass.
        let matches_by_scope: Vec<Vec<usize>> = scopes
            .iter()
            .map(|scope| {
                title_files(&scope.title_id)
                    .iter()
                    .copied()
                    .filter(|index| {
                        scope.matches(&files[*index], |collection_id| {
                            members_of(&members_by_collection, &scope.title_id, collection_id)
                        })
                    })
                    .collect()
            })
            .collect();
        let scored_indices: HashSet<usize> = matches_by_scope.iter().flatten().copied().collect();
        if scored_indices.is_empty() {
            return bars;
        }

        let titles = self
            .services
            .catalog
            .titles
            .get_by_ids(&title_ids)
            .await
            .unwrap_or_default();

        // An added quality profile's scopes are scored with that profile. The
        // titles' quality profiles and the catalog are read once for the page,
        // and only when such a scope has a file to score.
        let mut added_titles: Vec<String> = scopes
            .iter()
            .zip(&matches_by_scope)
            .filter(|(scope, matches)| !scope.profile_slot.is_main() && !matches.is_empty())
            .map(|(scope, _)| scope.title_id.clone())
            .collect();
        added_titles.sort();
        added_titles.dedup();
        let added_profiles = if added_titles.is_empty() {
            None
        } else {
            self.read_added_profiles_for_landed_bars(&added_titles)
                .await
        };

        let page = LandedBarPage {
            scopes,
            files: &files,
            matches_by_scope: &matches_by_scope,
            episodes_by_title: &episodes_by_title,
            members_by_collection: &members_by_collection,
            memo_ticket,
        };
        let mut tally = LandedBarTally {
            bars,
            // One bar per scored file and episode span, reused by every scope
            // that file occupies.
            bars_by_scope: HashMap::new(),
            // Titles on a page share a handful of libraries.
            library_names: HashMap::new(),
        };
        // Each title's scopes, in page order.
        let mut scopes_by_title: HashMap<&str, Vec<usize>> = HashMap::new();
        for (scope_index, scope) in scopes.iter().enumerate() {
            scopes_by_title
                .entry(scope.title_id.as_str())
                .or_default()
                .push(scope_index);
        }
        for title in &titles {
            if !title_files(&title.id)
                .iter()
                .any(|index| scored_indices.contains(index))
            {
                continue;
            }
            let title_scopes = scopes_by_title
                .get(title.id.as_str())
                .map_or(&[][..], Vec::as_slice);
            // Each quality profile's scopes are scored with that profile, in
            // page order. A title with only main scopes is one group.
            let mut profile_slots: Vec<&scryer_domain::ProfileSlot> = Vec::new();
            for &scope_index in title_scopes {
                let profile_slot = &scopes[scope_index].profile_slot;
                if !profile_slots.contains(&profile_slot) {
                    profile_slots.push(profile_slot);
                }
            }
            for profile_slot in profile_slots {
                let slot_scopes: Vec<usize> = title_scopes
                    .iter()
                    .copied()
                    .filter(|&scope_index| &scopes[scope_index].profile_slot == profile_slot)
                    .collect();
                if slot_scopes
                    .iter()
                    .all(|&scope_index| matches_by_scope[scope_index].is_empty())
                {
                    continue;
                }
                let profile = if profile_slot.is_main() {
                    self.resolve_quality_profile_for_title_in_slot(title, None, profile_slot)
                        .await
                } else {
                    let Some((slots_by_title, catalog)) = added_profiles.as_ref() else {
                        continue;
                    };
                    crate::acquisition_decision_helpers::added_quality_profile_in_catalog(
                        slots_by_title.get(&title.id).map_or(&[][..], Vec::as_slice),
                        profile_slot,
                        catalog,
                    )
                };
                let profile = match profile {
                    Ok(profile) => profile,
                    Err(error) => {
                        tracing::warn!(
                            error = %error,
                            title_id = %title.id,
                            profile_slot = %profile_slot.as_str(),
                            "failed to resolve quality profile for the landed bar; leaving it unset"
                        );
                        continue;
                    }
                };
                self.score_landed_bars_for_profile(
                    &page,
                    title,
                    &profile,
                    profile_slot,
                    &slot_scopes,
                    &mut tally,
                )
                .await;
            }
        }
        tally.bars
    }

    /// Each title's quality profiles and the quality profile catalog, read
    /// once for a page of landed bars. `None` when either read fails: the
    /// added quality profiles' bars are then left unset.
    async fn read_added_profiles_for_landed_bars(
        &self,
        title_ids: &[String],
    ) -> Option<(
        HashMap<String, Vec<scryer_domain::EffectiveProfileSlot>>,
        Vec<QualityProfile>,
    )> {
        let read = async {
            let slots = self
                .services
                .library
                .quality_profile_slots
                .effective_profile_slots_for_titles(title_ids)
                .await?;
            let catalog = self.load_quality_profiles().await?;
            AppResult::Ok((slots, catalog))
        };
        match read.await {
            Ok(read) => Some(read),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "failed to read added quality profiles for the landed bars; leaving them unset"
                );
                None
            }
        }
    }

    /// Score the landed bars of one quality profile's scopes of `title` with
    /// that profile, into `tally`.
    async fn score_landed_bars_for_profile(
        &self,
        page: &LandedBarPage<'_>,
        title: &scryer_domain::Title,
        profile: &QualityProfile,
        profile_slot: &scryer_domain::ProfileSlot,
        slot_scopes: &[usize],
        tally: &mut LandedBarTally,
    ) {
        // Tagged with its key so rules see which quality profile they judge
        // for, and an added profile's bars never share main's memo entries.
        let context = self
            .resolve_canonical_scoring_context_with_library_names(
                title,
                profile,
                &mut tally.library_names,
            )
            .await
            .for_profile_slot(profile_slot.clone());
        let memo_base = page.memo_ticket.map(|_| {
            let mut hasher = blake3::Hasher::new();
            context.hash_memo_inputs(&mut hasher);
            hasher
        });
        let title_episodes = page
            .episodes_by_title
            .get(title.id.as_str())
            .map_or(&[][..], Vec::as_slice);
        for &scope_index in slot_scopes {
            let scope = &page.scopes[scope_index];
            for &index in &page.matches_by_scope[scope_index] {
                let file = &page.files[index];
                let mut episode_ids = Vec::new();
                if file.file.analysis_details.disc.is_some() {
                    if let Some(id) = LandedBarScope::non_empty(&scope.episode_id) {
                        episode_ids.push(id.to_owned());
                    } else if let Some(id) = LandedBarScope::non_empty(&scope.collection_id)
                        && LandedBarScope::non_empty(&scope.series_movie_link_id).is_none()
                    {
                        episode_ids.extend(
                            members_of(page.members_by_collection, &scope.title_id, id)
                                .iter()
                                .copied()
                                .filter(|id| file.is_primary_for(id))
                                .map(str::to_owned),
                        );
                    }
                    episode_ids.sort();
                    episode_ids.dedup();
                }
                let landed = *tally
                    .bars_by_scope
                    .entry((index, episode_ids.clone()))
                    .or_insert_with(|| {
                        // Ordinary multi-episode files retain their whole-span
                        // runtime basis. Disc title facts are scoped separately.
                        let basis = crate::acquisition_coverage::episode_span_size_basis(
                            title_episodes,
                            &file.episode_ids,
                            title.runtime_minutes,
                        );
                        // The key covers exactly the arguments the derivation
                        // below reads; the context's share was hashed once for
                        // the title.
                        let memo =
                            page.memo_ticket
                                .zip(memo_base.as_ref())
                                .map(|(ticket, base)| {
                                    use crate::quality::landed_bar_memo::{finish_key, hash_debug};
                                    let mut hasher = base.clone();
                                    hash_debug(&mut hasher, &file.file);
                                    hash_debug(&mut hasher, &basis);
                                    hash_debug(&mut hasher, &episode_ids);
                                    (ticket, finish_key(&hasher))
                                });
                        let memo_store = &self.runtime.acquisition.landed_bar_memo;
                        if let Some(bar) =
                            memo.and_then(|(ticket, key)| memo_store.get(ticket, &key))
                        {
                            return bar;
                        }
                        let facts = self.incumbent_bar_for_episodes(
                            &file.file,
                            &context,
                            basis,
                            &episode_ids,
                        );
                        let bar = crate::quality::landed_bar_memo::LandedBar {
                            score: facts.score,
                            tier_index: facts.tier_index,
                            language: facts.language,
                        };
                        if let Some((ticket, key)) = memo {
                            memo_store.fill(ticket, key, bar);
                        }
                        bar
                    });
                tally.bars[scope_index] = Some(tally.bars[scope_index].map_or(landed, |current| {
                    current.with_file(landed, &context.profile().criteria.decision_pipeline)
                }));
            }
        }
    }

    /// [`Self::landed_bars_for_scopes`] over persisted state rows — the
    /// `Title.wantedItems` relation. The Wanted page decorates its *views*
    /// instead, because half of them have no row.
    pub(crate) async fn decorate_landed_bars(&self, items: &mut [&mut AcquisitionScopeState]) {
        if items.is_empty() {
            return;
        }
        let scopes: Vec<LandedBarScope> = items
            .iter()
            .map(|item| LandedBarScope {
                title_id: item.title_id.clone(),
                episode_id: item.episode_id.clone(),
                collection_id: item.collection_id.clone(),
                series_movie_link_id: item.series_movie_link_id.clone(),
                profile_slot: item.profile_slot.clone(),
            })
            .collect();
        let bars = self.landed_bars_for_scopes(&scopes).await;
        for (item, bar) in items.iter_mut().zip(bars) {
            item.landed_bar = bar;
        }
    }
}

/// Each title's collections' members, in catalog order, for one page of
/// landed bars.
type MembersByCollection<'m> = HashMap<&'m str, HashMap<&'m str, Vec<&'m str>>>;

fn members_of<'m>(
    index: &'m MembersByCollection<'m>,
    title_id: &str,
    collection_id: &str,
) -> &'m [&'m str] {
    index
        .get(title_id)
        .and_then(|collections| collections.get(collection_id))
        .map_or(&[], Vec::as_slice)
}

fn indices_of<'m>(index: &'m HashMap<&str, Vec<usize>>, title_id: &str) -> &'m [usize] {
    index.get(title_id).map_or(&[], Vec::as_slice)
}

/// What one page of landed bars is scored from.
struct LandedBarPage<'p> {
    scopes: &'p [LandedBarScope],
    files: &'p [LandedBarFile],
    /// The files occupying each scope, by index into `files`.
    matches_by_scope: &'p [Vec<usize>],
    episodes_by_title: &'p HashMap<&'p str, Vec<scryer_domain::Episode>>,
    members_by_collection: &'p MembersByCollection<'p>,
    memo_ticket: Option<crate::quality::landed_bar_memo::LandedBarMemoTicket>,
}

/// The bars of one page as they are scored.
struct LandedBarTally {
    bars: Vec<Option<crate::quality::landed_bar_memo::LandedBar>>,
    bars_by_scope: HashMap<(usize, Vec<String>), crate::quality::landed_bar_memo::LandedBar>,
    library_names: HashMap<String, Option<String>>,
}

/// One scope's identity for landed-bar resolution.
///
/// Both listing paths produce it: a persisted `AcquisitionScopeState` row, and a
/// `WantedScopeView` derived from the projection that may have no row at all.
/// The precedence mirrors [`crate::AcquisitionScopeState::submission_scope`]
/// exactly, so the display number and the gate agree about what a scope covers.
#[derive(Clone, Debug)]
pub(crate) struct LandedBarScope {
    pub title_id: String,
    pub episode_id: Option<String>,
    pub collection_id: Option<String>,
    pub series_movie_link_id: Option<String>,
    /// The quality profile whose files occupy the scope. Files under another
    /// quality profile of the title never set its bar.
    pub profile_slot: scryer_domain::ProfileSlot,
}

impl LandedBarScope {
    /// The precedence every scope test shares: a present-but-blank id is no id.
    /// The collection pre-resolution used to test `is_none()` instead, so a row
    /// carrying `Some("")` skipped it and then reported no bar at all.
    fn non_empty(value: &Option<String>) -> Option<&str> {
        value
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
    }

    /// Does `file` occupy this scope? `collection_members` resolves a
    /// collection id to its episode ids.
    /// Only a **primary** occupant sets a bar, and primary is per episode: a
    /// file that is primary for E02 and additional for E03 answers `true` for
    /// the first scope and `false` for the second.
    fn matches<'a>(
        &self,
        file: &LandedBarFile,
        collection_members: impl Fn(&str) -> &'a [&'a str],
    ) -> bool {
        if file.file.profile_slot != self.profile_slot {
            return false;
        }
        if let Some(episode_id) = Self::non_empty(&self.episode_id) {
            return file.is_primary_for(episode_id);
        }
        if let Some(link_id) = Self::non_empty(&self.series_movie_link_id) {
            return file.is_primary_without_episodes()
                && file
                    .file
                    .series_movie_link_ids
                    .iter()
                    .any(|candidate| candidate == link_id);
        }
        if let Some(collection_id) = Self::non_empty(&self.collection_id) {
            return collection_members(collection_id)
                .iter()
                .any(|member| file.is_primary_for(member));
        }
        file.is_primary_without_episodes()
            && file.episode_ids.is_empty()
            && file.file.series_movie_link_ids.is_empty()
    }
}

/// One media file with its whole episode span, rebuilt from the joined listing.
///
/// `list_media_files_for_titles` emits one row per file-episode link, so the
/// scalar `episode_id` on a row is *a* member of the file's span, never the
/// span. Everything that asks "how long is this file" or "does it cover that
/// episode" needs the span, and answering either from a single row is what made
/// the Wanted page's `currentScore` disagree with the gate's bar for every
/// multi-episode file.
///
/// The role is **per episode**, not per file: the listing selects
/// `COALESCE(fem.role, mf.role)`, so a file can be primary for one episode it
/// covers and additional for another. Reading the role off whichever row
/// happened to come back first made a scope's bar depend on row order.
#[derive(Clone, Debug)]
pub(crate) struct LandedBarFile {
    pub file: crate::TitleMediaFile,
    /// Every episode the file covers, whatever role it holds there.
    pub episode_ids: Vec<String>,
    /// The subset it is the **primary** occupant of. Only these decide a bar.
    primary_episode_ids: Vec<String>,
    /// For a file with no episode rows at all (a movie, a series-movie link),
    /// where the row's role is the file's own.
    role_is_primary: bool,
}

impl LandedBarFile {
    fn group(rows: Vec<crate::TitleMediaFile>) -> Vec<Self> {
        let mut by_file: HashMap<String, usize> = HashMap::new();
        let mut files: Vec<Self> = Vec::new();
        for row in rows {
            let episode_id = row.episode_id.clone();
            let is_primary = row.role.is_primary();
            let index = *by_file.entry(row.id.clone()).or_insert_with(|| {
                files.push(Self {
                    file: row,
                    episode_ids: Vec::new(),
                    primary_episode_ids: Vec::new(),
                    role_is_primary: false,
                });
                files.len() - 1
            });
            files[index].role_is_primary |= is_primary;
            if let Some(episode_id) = episode_id {
                if !files[index].episode_ids.contains(&episode_id) {
                    files[index].episode_ids.push(episode_id.clone());
                }
                if is_primary && !files[index].primary_episode_ids.contains(&episode_id) {
                    files[index].primary_episode_ids.push(episode_id);
                }
            }
        }
        files
    }

    /// Is this file the primary occupant of `episode_id`?
    fn is_primary_for(&self, episode_id: &str) -> bool {
        self.primary_episode_ids
            .iter()
            .any(|candidate| candidate == episode_id)
    }

    /// Is this file the primary occupant of a scope that has no episodes?
    fn is_primary_without_episodes(&self) -> bool {
        self.role_is_primary
    }
}

impl AppUseCase {
    async fn list_wanted_items_for_libraries(
        &self,
        query: AcquisitionScopeStatesQuery,
        library_ids: Vec<String>,
    ) -> AppResult<(Vec<AcquisitionScopeState>, i64)> {
        let AcquisitionScopeStatesQuery {
            statuses,
            media_types,
            title_id,
            library_ids: _,
            title_search,
            latest_decision_codes,
            mismatch_recovery_eligible_only,
            limit,
            offset,
            skip_total,
            explanation,
        } = query;
        let title_search = title_search.and_then(|value| {
            let trimmed = value.trim();
            (!trimmed.is_empty()).then(|| trimmed.to_string())
        });
        if library_ids.is_empty() {
            return Ok((Vec::new(), 0));
        }
        let items = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states(AcquisitionScopeStatesQuery {
                statuses: statuses.clone(),
                media_types: media_types.clone(),
                title_id: title_id.clone(),
                library_ids: library_ids.clone(),
                title_search: title_search.clone(),
                latest_decision_codes: latest_decision_codes.clone(),
                mismatch_recovery_eligible_only,
                limit,
                offset,
                skip_total,
                explanation,
            })
            .await?;
        if skip_total {
            return Ok((items, 0));
        }
        let total = self
            .services
            .workflow
            .acquisition_scope_states
            .count_acquisition_scope_states(AcquisitionScopeStatesQuery {
                statuses,
                media_types,
                title_id,
                library_ids,
                title_search,
                latest_decision_codes,
                mismatch_recovery_eligible_only,
                ..AcquisitionScopeStatesQuery::default()
            })
            .await?;
        Ok((items, total))
    }
}
impl AppUseCase {
    /// Pause acquisition for a scope: user intent persisted on the state row.
    /// A paused scope is excluded from the derived target set until resumed. The
    /// identifier is a state-row id or a convergence scope key; a
    /// scope key with no row yet materializes one so the pause has somewhere to live.
    pub async fn pause_wanted_item(&self, actor: &User, wanted_item_id: &str) -> AppResult<()> {
        let item = self
            .resolve_or_create_wanted_state_row(wanted_item_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::AcquisitionReason::WantedItemNotFound, "wanted item not found".to_string()))?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&item.title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", item.title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        self.services
            .workflow
            .acquisition_scope_states
            .transition_acquisition_scope_to_paused(&AcquisitionScopePauseTransition {
                id: item.id.clone(),
                last_search_at: item.last_search_at.clone(),
                grabbed_release: item.grabbed_release.clone(),
            })
            .await
    }
}
impl AppUseCase {
    /// Resume acquisition for a paused scope: it re-enters the derived target
    /// set. Existing coverage stays valid — the cursor only searches indexers
    /// it has not already searched under the current fingerprint. Accepts a
    /// state-row id or a convergence scope key.
    pub async fn resume_wanted_item(&self, actor: &User, wanted_item_id: &str) -> AppResult<()> {
        let item = self
            .resolve_or_create_wanted_state_row(wanted_item_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::AcquisitionReason::WantedItemNotFound, "wanted item not found".to_string()))?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&item.title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {}", item.title_id)))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        self.services
            .workflow
            .acquisition_scope_states
            .update_acquisition_scope_status(
                &item.id,
                AcquisitionScopeStatus::Wanted.as_str(),
                item.last_search_at.as_deref(),
                item.grabbed_release.as_deref(),
            )
            .await?;
        self.runtime
            .acquisition
            .target_cache
            .mark_title(&item.title_id);
        self.runtime.acquisition.acquisition_wake.notify_one();
        Ok(())
    }
}
impl AppUseCase {
    async fn wanted_item_submission_scope(
        &self,
        item: &AcquisitionScopeState,
    ) -> AppResult<SubmissionScope> {
        let episode = if let Some(episode_id) = item.episode_id.as_deref() {
            self.services
                .catalog
                .shows
                .get_episode_by_id(episode_id)
                .await?
        } else {
            None
        };
        Ok(direct_download_submission_scope_for_wanted_item(
            item,
            episode.as_ref(),
        ))
    }
}
impl AppUseCase {
    /// The title's wanted rows a submission over `scope` for `profile_slot`
    /// covers. Rows of the title's other quality profiles are never covered:
    /// a grab for one profile leaves the others wanted.
    pub(crate) async fn covered_wanted_item_ids_for_submission_scope(
        &self,
        title_id: &str,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
        fallback_wanted_item_id: &str,
    ) -> AppResult<Vec<String>> {
        let title_ids = [title_id.to_string()];
        let items = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids_without_decisions(&title_ids)
            .await?;
        if items.is_empty() {
            return Ok(if fallback_wanted_item_id.is_empty() {
                Vec::new()
            } else {
                vec![fallback_wanted_item_id.to_string()]
            });
        }

        let episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(title_id)
            .await?;
        let fake_submission = DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title_id.to_string(),
            // Scope matching only; this submission is never persisted.
            release_size_bytes: None,
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: String::new(),
            download_client_id: None,
            download_client_type: String::new(),
            download_client_item_id: String::new(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: None,
            info_hash: None,
            request_signature: None,
            scope: scope.clone(),
            release_listing_json: None,
            profile_slot: profile_slot.clone(),
        };

        let mut covered = items
            .iter()
            .filter(|item| {
                let episode_collection_id = item.episode_id.as_ref().and_then(|episode_id| {
                    episodes
                        .iter()
                        .find(|episode| &episode.id == episode_id)
                        .and_then(|episode| episode.collection_id.as_deref())
                });
                item.id == fallback_wanted_item_id
                    || (item.profile_slot == *profile_slot
                        && submission_blocks_wanted_item(
                            &fake_submission,
                            item,
                            episode_collection_id,
                        ))
            })
            .map(|item| item.id.clone())
            .collect::<Vec<_>>();
        covered.sort();
        covered.dedup();
        if covered.is_empty() && !fallback_wanted_item_id.is_empty() {
            covered.push(fallback_wanted_item_id.to_string());
        }
        Ok(covered)
    }
}
impl AppUseCase {
    /// Operator queue replacement: the blocking download is gone, so every
    /// scope it covered re-opens from scratch — score baseline cleared (the
    /// replacement decides on its own merits), all coverage pruned, loop woken.
    ///
    /// Rows `kept` covers stay as they are: a release already queued in the
    /// blocking download's place holds them.
    pub(crate) async fn reset_wanted_items_for_submission_scope(
        &self,
        title_id: &str,
        scope: &SubmissionScope,
        profile_slot: &scryer_domain::ProfileSlot,
        kept: Option<&SubmissionScope>,
    ) -> AppResult<()> {
        let mut wanted_item_ids = self
            .covered_wanted_item_ids_for_submission_scope(title_id, scope, profile_slot, "")
            .await?;
        if let Some(kept) = kept {
            let held = self
                .covered_wanted_item_ids_for_submission_scope(title_id, kept, profile_slot, "")
                .await?;
            wanted_item_ids.retain(|id| !held.contains(id));
        }
        for wanted_item_id in wanted_item_ids {
            if let Some(item) = self
                .services
                .workflow
                .acquisition_scope_states
                .get_acquisition_scope_state_by_id(&wanted_item_id)
                .await?
            {
                self.services
                    .workflow
                    .acquisition_scope_states
                    .update_acquisition_scope_status(
                        &item.id,
                        AcquisitionScopeStatus::Wanted.as_str(),
                        None,
                        None,
                    )
                    .await?;
                self.reopen_wanted_scope_for_acquisition(&item, CoverageReopen::All)
                    .await;
            }
        }
        Ok(())
    }
}
