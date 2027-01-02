use super::*;

pub(super) fn public_feed_sections(
    result: &DiscoveryDashboardResult,
) -> impl Iterator<Item = &DiscoveryDashboardSection> {
    result
        .sections
        .iter()
        .filter(|section| !discovery_section_is_complete_the_collection(&section.section_type))
}

pub(super) fn discovery_section_is_complete_the_collection(section_type: &str) -> bool {
    section_type
        .trim()
        .eq_ignore_ascii_case("COMPLETE_THE_COLLECTION")
}

pub(super) fn public_feed_section_record(
    run_id: &str,
    index: usize,
    section: &DiscoveryDashboardSection,
    now: DateTime<Utc>,
) -> AppResult<DiscoverySectionRecord> {
    Ok(DiscoverySectionRecord {
        id: format!("{run_id}:section:{index}"),
        run_id: run_id.to_string(),
        section_id: section.section_id.clone(),
        section_type: section.section_type.clone(),
        surface: "public".to_string(),
        title: section.title.clone(),
        sort_index: index as i32,
        created_at: now,
        updated_at: now,
    })
}

/// Appends one snapshot page's facet values, in page order, to `facets`. The
/// page's facet groups are consumed, not copied.
pub(crate) fn append_snapshot_page_facet_records(
    run_id: &str,
    page_facets: Vec<DiscoverySnapshotFacetGroup>,
    facets: &mut Vec<DiscoveryFacetRecord>,
) {
    for group in page_facets {
        for value in group.values {
            facets.push(DiscoveryFacetRecord {
                run_id: run_id.to_string(),
                facet_name: group.name.clone(),
                facet_value: value.value,
                smg_count: Some(i64::from(value.count)),
                local_count: None,
            });
        }
    }
}

/// An unresolved item no discovery run stored, holding only what names the
/// title. `run_kind` stands in for its run and prefixes its id.
pub(super) fn bare_discovery_item_record(
    run_kind: DiscoveryItemRunKind,
    target_key: &str,
    entity: crate::MetadataEntity,
    media_kind: &str,
    display_title: String,
    at: DateTime<Utc>,
) -> DiscoveryItemRecord {
    DiscoveryItemRecord {
        id: format!("{run_kind}:{target_key}"),
        run_id: run_kind.to_string(),
        base_generation_id: None,
        source_run_kind: run_kind.into(),
        section_id: None,
        sort_index: 0,
        target_key: target_key.to_string(),
        target_kind: entity.as_str().to_string(),
        resolved: false,
        resolved_title_id: None,
        sort_title: Some(display_title.clone()),
        display_title,
        original_title: None,
        original_language: None,
        origin_country: None,
        year: None,
        poster_path: None,
        poster_url: None,
        background_url: None,
        overview: None,
        content_type: Some(media_kind.to_string()),
        canonical_tags: Vec::new(),
        affinity_signals: Vec::new(),
        is_adult: false,
        content_ratings: Vec::new(),
        rating: None,
        rating_sources: Vec::new(),
        external_ratings: Vec::new(),
        external_ids: Vec::new(),
        status_tags: Vec::new(),
        source_tags: Vec::new(),
        sources: Vec::new(),
        best_source: None,
        relation_types: Vec::new(),
        relation_subtypes: Vec::new(),
        chart_signals: Vec::new(),
        provider_signals: Vec::new(),
        rank_components: Vec::new(),
        top_reason: None,
        source_count: None,
        edge_count: None,
        relation_count: None,
        source_subject_count: None,
        rank_score: None,
        recommendation_score: None,
        base_rank: None,
        matched_subjects: Vec::new(),
        matched_subject_titles: Vec::new(),
        matched_subject_count: 0,
        library_provenance: Vec::new(),
        tmdb_collection_id: None,
        tmdb_collection_name: None,
        owned_in_input: false,
        studio_slug: None,
        person_ids: Vec::new(),
        facet_terms: Vec::new(),
        context_terms: Vec::new(),
        change_subject_keys: Vec::new(),
        removed_subject_keys: Vec::new(),
        tombstoned_by_run_id: None,
        tombstoned_at: None,
        created_at: at,
        updated_at: at,
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "discovery item persistence maps explicit run and projection fields"
)]
pub(super) fn discovery_item_record(
    run_id: &str,
    base_generation_id: &str,
    source_run_kind: DiscoveryItemRunKind,
    section_id: Option<String>,
    index: usize,
    item: &DiscoveryTitle,
    provenance_by_subject_key: &HashMap<String, Vec<DiscoveryLibraryProvenance>>,
    now: DateTime<Utc>,
) -> AppResult<DiscoveryItemRecord> {
    let library_provenance =
        discovery_item_library_provenance_records(item, provenance_by_subject_key);
    Ok(DiscoveryItemRecord {
        id: format!("{run_id}:item:{index}"),
        run_id: run_id.to_string(),
        base_generation_id: Some(base_generation_id.to_string()),
        source_run_kind: source_run_kind.into(),
        section_id,
        sort_index: index as i32,
        target_key: item.target_key.clone(),
        target_kind: item.target_kind.clone(),
        resolved: item.resolved,
        resolved_title_id: None,
        display_title: discovery_display_title(item).unwrap_or_default(),
        original_title: non_identifier_discovery_title(&item.original_title).map(str::to_string),
        original_language: item.original_language.as_deref().and_then(non_empty_string),
        origin_country: item.origin_country.as_deref().and_then(non_empty_string),
        sort_title: discovery_sort_title(item),
        year: item.year,
        poster_path: non_empty_string(&item.poster_path),
        poster_url: non_empty_string(&item.poster_url),
        background_url: non_empty_string(&item.background_url),
        overview: non_empty_string(&item.overview),
        content_type: non_empty_string(&item.content_type),
        canonical_tags: item.canonical_tags.clone(),
        affinity_signals: item.affinity_signals.clone(),
        is_adult: item.is_adult,
        content_ratings: item.content_ratings.clone(),
        rating: item.rating,
        rating_sources: item.rating_sources.clone(),
        external_ratings: item.external_ratings.clone(),
        external_ids: discovery_external_id_records(item),
        status_tags: item.status_tags.clone(),
        source_tags: discovery_source_tag_records(&item.source_tags),
        sources: item.sources.clone(),
        best_source: non_empty_string(&item.best_source),
        relation_types: item.relation_types.clone(),
        relation_subtypes: item.relation_subtypes.clone(),
        chart_signals: discovery_chart_signal_terms(&item.chart_signals),
        provider_signals: discovery_provider_signal_terms(&item.provider_signals),
        rank_components: discovery_rank_component_records(&item.rank_components),
        top_reason: crate::discovery_rank::derive_discovery_top_reason(&item.rank_components),
        source_count: Some(item.source_count),
        edge_count: Some(item.edge_count),
        relation_count: Some(item.relation_count),
        source_subject_count: Some(item.source_subject_count),
        rank_score: Some(item.rank_score),
        recommendation_score: item.recommendation_score,
        base_rank: item.base_rank,
        matched_subjects: discovery_matched_subjects(item),
        matched_subject_titles: item.matched_subject_titles.clone(),
        matched_subject_count: item.matched_subject_count,
        library_provenance,
        tmdb_collection_id: item.tmdb_collection_id.map(|id| id.to_string()),
        tmdb_collection_name: non_empty_string(&item.tmdb_collection_name),
        owned_in_input: item.owned_in_input,
        studio_slug: item.studio_slug.clone(),
        person_ids: item.person_ids.clone(),
        facet_terms: discovery_canonical_facet_terms(item),
        context_terms: item.context_terms.clone(),
        change_subject_keys: item.change_subject_keys.clone(),
        removed_subject_keys: item.removed_subject_keys.clone(),
        tombstoned_by_run_id: None,
        tombstoned_at: None,
        created_at: now,
        updated_at: now,
    })
}

/// The titles that led to `item`, each with how close the item is to it. A
/// closeness list that does not line up with the keys is ignored whole, and a
/// value outside 0 to 1 counts as not measured.
pub(super) fn discovery_matched_subjects(item: &DiscoveryTitle) -> Vec<DiscoveryMatchedSubject> {
    let closeness = item
        .matched_subject_closeness
        .as_deref()
        .filter(|values| values.len() == item.matched_subject_keys.len())
        .unwrap_or_default();
    item.matched_subject_keys
        .iter()
        .enumerate()
        .map(|(index, key)| DiscoveryMatchedSubject {
            key: key.clone(),
            closeness: closeness
                .get(index)
                .copied()
                .filter(|value| (0.0..=1.0).contains(value)),
        })
        .collect()
}

pub(crate) fn title_more_like_this_item_records(
    title_id: &str,
    source_target_keys: &[String],
    items: &[DiscoveryTitle],
    limit: usize,
    now: DateTime<Utc>,
) -> AppResult<Vec<DiscoveryItemRecord>> {
    let run_id = format!("title:{title_id}:more_like_this");
    let provenance = HashMap::new();
    let source_keys = source_target_keys
        .iter()
        .map(|value| value.trim())
        .filter(|value| !value.is_empty())
        .collect::<HashSet<_>>();
    let mut seen = HashSet::new();
    let mut records = Vec::new();
    for item in items {
        let target_key = item.target_key.trim();
        if target_key.is_empty()
            || discovery_target_key_parts(target_key).is_none()
            || discovery_display_title(item).is_none()
            || source_keys.contains(target_key)
            || !seen.insert(target_key.to_string())
        {
            continue;
        }
        let mut record = discovery_item_record(
            &run_id,
            &run_id,
            DiscoveryItemRunKind::TitleMoreLikeThis,
            None,
            records.len(),
            item,
            &provenance,
            now,
        )?;
        record.base_generation_id = None;
        record.matched_subjects.clear();
        record.matched_subject_titles.clear();
        record.matched_subject_count = 0;
        record.library_provenance.clear();
        record.owned_in_input = false;
        record.resolved_title_id = None;
        records.push(record);
        if records.len() >= limit {
            break;
        }
    }
    Ok(records)
}

pub(crate) fn title_recommendations_subject(
    title: &Title,
    external_ids: &[ExternalId],
) -> Option<(DiscoverySubjectInput, Vec<String>)> {
    let mut ids = title
        .external_ids
        .iter()
        .chain(external_ids.iter())
        .filter_map(normalized_discovery_external_id)
        .collect::<BTreeSet<(String, String)>>();
    if let Some(imdb_id) = title
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
    {
        ids.insert(("imdb".to_string(), imdb_id));
    }

    if ids.is_empty() {
        return None;
    }

    let mut subject = DiscoverySubjectInput {
        kind: Some(title.facet.as_str().to_string()),
        facet: Some(title.facet.as_str().to_string()),
        ..Default::default()
    };
    let mut target_keys = Vec::new();
    for (source, value) in &ids {
        subject.external_ids.push(DiscoveryExternalIdInput {
            source: source.clone(),
            value: value.clone(),
        });
        let id = parse_positive_i32(value);
        match source.as_str() {
            "tvdb" => subject.tvdb_id = subject.tvdb_id.or(id),
            "tmdb" => subject.tmdb_id = subject.tmdb_id.or(id),
            "mal" => subject.mal_id = subject.mal_id.or(id),
            "anidb" => subject.anidb_id = subject.anidb_id.or(id),
            _ => {}
        }
        target_keys.extend(discovery_target_key_for_external_id(
            source,
            value,
            &title.facet,
        ));
    }
    subject.key = title_recommendations_preferred_subject_key(&ids, &title.facet);
    Some((subject, unique_discovery_text_terms(target_keys)))
}

/// An external id in the form discovery keys on: a supported source and a
/// normalized value. `None` for a source discovery cannot key a target on.
pub(super) fn normalized_discovery_external_id(
    external_id: &ExternalId,
) -> Option<(String, String)> {
    let raw_source = external_id.source.trim().to_ascii_lowercase();
    let source = if matches!(raw_source.as_str(), "imdb" | "imdb_id") {
        "imdb".to_string()
    } else {
        normalize_supported_external_id_source(&external_id.source)?
    };
    let value = external_id.value.trim();
    if value.is_empty() {
        return None;
    }
    let value = if source == "imdb" {
        crate::normalize::normalize_imdb_id(value)?
    } else {
        parse_positive_external_numeric_id(value)?.to_string()
    };
    Some((source, value))
}

/// The discovery target key a normalized external id names for a title of
/// `facet`, in the shape SMG keys its targets.
pub(super) fn discovery_target_key_for_external_id(
    source: &str,
    value: &str,
    facet: &MediaFacet,
) -> Option<String> {
    match source {
        "tvdb" | "tmdb" => {
            parse_positive_i32(value).map(|_| keyed_discovery_target_key(source, facet, value))
        }
        "mal" | "anidb" => parse_positive_i32(value).map(|_| format!("{source}:anime:{value}")),
        "anilist" => Some(format!("anilist:anime:{value}")),
        "imdb" => Some(format!("imdb:title:{value}")),
        _ => None,
    }
}

pub(super) fn title_recommendations_preferred_subject_key(
    ids: &BTreeSet<(String, String)>,
    facet: &MediaFacet,
) -> Option<String> {
    for source in ["tvdb", "tmdb", "mal", "anidb", "anilist", "imdb"] {
        let Some((_, value)) = ids.iter().find(|(candidate, _)| candidate == source) else {
            continue;
        };
        return Some(match source {
            "tvdb" | "tmdb" => keyed_discovery_target_key(source, facet, value),
            "mal" | "anidb" | "anilist" => format!("{source}:anime:{value}"),
            "imdb" => format!("imdb:title:{value}"),
            _ => unreachable!("source priority list contains only known sources"),
        });
    }
    None
}

pub(super) fn keyed_discovery_target_key(source: &str, facet: &MediaFacet, value: &str) -> String {
    let kind = crate::facet_definition(facet).metadata_entity.as_str();
    format!("{source}:{kind}:{value}")
}

pub(super) fn parse_positive_i32(value: &str) -> Option<i32> {
    value.trim().parse::<i32>().ok().filter(|value| *value > 0)
}

pub(super) fn discovery_target_key_parts(target_key: &str) -> Option<(String, String, String)> {
    let mut parts = target_key.split(':');
    let source = parts.next()?.trim();
    let kind = parts.next()?.trim();
    let value = parts.next()?.trim();
    if source.is_empty() || kind.is_empty() || value.is_empty() {
        return None;
    }
    Some((
        source.to_ascii_lowercase(),
        kind.to_ascii_lowercase(),
        value.to_string(),
    ))
}

pub(super) fn discovery_local_external_id_sources(source: &str, kind: &str) -> Vec<String> {
    match source {
        "tvdb" => match kind {
            "movie" => vec!["tvdb".to_string(), "tvdb_movie".to_string()],
            _ => vec![
                "tvdb".to_string(),
                "tvdb_series".to_string(),
                "tvdb_show".to_string(),
            ],
        },
        "tmdb" => match kind {
            "movie" => vec!["tmdb".to_string(), "tmdb_movie".to_string()],
            _ => vec![
                "tmdb".to_string(),
                "tmdb_series".to_string(),
                "tmdb_tv".to_string(),
                "tmdb_show".to_string(),
            ],
        },
        "mal" => vec!["mal".to_string(), "myanimelist".to_string()],
        "anilist" => vec![
            "anilist".to_string(),
            "anilist_anime".to_string(),
            "anilist:anime".to_string(),
        ],
        "anidb" => vec!["anidb".to_string()],
        "imdb" => vec!["imdb".to_string()],
        _ => vec![source.to_string()],
    }
}

pub(super) fn discovery_local_external_id_values(kind: &str, value: &str) -> Vec<String> {
    unique_discovery_text_terms(vec![value.to_string(), format!("{kind}:{value}")])
}

pub(super) fn discovery_item_library_provenance_records(
    item: &DiscoveryTitle,
    provenance_by_subject_key: &HashMap<String, Vec<DiscoveryLibraryProvenance>>,
) -> Vec<DiscoveryItemLibraryProvenanceRecord> {
    let mut provenance = Vec::new();
    let mut seen = BTreeSet::new();
    let mut push_subject_key = |subject_key: &str| {
        let subject_key = subject_key.trim();
        if subject_key.is_empty() {
            return;
        }
        let Some(entries) = provenance_by_subject_key.get(subject_key) else {
            return;
        };
        for entry in entries {
            if seen.insert((
                entry.subject_key.clone(),
                entry.title_id.clone(),
                entry.library_id.clone(),
            )) {
                provenance.push(DiscoveryItemLibraryProvenanceRecord {
                    subject_key: entry.subject_key.clone(),
                    title_id: entry.title_id.clone(),
                    library_id: Some(entry.library_id.clone()),
                });
            }
        }
    };

    for subject_key in &item.matched_subject_keys {
        push_subject_key(subject_key);
    }
    for subject_key in &item.change_subject_keys {
        push_subject_key(subject_key);
    }
    for subject_key in &item.removed_subject_keys {
        push_subject_key(subject_key);
    }
    if item.owned_in_input {
        push_subject_key(&item.target_key);
    }

    provenance
}

/// A source tag's record: its category and name, and as values the provider
/// that tagged the title and the tag's own key, trimmed, empty ones dropped.
pub(super) fn discovery_source_tag_records(
    tags: &[DiscoverySourceTag],
) -> Vec<DiscoverySourceTagRecord> {
    tags.iter()
        .map(|tag| DiscoverySourceTagRecord {
            category: non_empty_string(&tag.category),
            name: non_empty_string(&tag.name),
            values: unique_discovery_text_terms(vec![tag.source.clone(), tag.key.clone()]),
        })
        .collect()
}

pub(super) fn discovery_external_id_records(
    item: &DiscoveryTitle,
) -> Vec<DiscoveryExternalIdRecord> {
    item.external_ids
        .iter()
        .filter_map(|external_id| {
            let source = external_id.source.trim();
            let id = external_id.id.trim();
            let key = external_id.key.trim();
            if source.is_empty() || (id.is_empty() && key.is_empty()) {
                return None;
            }
            Some(DiscoveryExternalIdRecord {
                source: source.to_ascii_lowercase(),
                kind: external_id.kind.trim().to_ascii_lowercase(),
                id: id.to_string(),
                key: key.to_string(),
            })
        })
        .collect()
}

pub(super) fn discovery_canonical_facet_terms(item: &DiscoveryTitle) -> Vec<String> {
    let mut values = item.facet_terms.clone();
    for canonical_tag in &item.canonical_tags {
        values.extend(canonical_discovery_terms_from_canonical_tag(canonical_tag));
    }
    unique_discovery_text_terms(values)
}

/// The canonical genre and theme facet terms a canonical tag gives a
/// discovery title.
///
/// A key (or source tag key, source or name) already in the
/// `canonical:genre:…` / `canonical:theme:…` form is the term. Otherwise a
/// genre or theme tag yields `canonical:{category}:{slug}` from the tail of
/// its key, or of its name when the key is empty.
pub(super) fn canonical_discovery_terms_from_canonical_tag(tag: &CanonicalMediaTag) -> Vec<String> {
    let terms = std::iter::once(tag.key.as_str())
        .chain(std::iter::once(tag.name.as_str()))
        .chain(tag.sources.iter().map(String::as_str))
        .chain(tag.source_tag_keys.iter().map(String::as_str))
        .filter_map(canonical_discovery_term)
        .map(str::to_string)
        .collect::<Vec<_>>();
    if !terms.is_empty() {
        return unique_discovery_text_terms(terms);
    }

    let category = tag.category.trim().to_ascii_lowercase();
    if category != "genre" && category != "theme" {
        return Vec::new();
    }
    let label = [tag.key.trim(), tag.name.trim()]
        .into_iter()
        .find(|label| !label.is_empty())
        .unwrap_or_default();
    if label.is_empty() {
        return Vec::new();
    }
    let tail = label
        .rsplit(':')
        .next()
        .unwrap_or(label)
        .trim()
        .to_ascii_lowercase()
        .replace(|character: char| !character.is_ascii_alphanumeric(), "-")
        .split('-')
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    if tail.is_empty() {
        return Vec::new();
    }
    vec![format!("canonical:{category}:{tail}")]
}

pub(super) fn unique_discovery_text_terms(values: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .into_iter()
        .filter_map(|value| {
            let value = value.trim().to_string();
            if value.is_empty() {
                return None;
            }
            seen.insert(normalize_discovery_filter_value(&value))
                .then_some(value)
        })
        .collect()
}

pub(super) fn canonical_discovery_term(value: &str) -> Option<&str> {
    let value = value.trim();
    if canonical_discovery_term_tail(value, "genre").is_some()
        || canonical_discovery_term_tail(value, "theme").is_some()
    {
        Some(value)
    } else {
        None
    }
}

pub(super) fn canonical_discovery_term_tail<'a>(value: &'a str, kind: &str) -> Option<&'a str> {
    let value = value.trim();
    let mut parts = value.splitn(3, ':');
    if !parts.next()?.eq_ignore_ascii_case("canonical") {
        return None;
    }
    if !parts.next()?.eq_ignore_ascii_case(kind) {
        return None;
    }
    let tail = parts.next()?.trim();
    if tail.is_empty() {
        return None;
    }
    Some(tail)
}

pub(super) fn canonical_discovery_facet_label(value: &str, kind: &str) -> Option<String> {
    canonical_discovery_term_tail(value, kind).map(format_canonical_discovery_label)
}

pub(super) fn format_canonical_discovery_label(value: &str) -> String {
    value
        .split(|character: char| {
            character == '-' || character == '_' || character == ':' || character.is_whitespace()
        })
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => {
                    let mut word = first.to_uppercase().collect::<String>();
                    word.extend(characters.flat_map(char::to_lowercase));
                    word
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The charts a title appears on, as their chart keys in SMG's order, once
/// each.
pub(super) fn discovery_chart_signal_terms(signals: &[DiscoveryChartSignal]) -> Vec<String> {
    unique_discovery_text_terms(
        signals
            .iter()
            .map(|signal| signal.chart_key.clone())
            .collect(),
    )
}

/// The watch providers offering a title, as their provider keys in SMG's
/// order, once each.
pub(super) fn discovery_provider_signal_terms(signals: &[DiscoveryProviderSignal]) -> Vec<String> {
    unique_discovery_text_terms(signals.iter().map(|signal| signal.key.clone()).collect())
}

/// The components kept for storage: SMG's order, finite values only.
pub(super) fn discovery_rank_component_records(
    components: &[DiscoveryRankComponent],
) -> Vec<DiscoveryRankComponent> {
    components
        .iter()
        .filter(|component| component.value.is_finite())
        .copied()
        .collect()
}

pub(crate) fn pending_context_changes_need_snapshot_reconciliation(
    pending_changes: &[DiscoveryPendingContextChangeRecord],
) -> bool {
    match pending_context_changes_resolved_key_count(pending_changes) {
        Ok(count) => count > DISCOVERY_CONTEXT_CHANGES_MAX_CHANGED_SUBJECTS,
        Err(_) => true,
    }
}

pub(crate) fn pending_context_changes_resolved_key_count(
    pending_changes: &[DiscoveryPendingContextChangeRecord],
) -> AppResult<usize> {
    let mut keys = BTreeSet::new();
    for change in pending_changes {
        let change_type = discovery_change_type_from_str(&change.change_type)?;
        match change_type {
            DiscoveryContextChangeType::Added | DiscoveryContextChangeType::Updated => {
                keys.insert(required_pending_context_subject_key(change)?);
            }
            DiscoveryContextChangeType::Removed => {
                keys.insert(
                    change
                        .previous_subject_key
                        .clone()
                        .or_else(|| change.subject_key.clone())
                        .ok_or_else(|| {
                            AppError::validation_refused(
                                crate::DiscoveryReason::PendingDiscoveryRemovalMissingSubjectKey,
                                format!(
                                    "pending discovery removal {} is missing subject key",
                                    change.id
                                ),
                            )
                        })?,
                );
            }
            DiscoveryContextChangeType::Rematched => {
                keys.insert(required_pending_context_subject_key(change)?);
                keys.insert(change.previous_subject_key.clone().ok_or_else(|| {
                    AppError::validation_refused(
                        crate::DiscoveryReason::PendingDiscoveryRematchMissingPreviousSubjectKey,
                        format!(
                            "pending discovery rematch {} is missing previous subject key",
                            change.id
                        ),
                    )
                })?);
            }
        }
    }
    Ok(keys.len())
}

pub(super) fn required_pending_context_subject_key(
    change: &DiscoveryPendingContextChangeRecord,
) -> AppResult<String> {
    change.subject_key.clone().ok_or_else(|| {
        AppError::validation_refused(
            crate::DiscoveryReason::PendingDiscoveryChangeMissingSubjectKey,
            format!(
                "pending discovery change {} is missing subject key",
                change.id
            ),
        )
    })
}

pub(super) fn changed_subject_from_pending(
    change: &DiscoveryPendingContextChangeRecord,
) -> AppResult<DiscoveryContextChangedSubjectInput> {
    let raw_subject = change.raw_subject_json.as_deref().ok_or_else(|| {
        AppError::validation_refused(
            crate::DiscoveryReason::PendingDiscoveryChangeMissingRawSubjectJson,
            format!(
                "pending discovery change {} is missing raw subject JSON",
                change.id
            ),
        )
    })?;
    let subject =
        scryer_codec::json::from_str::<DiscoverySubjectInput>(raw_subject).map_err(|error| {
            AppError::validation_refused(
                crate::DiscoveryReason::PendingDiscoveryChangeInvalidRawSubjectJson,
                format!(
                    "pending discovery change {} has invalid raw subject JSON: {error}",
                    change.id
                ),
            )
        })?;
    let previous_subject = change
        .raw_previous_subject_json
        .as_deref()
        .map(|raw| {
            scryer_codec::json::from_str::<DiscoverySubjectInput>(raw).map_err(|error| {
                AppError::validation_refused(
                    crate::DiscoveryReason::PendingDiscoveryChangeInvalidPreviousSubjectJson,
                    format!(
                        "pending discovery change {} has invalid previous subject JSON: {error}",
                        change.id
                    ),
                )
            })
        })
        .transpose()?;
    Ok(DiscoveryContextChangedSubjectInput {
        subject,
        change_type: discovery_change_type_from_str(&change.change_type)?,
        previous_subject,
    })
}

pub(super) fn discovery_change_type_from_str(value: &str) -> AppResult<DiscoveryContextChangeType> {
    match value.trim().to_ascii_lowercase().as_str() {
        "added" | "add" => Ok(DiscoveryContextChangeType::Added),
        "updated" | "update" => Ok(DiscoveryContextChangeType::Updated),
        "removed" | "delete" | "deleted" => Ok(DiscoveryContextChangeType::Removed),
        "rematched" | "rematch" => Ok(DiscoveryContextChangeType::Rematched),
        other => Err(AppError::validation_refused(
            crate::DiscoveryReason::ContextChangeTypeUnsupported,
            format!("unsupported discovery context change type {other}"),
        )),
    }
}

pub(super) fn non_empty_string(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

pub(super) fn non_identifier_discovery_title(value: &str) -> Option<&str> {
    let value = value.trim();
    if value.is_empty() || value.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let mut parts = value.splitn(3, ':');
    let Some(provider) = parts.next() else {
        return Some(value);
    };
    let Some(kind) = parts.next() else {
        return Some(value);
    };
    let Some(_) = parts.next() else {
        return Some(value);
    };
    let source_like = !provider.is_empty()
        && provider
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '+' | '-'))
        && provider
            .chars()
            .next()
            .is_some_and(|ch| ch.is_ascii_alphabetic())
        && !kind.is_empty()
        && kind
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '_' | '+' | '-'));
    (!source_like).then_some(value)
}

pub(super) fn discovery_display_title(item: &DiscoveryTitle) -> Option<String> {
    non_identifier_discovery_title(&item.display_title)
        .or_else(|| non_identifier_discovery_title(&item.original_title))
        .map(str::to_string)
}

pub(super) fn discovery_sort_title(item: &DiscoveryTitle) -> Option<String> {
    let title = discovery_display_title(item)?;
    let sort_title = title_catalog_sort_input(&title);
    non_identifier_discovery_title(&sort_title)
        .or_else(|| non_identifier_discovery_title(&title))
        .map(str::to_string)
}

pub(super) fn discovery_json_error(error: scryer_codec::json::JsonError) -> AppError {
    AppError::Repository(format!("failed to encode discovery payload JSON: {error}"))
}
