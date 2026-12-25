use super::*;

pub(super) fn discovery_section_limit(limit: usize) -> usize {
    if limit == 0 { 25 } else { limit.clamp(1, 100) }
}

pub(super) fn top_rated_home_candidate_limit(section_limit: usize) -> usize {
    (section_limit.max(25) * 80).clamp(DISCOVERY_HOME_MIN_CANDIDATES, DISCOVERY_HOME_MAX_CANDIDATES)
}

pub(super) fn personalized_home_candidate_limit(section_limit: usize) -> usize {
    (section_limit.max(25) * 40).clamp(DISCOVERY_HOME_MIN_CANDIDATES, DISCOVERY_HOME_MAX_CANDIDATES)
}

pub(super) fn complete_collection_candidate_limit(section_limit: usize) -> usize {
    (section_limit.max(25) * 8).clamp(
        DISCOVERY_COMPLETE_COLLECTION_MIN_CANDIDATES,
        DISCOVERY_COMPLETE_COLLECTION_MAX_CANDIDATES,
    )
}

pub(super) fn discovery_items_limit(limit: usize) -> usize {
    if limit == 0 { 50 } else { limit.clamp(1, 200) }
}

pub(super) fn sorted_discovery_library_ids(library_ids: &HashSet<String>) -> Vec<String> {
    let mut library_ids = library_ids.iter().cloned().collect::<Vec<_>>();
    library_ids.sort();
    library_ids
}

pub(super) fn section_items_record_to_result(
    record: DiscoverySectionItemsRecord,
) -> Option<DiscoverySectionResult> {
    if record.items.is_empty() {
        return None;
    }
    Some(DiscoverySectionResult {
        section_id: record.section.section_id,
        section_type: record.section.section_type,
        title: record.section.title,
        surface: record.section.surface,
        total_count: record.total_count,
        items: record.items,
        label_key: None,
        seed: None,
    })
}

pub(super) fn home_section_candidates_record_to_result(
    record: DiscoveryHomeSectionCandidatesRecord,
    candidates_by_id: &mut HashMap<String, DiscoveryHomeCandidate>,
) -> Option<DiscoverySectionResult> {
    let items = home_selection_items_from_candidates(record.items, candidates_by_id);
    section_items_record_to_result(DiscoverySectionItemsRecord {
        section: record.section,
        total_count: record.total_count,
        items,
    })
}

pub(super) fn home_selection_items_from_candidates(
    candidates: Vec<DiscoveryHomeCandidate>,
    candidates_by_id: &mut HashMap<String, DiscoveryHomeCandidate>,
) -> Vec<DiscoveryItemRecord> {
    candidates
        .into_iter()
        .map(|candidate| {
            let selection_item = home_candidate_selection_item(&candidate);
            candidates_by_id
                .entry(selection_item.id.clone())
                .or_insert(candidate);
            selection_item
        })
        .collect()
}

pub(super) fn home_candidate_selection_item(
    candidate: &DiscoveryHomeCandidate,
) -> DiscoveryItemRecord {
    let mut item = candidate.item.clone();
    item.matched_subjects = candidate.matched_subjects.clone();
    item.facet_terms = candidate.affinity_terms.clone();
    item
}

pub(super) fn selected_discovery_home_item_ids(result: &DiscoveryHomeResult) -> BTreeSet<String> {
    let mut item_ids = BTreeSet::new();
    for item in result
        .public_sections
        .iter()
        .chain(result.personalized_sections.iter())
        .flat_map(|section| section.items.iter())
        .chain(
            result
                .complete_collection
                .iter()
                .flat_map(|section| section.items.iter()),
        )
        .chain(result.hero_item.iter())
    {
        item_ids.insert(item.id.clone());
    }
    item_ids
}

/// Every matched subject key carried by an item that subject resolution
/// rewrites.
pub(super) fn discovery_home_subject_keys(result: &DiscoveryHomeResult) -> BTreeSet<String> {
    result
        .personalized_sections
        .iter()
        .flat_map(|section| section.items.iter())
        .chain(
            result
                .complete_collection
                .iter()
                .flat_map(|section| section.items.iter()),
        )
        .flat_map(|item| item.matched_subjects.iter())
        .map(|subject| subject.key.clone())
        .collect()
}

pub(super) fn discovery_home_subject_resolution_item_ids(
    result: &DiscoveryHomeResult,
) -> HashSet<String> {
    result
        .personalized_sections
        .iter()
        .flat_map(|section| section.items.iter())
        .chain(
            result
                .complete_collection
                .iter()
                .flat_map(|section| section.items.iter()),
        )
        .map(|item| item.id.clone())
        .collect()
}

pub(super) fn resolve_discovery_home_selected_subjects(
    result: &mut DiscoveryHomeResult,
    submitted_subjects: &[DiscoverySubmittedSubjectRecord],
) -> AppResult<()> {
    let subject_resolution_ids = discovery_home_subject_resolution_item_ids(result);
    if subject_resolution_ids.is_empty() {
        return Ok(());
    }
    let mut items_by_id = HashMap::<String, DiscoveryItemRecord>::new();
    for item in result
        .personalized_sections
        .iter()
        .flat_map(|section| section.items.iter())
        .chain(
            result
                .complete_collection
                .iter()
                .flat_map(|section| section.items.iter()),
        )
    {
        items_by_id
            .entry(item.id.clone())
            .or_insert_with(|| item.clone());
    }
    let mut resolved_items = items_by_id.into_values().collect::<Vec<_>>();
    resolve_discovery_matched_subjects(&mut resolved_items, submitted_subjects)?;
    let resolved_by_id = resolved_items
        .into_iter()
        .map(|item| (item.id.clone(), item))
        .collect::<HashMap<_, _>>();
    replace_discovery_home_result_items(result, &resolved_by_id, &subject_resolution_ids);
    // The resolved copies originate from section items, which on the card-only
    // path lack presentation fields; merge only what subject resolution
    // produced so the hero keeps its dedicated hydration.
    if let Some(hero_item) = &mut result.hero_item
        && let Some(resolved) = resolved_by_id.get(&hero_item.id)
    {
        hero_item.matched_subject_titles = resolved.matched_subject_titles.clone();
        hero_item.matched_subject_count = resolved.matched_subject_count;
    }
    Ok(())
}

pub(super) fn replace_discovery_home_result_items(
    result: &mut DiscoveryHomeResult,
    hydrated_by_id: &HashMap<String, DiscoveryItemRecord>,
    subject_resolution_ids: &HashSet<String>,
) {
    for section in &mut result.public_sections {
        for item in &mut section.items {
            replace_discovery_home_item(item, hydrated_by_id, false);
        }
    }
    for section in &mut result.personalized_sections {
        for item in &mut section.items {
            replace_discovery_home_item(
                item,
                hydrated_by_id,
                subject_resolution_ids.contains(&item.id),
            );
        }
    }
    if let Some(section) = &mut result.complete_collection {
        for item in &mut section.items {
            replace_discovery_home_item(
                item,
                hydrated_by_id,
                subject_resolution_ids.contains(&item.id),
            );
        }
    }
    // The hero is deliberately NOT replaced here: on the card-only path the
    // section copies carry the lean candidate projection (NULL background_url/
    // overview), and a wholesale replace would discard the hero's dedicated
    // presentation hydration. Callers that want the hero swapped do it
    // explicitly (hydrate_discovery_home_result); subject resolution merges
    // only its own outputs into the hero (resolve_discovery_home_selected_subjects).
}

pub(super) fn replace_discovery_home_item(
    item: &mut DiscoveryItemRecord,
    hydrated_by_id: &HashMap<String, DiscoveryItemRecord>,
    use_hydrated_subject_resolution: bool,
) {
    let Some(hydrated) = hydrated_by_id.get(&item.id) else {
        return;
    };
    let mut replacement = hydrated.clone();
    if !use_hydrated_subject_resolution {
        replacement.matched_subject_titles = item.matched_subject_titles.clone();
        replacement.matched_subject_count = item.matched_subject_count;
    }
    *item = replacement;
}

pub(super) fn discovery_home_elapsed_ms(started_at: Instant) -> u128 {
    started_at.elapsed().as_millis()
}

/// Gives each of `items` the matched subjects its copy in the `resolved` pool
/// carries. Top Rated reads its titles without their subjects, and whatever
/// judges one by its evidence needs the ones the viewer may read.
pub(super) fn adopt_resolved_matched_subjects(
    items: &mut [DiscoveryItemRecord],
    resolved: &[DiscoveryItemRecord],
) {
    let resolved_by_id = resolved
        .iter()
        .map(|item| (item.id.as_str(), item))
        .collect::<HashMap<_, _>>();
    for item in items {
        if let Some(resolved) = resolved_by_id.get(item.id.as_str()) {
            item.matched_subjects = resolved.matched_subjects.clone();
            item.matched_subject_titles = resolved.matched_subject_titles.clone();
            item.matched_subject_count = resolved.matched_subject_count;
        }
    }
}

/// Leaves in each section what the viewer may see and does not own, at the
/// depth it was read. The rails are cut to size once each has claimed its
/// titles, in [`fill_discovery_public_rails`].
pub(super) fn visible_unowned_discovery_sections(
    sections: Vec<DiscoverySectionResult>,
    owned_visibility: &CatalogOwnedVisibility,
    visibility: &DiscoveryVisibility,
) -> Vec<DiscoverySectionResult> {
    sections
        .into_iter()
        .filter_map(|mut section| {
            let original_len = section.items.len();
            section.items.retain(|item| {
                visibility.allows_item(item) && !owned_visibility.item_is_owned(item)
            });
            if section.items.is_empty() {
                return None;
            }
            let removed_count = original_len.saturating_sub(section.items.len()) as i64;
            section.total_count = section
                .total_count
                .saturating_sub(removed_count)
                .max(section.items.len() as i64);
            Some(section)
        })
        .collect()
}

#[cfg(test)]
pub(super) fn select_discovery_home_hero(
    public_sections: &[DiscoverySectionResult],
    personalized_sections: &[DiscoverySectionResult],
) -> Option<DiscoveryItemRecord> {
    select_discovery_home_hero_with_candidates(
        public_sections,
        personalized_sections,
        &HashMap::new(),
        usize::MAX,
        None,
    )
}

/// `public_window` is how many leading titles of each public section may be
/// featured: the sections are deeper than the rails they fill.
pub(super) fn select_discovery_home_hero_with_candidates(
    public_sections: &[DiscoverySectionResult],
    personalized_sections: &[DiscoverySectionResult],
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    public_window: usize,
    preference: Option<&DiscoveryHeroPreference<'_>>,
) -> Option<DiscoveryItemRecord> {
    select_personalized_discovery_home_hero(personalized_sections, candidates_by_id, preference)
        .or_else(|| {
            select_public_discovery_home_hero_with_candidates(
                public_sections,
                candidates_by_id,
                public_window,
            )
        })
}

#[cfg(test)]
pub(super) fn top_rated_discovery_home_section(
    top_rated_items: &[DiscoveryItemRecord],
    live_public_sections: &[DiscoverySectionResult],
    include_unresolved: bool,
    limit: usize,
) -> Option<DiscoverySectionResult> {
    top_rated_discovery_home_section_with_candidates(
        top_rated_items,
        live_public_sections,
        &HashMap::new(),
        include_unresolved,
        DiscoveryTopRatedAdmission {
            rating_floor: true,
            now: Utc::now(),
        },
        limit,
    )
}

pub(super) fn top_rated_discovery_home_section_with_candidates(
    top_rated_items: &[DiscoveryItemRecord],
    live_public_sections: &[DiscoverySectionResult],
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    include_unresolved: bool,
    admission: DiscoveryTopRatedAdmission,
    limit: usize,
) -> Option<DiscoverySectionResult> {
    let candidates = ranked_top_rated_discovery_items(
        top_rated_items.iter().chain(
            live_public_sections
                .iter()
                .flat_map(|section| section.items.iter()),
        ),
        candidates_by_id,
        include_unresolved,
        false,
        admission,
    );
    section_result(
        "top_rated".to_string(),
        "TOP_RATED".to_string(),
        "Top Rated".to_string(),
        "mixed".to_string(),
        candidates,
        limit,
    )
}

/// Top-rated order over the `items` that `admission` lets in, distinct by
/// identity. Owned titles take part only when `include_owned` is set. A title
/// found through the library as another version of one it holds takes no part,
/// in any copy.
pub(super) fn ranked_top_rated_discovery_items<'a>(
    items: impl Iterator<Item = &'a DiscoveryItemRecord>,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    include_unresolved: bool,
    include_owned: bool,
    admission: DiscoveryTopRatedAdmission,
) -> Vec<DiscoveryItemRecord> {
    let mut candidates = items
        .filter(|item| {
            (include_owned || !item.owned_in_input)
                && (include_unresolved || item.resolved)
                && admission.admits(item, candidates_by_id)
        })
        .cloned()
        .collect::<Vec<_>>();
    let other_versions = candidates
        .iter()
        .filter(|item| {
            discovery_home_item_is_personalized(item)
                && discovery_item_is_other_version(item, candidates_by_id)
        })
        .map(|item| discovery_item_identity_key(item).to_string())
        .collect::<HashSet<_>>();
    candidates.retain(|item| !other_versions.contains(discovery_item_identity_key(item)));
    candidates.sort_by(|left, right| {
        compare_top_rated_discovery_home_items(left, right, candidates_by_id)
    });
    let mut seen = HashSet::new();
    candidates.retain(|item| seen.insert(discovery_item_identity_key(item).to_string()));
    candidates
}

pub(super) fn discovery_home_item_is_personalized(item: &DiscoveryItemRecord) -> bool {
    match item.source_run_kind.known() {
        Some(DiscoveryItemRunKind::PublicFeed) => false,
        Some(
            DiscoveryItemRunKind::ContextSnapshot
            | DiscoveryItemRunKind::ContextIncremental
            | DiscoveryItemRunKind::TitleMoreLikeThis
            | DiscoveryItemRunKind::Watchlist
            | DiscoveryItemRunKind::GatewayTitle,
        )
        | None => true,
    }
}

/// What the viewer watched, as far as it decides which personalized title the
/// home features.
pub(super) struct DiscoveryHeroPreference<'a> {
    /// The watched titles that name a rail on this home.
    pub(super) shown_seeds: Vec<&'a DiscoveryWatchedSeed>,
    pub(super) viewer: &'a DiscoveryViewerTaste,
    pub(super) evidence_gate: bool,
    pub(super) median_base_rank: Option<f64>,
    pub(super) language_profile: &'a DiscoveryLibraryLanguageProfile,
}

impl DiscoveryHeroPreference<'_> {
    /// The hero is held to the same evidence floor as the rails.
    fn admits(
        &self,
        item: &DiscoveryItemRecord,
        candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    ) -> bool {
        !self.evidence_gate
            || discovery_home_item_passes_evidence_floor(
                item,
                candidates_by_id,
                self.median_base_rank,
                self.language_profile,
            )
    }

    fn matches_shown_seed(&self, item: &DiscoveryItemRecord) -> bool {
        self.shown_seeds.iter().any(|seed| seed.matches(item))
    }

    /// A title related to one of the home's watched rails first, then the
    /// order the rails themselves use.
    fn compare(
        &self,
        left: &DiscoveryItemRecord,
        right: &DiscoveryItemRecord,
        candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    ) -> Ordering {
        self.matches_shown_seed(right)
            .cmp(&self.matches_shown_seed(left))
            .then_with(|| {
                compare_discovery_home_relevance_items(left, right, candidates_by_id, self.viewer)
            })
    }
}

/// `preference` is absent while viewer weighting is switched off.
pub(super) fn select_personalized_discovery_home_hero(
    sections: &[DiscoverySectionResult],
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    preference: Option<&DiscoveryHeroPreference<'_>>,
) -> Option<DiscoveryItemRecord> {
    let mut candidates = sections
        .iter()
        .flat_map(|section| section.items.iter())
        .filter(|item| discovery_home_item_is_personalized(item))
        .filter(|item| !item.owned_in_input)
        .filter(|item| discovery_home_item_has_hero_backdrop(item, candidates_by_id))
        .filter(|item| {
            preference.is_none_or(|preference| preference.admits(item, candidates_by_id))
        })
        .cloned()
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| match preference {
        Some(preference) => preference.compare(left, right, candidates_by_id),
        None => compare_personalized_discovery_home_hero_items(left, right, candidates_by_id),
    });
    candidates.into_iter().next()
}

#[cfg(test)]
pub(super) fn select_public_discovery_home_hero(
    sections: &[DiscoverySectionResult],
) -> Option<DiscoveryItemRecord> {
    select_public_discovery_home_hero_with_candidates(sections, &HashMap::new(), usize::MAX)
}

pub(super) fn select_public_discovery_home_hero_with_candidates(
    sections: &[DiscoverySectionResult],
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    window: usize,
) -> Option<DiscoveryItemRecord> {
    let mut candidates = sections
        .iter()
        .flat_map(|section| section.items.iter().take(window))
        .filter(|item| discovery_home_item_has_hero_backdrop(item, candidates_by_id))
        .cloned()
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| {
        compare_public_discovery_home_hero_items(left, right, candidates_by_id)
    });
    candidates.into_iter().next()
}

pub(super) fn compare_personalized_discovery_home_hero_items(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Ordering {
    discovery_home_item_has_hero_backdrop(right, candidates_by_id)
        .cmp(&discovery_home_item_has_hero_backdrop(
            left,
            candidates_by_id,
        ))
        .then_with(|| right.matched_subject_count.cmp(&left.matched_subject_count))
        .then_with(|| compare_optional_f64_desc(left.rank_score, right.rank_score))
        .then_with(|| compare_discovery_item_rating_desc(left, right))
        .then_with(|| {
            right
                .source_count
                .unwrap_or_default()
                .cmp(&left.source_count.unwrap_or_default())
        })
        .then_with(|| left.target_key.cmp(&right.target_key))
}

pub(super) fn compare_public_discovery_home_hero_items(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Ordering {
    discovery_home_item_has_hero_backdrop(right, candidates_by_id)
        .cmp(&discovery_home_item_has_hero_backdrop(
            left,
            candidates_by_id,
        ))
        .then_with(|| compare_optional_f64_desc(left.rank_score, right.rank_score))
        .then_with(|| {
            discovery_home_item_has_credible_rating_evidence(right, candidates_by_id).cmp(
                &discovery_home_item_has_credible_rating_evidence(left, candidates_by_id),
            )
        })
        .then_with(|| compare_discovery_item_rating_desc(left, right))
        .then_with(|| {
            right
                .source_count
                .unwrap_or_default()
                .cmp(&left.source_count.unwrap_or_default())
        })
        .then_with(|| left.target_key.cmp(&right.target_key))
}

pub(super) fn discovery_item_has_hero_backdrop(item: &DiscoveryItemRecord) -> bool {
    item.background_url
        .as_deref()
        .is_some_and(|url| !url.trim().is_empty())
}

pub(super) fn discovery_home_item_has_hero_backdrop(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    candidates_by_id
        .get(&item.id)
        .map(|candidate| candidate.has_hero_backdrop)
        .unwrap_or_else(|| discovery_item_has_hero_backdrop(item))
}

pub(super) fn compare_discovery_item_rating_desc(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
) -> Ordering {
    discovery_item_comparable_rating(right).total_cmp(&discovery_item_comparable_rating(left))
}

/// Collapse a raw rating-source string to a provider identity so aliases and
/// per-provider sub-metrics ("mal" vs "MyAnimeList.net", RT critic vs audience)
/// cannot inflate the distinct-provider count. Mirrors the web app's
/// `normalizedRatingSource` alias handling in `lib/utils/title-ratings.ts`.
pub(super) fn canonical_rating_source_identity(source: &str) -> String {
    let normalized: String = source
        .trim()
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .collect::<String>()
        .to_ascii_lowercase();
    match normalized.as_str() {
        "rottentomatoes" | "audience" | "popcorn" | "popcornmeter" => "tomatoes".to_string(),
        "mcuser" | "metacriticuser" => "metacritic".to_string(),
        "themoviedb" => "tmdb".to_string(),
        "thetvdb" => "tvdb".to_string(),
        "myanimelist" | "myanimelistnet" => "mal".to_string(),
        _ => normalized,
    }
}

/// Number of distinct rating providers backing an item's rating, drawn from the
/// persisted rating-source list and the per-source external ratings. Both are
/// hydrated onto the item from `discovery_title_metadata_rating_summaries` /
/// `_rating_sources` / `_external_ratings`, so no schema change is needed to
/// reach this signal.
pub(super) fn discovery_item_distinct_rating_source_count(item: &DiscoveryItemRecord) -> usize {
    let mut seen = HashSet::new();
    for source in item
        .rating_sources
        .iter()
        .chain(item.external_ratings.iter().map(|rating| &rating.source))
    {
        let identity = canonical_rating_source_identity(source);
        if !identity.is_empty() {
            seen.insert(identity);
        }
    }
    seen.len()
}

/// Credible rating evidence means the item actually carries a rating signal AND
/// that signal is corroborated: either multiple distinct providers agree it is
/// rated, or a single provider's score is backed by a meaningful vote count.
/// A bare list of source names with no score, or a lone low-vote score, is not
/// credible.
pub(super) fn discovery_item_has_credible_rating_evidence(item: &DiscoveryItemRecord) -> bool {
    let has_rating_signal = discovery_item_comparable_rating(item) > 0.0
        || discovery_item_best_external_rating_score(item).is_some();
    if !has_rating_signal {
        return false;
    }
    discovery_item_distinct_rating_source_count(item) >= DISCOVERY_MIN_CREDIBLE_RATING_SOURCE_COUNT
        || discovery_item_external_rating_vote_count(item) >= DISCOVERY_CREDIBLE_RATING_MIN_VOTES
}

/// The rating-evidence half of every home comparator: credible first, then a
/// present external score, then the score, then votes, then the item's own
/// rating. Factored out so the top-rated rail and the personalized relevance
/// order break ties on rating in exactly the same way.
pub(super) fn compare_discovery_home_rating_evidence(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Ordering {
    let left_external_rating =
        discovery_home_item_best_external_rating_score(left, candidates_by_id);
    let right_external_rating =
        discovery_home_item_best_external_rating_score(right, candidates_by_id);
    discovery_home_item_has_credible_rating_evidence(right, candidates_by_id)
        .cmp(&discovery_home_item_has_credible_rating_evidence(
            left,
            candidates_by_id,
        ))
        .then_with(|| {
            right_external_rating
                .is_some()
                .cmp(&left_external_rating.is_some())
        })
        .then_with(|| compare_optional_f64_desc(left_external_rating, right_external_rating))
        .then_with(|| {
            discovery_home_item_external_rating_vote_count(right, candidates_by_id).cmp(
                &discovery_home_item_external_rating_vote_count(left, candidates_by_id),
            )
        })
        .then_with(|| compare_discovery_item_rating_desc(left, right))
}

pub(super) fn compare_top_rated_discovery_home_items(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Ordering {
    compare_discovery_home_rating_evidence(left, right, candidates_by_id)
        .then_with(|| compare_optional_f64_desc(left.rank_score, right.rank_score))
        .then_with(|| {
            right
                .source_count
                .unwrap_or_default()
                .cmp(&left.source_count.unwrap_or_default())
        })
        .then_with(|| discovery_item_identity_key(left).cmp(discovery_item_identity_key(right)))
}

pub(super) fn discovery_home_item_has_credible_rating_evidence(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> bool {
    let Some(candidate) = candidates_by_id.get(&item.id) else {
        return discovery_item_has_credible_rating_evidence(item);
    };
    let has_rating_signal =
        discovery_item_comparable_rating(item) > 0.0 || candidate.best_external_rating.is_some();
    has_rating_signal
        && (candidate.rating_source_count as usize >= DISCOVERY_MIN_CREDIBLE_RATING_SOURCE_COUNT
            || candidate.best_external_rating_votes >= DISCOVERY_CREDIBLE_RATING_MIN_VOTES)
}

pub(super) fn discovery_home_item_best_external_rating_score(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> Option<f64> {
    candidates_by_id
        .get(&item.id)
        .and_then(|candidate| candidate.best_external_rating)
        .or_else(|| discovery_item_best_external_rating_score(item))
}

pub(super) fn discovery_home_item_external_rating_vote_count(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
) -> i32 {
    candidates_by_id
        .get(&item.id)
        .map(|candidate| candidate.best_external_rating_votes)
        .unwrap_or_else(|| discovery_item_external_rating_vote_count(item))
}

pub(super) fn discovery_item_best_external_rating_score(item: &DiscoveryItemRecord) -> Option<f64> {
    item.external_ratings
        .iter()
        .filter_map(|rating| {
            let normalized = rating.normalized;
            normalized.is_finite().then_some(if normalized <= 1.0 {
                normalized * 10.0
            } else {
                normalized
            })
        })
        .filter(|rating| *rating > 0.0)
        .max_by(f64::total_cmp)
}

pub(super) fn discovery_item_external_rating_vote_count(item: &DiscoveryItemRecord) -> i32 {
    item.external_ratings
        .iter()
        .filter_map(|rating| rating.votes)
        .max()
        .unwrap_or_default()
}

// Missing and non-finite values both collapse to 0.0 so the comparator stays a
// total order (a NaN score must never make sort_by panic or misorder).
pub(super) fn comparable_finite_f64(value: Option<f64>) -> f64 {
    value
        .filter(|candidate| candidate.is_finite())
        .unwrap_or_default()
}

pub(super) fn compare_optional_f64_desc(left: Option<f64>, right: Option<f64>) -> Ordering {
    comparable_finite_f64(right).total_cmp(&comparable_finite_f64(left))
}

#[cfg(test)]
pub(super) fn personalized_section_results(
    items: &[DiscoveryItemRecord],
    library_profile: &DiscoveryLibraryAffinityProfile,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    claimed_item_keys: &HashSet<String>,
    settings: DiscoveryRailCompositionSettings,
    include_unresolved: bool,
    limit: usize,
) -> Vec<DiscoverySectionResult> {
    let visible_items = discovery_home_visible_items(items, include_unresolved);
    let viewer = DiscoveryViewerTaste::default();
    let context = DiscoveryRailContext::new(
        candidates_by_id,
        settings,
        library_profile,
        &visible_items,
        limit,
        &viewer,
    );
    personalized_section_results_in_context(
        visible_items,
        &[],
        library_profile,
        &context,
        claimed_item_keys,
    )
}

pub(super) fn discovery_home_visible_items(
    items: &[DiscoveryItemRecord],
    include_unresolved: bool,
) -> Vec<DiscoveryItemRecord> {
    items
        .iter()
        .filter(|item| home_item_visible(item, include_unresolved))
        .cloned()
        .collect()
}

/// Composes the personalized shelf over an already visibility-filtered pool.
///
/// `claimed_item_keys` are titles another rail has already claimed before the
/// shelf composes; no personalized rail repeats them.
pub(super) fn personalized_section_results_in_context(
    visible_items: Vec<DiscoveryItemRecord>,
    watched_seeds: &[DiscoveryWatchedSeed],
    library_profile: &DiscoveryLibraryAffinityProfile,
    context: &DiscoveryRailContext<'_>,
    claimed_item_keys: &HashSet<String>,
) -> Vec<DiscoverySectionResult> {
    let mut sections = Vec::new();
    // Titles a more personal section already holds (the viewer's watchlist)
    // count as emitted before the first rail composes, so no reason rail and
    // not FOR_YOU can show them again.
    let mut emitted_item_keys = claimed_item_keys.clone();

    // One title the viewer watched is a more specific reason than any theme,
    // and direct evidence however small the library, so these rails compose
    // first and outside the label budget.
    sections.extend(watched_section_results(
        &visible_items,
        watched_seeds,
        context,
        &mut emitted_item_keys,
    ));

    // A library too small to have said anything gets the one honest rail.
    // Composing a "Because you like crime" out of four titles is the failure
    // this budget exists to prevent, so the ladder widens only as the library
    // earns it.
    let label_budget = discovery_rail_label_budget(library_profile.owned_title_count);

    // Composition order is dedupe priority: `emitted_item_keys` lets an earlier
    // section claim a title outright, so the most specific reason must compose
    // first. Tag/theme rails lead the ladder - a title that earns "Because you
    // like isekai" must not be eaten first by the far broader "Because you like
    // fantasy" genre rail.
    sections.extend(label_affinity_sections(
        &visible_items,
        &library_profile.theme_labels,
        "theme",
        "BECAUSE_YOU_LIKE_TAG",
        "because_you_like_tag",
        label_budget,
        context,
        &mut emitted_item_keys,
    ));
    sections.extend(label_affinity_sections(
        &visible_items,
        &library_profile.genre_labels,
        "genre",
        "BECAUSE_YOU_LIKE_GENRE",
        "because_you_like_genre",
        label_budget,
        context,
        &mut emitted_item_keys,
    ));

    // FOR_YOU is the single generic personalized rail and composes last so it
    // only sweeps up whatever no reason-based rail claimed. Medium is owned by
    // the dashboard's facet chips, so it must never become a rail identity: the
    // MOVIES_FOR_YOU / SERIES_FOR_YOU / ANIME_FOR_YOU variants are retired. So is
    // BECAUSE_YOU_HAVE, which duplicated the title page's More Like This shelf.
    sections.extend(compose_personalized_section(
        DISCOVERY_FOR_YOU_SECTION_ID.to_string(),
        "FOR_YOU".to_string(),
        "For You".to_string(),
        visible_items,
        DiscoveryRail::ForYou,
        context,
        &mut emitted_item_keys,
    ));

    sections
}

/// Everything a rail needs to decide what it may contain, gathered once.
pub(super) struct DiscoveryRailContext<'a> {
    pub(super) candidates_by_id: &'a HashMap<String, DiscoveryHomeCandidate>,
    pub(super) settings: DiscoveryRailCompositionSettings,
    pub(super) medium_mix: DiscoveryLibraryMediumMix,
    /// What the viewer finished lately, which the share caps lean towards.
    pub(super) viewer_mediums: DiscoveryViewerMediumMix,
    pub(super) language_profile: &'a DiscoveryLibraryLanguageProfile,
    pub(super) median_base_rank: Option<f64>,
    pub(super) limit: usize,
    /// What the viewer's own watching adds to the relevance order.
    pub(super) viewer: &'a DiscoveryViewerTaste,
}

impl<'a> DiscoveryRailContext<'a> {
    pub(super) fn new(
        candidates_by_id: &'a HashMap<String, DiscoveryHomeCandidate>,
        settings: DiscoveryRailCompositionSettings,
        library_profile: &'a DiscoveryLibraryAffinityProfile,
        visible_items: &[DiscoveryItemRecord],
        limit: usize,
        viewer: &'a DiscoveryViewerTaste,
    ) -> Self {
        Self {
            candidates_by_id,
            settings,
            medium_mix: library_profile.medium_mix,
            viewer_mediums: DiscoveryViewerMediumMix::default(),
            language_profile: &library_profile.language_profile,
            // The evidence floor's popularity arm is relative to the pool it
            // is filtering, so the median is taken once over everything
            // visible, not per rail: a rail must not lower its own bar by
            // being thin.
            median_base_rank: discovery_pool_median_base_rank(visible_items),
            limit,
            viewer,
        }
    }

    /// Lets the share caps follow `history`, unless weighing what a viewer
    /// watched is switched off.
    pub(super) fn following_history(
        mut self,
        history: &[crate::ports::ViewerTitleHistory],
        library_profile: &DiscoveryLibraryAffinityProfile,
        now: DateTime<Utc>,
    ) -> Self {
        if self.settings.viewer_weighting {
            self.viewer_mediums = DiscoveryViewerMediumMix::from_history(
                history,
                &library_profile.title_mediums,
                now,
            );
        }
        self
    }
}

/// Rollback levers for the rail-quality rules. Each one is a named setting so a
/// bad interaction can be switched off in place rather than waiting for a
/// downgrade; the defaults are the intended behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DiscoveryRailCompositionSettings {
    pub(super) medium_affinity_gate: bool,
    pub(super) genre_rail_corroboration: bool,
    pub(super) evidence_gate: bool,
    pub(super) rail_order: DiscoveryRailOrder,
    pub(super) viewer_weighting: bool,
    pub(super) rating_floor: bool,
}

impl Default for DiscoveryRailCompositionSettings {
    fn default() -> Self {
        Self {
            medium_affinity_gate: true,
            genre_rail_corroboration: true,
            evidence_gate: true,
            rail_order: DiscoveryRailOrder::Relevance,
            viewer_weighting: true,
            rating_floor: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(super) enum DiscoveryRailOrder {
    /// SMG's blended relevance leads, popularity and edge strength only break
    /// ties. This is the order the rails are designed around.
    #[default]
    Relevance,
    /// Pre-154 ordering: strongest single edge score, then title. Kept only as
    /// a rollback lever.
    Legacy,
}

/// Per-rail composition counters. These are the numbers that make a bad
/// rail diagnosable from a log line instead of a database session: how much of
/// what shipped was backed by a real relation edge, how much was carried by
/// ratings alone, what the rail's medium mix came out as, and how many
/// candidates each gate removed on the way.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct DiscoveryRailStats {
    pub(super) emitted: usize,
    pub(super) edge_backed: usize,
    pub(super) evidence_less: usize,
    pub(super) credible_rated: usize,
    pub(super) live_action: usize,
    pub(super) animation: usize,
    pub(super) anime: usize,
    pub(super) medium_gate_dropped: usize,
    pub(super) medium_cap_dropped: usize,
    pub(super) franchise_cap_dropped: usize,
    pub(super) evidence_floor_dropped: usize,
    pub(super) rating_floor_dropped: usize,
    pub(super) other_version_dropped: usize,
}

impl DiscoveryRailStats {
    fn record_emitted(&mut self, item: &DiscoveryItemRecord, context: &DiscoveryRailContext<'_>) {
        self.emitted += 1;
        if discovery_item_has_edge_evidence(item) {
            self.edge_backed += 1;
        } else {
            self.evidence_less += 1;
        }
        if discovery_home_item_has_credible_rating_evidence(item, context.candidates_by_id) {
            self.credible_rated += 1;
        }
        match discovery_item_medium(item) {
            DiscoveryMedium::LiveAction => self.live_action += 1,
            DiscoveryMedium::Animation => self.animation += 1,
            DiscoveryMedium::Anime => self.anime += 1,
        }
    }

    fn credible_rated_fraction(&self) -> f64 {
        if self.emitted == 0 {
            return 0.0;
        }
        self.credible_rated as f64 / self.emitted as f64
    }
}

/// Composes one personalized rail: medium gate, evidence floor, relevance
/// order, per-medium cap with refill, and the never-pad / drop-below-minimum
/// rule.
///
/// A rail is the first window of `context.limit` items; a section page
/// continues past it with `compose_discovery_browse_items`.
pub(super) fn compose_personalized_section(
    section_id: String,
    section_type: String,
    title: String,
    items: Vec<DiscoveryItemRecord>,
    rail: DiscoveryRail<'_>,
    context: &DiscoveryRailContext<'_>,
    emitted_item_keys: &mut HashSet<String>,
) -> Option<DiscoverySectionResult> {
    let mut stats = DiscoveryRailStats::default();
    let eligible =
        eligible_discovery_rail_items(items, context, rail.lead(), emitted_item_keys, &mut stats);

    let total_count = eligible.len() as i64;
    let (first_window, _) = take_discovery_rail_window(
        eligible,
        context,
        rail.medium_policy(),
        DiscoveryFranchiseCap::Always,
        Some(&mut stats),
    );
    let rail_len = first_window.len();
    let mut emitted = Vec::with_capacity(rail_len);
    for (key, item) in first_window {
        stats.record_emitted(&item, context);
        emitted_item_keys.insert(key);
        emitted.push(item);
    }

    log_discovery_rail_stats(rail.log_name(&section_id), &section_type, &stats, context);

    // Never pad. A rail ships with whatever passed, and if that is too little to
    // be a rail it does not ship at all — an eight-item floor, or the caller's
    // own limit when that is smaller.
    if rail_len < DISCOVERY_RAIL_MIN_ITEMS.min(context.limit) {
        for item in &emitted {
            emitted_item_keys.remove(discovery_item_identity_key(item));
        }
        return None;
    }

    Some(DiscoverySectionResult {
        section_id,
        section_type,
        title,
        surface: "personalized".to_string(),
        total_count,
        items: emitted,
        label_key: None,
        seed: None,
    })
}

/// The items a rail may hold, in rail order: unclaimed, distinct, through the
/// medium gate, the evidence floor and the rating floor, and no other version
/// of a library title.
fn eligible_discovery_rail_items(
    items: Vec<DiscoveryItemRecord>,
    context: &DiscoveryRailContext<'_>,
    lead: DiscoveryRailLead<'_>,
    claimed_item_keys: &HashSet<String>,
    stats: &mut DiscoveryRailStats,
) -> Vec<(String, DiscoveryItemRecord)> {
    let mut eligible = Vec::new();
    let mut seen = HashSet::new();
    for item in items {
        let key = discovery_item_identity_key(&item).to_string();
        if claimed_item_keys.contains(&key) || !seen.insert(key.clone()) {
            continue;
        }
        if context.settings.medium_affinity_gate
            && !context.medium_mix.admits(discovery_item_medium(&item))
        {
            stats.medium_gate_dropped += 1;
            continue;
        }
        if context.settings.evidence_gate
            && !discovery_home_item_passes_evidence_floor(
                &item,
                context.candidates_by_id,
                context.median_base_rank,
                context.language_profile,
            )
        {
            stats.evidence_floor_dropped += 1;
            continue;
        }
        if context.settings.rating_floor
            && discovery_item_shown_rating(&item, context.candidates_by_id)
                .is_some_and(|rating| rating < DISCOVERY_RAIL_RATING_FLOOR)
        {
            stats.rating_floor_dropped += 1;
            continue;
        }
        if discovery_item_is_other_version(&item, context.candidates_by_id) {
            stats.other_version_dropped += 1;
            continue;
        }
        eligible.push((key, item));
    }
    sort_personalized_discovery_items(&mut eligible, context);
    match lead {
        DiscoveryRailLead::MostRelevant => eligible,
        DiscoveryRailLead::ClosestToTitle(seed) => seed.closest_first(eligible),
    }
}

/// Every eligible item not in `claimed_item_keys`, in rail windows: the
/// order a rail continues in past its first window. Nothing is claimed and
/// nothing is dropped for being short: this is a browse list, not a rail
/// that has to earn its place.
pub(super) fn compose_discovery_browse_items(
    items: Vec<DiscoveryItemRecord>,
    context: &DiscoveryRailContext<'_>,
    rail: DiscoveryRail<'_>,
    claimed_item_keys: &HashSet<String>,
) -> Vec<DiscoveryItemRecord> {
    let mut stats = DiscoveryRailStats::default();
    let mut pending =
        eligible_discovery_rail_items(items, context, rail.lead(), claimed_item_keys, &mut stats);
    let mut emitted = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let (window, rest) = take_discovery_rail_window(
            pending,
            context,
            rail.medium_policy(),
            DiscoveryFranchiseCap::WhileOthersRemain,
            None,
        );
        if window.is_empty() {
            break;
        }
        emitted.extend(window.into_iter().map(|(_, item)| item));
        pending = rest;
    }
    emitted
}

/// What a rail window does with a third card of one franchise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiscoveryFranchiseCap {
    /// The home's rail: leave it out, even from a rail with room for it.
    Always,
    /// A page that lists everything: put it off while anything else is left.
    WhileOthersRemain,
}

/// One rail window: up to `context.limit` items in order, each medium held to
/// its slot cap where `medium_policy` sets one and each franchise to
/// [`DISCOVERY_RAIL_FRANCHISE_MAX_ITEMS`]. Items the window could not take
/// keep their order and are returned for the next window.
///
/// Refills rather than truncates: a capped item is passed over for the next one
/// the rail may show. Caps that follow the viewer are tighter than the
/// library's, so a rail they leave short is filled up to the library's.
#[allow(clippy::type_complexity)]
fn take_discovery_rail_window(
    eligible: Vec<(String, DiscoveryItemRecord)>,
    context: &DiscoveryRailContext<'_>,
    medium_policy: DiscoveryRailMediumPolicy,
    franchise_cap: DiscoveryFranchiseCap,
    stats: Option<&mut DiscoveryRailStats>,
) -> (
    Vec<(String, DiscoveryItemRecord)>,
    Vec<(String, DiscoveryItemRecord)>,
) {
    let share_capped = match medium_policy {
        DiscoveryRailMediumPolicy::ShareCapped => context.settings.medium_affinity_gate,
        DiscoveryRailMediumPolicy::AdmittedOnly => false,
    };
    let library_caps = share_capped.then(|| context.medium_mix.slot_caps(context.limit));
    let viewer_caps = library_caps.and_then(|_| {
        context
            .viewer_mediums
            .slot_caps(&context.medium_mix, context.limit)
    });
    let (taken, len) = {
        let mut selection = DiscoveryWindowSelection::new(&eligible, context);
        selection.take(viewer_caps.or(library_caps), true);
        if let Some(stats) = stats {
            stats.medium_cap_dropped += selection.passed_over_medium;
            stats.franchise_cap_dropped += selection.passed_over_franchise;
        }
        if viewer_caps.is_some() {
            selection.take(library_caps, true);
        }
        match franchise_cap {
            DiscoveryFranchiseCap::Always => {}
            DiscoveryFranchiseCap::WhileOthersRemain => selection.take(library_caps, false),
        }
        (selection.taken, selection.len)
    };
    let mut window = Vec::with_capacity(len);
    let mut deferred = Vec::with_capacity(eligible.len() - len);
    for (entry, taken) in eligible.into_iter().zip(taken) {
        if taken {
            window.push(entry);
        } else {
            deferred.push(entry);
        }
    }
    (window, deferred)
}

/// Which of a rail's eligible items its window holds so far.
struct DiscoveryWindowSelection<'a> {
    eligible: &'a [(String, DiscoveryItemRecord)],
    context: &'a DiscoveryRailContext<'a>,
    taken: Vec<bool>,
    len: usize,
    taken_per_medium: DiscoveryMediumSlots,
    /// At most the franchises of `context.limit` items.
    taken_per_franchise: HashMap<DiscoveryFranchiseKey<'a>, usize>,
    passed_over_medium: usize,
    passed_over_franchise: usize,
}

impl<'a> DiscoveryWindowSelection<'a> {
    fn new(
        eligible: &'a [(String, DiscoveryItemRecord)],
        context: &'a DiscoveryRailContext<'a>,
    ) -> Self {
        Self {
            eligible,
            context,
            taken: vec![false; eligible.len()],
            len: 0,
            taken_per_medium: DiscoveryMediumSlots::default(),
            taken_per_franchise: HashMap::new(),
            passed_over_medium: 0,
            passed_over_franchise: 0,
        }
    }

    /// Takes the next items `medium_caps` and, if `cap_franchises`, the
    /// franchise cap leave room for, until the window is full.
    fn take(&mut self, medium_caps: Option<DiscoveryMediumSlots>, cap_franchises: bool) {
        for ((_, item), taken) in self.eligible.iter().zip(&mut self.taken) {
            if self.len >= self.context.limit {
                break;
            }
            if *taken {
                continue;
            }
            let medium = discovery_item_medium(item);
            if medium_caps
                .is_some_and(|caps| self.taken_per_medium.count(medium) >= caps.count(medium))
            {
                self.passed_over_medium += 1;
                continue;
            }
            let franchises = discovery_item_franchises(item, self.context.candidates_by_id);
            if cap_franchises
                && franchises.iter().any(|franchise| {
                    self.taken_per_franchise
                        .get(franchise)
                        .is_some_and(|count| *count >= DISCOVERY_RAIL_FRANCHISE_MAX_ITEMS)
                })
            {
                self.passed_over_franchise += 1;
                continue;
            }
            for franchise in franchises {
                *self.taken_per_franchise.entry(franchise).or_default() += 1;
            }
            self.taken_per_medium.add(medium);
            *taken = true;
            self.len += 1;
        }
    }
}

fn sort_personalized_discovery_items(
    items: &mut [(String, DiscoveryItemRecord)],
    context: &DiscoveryRailContext<'_>,
) {
    match context.settings.rail_order {
        DiscoveryRailOrder::Relevance => items.sort_by(|left, right| {
            compare_discovery_home_relevance_items(
                &left.1,
                &right.1,
                context.candidates_by_id,
                context.viewer,
            )
        }),
        DiscoveryRailOrder::Legacy => {
            items.sort_by(|left, right| compare_discovery_items(&left.1, &right.1))
        }
    }
}

/// Relevance order for personalized rails.
///
/// `recommendation_score` is the only field that means "SMG thinks this is
/// relevant to your library", so it leads, scaled by what the viewer watched:
/// scores are fine-grained enough that anything after them almost never
/// decides. `rank_score` is the strength of a single edge, not relevance and
/// not popularity, which is why it sits near the bottom — ordering by it is
/// what put four tag-inflated titles above three well-evidenced ones. Title is the very last tiebreak: a rail that falls into
/// alphabetical order has told the user it has nothing to say.
pub(super) fn compare_discovery_home_relevance_items(
    left: &DiscoveryItemRecord,
    right: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    viewer: &DiscoveryViewerTaste,
) -> Ordering {
    compare_optional_f64_desc(viewer.weighted_score(left), viewer.weighted_score(right))
        .then_with(|| right.matched_subject_count.cmp(&left.matched_subject_count))
        .then_with(|| compare_discovery_home_rating_evidence(left, right, candidates_by_id))
        .then_with(|| compare_optional_f64_desc(left.base_rank, right.base_rank))
        .then_with(|| compare_optional_f64_desc(left.rank_score, right.rank_score))
        .then_with(|| left.sort_index.cmp(&right.sort_index))
        .then_with(|| {
            left.sort_title
                .as_deref()
                .unwrap_or(&left.display_title)
                .cmp(right.sort_title.as_deref().unwrap_or(&right.display_title))
        })
        .then_with(|| left.target_key.cmp(&right.target_key))
}

/// Ladder width for a library of this size: nothing below
/// [`DISCOVERY_RAIL_BUDGET_MIN_OWNED_TITLES`] owned titles (FOR_YOU only), one
/// rail per family until [`DISCOVERY_RAIL_BUDGET_FULL_LADDER_OWNED_TITLES`],
/// then the full ladder.
pub(super) fn discovery_rail_label_budget(owned_title_count: usize) -> usize {
    if owned_title_count < DISCOVERY_RAIL_BUDGET_MIN_OWNED_TITLES {
        0
    } else if owned_title_count < DISCOVERY_RAIL_BUDGET_FULL_LADDER_OWNED_TITLES {
        1
    } else {
        DISCOVERY_RAIL_LADDER_LABELS
    }
}

/// An item reached by a real relation edge: it matched at least one owned
/// subject, and the edge that found it scored above the evidence-less band
/// (SMG's semantic floor near 1.0 and the affiliation-key-only 0).
pub(super) fn discovery_item_has_edge_evidence(item: &DiscoveryItemRecord) -> bool {
    item.matched_subject_count > 0
        && item
            .rank_score
            .is_some_and(|score| score > DISCOVERY_EVIDENCE_LESS_RANK_SCORE_CEILING)
}

/// The item evidence floor. A personalized rail may show an item only when
/// something vouches for it: a real edge, a credible rating, or popularity at
/// or above the pool's median. What it may never show is the evidence-less
/// band — items that arrived with a bare semantic or affiliation-key match, no
/// ratings and no standing, which is precisely the alphabetical tail.
///
/// Rating and popularity vouch only for an item in a language the library
/// holds. An item in a language it holds little or none of needs a real edge.
pub(super) fn discovery_home_item_passes_evidence_floor(
    item: &DiscoveryItemRecord,
    candidates_by_id: &HashMap<String, DiscoveryHomeCandidate>,
    median_base_rank: Option<f64>,
    language_profile: &DiscoveryLibraryLanguageProfile,
) -> bool {
    if discovery_item_has_edge_evidence(item) {
        return true;
    }
    if language_profile.item_is_out_of_profile(item) {
        return false;
    }
    if discovery_home_item_has_credible_rating_evidence(item, candidates_by_id) {
        return true;
    }
    match (median_base_rank, item.base_rank) {
        (Some(median), Some(base_rank)) => base_rank.is_finite() && base_rank >= median,
        _ => false,
    }
}

/// Median `base_rank` over the items that report one. Items without a base rank
/// are not counted as zero: an unknown popularity is not evidence of an
/// unpopular title, and letting it drag the median down would widen the floor
/// instead of holding it.
pub(super) fn discovery_pool_median_base_rank(items: &[DiscoveryItemRecord]) -> Option<f64> {
    let mut ranks = items
        .iter()
        .filter_map(|item| item.base_rank)
        .filter(|rank| rank.is_finite() && *rank > 0.0)
        .collect::<Vec<_>>();
    if ranks.is_empty() {
        return None;
    }
    ranks.sort_by(f64::total_cmp);
    let middle = ranks.len() / 2;
    if ranks.len().is_multiple_of(2) {
        Some((ranks[middle - 1] + ranks[middle]) / 2.0)
    } else {
        Some(ranks[middle])
    }
}

fn log_discovery_rail_stats(
    section_id: &str,
    section_type: &str,
    stats: &DiscoveryRailStats,
    context: &DiscoveryRailContext<'_>,
) {
    debug!(
        section_id,
        section_type,
        emitted = stats.emitted,
        edge_backed = stats.edge_backed,
        evidence_less = stats.evidence_less,
        credible_rated = stats.credible_rated,
        credible_rated_fraction = stats.credible_rated_fraction(),
        rail_live_action = stats.live_action,
        rail_animation = stats.animation,
        rail_anime = stats.anime,
        library_live_action = context.medium_mix.live_action,
        library_animation = context.medium_mix.animation,
        library_anime = context.medium_mix.anime,
        medium_gate_dropped = stats.medium_gate_dropped,
        medium_cap_dropped = stats.medium_cap_dropped,
        franchise_cap_dropped = stats.franchise_cap_dropped,
        evidence_floor_dropped = stats.evidence_floor_dropped,
        rating_floor_dropped = stats.rating_floor_dropped,
        other_version_dropped = stats.other_version_dropped,
        "composed personalized discovery rail"
    );
}

pub(super) fn canonical_affinity_labels_for_profile(
    items: &[DiscoveryItemRecord],
    profile_labels: &[String],
    canonical_kind: &str,
) -> Vec<String> {
    let mut canonical_labels_by_key = HashMap::new();
    for item in items {
        for label in discovery_item_canonical_facet_labels(item, canonical_kind) {
            if canonical_kind == "theme"
                && !discovery_item_matches_affinity_label(item, &label, canonical_kind, true)
            {
                continue;
            }
            let key = normalize_discovery_affinity_key(&label);
            if !key.is_empty() {
                canonical_labels_by_key.entry(key).or_insert(label);
            }
        }
    }

    let mut labels = Vec::new();
    let mut seen = HashSet::new();
    for profile_label in profile_labels {
        let key = normalize_discovery_affinity_key(profile_label);
        if let Some(label) = canonical_labels_by_key.get(&key) {
            push_unique_discovery_label(&mut labels, &mut seen, label.clone());
        }
    }
    labels
}

#[allow(clippy::too_many_arguments)]
pub(super) fn label_affinity_sections(
    items: &[DiscoveryItemRecord],
    labels: &[String],
    canonical_kind: &str,
    section_type: &str,
    section_id_prefix: &str,
    label_budget: usize,
    context: &DiscoveryRailContext<'_>,
    emitted_item_keys: &mut HashSet<String>,
) -> Vec<DiscoverySectionResult> {
    let mut sections = Vec::new();
    // The rejection count only feeds a debug log; skip the per-item scan on
    // every home render unless that log is actually emitted.
    if canonical_kind == "theme" && tracing::enabled!(tracing::Level::DEBUG) {
        let label_keys = labels
            .iter()
            .map(|label| normalize_discovery_affinity_key(label))
            .collect::<Vec<_>>();
        let rejected = items
            .iter()
            .filter(|item| {
                let candidate_keys = discovery_item_canonical_facet_labels(item, "theme")
                    .iter()
                    .map(|candidate| normalize_discovery_affinity_key(candidate))
                    .collect::<HashSet<_>>();
                labels.iter().zip(&label_keys).any(|(label, label_key)| {
                    candidate_keys.contains(label_key)
                        && !discovery_item_matches_affinity_label(item, label, "theme", true)
                })
            })
            .count();
        tracing::debug!(
            reason = "insufficient_theme_evidence",
            rejected,
            "discovery candidate admission"
        );
    }
    let Some(family) = DiscoveryRailLabelFamily::from_canonical_kind(canonical_kind) else {
        return sections;
    };
    // The profile only holds allowlisted labels; this is the floor that keeps
    // any other path from naming a rail after a raw tag. It runs before the
    // budget so a label that can never name a rail never spends a slot.
    for (label, rail_label) in canonical_affinity_labels_for_profile(items, labels, canonical_kind)
        .into_iter()
        .filter_map(|label| discovery_rail_label(family, &label).map(|entry| (label, entry)))
        .take(label_budget)
    {
        let section_items = items
            .iter()
            .filter(|item| {
                item.matched_subject_count > 0
                    && discovery_item_matches_affinity_label(
                        item,
                        &label,
                        canonical_kind,
                        context.settings.genre_rail_corroboration,
                    )
            })
            .cloned()
            .collect::<Vec<_>>();
        let section_id = format!(
            "{}_{}",
            section_id_prefix,
            slugify_discovery_section_part(&label)
        );
        if let Some(mut section) = compose_personalized_section(
            section_id,
            section_type.to_string(),
            rail_label.title.to_string(),
            section_items,
            DiscoveryRail::Label(family),
            context,
            emitted_item_keys,
        ) {
            section.label_key = Some(rail_label.key.to_string());
            sections.push(section);
        }
    }
    sections
}

/// Media kind is the primary anime signal, but `discovery_item_media_kind` falls
/// back to `target_kind` when `content_type` is missing, which reports an anime
/// as a plain `series`. The canonical `anime` genre facet is the second witness
/// that stops such an item leaking into the animation rail, mirroring how the
/// metadata gateway classifies an anime-tagged title.
pub(super) fn discovery_item_is_anime(item: &DiscoveryItemRecord) -> bool {
    discovery_item_media_kind(item) == Some("anime")
        || discovery_item_canonical_facet_labels(item, "genre")
            .iter()
            .any(|label| normalize_discovery_affinity_key(label) == "anime")
}

/// What an owner's library says they like, expressed only in canonical labels.
///
/// This deliberately carries no user tags. User tags are private catalog
/// vocabulary an operator invented for their own workflow ("keep", "needs
/// review"); feeding them into affinity would send them out with every
/// discovery request and would compose rails out of labels that mean nothing to
/// the metadata gateway. Both rail families are therefore sourced from the
/// canonical tags SMG itself assigned.
#[derive(Clone, Debug, Default)]
pub(crate) struct DiscoveryLibraryAffinityProfile {
    pub(super) genre_labels: Vec<String>,
    pub(super) theme_labels: Vec<String>,
    /// Owned titles per medium, from the same classifier the rails gate on.
    /// This is the whole medium law in one field: zero excludes, and the share
    /// caps.
    pub(super) medium_mix: DiscoveryLibraryMediumMix,
    /// The medium of each owned title, so a watched one can be placed without
    /// reading it again. One entry per owned title, shared between the
    /// requests that use a cached profile rather than copied for each.
    pub(super) title_mediums: Arc<HashMap<String, DiscoveryMedium>>,
    /// Owned titles per original language, per movie, series and anime. An
    /// item in a language the library holds little or none of loses the
    /// standing popularity and ratings would otherwise give it.
    pub(super) language_profile: DiscoveryLibraryLanguageProfile,
    /// Owned titles considered when the profile was built. Sets both the label
    /// support floor and the rail budget, so a small library cannot talk as if
    /// it were a large one.
    pub(super) owned_title_count: usize,
}
