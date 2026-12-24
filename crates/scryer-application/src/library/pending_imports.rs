use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::Duration as StdDuration;

use scryer_domain::{MediaFacet, NewTitle};

use chrono::Utc;
use tracing::warn;

use super::*;
use crate::disk::{Disk, EntryKind};
use crate::library::library::{
    PlannedTitleScanFile, PlannedTitleScanRecord, ScannedEpisodeCompletions,
    file_source_snapshot_from_path, finalize_title_scan_file,
};
use crate::library_scan_metadata::metadata_search_type;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};

const MAX_PENDING_IMPORTS_PAGE_SIZE: i64 = 200;
/// The most distinct pending imports one bulk ignore accepts. A larger
/// request is refused whole, before anything is read or claimed.
pub const PENDING_IMPORT_IGNORE_BATCH_MAX: usize = 1000;

/// The identities a pending import's chosen title is looked up by, tried in
/// this order: SMG title id, TVDB id, TMDB id, and for a movie also its IMDb
/// id. Each is the first id of that source among `external_ids` whose kind
/// fits the facet. Every one is tried because any may be the one the library
/// stored: a series SMG knows only from TMDB has no TVDB id, and a title
/// added before SMG ids were stored has no SMG id. A series with neither a TVDB
/// nor a TMDB id is matched by its AniDB and MyAnimeList ids instead; one that
/// has either can share those with another title. The resolver and the
/// search annotation both use this, so a candidate shown as already in the
/// library is exactly one the resolver finds there.
fn pending_import_target_identities(
    facet: &MediaFacet,
    external_ids: &[ExternalId],
) -> Vec<(&'static str, String)> {
    let sources: &[&'static str] = match crate::facet_definition(facet).metadata_entity {
        crate::MetadataEntity::Movie => &["smg", "tvdb", "tmdb", "imdb"],
        crate::MetadataEntity::Series
            if external_ids.iter().any(|external_id| {
                matches!(
                    crate::ExternalIdProvider::parse(&external_id.source),
                    Some(crate::ExternalIdProvider::Tvdb | crate::ExternalIdProvider::Tmdb)
                )
            }) =>
        {
            &["smg", "tvdb", "tmdb"]
        }
        crate::MetadataEntity::Series => &["smg", "anidb", "mal"],
    };
    sources
        .iter()
        .filter_map(|source| {
            external_ids
                .iter()
                .find(|external_id| {
                    external_id.source.trim().eq_ignore_ascii_case(source)
                        && !external_id.value.trim().is_empty()
                        && crate::normalize::external_id_kind_fits_facet(external_id, facet)
                })
                .map(|external_id| (*source, external_id.value.trim().to_string()))
        })
        .collect()
}

/// Whether `title` carries `source:value` as an id of `facet`'s kind. The
/// title store matches source and value only; a TMDB id must also be kinded
/// for the facet (or not kinded), so an anime title's `tmdb:movie:N` never
/// stands for series `N`.
fn title_carries_identity(title: &Title, facet: &MediaFacet, source: &str, value: &str) -> bool {
    !source.eq_ignore_ascii_case("tmdb")
        || title.external_ids.iter().any(|external_id| {
            external_id.source.trim().eq_ignore_ascii_case("tmdb")
                && external_id.value.trim() == value
                && crate::normalize::external_id_kind_fits_facet(external_id, facet)
        })
}

/// The ids a title search result names its title by, in the order the web
/// client sends them when that result is chosen: the result's own ids first,
/// then its SMG, TVDB and IMDb ids.
fn search_result_external_ids(result: &RichMetadataSearchItem) -> Vec<ExternalId> {
    let mut external_ids = result.external_ids.clone();
    if let Some(smg_id) = result.smg_id {
        external_ids.push(ExternalId::new("smg", smg_id.to_string()));
    }
    let tvdb_id = result.tvdb_id.trim();
    if !tvdb_id.is_empty() {
        external_ids.push(ExternalId::new("tvdb", tvdb_id));
    }
    if let Some(imdb_id) = result
        .imdb_id
        .as_deref()
        .map(str::trim)
        .filter(|imdb_id| !imdb_id.is_empty())
    {
        external_ids.push(ExternalId::new("imdb", imdb_id));
    }
    external_ids
}

/// One stored attempt as a user with `adult_titles` may see it. A scan matches
/// adult titles whoever set it going, so what it found is filtered here.
fn build_pending_import_search_attempt(
    attempt: &LibraryScanUnmatchedSearchAttempt,
    adult_titles: AdultTitles,
) -> PendingImportSearchAttempt {
    let top_results = attempt
        .top_results
        .iter()
        .enumerate()
        .filter(|(index, _)| adult_titles.shows(attempt.adult_results.top_results.contains(index)))
        .map(|(_, name)| name.clone())
        .collect::<Vec<_>>();
    let result_count = if adult_titles.included() {
        attempt.result_count
    } else {
        attempt
            .result_count
            .saturating_sub(attempt.adult_results.count)
    };
    let top_results_summary = if top_results.is_empty() {
        "no results".to_string()
    } else {
        top_results.join(" | ")
    };

    PendingImportSearchAttempt {
        query: attempt.query.clone(),
        result_count,
        top_results,
        summary: format!(
            "{} result{}: {}",
            result_count,
            if result_count == 1 { "" } else { "s" },
            top_results_summary
        ),
    }
}

fn pending_import_movie_entry_path(item: &LibraryScanUnmatchedItem) -> PathBuf {
    let item_path = stored_path_to_path_buf(item.item_path.trim());
    if Disk::process()
        .follow_blocking(&item_path)
        .is(EntryKind::File)
    {
        return item_path.parent().unwrap_or(&item_path).to_path_buf();
    }

    item_path
}

fn pending_import_folder_path(item: &LibraryScanUnmatchedItem) -> Option<String> {
    if crate::facet_definition(&item.facet).has_episodes {
        return Some(item.item_path.clone());
    }
    let entry_path = pending_import_movie_entry_path(item);
    let entry_path = path_to_stored_string(&entry_path).trim().to_string();
    if entry_path.is_empty() || entry_path == item.item_path {
        None
    } else {
        Some(entry_path)
    }
}

fn pending_import_item_from_unmatched(
    item: LibraryScanUnmatchedItem,
    adult_titles: AdultTitles,
) -> PendingImportItem {
    let folder_path = pending_import_folder_path(&item);
    let search_attempts = item
        .search_attempts
        .iter()
        .map(|attempt| build_pending_import_search_attempt(attempt, adult_titles))
        .collect();

    PendingImportItem {
        id: item.id,
        library_id: item.library_id,
        library_slug: None,
        facet: item.facet,
        status: item.status,
        title_id: item.title_id,
        title_name: None,
        title_slug: None,
        title_folder_path: None,
        display_name: item.display_name,
        path: item.item_path,
        folder_path,
        query: item.query,
        year_hint: item.year_hint,
        reason_class: PendingImportReasonClass::from_reason_code(&item.reason_code),
        reason: item.reason_code,
        search_attempts,
        size_bytes: item.size_bytes,
        created_at: item.created_at,
    }
}

async fn build_pending_import_library_file(
    item: &LibraryScanUnmatchedItem,
) -> AppResult<LibraryFile> {
    let item_path = item.item_path.trim();
    if item_path.is_empty() {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::PENDING_IMPORT_PATH_INVALID,
            "pending import path is missing or invalid",
        ));
    }

    let path = stored_path_to_path_buf(item_path);
    let reading = Disk::process().follow(&path).await;
    if reading.exists() != Some(true) {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::PENDING_IMPORT_FILE_UNAVAILABLE,
            format!("pending import file is unavailable: {}", path.display()),
        ));
    }
    if !reading.is(EntryKind::File) {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::PENDING_IMPORT_PATH_NOT_FILE,
            "pending import path is not a file",
        ));
    }

    let display_name = if item.display_name.trim().is_empty() {
        path.file_name()
            .and_then(|value| value.to_str())
            .unwrap_or(item_path)
            .to_string()
    } else {
        item.display_name.clone()
    };

    Ok(LibraryFile {
        path: path_to_stored_string(&path).trim().to_string(),
        display_name,
        nfo_path: None,
        size_bytes: reading.size().map(|len| len as i64),
        source_signature_scheme: None,
        source_signature_value: None,
    })
}

/// Whether this pending import names a directory on disk right now. A path the
/// process cannot stat is reported as "not a directory" so the file-shaped
/// paths keep their existing behaviour when media storage is unavailable.
async fn pending_import_path_is_directory(item: &LibraryScanUnmatchedItem) -> bool {
    let item_path = item.item_path.trim();
    if item_path.is_empty() {
        return false;
    }
    Disk::process()
        .follow(stored_path_to_path_buf(item_path))
        .await
        .is(EntryKind::Directory)
}

async fn list_pending_import_title_episodes(
    app: &AppUseCase,
    title_id: &str,
) -> AppResult<Vec<Episode>> {
    let mut episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(title_id)
        .await?;
    episodes.sort_by(|left, right| {
        let left_season = left
            .season_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let right_season = right
            .season_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let left_episode = left
            .episode_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        let right_episode = right
            .episode_number
            .as_deref()
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
        left_season
            .cmp(&right_season)
            .then(left_episode.cmp(&right_episode))
            .then(left.id.cmp(&right.id))
    });
    Ok(episodes)
}

fn pending_import_parse_raw_name(item: &LibraryScanUnmatchedItem) -> String {
    stored_path_to_path_buf(item.item_path.trim())
        .file_stem()
        .and_then(|value| value.to_str())
        .filter(|value| !value.trim().is_empty())
        .map(ToString::to_string)
        .unwrap_or_else(|| item.display_name.clone())
}

fn pending_import_suggested_episode_ids(
    parsed: &ParsedReleaseMetadata,
    available_episodes: &[Episode],
) -> Vec<String> {
    let Some(episode) = parsed.episode.as_ref() else {
        return Vec::new();
    };

    let mut suggested = Vec::new();

    if !episode.episode_numbers.is_empty() {
        let season_number = episode.season.unwrap_or(1).to_string();
        for episode_number in &episode.episode_numbers {
            let episode_number = episode_number.to_string();
            if let Some(matched) = available_episodes.iter().find(|candidate| {
                candidate.season_number.as_deref() == Some(season_number.as_str())
                    && candidate.episode_number.as_deref() == Some(episode_number.as_str())
            }) {
                suggested.push(matched.id.clone());
            }
        }
    }

    if suggested.is_empty()
        && let Some(absolute_episode) = episode.absolute_episode
    {
        // Matched on the title's one absolute scale; see `AbsoluteScale`.
        let scale = scryer_domain::AbsoluteScale::for_catalog(available_episodes);
        if let Some(matched) = available_episodes
            .iter()
            .find(|candidate| scale.episode_absolute(candidate) == Some(absolute_episode))
        {
            suggested.push(matched.id.clone());
        }
    }

    if suggested.is_empty() && !episode.special_absolute_episode_numbers.is_empty() {
        for absolute_episode in &episode.special_absolute_episode_numbers {
            let absolute_episode = absolute_episode.to_string();
            if let Some(matched) = available_episodes.iter().find(|candidate| {
                candidate.absolute_number.as_deref() == Some(absolute_episode.as_str())
            }) {
                suggested.push(matched.id.clone());
            }
        }
    }

    if suggested.is_empty()
        && let Some(air_date) = episode.air_date
    {
        let air_date = air_date.to_string();
        suggested.extend(
            available_episodes
                .iter()
                .filter(|candidate| candidate.air_date.as_deref() == Some(air_date.as_str()))
                .map(|candidate| candidate.id.clone()),
        );
    }

    if suggested.is_empty() && episode.full_season {
        let season_number = episode.season.unwrap_or(1).to_string();
        suggested.extend(
            available_episodes
                .iter()
                .filter(|candidate| {
                    candidate.season_number.as_deref() == Some(season_number.as_str())
                })
                .map(|candidate| candidate.id.clone()),
        );
    }

    let mut deduped = Vec::with_capacity(suggested.len());
    let mut seen = HashSet::new();
    for episode_id in suggested {
        if seen.insert(episode_id.clone()) {
            deduped.push(episode_id);
        }
    }
    deduped
}

fn library_scan_summary_has_pending_import_success(summary: &LibraryScanSummary) -> bool {
    summary.imported > 0 || summary.matched > 0
}

/// Whether this item names a folder-ownership problem a person has to settle:
/// either a scan found a title already owning some other folder, or a user
/// deliberately took a folder away from its owner (FR-007).
fn pending_import_item_is_folder_ownership_item(item: &LibraryScanUnmatchedItem) -> bool {
    item.reason_code
        == crate::library_scan_unmatched::LIBRARY_SCAN_TITLE_ALREADY_OWNS_ANOTHER_FOLDER
        || item.reason_code
            == crate::library_scan_unmatched::LIBRARY_SCAN_FOLDER_OWNERSHIP_CHANGED_BY_USER
}

/// The reason codes [`pending_import_item_is_folder_ownership_item`] matches.
pub const PENDING_IMPORT_FOLDER_OWNERSHIP_REASON_CODES: [&str; 2] = [
    crate::library_scan_unmatched::LIBRARY_SCAN_TITLE_ALREADY_OWNS_ANOTHER_FOLDER,
    crate::library_scan_unmatched::LIBRARY_SCAN_FOLDER_OWNERSHIP_CHANGED_BY_USER,
];

/// Whether a pending item still needs a person: a folder-ownership item, or
/// anything other than a movie already bound to a title.
pub fn pending_import_item_requires_action(item: &LibraryScanUnmatchedItem) -> bool {
    pending_import_item_is_folder_ownership_item(item)
        || crate::facet_definition(&item.facet).has_episodes
        || item.title_id.is_none()
}

/// Whether a person may match this item to a different title: a movie the
/// scan bound to a title that already owns another folder.
fn pending_import_item_allows_fix_match(item: &LibraryScanUnmatchedItem) -> bool {
    !crate::facet_definition(&item.facet).has_episodes
        && item.reason_code
            == crate::library_scan_unmatched::LIBRARY_SCAN_TITLE_ALREADY_OWNS_ANOTHER_FOLDER
}

fn reject_folder_ownership_conflict_resolution(item: &LibraryScanUnmatchedItem) -> AppResult<()> {
    if item.reason_code == crate::library_scan_unmatched::LIBRARY_SCAN_INVALID_TITLE_BOUNDARY {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::FOLDER_NOT_TITLE_BOUNDARY,
            "this folder is not a title boundary; select an individual title folder through Change folder",
        ));
    }
    if pending_import_item_is_folder_ownership_item(item) {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::FOLDER_OWNERSHIP_CONFLICT,
            "folder ownership conflicts cannot be bound or adopted",
        ));
    }
    Ok(())
}

struct PendingImportResolutionGuard {
    pending_import_id: String,
    locks: Arc<std::sync::Mutex<HashSet<String>>>,
}

impl Drop for PendingImportResolutionGuard {
    fn drop(&mut self) {
        if let Ok(mut locks) = self.locks.lock() {
            locks.remove(&self.pending_import_id);
        }
    }
}

impl AppUseCase {
    fn acquire_pending_import_resolution_guard(
        &self,
        pending_import_id: &str,
    ) -> AppResult<PendingImportResolutionGuard> {
        let mut locks = self
            .pending_import_resolution_locks
            .lock()
            .map_err(|_| AppError::Repository("pending import resolution lock poisoned".into()))?;
        if !locks.insert(pending_import_id.to_string()) {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ALREADY_BEING_RESOLVED,
                format!("pending import {pending_import_id} is already being resolved"),
            ));
        }

        Ok(PendingImportResolutionGuard {
            pending_import_id: pending_import_id.to_string(),
            locks: self.pending_import_resolution_locks.clone(),
        })
    }

    /// Release a title binding that can never be resolved file by file.
    ///
    /// Folder-level series and anime rows attached before folder binding
    /// existed still carry a title id, and every episode-binding call on them
    /// fails because the path is a directory. Dropping the stale binding puts
    /// the row back in the un-attached state so "Search & Match" can attach the
    /// folder again, this time through the folder-scanning path.
    async fn release_stale_directory_title_binding(
        &self,
        item: &LibraryScanUnmatchedItem,
    ) -> AppResult<AppError> {
        if item.title_id.is_some() {
            let mut released = item.clone();
            released.title_id = None;
            released.updated_at = Utc::now().to_rfc3339();
            self.services
                .library
                .library_scan_unmatched_items
                .upsert_library_scan_unmatched_item(&released)
                .await?;
        }

        Ok(AppError::validation_refused(crate::error_reasons::library::PENDING_IMPORT_PATH_FOLDER_NOT_FILE_SO_CANNOT_BOUND_EPISODES, "pending import path is a folder, not a file, so it cannot be bound to episodes; \
             its stale title link was cleared, so reload pending imports and attach the folder \
             to a title again"
                ))
    }

    pub async fn pending_import_counts(&self, actor: &User) -> AppResult<PendingImportCounts> {
        let manageable = self
            .authorized_library_ids(
                actor,
                None,
                scryer_domain::LibraryPermission::ResolveImports,
            )
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let by_library = self.pending_import_counts_by_library().await?;
        let mut counts = PendingImportCounts::default();
        for (library_id, library_counts) in by_library {
            if manageable.contains(&library_id) {
                counts.movie += library_counts.movie;
                counts.series += library_counts.series;
                counts.anime += library_counts.anime;
            }
        }
        Ok(counts)
    }

    /// The same counts, per library and before any actor is considered, so a
    /// caller that answers for many actors — the navigation badges — counts
    /// once and filters in memory.
    pub(crate) async fn pending_import_counts_by_library(
        &self,
    ) -> AppResult<HashMap<String, PendingImportCounts>> {
        let repository = self.services.library.library_scan_unmatched_items.clone();
        let mut by_library: HashMap<String, PendingImportCounts> = HashMap::new();
        // A store that counts in place applies the same predicate there.
        if let Some(grouped) = repository
            .count_pending_library_scan_items_requiring_action(
                &PENDING_IMPORT_FOLDER_OWNERSHIP_REASON_CODES,
            )
            .await?
        {
            for (library_id, facet, count) in grouped {
                let counts = by_library.entry(library_id).or_default();
                match facet {
                    MediaFacet::Movie => counts.movie += count,
                    MediaFacet::Series => counts.series += count,
                    MediaFacet::Anime => counts.anime += count,
                }
            }
            return Ok(by_library);
        }
        for definition in crate::facet_definitions() {
            let facet = &definition.facet;
            let items = repository
                .list_library_scan_unmatched_items(
                    Some(facet.clone()),
                    None,
                    Some(PendingImportStatus::Pending),
                    i64::MAX,
                    0,
                )
                .await?;
            for item in items
                .into_iter()
                .filter(pending_import_item_requires_action)
            {
                let counts = by_library.entry(item.library_id).or_default();
                match facet {
                    MediaFacet::Movie => counts.movie += 1,
                    MediaFacet::Series => counts.series += 1,
                    MediaFacet::Anime => counts.anime += 1,
                }
            }
        }
        Ok(by_library)
    }

    pub async fn pending_imports(
        &self,
        actor: &User,
        facet: MediaFacet,
        library_ids: Option<Vec<String>>,
        status: PendingImportStatus,
        limit: i64,
        offset: i64,
    ) -> AppResult<PendingImportConnection> {
        let limit = limit.clamp(0, MAX_PENDING_IMPORTS_PAGE_SIZE);
        let offset = offset.max(0);
        let manageable = self
            .authorized_library_ids(
                actor,
                Some(facet.clone()),
                scryer_domain::LibraryPermission::ResolveImports,
            )
            .await?
            .into_iter()
            .collect::<HashSet<_>>();
        let requested_library_ids = library_ids
            .unwrap_or_default()
            .into_iter()
            .map(|library_id| library_id.trim().to_string())
            .filter(|library_id| !library_id.is_empty())
            .collect::<HashSet<_>>();
        let mut library_ids = manageable
            .iter()
            .filter(|library_id| {
                requested_library_ids.is_empty() || requested_library_ids.contains(*library_id)
            })
            .cloned()
            .collect::<Vec<_>>();
        library_ids.sort();
        let adult_titles = self.adult_titles_for(actor).await?;
        if let Some((total, page)) = self
            .services
            .library
            .library_scan_unmatched_items
            .page_library_scan_items_requiring_action(
                facet.clone(),
                status,
                &library_ids,
                &PENDING_IMPORT_FOLDER_OWNERSHIP_REASON_CODES,
                limit,
                offset,
            )
            .await?
        {
            let mut items = page
                .into_iter()
                .map(|item| pending_import_item_from_unmatched(item, adult_titles))
                .collect::<Vec<_>>();
            self.hydrate_pending_import_known_titles(&mut items).await?;
            return Ok(PendingImportConnection { total, items });
        }
        let filtered = self
            .services
            .library
            .library_scan_unmatched_items
            .list_library_scan_unmatched_items(Some(facet), None, Some(status), i64::MAX, 0)
            .await?
            .into_iter()
            .filter(|item| {
                manageable.contains(&item.library_id)
                    && (requested_library_ids.is_empty()
                        || requested_library_ids.contains(&item.library_id))
                    && pending_import_item_requires_action(item)
            })
            .collect::<Vec<_>>();
        let total = filtered.len() as i64;
        let mut items = filtered
            .into_iter()
            .skip(offset as usize)
            .take(limit as usize)
            .map(|item| pending_import_item_from_unmatched(item, adult_titles))
            .collect::<Vec<_>>();
        self.hydrate_pending_import_known_titles(&mut items).await?;
        // Keep list requests independent of media storage: unknown scan-time
        // sizes stay unknown rather than blocking the page on filesystem I/O.

        Ok(PendingImportConnection { total, items })
    }

    async fn hydrate_pending_import_known_titles(
        &self,
        items: &mut [PendingImportItem],
    ) -> AppResult<()> {
        let title_ids = items
            .iter()
            .filter_map(|item| item.title_id.as_deref())
            .map(str::trim)
            .filter(|title_id| !title_id.is_empty())
            .collect::<HashSet<_>>();
        if title_ids.is_empty() {
            return Ok(());
        }

        let roots = self
            .services
            .catalog
            .libraries
            .list(None)
            .await?
            .into_iter()
            .flat_map(|library| library.roots)
            .collect::<Vec<_>>();
        let mut invalid_ownership = HashSet::new();
        let mut known_titles = HashMap::with_capacity(title_ids.len());
        let title_ids = title_ids
            .into_iter()
            .map(str::to_string)
            .collect::<Vec<_>>();
        for title in self.services.catalog.titles.get_by_ids(&title_ids).await? {
            if crate::location::title_folder_recovery::eligible(
                title.folder_path.as_deref(),
                &roots,
            ) {
                invalid_ownership.insert(title.id.clone());
            }
            known_titles.insert(title.id, (title.name, title.slug, title.folder_path));
        }

        for item in items.iter_mut() {
            let Some(title_id) = item
                .title_id
                .as_deref()
                .map(str::trim)
                .filter(|title_id| !title_id.is_empty())
            else {
                continue;
            };

            if let Some((title_name, title_slug, title_folder_path)) = known_titles.get(title_id) {
                item.title_name = Some(title_name.clone());
                item.title_slug = title_slug.clone();
                item.title_folder_path = title_folder_path.clone();
                if item.reason
                    == crate::library_scan_unmatched::LIBRARY_SCAN_TITLE_ALREADY_OWNS_ANOTHER_FOLDER
                    && invalid_ownership.contains(title_id)
                {
                    item.reason = "invalid_title_folder_ownership".into();
                }
            }
        }

        Ok(())
    }

    pub async fn ignore_pending_import(
        &self,
        actor: &User,
        pending_import_id: &str,
    ) -> AppResult<IgnorePendingImportResult> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }
        let _pending_import_resolution_guard =
            self.acquire_pending_import_resolution_guard(pending_import_id)?;

        let mut item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;

        if item.status != PendingImportStatus::Ignored {
            item.status = PendingImportStatus::Ignored;
            item.updated_at = Utc::now().to_rfc3339();
            self.services
                .library
                .library_scan_unmatched_items
                .upsert_library_scan_unmatched_item(&item)
                .await?;
        }

        Ok(IgnorePendingImportResult {
            id: item.id,
            status: item.status,
        })
    }

    /// [`Self::ignore_pending_import`] for each of `pending_import_ids`, in
    /// order, with each id's own outcome: one read of the rows, one read of
    /// the actor's permissions and one write transaction for the batch. A
    /// failed write is replayed row by row so each id still gets its own
    /// outcome. A repeated id is answered once. More than
    /// [`PENDING_IMPORT_IGNORE_BATCH_MAX`] distinct ids refuses the whole
    /// request before anything is read or claimed.
    pub async fn ignore_pending_imports(
        &self,
        actor: &User,
        pending_import_ids: &[String],
    ) -> AppResult<IgnorePendingImportsResult> {
        let mut seen = HashSet::new();
        let requested = pending_import_ids
            .iter()
            .filter(|id| seen.insert(id.trim().to_string()))
            .cloned()
            .collect::<Vec<_>>();
        if requested.len() > PENDING_IMPORT_IGNORE_BATCH_MAX {
            use crate::error_reasons::library as reasons;
            return Err(AppError::validation_refused_with_facts(
                reasons::PENDING_IMPORT_IGNORE_BATCH_TOO_LARGE,
                format!(
                    "one request may ignore at most {PENDING_IMPORT_IGNORE_BATCH_MAX} pending imports"
                ),
                vec![
                    crate::RefusalFact::new(
                        reasons::PENDING_IMPORT_IGNORE_MAX_IDS_FACT,
                        PENDING_IMPORT_IGNORE_BATCH_MAX.to_string(),
                    ),
                    crate::RefusalFact::new(
                        reasons::PENDING_IMPORT_IGNORE_REQUESTED_IDS_FACT,
                        requested.len().to_string(),
                    ),
                ],
            ));
        }
        let mut outcomes: Vec<Option<Result<IgnorePendingImportResult, AppError>>> =
            Vec::with_capacity(requested.len());
        let mut guards = Vec::with_capacity(requested.len());
        let mut guarded = Vec::with_capacity(requested.len());
        for (index, raw_id) in requested.iter().enumerate() {
            let id = raw_id.trim();
            if id.is_empty() {
                outcomes.push(Some(Err(AppError::validation_refused(
                    crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                    "pending import id is required",
                ))));
                continue;
            }
            match self.acquire_pending_import_resolution_guard(id) {
                Ok(guard) => {
                    guards.push(guard);
                    guarded.push((index, id.to_string()));
                    outcomes.push(None);
                }
                Err(error) => outcomes.push(Some(Err(error))),
            }
        }

        if !guarded.is_empty() {
            let ids = guarded.iter().map(|(_, id)| id.clone()).collect::<Vec<_>>();
            let mut items = self
                .services
                .library
                .library_scan_unmatched_items
                .get_library_scan_unmatched_items(&ids)
                .await?
                .into_iter()
                .map(|item| (item.id.clone(), item))
                .collect::<HashMap<_, _>>();
            let authorization = self.authorization_for_actor(actor).await?;
            let base = Utc::now();
            let mut to_write = Vec::new();
            for (index, id) in guarded {
                let Some(mut item) = items.remove(&id) else {
                    outcomes[index] = Some(Err(AppError::not_found_reason(
                        crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                        format!("pending import {id}"),
                    )));
                    continue;
                };
                if !crate::authorization::effective_library_permission(
                    &authorization,
                    &item.library_id,
                    scryer_domain::LibraryPermission::ResolveImports,
                ) {
                    outcomes[index] = Some(Err(AppError::unauthorized_reason(
                        crate::error_reasons::authorization::LIBRARY_ACCESS_DENIED,
                        "You do not have access to this library".to_string(),
                    )));
                    continue;
                }
                if item.status != PendingImportStatus::Ignored {
                    // One request ignores its rows one after another, so
                    // each row keeps its own later time and the ignored list
                    // shows them in the same order.
                    item.status = PendingImportStatus::Ignored;
                    item.updated_at =
                        (base + chrono::Duration::microseconds(to_write.len() as i64)).to_rfc3339();
                    to_write.push((index, item.clone()));
                }
                outcomes[index] = Some(Ok(IgnorePendingImportResult {
                    id: item.id,
                    status: item.status,
                }));
            }
            let rows = to_write
                .iter()
                .map(|(_, item)| (item.id.clone(), item.updated_at.clone()))
                .collect::<Vec<_>>();
            let written = self
                .services
                .library
                .library_scan_unmatched_items
                .ignore_library_scan_unmatched_items(&rows)
                .await;
            if !matches!(written, Ok(Some(()))) {
                if let Err(error) = &written {
                    warn!(%error, rows = rows.len(), "batched pending-import ignore failed; replaying row by row");
                }
                for (index, item) in &to_write {
                    if let Err(error) = self
                        .services
                        .library
                        .library_scan_unmatched_items
                        .upsert_library_scan_unmatched_item(item)
                        .await
                    {
                        outcomes[*index] = Some(Err(error));
                    }
                }
            }
        }
        drop(guards);

        let mut result = IgnorePendingImportsResult {
            ignored: Vec::new(),
            failed: Vec::new(),
        };
        for (raw_id, outcome) in requested.into_iter().zip(outcomes) {
            match outcome {
                Some(Ok(ignored)) => result.ignored.push(ignored),
                Some(Err(error)) => result.failed.push((raw_id, error)),
                None => {}
            }
        }
        Ok(result)
    }

    pub async fn resolve_pending_import(
        &self,
        actor: &User,
        pending_import_id: &str,
        mut request: NewTitle,
        attach_to_existing_title: bool,
    ) -> AppResult<ResolvePendingImportResult> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }
        let _pending_import_resolution_guard =
            self.acquire_pending_import_resolution_guard(pending_import_id)?;

        let item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        // The title it resolves to, new or existing, is in the item's facet.
        self.ensure_facet_enabled(&item.facet, "Resolving a pending import")
            .await?;
        // A movie whose scan bound it to a title that already owns another
        // folder may simply have been matched to the wrong film. Matching it
        // again replaces that binding: the chosen title takes the folder the
        // way any pending movie bind does, and the previously bound title and
        // its own folder stay as they are.
        let fix_match = pending_import_item_allows_fix_match(&item);
        let item = if fix_match {
            LibraryScanUnmatchedItem {
                title_id: None,
                ..item
            }
        } else {
            reject_folder_ownership_conflict_resolution(&item)?;
            item
        };
        if item.title_id.is_some() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_REQUIRES_EXPLICIT_EPISODE_BINDING,
                "pending import requires explicit episode binding",
            ));
        }

        request.facet = item.facet.clone();
        request.monitored = false;
        request.tags.clear();
        request.options = scryer_domain::TitleOptions::default();
        request.root_folder_id = None;
        request.min_availability = None;

        let target_identities =
            pending_import_target_identities(&item.facet, &request.external_ids);
        if target_identities.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::TITLE_IDENTITY_REQUIRED,
                "a title identity is required",
            ));
        }

        let mut existing_match = None;
        for (source, value) in &target_identities {
            existing_match = self
                .services
                .catalog
                .titles
                .find_by_external_id_in_library_and_facet(
                    &item.library_id,
                    item.facet.clone(),
                    source,
                    value,
                )
                .await?
                .filter(|title| title_carries_identity(title, &item.facet, source, value));
            if existing_match.is_some() {
                break;
            }
        }
        if let Some(existing_title) = existing_match {
            if !attach_to_existing_title {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::TITLE_ALREADY_EXISTS_LIBRARY,
                    "title already exists in this library",
                ));
            }

            let (title, library_scan) = self
                .bind_pending_import_to_existing_title(actor, &item, &existing_title)
                .await?;
            return Ok(ResolvePendingImportResult {
                title,
                created: false,
                library_scan,
                metadata_hydration_state: AddTitleHydrationState::NotRequired,
            });
        }

        let outcome = self
            .add_title_and_bind_pending_import_with_outcome_in_library(
                actor,
                request,
                item.library_id.clone(),
                pending_import_id,
            )
            .await?;

        if outcome.reused_existing_title {
            // Someone else created the title between the check above and the
            // insert. The create-and-bind store call leaves the pending import
            // untouched whenever it reuses a title, so bind it here.
            if !attach_to_existing_title {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::TITLE_ALREADY_EXISTS_LIBRARY,
                    "title already exists in this library",
                ));
            }

            let (title, library_scan) = self
                .bind_pending_import_to_existing_title(actor, &item, &outcome.title)
                .await?;
            return Ok(ResolvePendingImportResult {
                title,
                created: false,
                library_scan,
                metadata_hydration_state: outcome.metadata_hydration_state,
            });
        }

        // The create-and-bind store call stamps the new title onto the row.
        // For a folder-level series or anime row that leaves a title bound to
        // a directory, which no episode bind can use, so take the folder route
        // now: the new title claims the folder and each file becomes its own
        // title-bound row for episode binding once metadata arrives.
        if crate::facet_definition(&item.facet).has_episodes
            && pending_import_path_is_directory(&item).await
        {
            let (title, library_scan) = self
                .bind_pending_import_to_existing_title(actor, &item, &outcome.title)
                .await?;
            return Ok(ResolvePendingImportResult {
                title,
                created: true,
                library_scan,
                metadata_hydration_state: outcome.metadata_hydration_state,
            });
        }

        Ok(ResolvePendingImportResult {
            title: outcome.title,
            created: true,
            library_scan: None,
            metadata_hydration_state: outcome.metadata_hydration_state,
        })
    }

    /// Bind an item to a title that already exists. Movies are scanned before
    /// their pending row is deleted so an attach cannot silently lose a file.
    /// A folder-level series or anime row names the series directory itself, so
    /// it is scanned the same way; only file-level series and anime rows keep a
    /// title-bound pending row for episode selection.
    async fn bind_pending_import_to_existing_title(
        &self,
        actor: &User,
        item: &LibraryScanUnmatchedItem,
        title: &Title,
    ) -> AppResult<(Title, Option<LibraryScanSummary>)> {
        if !crate::facet_definition(&item.facet).has_episodes {
            let mut title = title.clone();
            let item_path = stored_path_to_path_buf(item.item_path.trim());
            let reading = Disk::process().follow(&item_path).await;
            if reading.exists() != Some(true) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::PENDING_IMPORT_PATH_UNAVAILABLE,
                    format!(
                        "pending import path is unavailable: {}",
                        item_path.display()
                    ),
                ));
            }
            let is_dir = reading.is(EntryKind::Directory);
            let discovered_files = if reading.is(EntryKind::File) {
                vec![build_pending_import_library_file(item).await?]
            } else if is_dir {
                self.services
                    .library
                    .library_scanner
                    .scan_library(path_to_stored_string(&item_path).as_str())
                    .await?
            } else {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::PENDING_IMPORT_PATH_NOT_FILE_DIRECTORY,
                    "pending import path is not a file or directory",
                ));
            };
            if discovered_files.is_empty() {
                return Err(AppError::validation_refused(crate::error_reasons::library::PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH, "pending import directory contains no files to attach"));
            }
            let entry_path = pending_import_movie_entry_path(item);
            if is_dir
                || (entry_path != item_path
                    && entry_path != stored_path_to_path_buf(item.scan_root.trim()))
            {
                refuse_library_root_as_title_folder(self, &entry_path).await?;
                let patterns =
                    crate::library_discovery::episode_folder_patterns(self, &title.facet).await?;
                crate::library_discovery::ensure_existing_title_boundary(&entry_path, &patterns)
                    .await?;
                crate::folder_ownership::claim_title_folder_if_missing(
                    self,
                    &mut title,
                    &entry_path,
                )
                .await?;
            } else if title.folder_path.is_some() {
                let parent = item_path.parent().ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::library::PENDING_IMPORT_PATH_NO_PARENT_FOLDER,
                        "pending import path has no parent folder",
                    )
                })?;
                crate::folder_ownership::ensure_folder_available_to_title(self, &title, parent)
                    .await?;
            }
            let expected_paths = discovered_files
                .iter()
                .map(|file| file.path.clone())
                .collect::<HashSet<_>>();
            let summary = self
                .scan_title_library_with_discovered_files(actor, title.clone(), discovered_files)
                .await?;
            let attached_paths = self
                .services
                .library
                .media_files
                .list_media_file_summaries_for_title(&title.id)
                .await?
                .into_iter()
                .map(|media_file| media_file.file_path)
                .collect::<HashSet<_>>();
            if !expected_paths.is_subset(&attached_paths) {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::FAILED_ATTACH_PENDING_IMPORT_FILE_SELECTED_MOVIE,
                    "failed to attach pending import file to selected movie",
                ));
            }
            self.services
                .library
                .library_scan_unmatched_items
                .delete_library_scan_unmatched_item(
                    &item.library_id,
                    item.facet.clone(),
                    &item.item_path,
                )
                .await?;
            return Ok((title, Some(summary)));
        }

        // A folder-level series or anime row points at the series directory, so
        // there is no single file to bind to an episode. Attaching it does what
        // the movie branch does: scan the folder, claim it for the title, and
        // let the normal title scan match episodes. Files the scan cannot place
        // come back as title-bound file-level rows, so "Bind Episodes" still
        // works per file afterwards.
        if pending_import_path_is_directory(item).await {
            let mut title = title.clone();
            let item_path = stored_path_to_path_buf(item.item_path.trim());
            let patterns =
                crate::library_discovery::episode_folder_patterns(self, &title.facet).await?;
            crate::library_discovery::ensure_existing_title_boundary(&item_path, &patterns).await?;
            let discovered_files = self
                .services
                .library
                .library_scanner
                .scan_library(path_to_stored_string(&item_path).as_str())
                .await?;
            if discovered_files.is_empty() {
                return Err(AppError::validation_refused(crate::error_reasons::library::PENDING_IMPORT_DIRECTORY_CONTAINS_NO_FILES_ATTACH, "pending import directory contains no files to attach"));
            }
            refuse_library_root_as_title_folder(self, &item_path).await?;
            crate::folder_ownership::claim_title_folder_if_missing(self, &mut title, &item_path)
                .await?;
            let summary = self
                .scan_title_library_with_discovered_files(actor, title.clone(), discovered_files)
                .await?;
            // The scan records its own file-level rows under the file paths, so
            // deleting the folder row by path leaves those untouched.
            self.services
                .library
                .library_scan_unmatched_items
                .delete_library_scan_unmatched_item(
                    &item.library_id,
                    item.facet.clone(),
                    &item.item_path,
                )
                .await?;
            return Ok((title, Some(summary)));
        }

        let mut bound = item.clone();
        bound.title_id = Some(title.id.clone());
        bound.status = PendingImportStatus::Pending;
        bound.updated_at = Utc::now().to_rfc3339();
        self.services
            .library
            .library_scan_unmatched_items
            .upsert_library_scan_unmatched_item(&bound)
            .await?;
        Ok((title.clone(), None))
    }

    pub async fn pending_import_title_search(
        &self,
        actor: &User,
        pending_import_id: &str,
        query: &str,
        limit: i32,
        language: &str,
        year: Option<i32>,
    ) -> AppResult<Vec<PendingImportTitleSearchItem>> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }

        let query = query.trim();
        if query.is_empty() {
            return Ok(Vec::new());
        }

        let item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        let limit = limit.clamp(1, 100);
        let search_limit = limit.saturating_mul(3).clamp(limit, 100);
        let gateway = &self.services.library.metadata_gateway;
        // The title surface finds every title, including a series SMG knows
        // only from TMDB, which has no TVDB id. The search type is the one the
        // library scan uses, so a folder can be matched by hand to anything the
        // scan could have matched it to. Adult titles, which a scan does match,
        // are found here only by a user who shows them.
        let search_type = metadata_search_type(&item.facet);
        let adult_titles = self.adult_titles_for(actor).await?;
        let mut results = gateway
            .search_titles(
                query,
                search_type,
                search_limit,
                language,
                year,
                adult_titles,
            )
            .await?;
        results.retain(|result| adult_titles.shows(result.is_adult));

        // Candidates the library already owns are annotated, not dropped: when
        // the only real candidate is already there, hiding it made the dialog
        // look like a search failure. The UI turns the annotation into an
        // "attach to existing title" action instead. A candidate is annotated
        // exactly when resolving it would find that title, so each is looked
        // up by the same identities, in the same order, as the resolver.
        let identities_by_result = results
            .iter()
            .map(|result| {
                pending_import_target_identities(&item.facet, &search_result_external_ids(result))
            })
            .collect::<Vec<_>>();
        let mut values_by_source: Vec<(&'static str, Vec<String>)> = Vec::new();
        for (source, value) in identities_by_result.iter().flatten() {
            match values_by_source
                .iter_mut()
                .find(|(known, _)| known == source)
            {
                Some((_, values)) => {
                    if !values.contains(value) {
                        values.push(value.clone());
                    }
                }
                None => values_by_source.push((source, vec![value.clone()])),
            }
        }
        let titles = &self.services.catalog.titles;
        let mut existing_title_ids: HashMap<(&'static str, String), String> = HashMap::new();
        for (source, values) in &values_by_source {
            let found = titles
                .map_existing_external_ids_to_title_ids_in_library_and_facet(
                    &item.library_id,
                    item.facet.clone(),
                    source,
                    values,
                )
                .await?;
            existing_title_ids.extend(
                found
                    .into_iter()
                    .map(|(value, title_id)| ((*source, value), title_id)),
            );
        }
        // The batch lookup matches source and value only, so a TMDB match is
        // kept only when the title carries the id in a kind that names this
        // facet, as the resolver requires.
        let tmdb_title_ids = existing_title_ids
            .iter()
            .filter(|((source, _), _)| *source == "tmdb")
            .map(|(_, title_id)| title_id.clone())
            .collect::<HashSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if !tmdb_title_ids.is_empty() {
            let tmdb_titles = titles
                .get_by_ids(&tmdb_title_ids)
                .await?
                .into_iter()
                .map(|title| (title.id.clone(), title))
                .collect::<HashMap<_, _>>();
            existing_title_ids.retain(|(source, value), title_id| {
                *source != "tmdb"
                    || tmdb_titles.get(title_id).is_some_and(|title| {
                        title_carries_identity(title, &item.facet, source, value)
                    })
            });
        }

        let mut annotated = Vec::with_capacity(limit as usize);
        for (result, identities) in results.into_iter().zip(identities_by_result) {
            let existing_title_id = identities
                .into_iter()
                .find_map(|identity| existing_title_ids.get(&identity).cloned());

            annotated.push(PendingImportTitleSearchItem {
                item: result,
                existing_title_id,
            });
            if annotated.len() >= limit as usize {
                break;
            }
        }

        Ok(annotated)
    }

    pub async fn preview_title_bound_pending_import(
        &self,
        actor: &User,
        pending_import_id: &str,
    ) -> AppResult<PendingImportBindingPreview> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }

        let item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        reject_folder_ownership_conflict_resolution(&item)?;
        if pending_import_path_is_directory(&item).await {
            return Err(self.release_stale_directory_title_binding(&item).await?);
        }
        let title_id = item.title_id.as_deref().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_DOES_NOT_KNOWN_TITLE,
                "pending import does not have a known title",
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
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;

        let available_episodes = list_pending_import_title_episodes(self, &title.id).await?;
        let parse_raw_name = pending_import_parse_raw_name(&item);
        let parse_context =
            crate::build_release_parse_context_for_title(&title, &available_episodes, None);
        let parsed =
            crate::parse_release_metadata_for_target(parse_raw_name.as_str(), &parse_context);
        let suggested_episode_ids =
            pending_import_suggested_episode_ids(&parsed, &available_episodes);
        let file = build_pending_import_library_file(&item).await?;

        Ok(PendingImportBindingPreview {
            title,
            file: PendingImportBindingFilePreview {
                file_path: file.path.clone(),
                file_name: file.display_name.clone(),
                size_bytes: file.size_bytes.unwrap_or_default(),
                parsed_season: parsed.episode.as_ref().and_then(|episode| episode.season),
                parsed_episodes: parsed
                    .episode
                    .as_ref()
                    .map(|episode| episode.episode_numbers.clone())
                    .unwrap_or_default(),
                parsed_absolute_numbers: parsed
                    .episode
                    .as_ref()
                    .map(|episode| {
                        let mut absolute_numbers = episode.special_absolute_episode_numbers.clone();
                        if let Some(value) = episode.absolute_episode {
                            absolute_numbers.push(value);
                        }
                        absolute_numbers
                    })
                    .unwrap_or_default(),
                suggested_episode_ids,
            },
            available_episodes,
        })
    }

    pub async fn bind_title_bound_pending_import(
        &self,
        actor: &User,
        pending_import_id: &str,
        collection_id: Option<&str>,
        episode_ids: &[String],
    ) -> AppResult<ResolvePendingImportResult> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }
        let _pending_import_resolution_guard =
            self.acquire_pending_import_resolution_guard(pending_import_id)?;

        let item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        reject_folder_ownership_conflict_resolution(&item)?;
        if pending_import_path_is_directory(&item).await {
            return Err(self.release_stale_directory_title_binding(&item).await?);
        }
        let title_id = item.title_id.as_deref().ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_DOES_NOT_KNOWN_TITLE,
                "pending import does not have a known title",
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
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        self.ensure_facet_enabled(&title.facet, "Binding a pending import")
            .await?;
        let available_episodes = list_pending_import_title_episodes(self, &title.id).await?;

        let target_episodes = if let Some(collection_id) = collection_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
        {
            let episodes = available_episodes
                .iter()
                .filter(|episode| episode.collection_id.as_deref() == Some(collection_id))
                .cloned()
                .collect::<Vec<_>>();
            if episodes.is_empty() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::COLLECTION_DOES_NOT_BELONG_TITLE,
                    format!(
                        "collection {collection_id} does not belong to title {}",
                        title.id
                    ),
                ));
            }
            episodes
        } else {
            let requested_ids = episode_ids
                .iter()
                .map(|value| value.trim())
                .filter(|value| !value.is_empty())
                .collect::<HashSet<_>>();
            if requested_ids.is_empty() {
                return Err(AppError::validation_refused(
                    crate::error_reasons::library::EPISODE_SELECTION_REQUIRED,
                    "at least one episode must be selected",
                ));
            }
            let episodes = available_episodes
                .iter()
                .filter(|episode| requested_ids.contains(episode.id.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            if episodes.len() != requested_ids.len() {
                return Err(AppError::validation_refused(crate::error_reasons::library::ONE_MORE_SELECTED_EPISODES_DO_NOT_BELONG_TARGET_TITLE, "one or more selected episodes do not belong to the target title"));
            }
            episodes
        };

        let file = build_pending_import_library_file(&item).await?;
        let parse_raw_name = pending_import_parse_raw_name(&item);
        let parse_context =
            crate::build_release_parse_context_for_title(&title, &available_episodes, None);
        let parsed =
            crate::parse_release_metadata_for_target(parse_raw_name.as_str(), &parse_context);
        let snapshot = file_source_snapshot_from_path(&stored_path_to_path_buf(&file.path)).await?;
        let analysis_outcome = match self
            .analyze_catalogued_media_file(None, stored_path_to_path_buf(&file.path))
            .await
        {
            Ok(outcome) => Some(outcome),
            Err(error) => {
                warn!(
                    error = %error,
                    title_id = %title.id,
                    file_path = %file.path,
                    "failed to analyze title-bound pending import file"
                );
                None
            }
        };

        let mut episode_links = HashSet::new();
        let mut summary = LibraryScanSummary::default();
        let mut db_elapsed = StdDuration::ZERO;
        let mut external_subtitle_cache =
            crate::subtitles::ExternalSubtitleDirectoryCache::default();
        let mut episode_completions = ScannedEpisodeCompletions::default();
        finalize_title_scan_file(
            self,
            &title,
            PlannedTitleScanFile {
                file,
                parsed,
                target_episodes,
                series_movie_link_id: None,
                snapshot,
                record: PlannedTitleScanRecord::New,
                arr_file: None,
                // The episodes were picked by hand. Recording the source path
                // marks the row as placed on purpose, the way every import
                // does, so a later scan never replaces these links with the
                // ones the filename names.
                original_file_path: Some(item.item_path.clone()),
            },
            analysis_outcome,
            LibraryScanMode::Full,
            &mut episode_links,
            &mut summary,
            &mut db_elapsed,
            &mut external_subtitle_cache,
            &mut episode_completions,
        )
        .await?;
        episode_completions.complete(self, &title.id).await;

        if !library_scan_summary_has_pending_import_success(&summary) {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::FAILED_BIND_PENDING_IMPORT_FILE_SELECTED_EPISODES,
                "failed to bind pending import file to selected episodes",
            ));
        }

        self.services
            .library
            .library_scan_unmatched_items
            .delete_library_scan_unmatched_item(
                &item.library_id,
                item.facet.clone(),
                &item.item_path,
            )
            .await?;

        let refreshed_title = self
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await?
            .unwrap_or(title);

        Ok(ResolvePendingImportResult {
            title: refreshed_title,
            created: false,
            library_scan: Some(summary),
            metadata_hydration_state: AddTitleHydrationState::NotRequired,
        })
    }

    /// Choose the Library numbering of a title whose first scan held its
    /// files because they could follow either numbering. Saves `numbering`,
    /// records that the files follow it, and scans the title's folder, which
    /// links them under it. Nothing on disk moves.
    ///
    /// Any other pending import is refused with
    /// `LIBRARY_NUMBERING_CHOICE_NOT_PENDING`. A title that has files by now
    /// changes its numbering only through the numbering switch, so a choice
    /// that would change it is refused with
    /// `LIBRARY_NUMBERING_CHANGE_REQUIRES_RENAME`.
    pub async fn choose_pending_import_library_numbering(
        &self,
        actor: &User,
        pending_import_id: &str,
        numbering: scryer_domain::LibraryNumbering,
    ) -> AppResult<ResolvePendingImportResult> {
        let pending_import_id = pending_import_id.trim();
        if pending_import_id.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::library::PENDING_IMPORT_ID_REQUIRED,
                "pending import id is required",
            ));
        }
        let _pending_import_resolution_guard =
            self.acquire_pending_import_resolution_guard(pending_import_id)?;
        let item = self
            .services
            .library
            .library_scan_unmatched_items
            .get_library_scan_unmatched_item(pending_import_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::library::PENDING_IMPORT_NOT_FOUND,
                    format!("pending import {pending_import_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &item.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        let not_pending = || {
            AppError::validation_refused(
                crate::error_reasons::library::NUMBERING_CHOICE_NOT_PENDING,
                "this pending import is not waiting for a library numbering choice",
            )
        };
        if item.status != PendingImportStatus::Pending
            || item.reason_code
                != crate::library_scan_unmatched::LIBRARY_SCAN_LIBRARY_LAYOUT_CHOICE_REQUIRED
        {
            return Err(not_pending());
        }
        let title_id = item.title_id.as_deref().ok_or_else(not_pending)?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        if !crate::facet_definition(&title.facet).has_episodes {
            return Err(not_pending());
        }
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.ensure_facet_enabled(&title.facet, "Choosing library numbering")
            .await?;
        if title.options.effective_library_numbering() != numbering {
            let settings = crate::library::rename::library_numbering_patch(numbering);
            let updated = self
                .update_title_metadata_checked(
                    actor,
                    &title.id,
                    None,
                    None,
                    Some(settings),
                    None,
                    false,
                    true,
                )
                .await?;
            self.require_library_layout_written(actor, &updated, &title)
                .await?;
        }
        self.services
            .catalog
            .titles
            .set_library_layout_applied(&title.id)
            .await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await?
            .unwrap_or(title);
        let import_paths = crate::import_workflow::resolve_import_paths(self, &title).await?;
        let title_dir = crate::effective_title_folder_path(
            &import_paths.media_root,
            &title,
            &import_paths.folder_template,
            None,
        );
        let discovered_files = self
            .services
            .library
            .library_scanner
            .scan_library(path_to_stored_string(&title_dir).as_str())
            .await?;
        // The person has chosen, so the scan links the files under that
        // numbering without judging them again.
        let summary = self
            .scan_title_library_with_discovered_files_judged(
                actor,
                title.clone(),
                discovered_files,
                false,
            )
            .await?;
        self.services
            .library
            .library_scan_unmatched_items
            .delete_library_scan_unmatched_item(
                &item.library_id,
                item.facet.clone(),
                &item.item_path,
            )
            .await?;
        let refreshed_title = self
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await?
            .unwrap_or(title);
        Ok(ResolvePendingImportResult {
            title: refreshed_title,
            created: false,
            library_scan: Some(summary),
            metadata_hydration_state: AddTitleHydrationState::NotRequired,
        })
    }
}

/// A pending import attaches everything in its folder to one title, so that
/// folder cannot be a library root.
async fn refuse_library_root_as_title_folder(
    app: &AppUseCase,
    folder_path: &std::path::Path,
) -> AppResult<()> {
    let folder_path = path_to_stored_string(folder_path);
    if crate::title_folder_rules::path_has_dot_segments(&folder_path) {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::PATH_COMPONENT_INVALID,
            format!(
                "{} must not contain . or .. components",
                crate::stored_paths::stored_path_to_display_string(&folder_path)
            ),
        ));
    }
    if crate::folder_ownership::folder_spans_a_library_root(app, &folder_path).await? {
        return Err(AppError::validation_refused(
            crate::error_reasons::library::FOLDER_NOT_TITLE_BOUNDARY,
            format!(
                "{} is a library root, not a title folder",
                crate::stored_paths::stored_path_to_display_string(&folder_path)
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod anime_identity_tests {
    use super::*;

    #[test]
    fn a_series_without_tvdb_or_tmdb_ids_is_identified_by_its_anime_ids() {
        let anime_ids = vec![
            ExternalId::new("smg", "990100"),
            ExternalId::new("anidb", "70001"),
            ExternalId::new("mal", "80001"),
        ];
        assert_eq!(
            pending_import_target_identities(&MediaFacet::Anime, &anime_ids),
            [
                ("smg", "990100".to_string()),
                ("anidb", "70001".to_string()),
                ("mal", "80001".to_string()),
            ]
        );

        let mut tvdb_ids = anime_ids;
        tvdb_ids.push(ExternalId::new("tvdb", "900001"));
        assert_eq!(
            pending_import_target_identities(&MediaFacet::Anime, &tvdb_ids),
            [
                ("smg", "990100".to_string()),
                ("tvdb", "900001".to_string()),
            ]
        );
    }
}
