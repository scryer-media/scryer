use super::*;
use crate::library_scan_metadata::series_id_lookup_reason;
use crate::library_scan_titles::MetadataMatchNameFallback;
use crate::library_scan_titles::find_existing_movie_title_index_for_metadata_match;
use crate::library_scan_titles::{
    SeriesProviderIdIndex, find_existing_series_title_index_for_metadata_match,
    series_title_index_by_provider_ids,
};
use crate::library_scan_unmatched::{
    AnimeIdLookupReason, IgnoredLibraryScanItemArgs, LibraryScanReason,
    build_title_bound_unmatched_scan_item, persist_ignored_library_scan_item,
    persist_library_scan_unmatched_item, series_unmatched_display_name,
};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use scryer_domain::Library;

fn normalize_title_folder_path(path: Option<String>) -> Option<String> {
    path.filter(|value| !value.is_empty())
}

#[expect(
    clippy::too_many_arguments,
    reason = "folder ownership conflicts retain the complete pending-import scan context"
)]
async fn persist_title_folder_ownership_conflict(
    app: &AppUseCase,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: Option<&str>,
    title: &Title,
    item_path: &str,
    display_name: &str,
    query: &str,
    year_hint: Option<u32>,
) -> AppResult<LibraryScanUnmatchedItem> {
    let item = build_title_bound_unmatched_scan_item(
        facet,
        library_id,
        &title.id,
        session_id,
        library_path,
        item_path,
        display_name,
        query,
        year_hint,
        LibraryScanReason::TitleAlreadyOwnsAnotherFolder,
        // Folder-ownership conflicts are recorded against a folder, not a file.
        None,
    );
    persist_library_scan_unmatched_item(app, &item).await?;
    Ok(item)
}

/// Heal a title whose recorded folder no longer exists by re-pointing it at
/// the folder the scan found its files in. Returns `true` when the title now
/// owns `scan_folder_path`; `false` leaves the ownership conflict to the
/// caller. A title whose owned folder is still on disk, or whose owned root
/// looks unmounted, is never touched — unless the recorded folder is a library
/// root or holds one, which no title owns and which is always on disk.
async fn reclaim_stale_title_folder_for_scan(
    app: &AppUseCase,
    title: &mut Title,
    scan_folder_path: &Path,
) -> AppResult<bool> {
    if !crate::folder_ownership::title_folder_is_stale(title).await
        && !recorded_at_a_library_root_with_media_in(app, title, scan_folder_path).await?
    {
        return Ok(false);
    }
    crate::folder_ownership::reclaim_stale_title_folder(app, title, scan_folder_path).await
}

/// Whether `title` records a library root while `scan_folder_path` holds
/// every media file the catalog tracks for it. The tracked media is the
/// evidence that this folder, and not some other folder matched to the same
/// title, is the one the record should point at. Media spread over several
/// folders is ambiguous: whichever folder a scan reached first would take the
/// record and the others would then read as second copies, so such a record
/// stays as it is (and guarded) for the operator to correct.
async fn recorded_at_a_library_root_with_media_in(
    app: &AppUseCase,
    title: &Title,
    scan_folder_path: &Path,
) -> AppResult<bool> {
    if !crate::folder_ownership::title_folder_spans_a_library_root(app, title).await? {
        return Ok(false);
    }
    let scan_folder_path = path_to_stored_string(scan_folder_path);
    let media_files = app
        .services
        .library
        .media_files
        .list_media_file_summaries_for_title(&title.id)
        .await?;
    Ok(!media_files.is_empty()
        && media_files.iter().all(|media_file| {
            crate::title_folder_rules::stored_path_is_inside_folder(
                &scan_folder_path,
                &media_file.file_path,
            )
        }))
}

async fn claim_series_candidate_folder(
    app: &AppUseCase,
    title: &mut Title,
    candidate: &PreparedSeriesLibraryScanCandidate,
) -> AppResult<()> {
    let folder_path = series_title_folder_for_candidate(title, &candidate.folder_path);
    crate::folder_ownership::claim_title_folder_for_scan_if_missing(app, title, &folder_path).await
}

/// The folder the scan works in for a title that
/// [`prepare_series_title_for_candidate`] accepted for `candidate_folder`.
///
/// A scanned folder that differs from the recorded one only by letter case
/// got past preparation only because both spellings are one directory, so
/// the title keeps the spelling its media rows are stored under. Claims,
/// walks and probes use that spelling; the scanned spelling would be refused
/// by the case-sensitive ownership checks and would read every stored file as
/// new.
fn series_title_folder_for_candidate(title: &Title, candidate_folder: &Path) -> std::path::PathBuf {
    match crate::folder_ownership::title_folder_path(title) {
        Some(recorded)
            if crate::stored_paths::paths_match_ignoring_case(
                recorded,
                &path_to_stored_string(candidate_folder),
            ) =>
        {
            stored_path_to_path_buf(recorded)
        }
        _ => candidate_folder.to_path_buf(),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "series candidate preparation needs its scan context, the run's library, and the title together"
)]
async fn prepare_series_title_for_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: Option<&str>,
    title: &mut Title,
    candidate: &PreparedSeriesLibraryScanCandidate,
) -> AppResult<Option<LibraryScanUnmatchedItem>> {
    if crate::folder_ownership::title_owns_another_folder(title, &candidate.folder_path)
        && !crate::folder_ownership::title_folder_is_case_variant_of(title, &candidate.folder_path)
            .await
        && !reclaim_stale_title_folder_for_scan(app, title, &candidate.folder_path).await?
    {
        crate::folder_ownership::unlink_title_media_in_folder(app, title, &candidate.folder_path)
            .await?;
        let item_path = candidate.item_path();
        let item_path = item_path.trim();
        let display_name = series_unmatched_display_name(candidate);
        let query = candidate.query.trim();
        let query = if query.is_empty() {
            display_name.as_str()
        } else {
            query
        };
        return persist_title_folder_ownership_conflict(
            app,
            facet,
            library_id,
            library_path,
            session_id,
            title,
            item_path,
            &display_name,
            query,
            candidate.year_hint,
        )
        .await
        .map(Some);
    }

    claim_series_candidate_folder(app, title, candidate).await?;
    heal_scanned_title_root_folder_id(app, library, title).await?;
    Ok(None)
}

/// Keep a scanned title's root id pointing at the root its folder is actually
/// under (#224). Evidence, not reassignment: the files are there.
pub(super) async fn heal_scanned_title_root_folder_id(
    app: &AppUseCase,
    library: Option<&Library>,
    title: &mut Title,
) -> AppResult<()> {
    const ENTRY: &crate::location::ownership_guard::GuardedEntry =
        &crate::location::ownership_guard::LIBRARY_SCAN_ENTRY;
    match library {
        // The pipeline loads the library once per run, so a title whose root id
        // is already right costs no query at all.
        Some(library) => {
            app.heal_title_root_folder_id_for_owned_folder_in_library(ENTRY, library, title)
                .await?;
        }
        None => {
            app.heal_title_root_folder_id_for_owned_folder(ENTRY, title)
                .await?;
        }
    }
    Ok(())
}

async fn persist_movie_title_folder_ownership_conflict(
    app: &AppUseCase,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: Option<&str>,
    title: &Title,
    candidate: &PreparedMovieLibraryScanCandidate,
) -> AppResult<LibraryScanUnmatchedItem> {
    let display_name = candidate.file.display_name.trim();
    let display_name = if display_name.is_empty() {
        candidate.file.path.as_str()
    } else {
        display_name
    };
    let query = candidate.query.trim();
    let query = if query.is_empty() {
        display_name
    } else {
        query
    };
    if let Some(folder_path) = scanned_movie_entry_folder_path(
        Path::new(library_path),
        &candidate.file.path,
        candidate.representative_is_directory,
    ) {
        crate::folder_ownership::unlink_title_media_in_folder(
            app,
            title,
            &stored_path_to_path_buf(&folder_path),
        )
        .await?;
    }
    persist_title_folder_ownership_conflict(
        app,
        facet,
        library_id,
        library_path,
        session_id,
        title,
        &candidate.file.path,
        display_name,
        query,
        candidate.year_hint,
    )
    .await
}

fn movie_scan_folder_conflicts(
    canonical_folder_path: Option<&str>,
    scan_folder_path: Option<&str>,
) -> bool {
    let canonical_folder_path =
        normalize_title_folder_path(canonical_folder_path.map(ToString::to_string));
    let scan_folder_path = normalize_title_folder_path(scan_folder_path.map(ToString::to_string));
    matches!(
        (canonical_folder_path, scan_folder_path),
        (Some(canonical), Some(scan))
            if !crate::stored_paths::folder_paths_match(&canonical, &scan)
    )
}

fn scanned_movie_entry_folder_path(
    scan_root: &Path,
    representative_path: &str,
    representative_is_directory: bool,
) -> Option<String> {
    let representative_path = representative_path.trim();
    if representative_path.is_empty() {
        return None;
    }

    let item_path = stored_path_to_path_buf(representative_path);
    let boundary = if representative_is_directory {
        item_path.as_path()
    } else {
        item_path.parent()?
    };
    crate::title_folder_rules::path_is_strictly_within(
        &path_to_stored_string(boundary),
        &path_to_stored_string(scan_root),
    )
    .then(|| path_to_stored_string(boundary))
}

async fn sync_movie_title_folder_path_for_scan(
    app: &AppUseCase,
    library: Option<&Library>,
    title: &mut Title,
    scan_root: &Path,
    representative_path: &str,
    representative_is_directory: bool,
) -> AppResult<(Option<String>, Option<String>)> {
    sync_movie_title_folder_path_for_scan_with_evidence(
        app,
        library,
        title,
        scan_root,
        representative_path,
        representative_is_directory,
        None,
    )
    .await
}

async fn sync_movie_title_folder_path_for_scan_with_evidence(
    app: &AppUseCase,
    library: Option<&Library>,
    title: &mut Title,
    scan_root: &Path,
    representative_path: &str,
    representative_is_directory: bool,
    evidence: Option<&crate::library_discovery::DiscoveredBoundaryEvidence>,
) -> AppResult<(Option<String>, Option<String>)> {
    let synced = sync_movie_title_folder_path_for_scan_inner(
        app,
        title,
        scan_root,
        representative_path,
        representative_is_directory,
        evidence,
    )
    .await?;
    heal_scanned_title_root_folder_id(app, library, title).await?;
    Ok(synced)
}

async fn sync_movie_title_folder_path_for_scan_inner(
    app: &AppUseCase,
    title: &mut Title,
    scan_root: &Path,
    representative_path: &str,
    representative_is_directory: bool,
    evidence: Option<&crate::library_discovery::DiscoveredBoundaryEvidence>,
) -> AppResult<(Option<String>, Option<String>)> {
    let scan_folder_path = scanned_movie_entry_folder_path(
        scan_root,
        representative_path,
        representative_is_directory,
    );
    let current_folder_path = normalize_title_folder_path(title.folder_path.clone());

    if let Some(current_folder_path) = current_folder_path {
        if let Some(folder_path) = scan_folder_path.as_deref()
            && !crate::stored_paths::folder_paths_match(&current_folder_path, folder_path)
            && reclaim_stale_title_folder_for_scan(
                app,
                title,
                &stored_path_to_path_buf(folder_path),
            )
            .await?
        {
            return Ok((
                normalize_title_folder_path(title.folder_path.clone()),
                scan_folder_path,
            ));
        }
        if let Some(folder_path) = scan_folder_path.as_deref()
            && crate::stored_paths::folder_paths_match(&current_folder_path, folder_path)
        {
            crate::folder_ownership::adopt_recorded_folder_links(
                app,
                &stored_path_to_path_buf(folder_path),
            )
            .await?;
        }
        return Ok((Some(current_folder_path), scan_folder_path));
    }

    let Some(folder_path) = scan_folder_path.as_deref() else {
        return Ok((None, scan_folder_path));
    };

    crate::folder_ownership::claim_title_folder_for_scan_with_evidence(
        app,
        title,
        &stored_path_to_path_buf(folder_path),
        evidence,
    )
    .await?;

    Ok((
        normalize_title_folder_path(title.folder_path.clone()),
        scan_folder_path,
    ))
}

fn sync_existing_title_folder_path_in_memory(existing_titles: &mut [Title], title: &Title) {
    if let Some(existing) = existing_titles
        .iter_mut()
        .find(|existing| existing.id == title.id)
    {
        existing.folder_path = title.folder_path.clone();
    }
}

fn find_existing_movie_title_index(
    candidate: &PreparedMovieLibraryScanCandidate,
    existing_titles: &[Title],
    existing_titles_by_name: &TitleNameIndex,
    existing_titles_by_tvdb_id: &HashMap<String, usize>,
    existing_titles_by_imdb_id: &HashMap<String, usize>,
    existing_titles_by_tmdb_id: &HashMap<String, usize>,
) -> Option<usize> {
    if let Some(identity_hint) = candidate
        .identity_hint
        .as_ref()
        .filter(|hint| hint.is_external_import_hint())
    {
        if let Some(tmdb_id) = identity_hint.tmdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tmdb_id.get(tmdb_id)
        {
            return Some(index);
        }
        if let Some(imdb_id) = identity_hint.imdb_id.as_deref()
            && let Some(&index) = existing_titles_by_imdb_id.get(imdb_id)
        {
            return Some(index);
        }
        if let Some(tvdb_id) = identity_hint.tvdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
        {
            return Some(index);
        }
        return None;
    }

    if let Some(tvdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.tvdb_id.as_deref())
        && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
    {
        return Some(index);
    }

    if let Some(nfo_imdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.imdb_id.as_deref())
        .and_then(crate::normalize::normalize_imdb_id)
        && let Some(&index) = existing_titles_by_imdb_id.get(&nfo_imdb_id)
    {
        return Some(index);
    }

    if let Some(nfo_tmdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.tmdb_id.as_deref())
        .map(str::to_string)
        && let Some(&index) = existing_titles_by_tmdb_id.get(&nfo_tmdb_id)
    {
        return Some(index);
    }

    if let Some(parsed_imdb_id) = candidate
        .parsed_release
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
        && let Some(&index) = existing_titles_by_imdb_id.get(&parsed_imdb_id)
    {
        return Some(index);
    }

    if let Some(parsed_tmdb_id) = candidate.parsed_release.tmdb_id.as_deref()
        && let Some(&index) = existing_titles_by_tmdb_id.get(parsed_tmdb_id)
    {
        return Some(index);
    }

    // An entry that names an external id binds only through that id. A file
    // inside a tagged folder carries the folder's id on its hint alone.
    if let Some(identity_hint) = candidate
        .identity_hint
        .as_ref()
        .filter(|hint| hint.has_external_ids())
    {
        if let Some(tmdb_id) = identity_hint.tmdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tmdb_id.get(tmdb_id)
        {
            return Some(index);
        }
        if let Some(imdb_id) = identity_hint
            .imdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_imdb_id)
            && let Some(&index) = existing_titles_by_imdb_id.get(&imdb_id)
        {
            return Some(index);
        }
        if let Some(tvdb_id) = identity_hint.tvdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
        {
            return Some(index);
        }
        return None;
    }

    candidate.query_variants.iter().find_map(|query_variant| {
        let normalized = crate::title_matching::canonical_lookup_key(query_variant);
        pick_same_name_title_index(
            existing_titles_by_name.get(&normalized)?,
            existing_titles,
            candidate.year_hint,
            |title| title_folder_contains_stored_path(title, &candidate.file.path),
        )
    })
}

/// Among the same-name titles under one name key, the one a scanned path
/// belongs to: it must be year-compatible, and when several are, the title
/// whose owned folder already contains the path wins — a title owns exactly one
/// folder, so binding to a same-name sibling could only end as "already owns
/// another folder". Otherwise the first compatible title.
fn pick_same_name_title_index(
    indexes: &[usize],
    existing_titles: &[Title],
    year_hint: Option<u32>,
    owns_scanned_path: impl Fn(&Title) -> bool,
) -> Option<usize> {
    let mut first_compatible = None;
    for &index in indexes {
        let Some(title) = existing_titles.get(index) else {
            continue;
        };
        if !title_year_compatible(title, year_hint) {
            continue;
        }
        if owns_scanned_path(title) {
            return Some(index);
        }
        first_compatible.get_or_insert(index);
    }
    first_compatible
}

fn title_folder_contains_stored_path(title: &Title, path: &str) -> bool {
    normalize_title_folder_path(title.folder_path.clone())
        .is_some_and(|folder| crate::stored_paths::stored_path_is_within_folder(&folder, path))
}

fn validate_owned_series_import_identity(
    candidate: &PreparedSeriesLibraryScanCandidate,
    owner: &Title,
) -> AppResult<()> {
    let Some(hint) = candidate
        .identity_hint
        .as_ref()
        .filter(|hint| hint.is_external_import_hint())
    else {
        return Ok(());
    };
    if series_identity_conflicts(hint, owner) {
        return Err(AppError::validation_refused(
            crate::LibraryReason::FolderOwnershipConflict,
            "Imported identity conflicts with the existing folder owner; resolve the title identity before scanning.",
        ));
    }
    Ok(())
}

/// Whether `title` carries another provider id where the hint names one.
///
/// An id the title lacks is incomplete metadata, not a conflicting identity.
/// AniDB, MyAnimeList and AniList ids are judged only when the hint names no
/// TVDB, IMDb or TMDB id: they are then the whole identity, while a TVDB
/// series legitimately spans several of them.
fn series_identity_conflicts(
    hint: &crate::library_scan_metadata::MetadataIdentityHint,
    title: &Title,
) -> bool {
    let conflicts = |provider: ExternalIdProvider, expected: &str| {
        let mut stored = title
            .external_ids
            .iter()
            .filter(|id| ExternalIdProvider::parse(&id.source) == Some(provider))
            .peekable();
        stored.peek().is_some() && !stored.any(|id| id.value == expected)
    };
    let primary_ids = [
        (ExternalIdProvider::Tvdb, hint.tvdb_id.as_deref()),
        (ExternalIdProvider::Imdb, hint.imdb_id.as_deref()),
        (ExternalIdProvider::Tmdb, hint.tmdb_id.as_deref()),
    ];
    if primary_ids.iter().any(|(_, expected)| expected.is_some()) {
        return primary_ids
            .into_iter()
            .any(|(provider, expected)| expected.is_some_and(|id| conflicts(provider, id)));
    }
    hint.other_ids
        .iter()
        .any(|id| conflicts(id.provider, &id.value))
}

fn find_existing_series_title_index(
    candidate: &PreparedSeriesLibraryScanCandidate,
    existing_titles: &[Title],
    existing_titles_by_name: &TitleNameIndex,
    existing_titles_by_tvdb_id: &HashMap<String, usize>,
    existing_titles_by_imdb_id: &HashMap<String, usize>,
    existing_titles_by_tmdb_id: &HashMap<String, usize>,
    existing_titles_by_provider_id: &SeriesProviderIdIndex,
) -> Option<usize> {
    if let Some(identity_hint) = candidate
        .identity_hint
        .as_ref()
        .filter(|hint| hint.is_external_import_hint())
    {
        if let Some(tvdb_id) = identity_hint.tvdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
        {
            return Some(index);
        }
        if let Some(imdb_id) = identity_hint.imdb_id.as_deref()
            && let Some(&index) = existing_titles_by_imdb_id.get(imdb_id)
        {
            return Some(index);
        }
        if let Some(tmdb_id) = identity_hint.tmdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tmdb_id.get(tmdb_id)
        {
            return Some(index);
        }
        return series_title_index_by_provider_ids(
            &identity_hint.other_ids,
            existing_titles_by_provider_id,
        )
        .filter(|index| {
            existing_titles
                .get(*index)
                .is_some_and(|title| !series_identity_conflicts(identity_hint, title))
        });
    }

    if let Some(tvdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.tvdb_id.as_deref())
        && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
    {
        return Some(index);
    }

    if let Some(nfo_imdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.imdb_id.as_deref())
        .and_then(crate::normalize::normalize_imdb_id)
        && let Some(&index) = existing_titles_by_imdb_id.get(&nfo_imdb_id)
    {
        return Some(index);
    }

    if let Some(nfo_tmdb_id) = candidate
        .nfo_meta
        .as_ref()
        .and_then(|meta| meta.tmdb_id.as_deref())
        .map(str::to_string)
        && let Some(&index) = existing_titles_by_tmdb_id.get(&nfo_tmdb_id)
    {
        return Some(index);
    }

    // An entry that names an external id binds only through that id.
    if let Some(identity_hint) = candidate
        .identity_hint
        .as_ref()
        .filter(|hint| hint.has_external_ids())
    {
        if let Some(tvdb_id) = identity_hint.tvdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tvdb_id.get(tvdb_id)
        {
            return Some(index);
        }
        if let Some(imdb_id) = identity_hint
            .imdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_imdb_id)
            && let Some(&index) = existing_titles_by_imdb_id.get(&imdb_id)
        {
            return Some(index);
        }
        if let Some(tmdb_id) = identity_hint.tmdb_id.as_deref()
            && let Some(&index) = existing_titles_by_tmdb_id.get(tmdb_id)
        {
            return Some(index);
        }
        return series_title_index_by_provider_ids(
            &identity_hint.other_ids,
            existing_titles_by_provider_id,
        )
        .filter(|index| {
            existing_titles
                .get(*index)
                .is_some_and(|title| !series_identity_conflicts(identity_hint, title))
        });
    }

    candidate
        .title_match_candidates
        .iter()
        .find_map(|name_key| {
            pick_same_name_title_index(
                existing_titles_by_name.get(name_key)?,
                existing_titles,
                candidate.year_hint,
                |title| crate::folder_ownership::title_owns_folder(title, &candidate.folder_path),
            )
        })
}

async fn load_existing_title_for_media_file_path(
    app: &AppUseCase,
    file_path: &str,
) -> AppResult<Option<Title>> {
    let Some(existing_media_file) = app
        .services
        .library
        .media_files
        .get_media_file_summary_by_path(file_path)
        .await?
    else {
        return Ok(None);
    };

    app.services
        .catalog
        .titles
        .get_by_id(&existing_media_file.title_id)
        .await
}

enum MovieCandidateResolution {
    Ready(Box<Title>),
    Skipped,
    Unresolved(Box<PreparedMovieLibraryScanCandidate>),
}

enum MovieMetadataResolution {
    Ready(Title),
    ReadyCreated { index: usize, title: Title },
    CreateFailed(AppError),
    Unmatched,
}

/// Ask the catalog whether a title about to be created by a scan could claim
/// `folder_path`, so a refused claim leaves no folder-less title behind.
async fn check_new_scan_title_folder(app: &AppUseCase, folder_path: String) -> AppResult<()> {
    app.services
        .catalog
        .titles
        .check_title_folder_writes(&[crate::TitleFolderWrite::assign(
            scryer_domain::Id::new().0,
            folder_path,
        )
        .expecting(None)])
        .await
}

/// Create a scan-discovered title on the root the scan actually walked.
///
/// `library_path` is the configured scan path of this pipeline run, so the
/// root containing it is the root the candidate's files live under. Leaving
/// `root_folder_id` unset would fall back to the library's *default* root
/// (#224), which then makes every later rename propose a cross-root move.
pub(crate) async fn create_title_without_hydration_for_library_scan(
    app: &AppUseCase,
    actor: &User,
    library_id: &str,
    library_path: &str,
    mut request: NewTitle,
) -> AppResult<CreateTitleOutcome> {
    if request.root_folder_id.is_none() {
        request.root_folder_id = app
            .library_root_folder_id_containing_path(library_id, library_path)
            .await?;
        if request.root_folder_id.is_none() {
            tracing::debug!(
                library_id,
                library_path,
                "library scan path lies under no configured root; the new title keeps the library default root"
            );
        }
    }
    // The candidate's linked folders are checked only now, after every check
    // on the new title has passed, and converted once a title records the
    // folder that holds them.
    crate::library::linked_adoption::adopt_pending(app, None).await?;
    let created = app
        .create_title_without_hydration_after_library_authorization(
            actor,
            request,
            library_id.to_string(),
        )
        .await?;
    if let Some(folder) = created
        .title
        .folder_path
        .as_deref()
        .filter(|folder| !folder.is_empty())
    {
        let folder = crate::stored_paths::stored_path_to_path_buf(folder);
        if let Err(error) = crate::library::linked_adoption::convert_adopted(Some(&folder)).await {
            tracing::warn!(
                folder = %folder.display(),
                error = %error,
                "a new title recorded its folder, but a linked folder in it stays a link"
            );
        }
    }
    Ok(created)
}

pub(super) fn movie_title_work(
    title: Title,
    pre_scanned_files: Vec<LibraryFile>,
    mode: LibraryScanTitleWalkMode,
    cleanup: LibraryScanMovieCleanupContext,
    created_in_scan: bool,
) -> LibraryScanTitleWork {
    LibraryScanTitleWork {
        title,
        facet_plan: LibraryScanTitleFacetPlan::Movie(cleanup),
        scope: LibraryScanTitleWorkScope::ScopedFiles(pre_scanned_files),
        mode,
        created_in_scan,
        judge_library_layout: true,
        linked_folders: Vec::new(),
    }
}

fn movie_cleanup_context(
    canonical_folder_path: Option<String>,
    scan_folder_path: Option<String>,
) -> LibraryScanMovieCleanupContext {
    LibraryScanMovieCleanupContext {
        canonical_folder_path,
        scan_folder_path,
        ..Default::default()
    }
}

fn merge_default_movie_title_work(
    executor: &mut dyn LibraryScanTitleWorkQueue,
    title: Title,
    discovered_files: Vec<LibraryFile>,
    mode: LibraryScanTitleWalkMode,
    cleanup: LibraryScanMovieCleanupContext,
    created_in_scan: bool,
) -> bool {
    executor.enqueue(movie_title_work(
        title,
        discovered_files,
        mode,
        cleanup,
        created_in_scan,
    ))
}

fn merge_movie_refresh_title_work(
    executor: &mut dyn LibraryScanTitleWorkQueue,
    title: Title,
    scope: LibraryScanTitleWorkScope,
    mode: LibraryScanTitleWalkMode,
    cleanup: LibraryScanMovieCleanupContext,
    created_in_scan: bool,
) -> bool {
    executor.enqueue(LibraryScanTitleWork {
        title,
        facet_plan: LibraryScanTitleFacetPlan::Movie(cleanup),
        scope,
        mode,
        created_in_scan,
        judge_library_layout: true,
        linked_folders: Vec::new(),
    })
}

fn movie_refresh_title_work_scope(
    scan_folder_path: Option<&str>,
    discovered_files: Vec<LibraryFile>,
) -> LibraryScanTitleWorkScope {
    if scan_folder_path.is_some() && discovered_files.is_empty() {
        LibraryScanTitleWorkScope::FullFolder
    } else {
        LibraryScanTitleWorkScope::ScopedFiles(discovered_files)
    }
}

pub(super) fn episodic_title_work(
    title: Title,
    pre_scanned_files: Vec<LibraryFile>,
    mode: LibraryScanTitleWalkMode,
    created_in_scan: bool,
) -> LibraryScanTitleWork {
    LibraryScanTitleWork {
        title,
        facet_plan: LibraryScanTitleFacetPlan::Episodic,
        scope: LibraryScanTitleWorkScope::ScopedFiles(pre_scanned_files),
        mode,
        created_in_scan,
        judge_library_layout: true,
        linked_folders: Vec::new(),
    }
}

fn deferred_episodic_title_work(
    title: Title,
    mode: LibraryScanTitleWalkMode,
    created_in_scan: bool,
) -> LibraryScanTitleWork {
    LibraryScanTitleWork {
        title,
        facet_plan: LibraryScanTitleFacetPlan::Episodic,
        scope: LibraryScanTitleWorkScope::FullFolder,
        mode,
        created_in_scan,
        judge_library_layout: true,
        linked_folders: Vec::new(),
    }
}

/// Walk a title folder for progress metrics, re-verifying an empty result.
///
/// A walk that comes back with no media files is not proof that the folder
/// holds none: a shared-folder mount under concurrent readdir load answers a
/// directory read with an empty listing and no error, which silently imported
/// whole shows with zero files. An empty result is therefore re-walked once
/// before it is accepted.
pub(super) async fn scan_episodic_title_directory_for_progress_metrics(
    library_scanner: Arc<dyn LibraryScanner>,
    folder_path: &Path,
) -> AppResult<LibraryDirectoryScanResult> {
    let target = path_to_stored_string(folder_path);
    let result = library_scanner
        .scan_directory_for_progress_with_metrics(target.as_str())
        .await?;
    if !result.files.is_empty() {
        return Ok(result);
    }

    let verification = library_scanner
        .scan_directory_for_progress_with_metrics(target.as_str())
        .await?;
    if !verification.files.is_empty() {
        tracing::warn!(
            path = %target,
            files = verification.files.len(),
            "title folder walk reported no media files; a re-walk found some and is used instead"
        );
    }
    Ok(verification)
}

#[expect(
    clippy::too_many_arguments,
    reason = "series work merging needs the scan's title index, the run's library, and executor state together"
)]
async fn merge_series_title_work_for_index(
    app: &AppUseCase,
    library: Option<&Library>,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut [Title],
    index: usize,
    folder_path: &Path,
    mode: LibraryScanTitleWalkMode,
    created_in_scan: bool,
) -> AppResult<()> {
    let folder_path = series_title_folder_for_candidate(&existing_titles[index], folder_path);
    crate::folder_ownership::claim_title_folder_for_scan_if_missing(
        app,
        &mut existing_titles[index],
        &folder_path,
    )
    .await?;
    heal_scanned_title_root_folder_id(app, library, &mut existing_titles[index]).await?;
    executor.enqueue(deferred_episodic_title_work(
        existing_titles[index].clone(),
        mode,
        created_in_scan,
    ));
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "series title insertion updates shared indexes and executor state together"
)]
async fn append_series_title_and_merge_work(
    app: &AppUseCase,
    library: Option<&Library>,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    existing_titles_by_provider_id: &mut SeriesProviderIdIndex,
    title: Title,
    folder_path: &Path,
    mode: LibraryScanTitleWalkMode,
    created_in_scan: bool,
) -> AppResult<usize> {
    let index = append_series_title(
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
        existing_titles_by_provider_id,
        title,
    );
    merge_series_title_work_for_index(
        app,
        library,
        executor,
        existing_titles,
        index,
        folder_path,
        mode,
        created_in_scan,
    )
    .await?;
    Ok(index)
}

async fn resolve_movie_scan_candidate(
    candidate: PreparedMovieLibraryScanCandidate,
    existing_titles: &mut [Title],
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
) -> AppResult<MovieCandidateResolution> {
    if let Some(index) = find_existing_movie_title_index(
        &candidate,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
    ) {
        return Ok(MovieCandidateResolution::Ready(Box::new(
            existing_titles[index].clone(),
        )));
    }

    if !candidate.metadata_lookup_attempted {
        return Ok(MovieCandidateResolution::Skipped);
    }

    Ok(MovieCandidateResolution::Unresolved(Box::new(candidate)))
}

#[expect(
    clippy::too_many_arguments,
    reason = "metadata matches update the same in-memory title indexes and creation context together"
)]
async fn resolve_movie_metadata_match(
    app: &AppUseCase,
    actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    candidate: &PreparedMovieLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_smg_id: &mut HashMap<String, usize>,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
) -> AppResult<MovieMetadataResolution> {
    let selected_metadata =
        select_movie_metadata_from_batch_results(candidate, batch_search_results)?;
    let Some(selected) = selected_metadata else {
        return Ok(MovieMetadataResolution::Unmatched);
    };

    if let Some(index) = find_existing_movie_title_index_for_metadata_match(
        &selected,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_smg_id,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
        MetadataMatchNameFallback::for_candidate(
            candidate.identity_hint.as_ref(),
            candidate.year_hint,
        ),
    ) {
        return Ok(MovieMetadataResolution::Ready(
            existing_titles[index].clone(),
        ));
    }

    let new_title = build_new_title_from_metadata_match(facet, &selected);
    if candidate.representative_is_directory
        && let Err(error) = crate::library_discovery::verify_new_scan_title_boundary_with_evidence(
            Path::new(&candidate.file.path),
            &new_title,
            candidate.boundary_evidence.as_ref(),
        )
        .await
    {
        return Ok(MovieMetadataResolution::CreateFailed(error));
    }
    // The new title claims the folder it was found in; refuse here, before the
    // title exists, when the catalog would refuse that claim.
    if let Some(folder_path) = scanned_movie_entry_folder_path(
        Path::new(library_path),
        &candidate.file.path,
        candidate.representative_is_directory,
    ) && let Err(error) = check_new_scan_title_folder(app, folder_path).await
    {
        return Ok(MovieMetadataResolution::CreateFailed(error));
    }

    match create_title_without_hydration_for_library_scan(
        app,
        actor,
        library_id,
        library_path,
        new_title,
    )
    .await
    {
        Ok(created) => {
            let was_created = !created.reused_existing;
            let created_title = created.title;
            let index = append_movie_title(
                existing_titles,
                existing_titles_by_name,
                existing_titles_by_smg_id,
                existing_titles_by_tvdb_id,
                existing_titles_by_imdb_id,
                existing_titles_by_tmdb_id,
                created_title.clone(),
            );
            Ok(if was_created {
                MovieMetadataResolution::ReadyCreated {
                    index,
                    title: created_title,
                }
            } else {
                MovieMetadataResolution::Ready(created_title)
            })
        }
        Err(error) => Ok(MovieMetadataResolution::CreateFailed(error)),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "movie full-scan processing coordinates shared scan state across a single candidate"
)]
pub(super) async fn process_movie_full_scan_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    _actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    coordinator: &LibraryScanCoordinator,
    candidate: PreparedMovieLibraryScanCandidate,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut [Title],
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
    _unmatched_items: &mut Vec<LibraryScanUnmatchedItem>,
) -> AppResult<Option<PreparedMovieLibraryScanCandidate>> {
    let discovered_files = candidate.discovered_files.clone();
    let item_path = normalize_library_scan_item_path(&candidate.file.path);
    let representative_path = candidate.file.path.clone();
    let representative_is_directory = candidate.representative_is_directory;
    let scan_root = Path::new(library_path);

    if let Some(mut title) =
        load_existing_title_for_media_file_path(app, &candidate.file.path).await?
    {
        let (canonical_folder_path, scan_folder_path) = sync_movie_title_folder_path_for_scan(
            app,
            library,
            &mut title,
            scan_root,
            &representative_path,
            representative_is_directory,
        )
        .await?;
        sync_existing_title_folder_path_in_memory(existing_titles, &title);
        if movie_scan_folder_conflicts(
            canonical_folder_path.as_deref(),
            scan_folder_path.as_deref(),
        ) {
            let conflict = persist_movie_title_folder_ownership_conflict(
                app,
                facet,
                library_id,
                library_path,
                Some(session_id),
                &title,
                &candidate,
            )
            .await?;
            _unmatched_items.push(conflict);
            summary.unmatched += 1;
            coordinator.mark_title_match_completed(1).await;
            return Ok(None);
        }
        let queued = merge_default_movie_title_work(
            executor,
            title,
            discovered_files,
            LibraryScanTitleWalkMode::Full,
            movie_cleanup_context(canonical_folder_path, scan_folder_path),
            false,
        );
        if queued {
            summary.matched += 1;
        }
        clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    let owned_folder_path = scanned_movie_entry_folder_path(
        scan_root,
        &representative_path,
        representative_is_directory,
    );
    if let Some((index, owned_folder_path)) = owned_folder_path.as_deref().and_then(|folder_path| {
        existing_titles
            .iter()
            .position(|title| {
                title.folder_path.as_deref().is_some_and(|owned| {
                    crate::stored_paths::folder_paths_match(owned, folder_path)
                })
            })
            .map(|index| (index, folder_path.to_string()))
    }) {
        let title = existing_titles[index].clone();
        // The title owns this folder: links in it left by an earlier
        // conversion are converted now.
        crate::folder_ownership::adopt_recorded_folder_links(
            app,
            &stored_path_to_path_buf(&owned_folder_path),
        )
        .await?;
        let queued = merge_default_movie_title_work(
            executor,
            title,
            discovered_files,
            LibraryScanTitleWalkMode::Full,
            movie_cleanup_context(Some(owned_folder_path.clone()), Some(owned_folder_path)),
            false,
        );
        if queued {
            summary.matched += 1;
        }
        clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    if !candidate.metadata_lookup_attempted {
        let display_name = candidate.file.display_name.trim();
        let display_name = if display_name.is_empty() {
            representative_path.as_str()
        } else {
            display_name
        };
        let query = candidate.query.trim();
        let query = if query.is_empty() {
            display_name
        } else {
            query
        };
        if let Err(error) = persist_ignored_library_scan_item(
            app,
            facet,
            library_id,
            IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: Some(session_id),
                library_path,
                item_path: &item_path,
                display_name,
                query,
                year_hint: candidate.year_hint,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                size_bytes: candidate.file.size_bytes,
            },
        )
        .await
        {
            warn!(
                item_path = %item_path,
                error = %error,
                "failed to persist unusable movie scan evidence"
            );
        }
        summary.skipped += 1;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    let pending_candidate = candidate.clone();
    match resolve_movie_scan_candidate(
        candidate,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
    )
    .await?
    {
        MovieCandidateResolution::Ready(title) => {
            let mut title = *title;
            let (canonical_folder_path, scan_folder_path) = sync_movie_title_folder_path_for_scan(
                app,
                library,
                &mut title,
                scan_root,
                &representative_path,
                representative_is_directory,
            )
            .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            if movie_scan_folder_conflicts(
                canonical_folder_path.as_deref(),
                scan_folder_path.as_deref(),
            ) {
                let conflict = persist_movie_title_folder_ownership_conflict(
                    app,
                    facet,
                    library_id,
                    library_path,
                    Some(session_id),
                    &title,
                    &pending_candidate,
                )
                .await?;
                _unmatched_items.push(conflict);
                summary.unmatched += 1;
                coordinator.mark_title_match_completed(1).await;
                return Ok(None);
            }
            let queued = merge_default_movie_title_work(
                executor,
                title,
                discovered_files,
                LibraryScanTitleWalkMode::Full,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                false,
            );
            if queued {
                summary.matched += 1;
            }
            clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
            coordinator.mark_title_match_completed(1).await;
            Ok(None)
        }
        MovieCandidateResolution::Skipped => {
            clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
            coordinator.mark_title_match_completed(1).await;
            Ok(None)
        }
        MovieCandidateResolution::Unresolved(candidate) => Ok(Some(*candidate)),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "series full-scan processing coordinates shared scan state across a single candidate"
)]
pub(super) async fn process_series_full_scan_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    _actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    coordinator: &LibraryScanCoordinator,
    candidate: PreparedSeriesLibraryScanCandidate,
    existing_titles: &mut [Title],
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    existing_titles_by_provider_id: &mut SeriesProviderIdIndex,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    summary: &mut LibraryScanSummary,
    _unmatched_items: &mut Vec<LibraryScanUnmatchedItem>,
) -> AppResult<Option<PreparedSeriesLibraryScanCandidate>> {
    let item_path = candidate.item_path().trim().to_string();
    if candidate.folder_name.as_deref().is_none() {
        if let Err(error) = persist_ignored_library_scan_item(
            app,
            facet,
            library_id,
            IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: Some(session_id),
                library_path,
                item_path: &item_path,
                display_name: &item_path,
                query: &item_path,
                year_hint: candidate.year_hint,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                // Series candidates are folder-shaped; no single file size.
                size_bytes: None,
            },
        )
        .await
        {
            warn!(
                item_path = %item_path,
                error = %error,
                "failed to persist unusable series scan evidence"
            );
        }
        summary.skipped += 1;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    let candidate_folder = candidate.folder_path.clone();
    if let Some(index) = existing_titles
        .iter()
        .position(|title| crate::folder_ownership::title_owns_folder(title, &candidate_folder))
    {
        validate_owned_series_import_identity(&candidate, &existing_titles[index])?;
        merge_series_title_work_for_index(
            app,
            library,
            executor,
            existing_titles,
            index,
            &candidate_folder,
            LibraryScanTitleWalkMode::Full,
            false,
        )
        .await?;
        summary.matched += 1;
        clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    if let Some(index) = find_existing_series_title_index(
        &candidate,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
        existing_titles_by_provider_id,
    ) {
        if let Some(conflict) = prepare_series_title_for_candidate(
            app,
            library,
            facet,
            library_id,
            library_path,
            Some(session_id),
            &mut existing_titles[index],
            &candidate,
        )
        .await?
        {
            summary.unmatched += 1;
            _unmatched_items.push(conflict);
            coordinator.mark_title_match_completed(1).await;
            return Ok(None);
        }
        merge_series_title_work_for_index(
            app,
            library,
            executor,
            existing_titles,
            index,
            &candidate_folder,
            LibraryScanTitleWalkMode::Full,
            false,
        )
        .await?;
        summary.matched += 1;
        clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    if !candidate.metadata_lookup_attempted {
        let display_name = candidate
            .folder_name
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or(item_path.as_str());
        let query = candidate.query.trim();
        let query = if query.is_empty() {
            display_name
        } else {
            query
        };
        if let Err(error) = persist_ignored_library_scan_item(
            app,
            facet,
            library_id,
            IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: Some(session_id),
                library_path,
                item_path: &item_path,
                display_name,
                query,
                year_hint: candidate.year_hint,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                // Series candidates are folder-shaped; no single file size.
                size_bytes: None,
            },
        )
        .await
        {
            warn!(
                item_path = %item_path,
                error = %error,
                "failed to persist unusable series scan evidence"
            );
        }
        summary.skipped += 1;
        coordinator.mark_title_match_completed(1).await;
        return Ok(None);
    }

    Ok(Some(candidate))
}

#[expect(
    clippy::too_many_arguments,
    reason = "resolved movie scan candidates update shared scan state, indexes, and reporting together"
)]
pub(super) async fn process_resolved_movie_full_scan_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    coordinator: &LibraryScanCoordinator,
    candidate: PreparedMovieLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_smg_id: &mut HashMap<String, usize>,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
    unmatched_items: &mut Vec<LibraryScanUnmatchedItem>,
) -> AppResult<()> {
    let discovered_files = candidate.discovered_files.clone();
    let scan_root = Path::new(library_path);
    match resolve_movie_metadata_match(
        app,
        actor,
        facet,
        library_id,
        library_path,
        &candidate,
        batch_search_results,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_smg_id,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
    )
    .await?
    {
        MovieMetadataResolution::Ready(mut title) => {
            let (canonical_folder_path, scan_folder_path) =
                sync_movie_title_folder_path_for_scan_with_evidence(
                    app,
                    library,
                    &mut title,
                    scan_root,
                    &candidate.file.path,
                    candidate.representative_is_directory,
                    candidate.boundary_evidence.as_ref(),
                )
                .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            if movie_scan_folder_conflicts(
                canonical_folder_path.as_deref(),
                scan_folder_path.as_deref(),
            ) {
                let conflict = persist_movie_title_folder_ownership_conflict(
                    app,
                    facet,
                    library_id,
                    library_path,
                    Some(session_id),
                    &title,
                    &candidate,
                )
                .await?;
                unmatched_items.push(conflict);
                summary.unmatched += 1;
                coordinator.mark_title_match_completed(1).await;
                return Ok(());
            }
            let queued = merge_default_movie_title_work(
                executor,
                title,
                discovered_files,
                LibraryScanTitleWalkMode::Full,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                false,
            );
            if queued {
                summary.matched += 1;
            }
            clear_library_scan_unmatched_item(app, facet, library_id, &candidate.file.path).await?;
            coordinator.mark_title_match_completed(1).await;
            Ok(())
        }
        MovieMetadataResolution::ReadyCreated { mut title, .. } => {
            let (canonical_folder_path, scan_folder_path) =
                sync_movie_title_folder_path_for_scan_with_evidence(
                    app,
                    library,
                    &mut title,
                    scan_root,
                    &candidate.file.path,
                    candidate.representative_is_directory,
                    candidate.boundary_evidence.as_ref(),
                )
                .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            let queued = merge_default_movie_title_work(
                executor,
                title,
                discovered_files,
                LibraryScanTitleWalkMode::Full,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                true,
            );
            if queued {
                summary.imported += 1;
                summary.matched += 1;
            }
            clear_library_scan_unmatched_item(app, facet, library_id, &candidate.file.path).await?;
            coordinator.mark_title_match_completed(1).await;
            Ok(())
        }
        // A refused linked folder is the caller's to record, as for series.
        MovieMetadataResolution::CreateFailed(error)
            if crate::library::linked_adoption::is_refusal(&error) =>
        {
            Err(error)
        }
        MovieMetadataResolution::CreateFailed(error) => {
            warn!(
                file = %candidate.file.path,
                query = %candidate.query,
                error = %error,
                "movie scan: failed to create title from search result"
            );
            let unmatched_item = build_movie_unmatched_scan_item(
                facet,
                library_id,
                session_id,
                library_path,
                &candidate,
                batch_search_results,
                Some(LibraryScanReason::TitleCreateFromSearchFailed),
                Some(error.to_string()),
            );
            persist_library_scan_unmatched_item(app, &unmatched_item).await?;
            unmatched_items.push(unmatched_item);
            summary.unmatched += 1;
            coordinator.mark_title_match_completed(1).await;
            Ok(())
        }
        MovieMetadataResolution::Unmatched => {
            let unmatched_item = build_movie_unmatched_scan_item(
                facet,
                library_id,
                session_id,
                library_path,
                &candidate,
                batch_search_results,
                None,
                None,
            );
            persist_library_scan_unmatched_item(app, &unmatched_item).await?;
            unmatched_items.push(unmatched_item);
            summary.unmatched += 1;
            coordinator.mark_title_match_completed(1).await;
            Ok(())
        }
    }
}

/// Per-candidate stage timings for resolved series candidates. Emitted once on
/// drop so every return path reports; stages that did not run stay at 0.
struct SeriesCandidateStageTiming {
    mode: &'static str,
    name: String,
    folder: String,
    started: std::time::Instant,
    existing_match: bool,
    boundary_verify_ms: f64,
    folder_check_ms: f64,
    create_ms: f64,
    prepare_ms: f64,
    merge_ms: f64,
    clear_unmatched_ms: f64,
    persist_unmatched_ms: f64,
    mark_completed_ms: f64,
    refresh_existing_match_ms: f64,
}

impl SeriesCandidateStageTiming {
    fn new(mode: &'static str, candidate: &PreparedSeriesLibraryScanCandidate) -> Self {
        Self {
            mode,
            name: candidate.query.clone(),
            folder: candidate.folder_path.display().to_string(),
            started: std::time::Instant::now(),
            existing_match: false,
            boundary_verify_ms: 0.0,
            folder_check_ms: 0.0,
            create_ms: 0.0,
            prepare_ms: 0.0,
            merge_ms: 0.0,
            clear_unmatched_ms: 0.0,
            persist_unmatched_ms: 0.0,
            mark_completed_ms: 0.0,
            refresh_existing_match_ms: 0.0,
        }
    }
}

fn elapsed_ms(started: std::time::Instant) -> f64 {
    started.elapsed().as_secs_f64() * 1000.0
}

impl Drop for SeriesCandidateStageTiming {
    fn drop(&mut self) {
        debug!(
            mode = self.mode,
            candidate = %self.name,
            folder = %self.folder,
            existing_match = self.existing_match,
            boundary_verify_ms = self.boundary_verify_ms,
            folder_check_ms = self.folder_check_ms,
            create_ms = self.create_ms,
            prepare_ms = self.prepare_ms,
            merge_ms = self.merge_ms,
            clear_unmatched_ms = self.clear_unmatched_ms,
            persist_unmatched_ms = self.persist_unmatched_ms,
            mark_completed_ms = self.mark_completed_ms,
            refresh_existing_match_ms = self.refresh_existing_match_ms,
            total_ms = elapsed_ms(self.started),
            "library scan series candidate stage timing"
        );
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "resolved series scan candidates update shared scan state, indexes, and reporting together"
)]
pub(super) async fn process_resolved_series_full_scan_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    coordinator: &LibraryScanCoordinator,
    candidate: PreparedSeriesLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    existing_titles_by_provider_id: &mut SeriesProviderIdIndex,
    summary: &mut LibraryScanSummary,
    unmatched_items: &mut Vec<LibraryScanUnmatchedItem>,
) -> AppResult<()> {
    let item_path = candidate.item_path().trim().to_string();
    let Some(folder_name) = candidate.folder_name.as_deref() else {
        if let Err(error) = persist_ignored_library_scan_item(
            app,
            facet,
            library_id,
            IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: Some(session_id),
                library_path,
                item_path: &item_path,
                display_name: &item_path,
                query: &item_path,
                year_hint: candidate.year_hint,
                reason_code: LibraryScanReason::SkippedUnusableTitleEvidence.into(),
                error_message: None,
                // Series candidates are folder-shaped; no single file size.
                size_bytes: None,
            },
        )
        .await
        {
            warn!(
                item_path = %item_path,
                error = %error,
                "failed to persist unusable resolved series scan evidence"
            );
        }
        summary.skipped += 1;
        coordinator.mark_title_match_completed(1).await;
        return Ok(());
    };
    let mut timing = SeriesCandidateStageTiming::new("full", &candidate);

    let selected_metadata =
        select_series_metadata_from_batch_results(&candidate, batch_search_results)?;
    let Some(selected) = selected_metadata else {
        debug!(
            folder = %folder_name,
            query = %candidate.query,
            "series scan: no metadata match"
        );
        let unmatched_item = build_series_unmatched_scan_item(
            facet,
            library_id,
            session_id,
            library_path,
            &candidate,
            batch_search_results,
            None,
            None,
        );
        let stage = std::time::Instant::now();
        persist_library_scan_unmatched_item(app, &unmatched_item).await?;
        timing.persist_unmatched_ms = elapsed_ms(stage);
        unmatched_items.push(unmatched_item);
        // A folder whose series the gateway is still collecting waits for the next
        // scan, which asks for it again; it has not failed to match.
        if series_id_lookup_reason(&candidate, batch_search_results)
            .is_some_and(AnimeIdLookupReason::is_held)
        {
            summary.skipped += 1;
        } else {
            summary.unmatched += 1;
        }
        let stage = std::time::Instant::now();
        coordinator.mark_title_match_completed(1).await;
        timing.mark_completed_ms = elapsed_ms(stage);
        return Ok(());
    };

    if let Some(index) = find_existing_series_title_index_for_metadata_match(
        &selected,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_provider_id,
        MetadataMatchNameFallback::for_candidate(
            candidate.identity_hint.as_ref(),
            candidate.year_hint,
        ),
    ) {
        timing.existing_match = true;
        let stage = std::time::Instant::now();
        let prepared = prepare_series_title_for_candidate(
            app,
            library,
            facet,
            library_id,
            library_path,
            Some(session_id),
            &mut existing_titles[index],
            &candidate,
        )
        .await?;
        timing.prepare_ms = elapsed_ms(stage);
        if let Some(conflict) = prepared {
            unmatched_items.push(conflict);
            summary.unmatched += 1;
            let stage = std::time::Instant::now();
            coordinator.mark_title_match_completed(1).await;
            timing.mark_completed_ms = elapsed_ms(stage);
            return Ok(());
        }
        let stage = std::time::Instant::now();
        merge_series_title_work_for_index(
            app,
            library,
            executor,
            existing_titles,
            index,
            &candidate.folder_path,
            LibraryScanTitleWalkMode::Full,
            false,
        )
        .await?;
        timing.merge_ms = elapsed_ms(stage);
        summary.matched += 1;
        let stage = std::time::Instant::now();
        clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
        timing.clear_unmatched_ms = elapsed_ms(stage);
        let stage = std::time::Instant::now();
        coordinator.mark_title_match_completed(1).await;
        timing.mark_completed_ms = elapsed_ms(stage);
        return Ok(());
    }

    let new_title = build_new_title_from_metadata_match(facet, &selected);
    // Validate the resolved boundary before creating even an unhydrated title.
    // A failed verification must not leave a catalog row behind.
    let stage = std::time::Instant::now();
    let boundary = crate::library_discovery::verify_new_scan_title_boundary(
        &candidate.folder_path,
        &new_title,
    )
    .await;
    timing.boundary_verify_ms = elapsed_ms(stage);
    if let Err(error) = boundary {
        let item = build_series_unmatched_scan_item(
            facet,
            library_id,
            session_id,
            library_path,
            &candidate,
            batch_search_results,
            Some(LibraryScanReason::TitleFolderBoundaryUnresolved),
            Some(error.to_string()),
        );
        let stage = std::time::Instant::now();
        persist_library_scan_unmatched_item(app, &item).await?;
        timing.persist_unmatched_ms = elapsed_ms(stage);
        unmatched_items.push(item);
        summary.unmatched += 1;
        let stage = std::time::Instant::now();
        coordinator.mark_title_match_completed(1).await;
        timing.mark_completed_ms = elapsed_ms(stage);
        return Ok(());
    }

    let stage = std::time::Instant::now();
    let folder_check =
        check_new_scan_title_folder(app, path_to_stored_string(&candidate.folder_path)).await;
    timing.folder_check_ms = elapsed_ms(stage);
    let created = match folder_check {
        Ok(()) => {
            let stage = std::time::Instant::now();
            let created = create_title_without_hydration_for_library_scan(
                app,
                actor,
                library_id,
                library_path,
                new_title,
            )
            .await;
            timing.create_ms = elapsed_ms(stage);
            created
        }
        Err(error) => Err(error),
    };
    match created {
        Ok(created) => {
            let was_created = !created.reused_existing;
            let mut created_title = created.title;
            let stage = std::time::Instant::now();
            let prepared = prepare_series_title_for_candidate(
                app,
                library,
                facet,
                library_id,
                library_path,
                Some(session_id),
                &mut created_title,
                &candidate,
            )
            .await?;
            timing.prepare_ms = elapsed_ms(stage);
            if let Some(conflict) = prepared {
                unmatched_items.push(conflict);
                summary.unmatched += 1;
                let stage = std::time::Instant::now();
                coordinator.mark_title_match_completed(1).await;
                timing.mark_completed_ms = elapsed_ms(stage);
                return Ok(());
            }
            let candidate_folder = candidate.folder_path.clone();
            let stage = std::time::Instant::now();
            append_series_title_and_merge_work(
                app,
                library,
                executor,
                existing_titles,
                existing_titles_by_name,
                existing_titles_by_tvdb_id,
                existing_titles_by_imdb_id,
                existing_titles_by_tmdb_id,
                existing_titles_by_provider_id,
                created_title,
                &candidate_folder,
                LibraryScanTitleWalkMode::Full,
                was_created,
            )
            .await?;
            timing.merge_ms = elapsed_ms(stage);
            if was_created {
                summary.imported += 1;
            }
            summary.matched += 1;
            let stage = std::time::Instant::now();
            clear_library_scan_unmatched_item(app, facet, library_id, &item_path).await?;
            timing.clear_unmatched_ms = elapsed_ms(stage);
            let stage = std::time::Instant::now();
            coordinator.mark_title_match_completed(1).await;
            timing.mark_completed_ms = elapsed_ms(stage);
        }
        // A refused linked folder is the caller's to record, as for movies.
        Err(error) if crate::library::linked_adoption::is_refusal(&error) => {
            return Err(error);
        }
        Err(error) => {
            warn!(
                folder = %folder_name,
                tvdb_id = %selected.tvdb_id,
                error = %error,
                "series scan: failed to create title from search"
            );
            let unmatched_item = build_series_unmatched_scan_item(
                facet,
                library_id,
                session_id,
                library_path,
                &candidate,
                batch_search_results,
                Some(LibraryScanReason::TitleCreateFromSearchFailed),
                Some(error.to_string()),
            );
            let stage = std::time::Instant::now();
            persist_library_scan_unmatched_item(app, &unmatched_item).await?;
            timing.persist_unmatched_ms = elapsed_ms(stage);
            unmatched_items.push(unmatched_item);
            summary.unmatched += 1;
            let stage = std::time::Instant::now();
            coordinator.mark_title_match_completed(1).await;
            timing.mark_completed_ms = elapsed_ms(stage);
        }
    }

    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "series refresh matching carries scan identity, indexing, and work queue state"
)]
async fn refresh_existing_series_title_match(
    app: &AppUseCase,
    library: Option<&Library>,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    title: &mut Title,
    index: usize,
    candidate: &PreparedSeriesLibraryScanCandidate,
    existing_titles_by_folder_path: &mut HashMap<String, usize>,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    summary: &mut LibraryScanSummary,
) -> AppResult<()> {
    if prepare_series_title_for_candidate(
        app,
        library,
        facet,
        library_id,
        library_path,
        Some(session_id),
        title,
        candidate,
    )
    .await?
    .is_some()
    {
        summary.unmatched += 1;
        return Ok(());
    }
    update_series_title_folder_path_index(existing_titles_by_folder_path, title, index);
    let folder_path = series_title_folder_for_candidate(title, &candidate.folder_path);
    maybe_probe_existing_series_title_for_background_refresh(
        app,
        title,
        &folder_path,
        session_id,
        executor,
        summary,
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "series refresh candidates need shared title indexes and executor state in one step"
)]
pub(super) async fn process_series_refresh_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    candidate: PreparedSeriesLibraryScanCandidate,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut [Title],
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    existing_titles_by_provider_id: &mut SeriesProviderIdIndex,
    existing_titles_by_folder_path: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
) -> AppResult<Option<PreparedSeriesLibraryScanCandidate>> {
    if candidate.folder_name.as_deref().is_none() {
        summary.skipped += 1;
        return Ok(None);
    }

    if let Some(index) = find_existing_series_title_index(
        &candidate,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
        existing_titles_by_provider_id,
    ) {
        refresh_existing_series_title_match(
            app,
            library,
            facet,
            library_id,
            library_path,
            session_id,
            &mut existing_titles[index],
            index,
            &candidate,
            existing_titles_by_folder_path,
            executor,
            summary,
        )
        .await?;
        return Ok(None);
    }

    // A folder named only by an id has no query text and is looked up by it.
    if !candidate.metadata_lookup_attempted {
        summary.skipped += 1;
        return Ok(None);
    }

    Ok(Some(candidate))
}

#[expect(
    clippy::too_many_arguments,
    reason = "resolved series refresh candidates update indexes and background work in one place"
)]
pub(super) async fn process_resolved_series_refresh_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    candidate: PreparedSeriesLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    existing_titles_by_provider_id: &mut SeriesProviderIdIndex,
    existing_titles_by_folder_path: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
) -> AppResult<()> {
    let Some(folder_name) = candidate.folder_name.as_deref() else {
        summary.skipped += 1;
        return Ok(());
    };
    let mut timing = SeriesCandidateStageTiming::new("refresh", &candidate);

    let selected_metadata =
        select_series_metadata_from_batch_results(&candidate, batch_search_results)?;
    let Some(selected) = selected_metadata else {
        if series_id_lookup_reason(&candidate, batch_search_results)
            .is_some_and(AnimeIdLookupReason::is_held)
        {
            summary.skipped += 1;
        } else {
            summary.unmatched += 1;
        }
        return Ok(());
    };

    if let Some(index) = find_existing_series_title_index_for_metadata_match(
        &selected,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_provider_id,
        MetadataMatchNameFallback::for_candidate(
            candidate.identity_hint.as_ref(),
            candidate.year_hint,
        ),
    ) {
        timing.existing_match = true;
        let stage = std::time::Instant::now();
        refresh_existing_series_title_match(
            app,
            library,
            facet,
            library_id,
            library_path,
            session_id,
            &mut existing_titles[index],
            index,
            &candidate,
            existing_titles_by_folder_path,
            executor,
            summary,
        )
        .await?;
        timing.refresh_existing_match_ms = elapsed_ms(stage);
        return Ok(());
    }

    let new_title = build_new_title_from_metadata_match(facet, &selected);
    let stage = std::time::Instant::now();
    let boundary = crate::library_discovery::verify_new_scan_title_boundary(
        &candidate.folder_path,
        &new_title,
    )
    .await;
    timing.boundary_verify_ms = elapsed_ms(stage);
    if let Err(error) = boundary {
        let item = build_series_unmatched_scan_item(
            facet,
            library_id,
            session_id,
            library_path,
            &candidate,
            batch_search_results,
            Some(LibraryScanReason::TitleFolderBoundaryUnresolved),
            Some(error.to_string()),
        );
        let stage = std::time::Instant::now();
        persist_library_scan_unmatched_item(app, &item).await?;
        timing.persist_unmatched_ms = elapsed_ms(stage);
        summary.unmatched += 1;
        return Ok(());
    }

    let stage = std::time::Instant::now();
    let folder_check =
        check_new_scan_title_folder(app, path_to_stored_string(&candidate.folder_path)).await;
    timing.folder_check_ms = elapsed_ms(stage);
    let created = match folder_check {
        Ok(()) => {
            let stage = std::time::Instant::now();
            let created = create_title_without_hydration_for_library_scan(
                app,
                actor,
                library_id,
                library_path,
                new_title,
            )
            .await;
            timing.create_ms = elapsed_ms(stage);
            created
        }
        Err(error) => Err(error),
    };
    match created {
        Ok(created) => {
            let was_created = !created.reused_existing;
            let mut created_title = created.title;
            let stage = std::time::Instant::now();
            let prepared = prepare_series_title_for_candidate(
                app,
                library,
                facet,
                library_id,
                library_path,
                Some(session_id),
                &mut created_title,
                &candidate,
            )
            .await?;
            timing.prepare_ms = elapsed_ms(stage);
            if prepared.is_some() {
                summary.unmatched += 1;
                return Ok(());
            }
            let stage = std::time::Instant::now();
            let index = append_series_title_and_merge_work(
                app,
                library,
                executor,
                existing_titles,
                existing_titles_by_name,
                existing_titles_by_tvdb_id,
                existing_titles_by_imdb_id,
                existing_titles_by_tmdb_id,
                existing_titles_by_provider_id,
                created_title,
                &candidate.folder_path,
                LibraryScanTitleWalkMode::Additive,
                was_created,
            )
            .await?;
            timing.merge_ms = elapsed_ms(stage);
            update_series_title_folder_path_index(
                existing_titles_by_folder_path,
                &existing_titles[index],
                index,
            );
            summary.matched += 1;
        }
        // A refused linked folder is the caller's to record, as for movies.
        Err(error) if crate::library::linked_adoption::is_refusal(&error) => {
            return Err(error);
        }
        Err(error) => {
            warn!(
                folder = %folder_name,
                tvdb_id = %selected.tvdb_id,
                error = %error,
                "background series refresh: failed to create title"
            );
            summary.unmatched += 1;
        }
    }

    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "movie refresh candidates need shared indexes, probe paths, and executor state together"
)]
pub(super) async fn process_movie_refresh_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    _actor: &User,
    library_id: &str,
    candidate: PreparedMovieLibraryScanCandidate,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut [Title],
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    root: &Path,
    existing_titles_by_probe_path: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
) -> AppResult<Option<PreparedMovieLibraryScanCandidate>> {
    let representative_path = candidate.file.path.clone();
    let representative_is_directory = candidate.representative_is_directory;
    let discovered_files = candidate.discovered_files.clone();
    let pending_candidate = candidate.clone();

    match resolve_movie_scan_candidate(
        candidate,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
    )
    .await?
    {
        MovieCandidateResolution::Ready(title) => {
            let mut title = *title;
            let (canonical_folder_path, scan_folder_path) = sync_movie_title_folder_path_for_scan(
                app,
                library,
                &mut title,
                root,
                &representative_path,
                representative_is_directory,
            )
            .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            if movie_scan_folder_conflicts(
                canonical_folder_path.as_deref(),
                scan_folder_path.as_deref(),
            ) {
                persist_movie_title_folder_ownership_conflict(
                    app,
                    &MediaFacet::Movie,
                    library_id,
                    &path_to_stored_string(root),
                    None,
                    &title,
                    &pending_candidate,
                )
                .await?;
                summary.unmatched += 1;
                return Ok(None);
            }
            if let Some(index) = existing_titles
                .iter()
                .position(|existing| existing.id == title.id)
            {
                update_movie_probe_path_index(
                    existing_titles_by_probe_path,
                    root,
                    &representative_path,
                    index,
                );
            }
            let scope =
                movie_refresh_title_work_scope(scan_folder_path.as_deref(), discovered_files);
            let queued = merge_movie_refresh_title_work(
                executor,
                title,
                scope,
                LibraryScanTitleWalkMode::Additive,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                false,
            );
            if queued {
                summary.matched += 1;
            }
            Ok(None)
        }
        MovieCandidateResolution::Skipped => Ok(None),
        MovieCandidateResolution::Unresolved(candidate) => Ok(Some(*candidate)),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "resolved movie refresh candidates update indexes and background work in one place"
)]
pub(super) async fn process_resolved_movie_refresh_candidate(
    app: &AppUseCase,
    library: Option<&Library>,
    actor: &User,
    library_id: &str,
    candidate: PreparedMovieLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    existing_titles: &mut Vec<Title>,
    existing_titles_by_name: &mut TitleNameIndex,
    existing_titles_by_smg_id: &mut HashMap<String, usize>,
    existing_titles_by_tvdb_id: &mut HashMap<String, usize>,
    existing_titles_by_imdb_id: &mut HashMap<String, usize>,
    existing_titles_by_tmdb_id: &mut HashMap<String, usize>,
    root: &Path,
    existing_titles_by_probe_path: &mut HashMap<String, usize>,
    summary: &mut LibraryScanSummary,
) -> AppResult<()> {
    let representative_path = candidate.file.path.clone();
    let representative_is_directory = candidate.representative_is_directory;
    let discovered_files = candidate.discovered_files.clone();
    match resolve_movie_metadata_match(
        app,
        actor,
        &MediaFacet::Movie,
        library_id,
        &path_to_stored_string(root),
        &candidate,
        batch_search_results,
        existing_titles,
        existing_titles_by_name,
        existing_titles_by_smg_id,
        existing_titles_by_tvdb_id,
        existing_titles_by_imdb_id,
        existing_titles_by_tmdb_id,
    )
    .await?
    {
        MovieMetadataResolution::Ready(mut title) => {
            let (canonical_folder_path, scan_folder_path) = sync_movie_title_folder_path_for_scan(
                app,
                library,
                &mut title,
                root,
                &representative_path,
                representative_is_directory,
            )
            .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            if movie_scan_folder_conflicts(
                canonical_folder_path.as_deref(),
                scan_folder_path.as_deref(),
            ) {
                persist_movie_title_folder_ownership_conflict(
                    app,
                    &MediaFacet::Movie,
                    library_id,
                    &path_to_stored_string(root),
                    None,
                    &title,
                    &candidate,
                )
                .await?;
                summary.unmatched += 1;
                return Ok(());
            }
            if let Some(index) = existing_titles
                .iter()
                .position(|existing| existing.id == title.id)
            {
                update_movie_probe_path_index(
                    existing_titles_by_probe_path,
                    root,
                    &representative_path,
                    index,
                );
            }
            let scope =
                movie_refresh_title_work_scope(scan_folder_path.as_deref(), discovered_files);
            let queued = merge_movie_refresh_title_work(
                executor,
                title,
                scope,
                LibraryScanTitleWalkMode::Additive,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                false,
            );
            if queued {
                summary.matched += 1;
            }
            Ok(())
        }
        MovieMetadataResolution::ReadyCreated { index, mut title } => {
            let (canonical_folder_path, scan_folder_path) = sync_movie_title_folder_path_for_scan(
                app,
                library,
                &mut title,
                root,
                &representative_path,
                representative_is_directory,
            )
            .await?;
            sync_existing_title_folder_path_in_memory(existing_titles, &title);
            update_movie_probe_path_index(
                existing_titles_by_probe_path,
                root,
                &representative_path,
                index,
            );
            let scope =
                movie_refresh_title_work_scope(scan_folder_path.as_deref(), discovered_files);
            let queued = merge_movie_refresh_title_work(
                executor,
                title,
                scope,
                LibraryScanTitleWalkMode::Additive,
                movie_cleanup_context(canonical_folder_path, scan_folder_path),
                true,
            );
            if queued {
                summary.imported += 1;
                summary.matched += 1;
            }
            Ok(())
        }
        // A refused linked folder is the caller's to record, as for series.
        MovieMetadataResolution::CreateFailed(error)
            if crate::library::linked_adoption::is_refusal(&error) =>
        {
            Err(error)
        }
        MovieMetadataResolution::CreateFailed(error) => {
            warn!(
                path = %representative_path,
                error = %error,
                "background movie refresh: failed to create title"
            );
            summary.unmatched += 1;
            Ok(())
        }
        MovieMetadataResolution::Unmatched => {
            summary.unmatched += 1;
            Ok(())
        }
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::library_scan_titles::find_existing_title_index_for_metadata_match;
    use async_trait::async_trait;
    use chrono::Utc;
    use scryer_domain::MediaFacet;
    use std::assert_matches;
    use std::collections::VecDeque;
    use std::sync::{Arc, Mutex};

    /// A scanner whose successive progress walks answer from a fixed script,
    /// so a first walk can report an empty folder the way a shared-folder
    /// mount does while a later walk reports the real files.
    #[derive(Clone)]
    struct SequencedLibraryScanner {
        responses: Arc<Mutex<VecDeque<Vec<LibraryFile>>>>,
        calls: Arc<Mutex<usize>>,
    }

    impl SequencedLibraryScanner {
        fn new(responses: Vec<Vec<LibraryFile>>) -> Self {
            Self {
                responses: Arc::new(Mutex::new(responses.into_iter().collect())),
                calls: Arc::new(Mutex::new(0)),
            }
        }

        fn call_count(&self) -> usize {
            *self.calls.lock().unwrap()
        }
    }

    #[async_trait]
    impl LibraryScanner for SequencedLibraryScanner {
        async fn scan_library(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
            panic!("unused in test")
        }

        async fn scan_library_batched(
            &self,
            _root: &str,
            _batch_size: usize,
        ) -> AppResult<LibraryFileBatchReceiver> {
            panic!("unused in test")
        }

        async fn scan_directory_batched(
            &self,
            _root: &str,
            _batch_size: usize,
        ) -> AppResult<LibraryFileBatchReceiver> {
            panic!("unused in test")
        }

        async fn scan_directory_with_metrics(
            &self,
            _root: &str,
        ) -> AppResult<LibraryDirectoryScanResult> {
            panic!("unused in test")
        }

        async fn scan_directory_for_progress_with_metrics(
            &self,
            _root: &str,
        ) -> AppResult<LibraryDirectoryScanResult> {
            *self.calls.lock().unwrap() += 1;
            let files = self
                .responses
                .lock()
                .unwrap()
                .pop_front()
                .expect("scripted scan response");
            Ok(LibraryDirectoryScanResult {
                files,
                walk_ms: 1,
                stat_ms: 0,
                elapsed_ms: 1,
                linked_folders: Vec::new(),
            })
        }
    }

    #[derive(Clone, Default)]
    struct CountingLibraryScanner {
        metrics_calls: Arc<Mutex<Vec<String>>>,
        progress_calls: Arc<Mutex<Vec<String>>>,
    }

    impl CountingLibraryScanner {
        fn metrics_call_count(&self) -> usize {
            self.metrics_calls.lock().unwrap().len()
        }

        fn progress_call_count(&self) -> usize {
            self.progress_calls.lock().unwrap().len()
        }
    }

    #[async_trait]
    impl LibraryScanner for CountingLibraryScanner {
        async fn scan_library(&self, _root: &str) -> AppResult<Vec<LibraryFile>> {
            panic!("unused in test")
        }

        async fn scan_library_batched(
            &self,
            _root: &str,
            _batch_size: usize,
        ) -> AppResult<LibraryFileBatchReceiver> {
            panic!("unused in test")
        }

        async fn scan_directory_batched(
            &self,
            _root: &str,
            _batch_size: usize,
        ) -> AppResult<LibraryFileBatchReceiver> {
            panic!("unused in test")
        }

        async fn scan_directory_with_metrics(
            &self,
            root: &str,
        ) -> AppResult<LibraryDirectoryScanResult> {
            self.metrics_calls.lock().unwrap().push(root.to_string());
            Ok(LibraryDirectoryScanResult {
                files: vec![build_library_file(&format!("{root}/Episode.mkv"))],
                walk_ms: 1,
                stat_ms: 1,
                elapsed_ms: 2,
                linked_folders: Vec::new(),
            })
        }

        async fn scan_directory_for_progress_with_metrics(
            &self,
            root: &str,
        ) -> AppResult<LibraryDirectoryScanResult> {
            self.progress_calls.lock().unwrap().push(root.to_string());
            Ok(LibraryDirectoryScanResult {
                files: vec![build_library_file(&format!("{root}/Episode.mkv"))],
                walk_ms: 1,
                stat_ms: 0,
                elapsed_ms: 1,
                linked_folders: Vec::new(),
            })
        }
    }

    #[derive(Default)]
    struct CapturingTitleWorkQueue {
        queued: Vec<LibraryScanTitleWork>,
    }

    impl LibraryScanTitleWorkQueue for CapturingTitleWorkQueue {
        fn enqueue(&mut self, work: LibraryScanTitleWork) -> bool {
            self.queued.push(work);
            true
        }
    }

    fn build_library_file(path: &str) -> LibraryFile {
        LibraryFile {
            path: path.to_string(),
            display_name: Path::new(path)
                .file_stem()
                .and_then(|value| value.to_str())
                .unwrap_or_default()
                .to_string(),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        }
    }

    fn build_movie_title(id: &str) -> Title {
        let mut title = build_series_title(id);
        title.name = "Test Movie".to_string();
        title.facet = MediaFacet::Movie;
        title.catalog_sort_key = "test movie".to_string();
        title
    }

    fn build_series_title(id: &str) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: id.to_string(),
            library_id: "library".to_string(),
            name: "Test Series".to_string(),
            facet: MediaFacet::Series,
            monitored: true,
            tags: Vec::new(),
            canonical_tags: vec![],
            external_ids: Vec::new(),
            root_folder_id: "root".to_string(),
            created_by: None,
            created_at: Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: "test series".to_string(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: Vec::new(),
            tagged_aliases: Vec::new(),
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn series_candidate_with_nfo_ids(
        nfo_meta: crate::nfo::NfoMetadata,
    ) -> PreparedSeriesLibraryScanCandidate {
        PreparedSeriesLibraryScanCandidate {
            folder_path: std::path::PathBuf::from("/library/Show"),
            linked_folders: Vec::new(),
            folder_name: Some("Show".to_string()),
            nfo_meta: Some(nfo_meta),
            identity_hint: None,
            query: String::new(),
            year_hint: None,
            search_candidates: Vec::new(),
            title_match_candidates: Vec::new(),
            metadata_lookup_attempted: true,
        }
    }

    #[test]
    fn find_existing_series_title_index_resolves_via_imdb_and_tmdb() {
        let mut imdb_title = build_series_title("series-imdb");
        imdb_title.external_ids = vec![scryer_domain::ExternalId::new(
            "imdb".to_string(),
            "tt2222222".to_string(),
        )];
        let mut tmdb_title = build_series_title("series-tmdb");
        tmdb_title.external_ids = vec![scryer_domain::ExternalId::new(
            "tmdb".to_string(),
            "55555".to_string(),
        )];
        let existing_titles = vec![imdb_title, tmdb_title];
        let (by_name, by_tvdb, by_imdb, by_tmdb, by_provider) =
            build_series_title_indexes(&existing_titles);

        // A re-scanned series whose tvdb isn't locally indexed still resolves via
        // its NFO imdb/tmdb id, mirroring the movie scan (no SMG round-trip).
        let imdb_candidate = series_candidate_with_nfo_ids(crate::nfo::NfoMetadata {
            imdb_id: Some("tt2222222".to_string()),
            ..Default::default()
        });
        assert_eq!(
            find_existing_series_title_index(
                &imdb_candidate,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            Some(0)
        );

        let tmdb_candidate = series_candidate_with_nfo_ids(crate::nfo::NfoMetadata {
            tmdb_id: Some("55555".to_string()),
            ..Default::default()
        });
        assert_eq!(
            find_existing_series_title_index(
                &tmdb_candidate,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            Some(1)
        );
    }

    fn build_movie_title_named(id: &str, name: &str, year: Option<i32>) -> Title {
        let mut title = build_movie_title(id);
        title.name = name.to_string();
        title.year = year;
        title
    }

    fn movie_candidate(query: &str, year_hint: Option<u32>) -> PreparedMovieLibraryScanCandidate {
        PreparedMovieLibraryScanCandidate {
            boundary_evidence: None,
            linked_folders: Vec::new(),
            linked_boundary: None,
            file: LibraryFile {
                path: format!("/library/{query}/{query}.mkv"),
                display_name: query.to_string(),
                nfo_path: None,
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            },
            representative_is_directory: false,
            discovered_files: Vec::new(),
            parsed_release: crate::ParsedReleaseMetadata::default(),
            nfo_meta: None,
            identity_hint: None,
            query: query.to_string(),
            year_hint,
            year_hint_variants: vec![year_hint],
            query_variants: vec![query.to_string()],
            search_candidates: Vec::new(),
            metadata_lookup_attempted: true,
        }
    }

    fn series_candidate(query: &str, year_hint: Option<u32>) -> PreparedSeriesLibraryScanCandidate {
        PreparedSeriesLibraryScanCandidate {
            folder_path: std::path::PathBuf::from(format!("/library/{query}")),
            linked_folders: Vec::new(),
            folder_name: Some(query.to_string()),
            nfo_meta: None,
            identity_hint: None,
            query: query.to_string(),
            year_hint,
            search_candidates: Vec::new(),
            title_match_candidates: crate::library_scan_metadata::build_title_match_candidates(&[
                query.to_string(),
            ]),
            metadata_lookup_attempted: true,
        }
    }

    #[test]
    fn imported_identity_cannot_bypass_a_conflicting_folder_owner() {
        let mut candidate = series_candidate("Namesake Series", None);
        candidate.identity_hint = Some(crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::ExternalImportSonarr,
            tvdb_id: Some("900002".into()),
            other_ids: Vec::new(),
            imdb_id: None,
            tmdb_id: None,
            title: None,
            year: None,
        });
        let mut owner = build_series_title("existing-owner");
        owner.folder_path = Some("/library/Namesake Series".into());
        owner.external_ids = vec![scryer_domain::ExternalId {
            source: "tvdb".into(),
            kind: None,
            value: "900001".into(),
        }];
        let original = owner.clone();
        let error = validate_owned_series_import_identity(&candidate, &owner)
            .expect_err("different source identity must be refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::FolderOwnershipConflict)
        );
        assert_eq!(owner.folder_path, original.folder_path);
        assert_eq!(owner.external_ids, original.external_ids);
        candidate.identity_hint.as_mut().unwrap().tvdb_id = Some("900001".into());
        validate_owned_series_import_identity(&candidate, &owner)
            .expect("matching identity keeps ownership");
        candidate.identity_hint = None;
        validate_owned_series_import_identity(&candidate, &owner)
            .expect("ordinary folder scans retain ownership");
    }

    #[test]
    fn imported_identity_allows_missing_provider_ids_on_the_folder_owner() {
        let mut candidate = series_candidate("Namesake Series", None);
        candidate.identity_hint = Some(crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::ExternalImportSonarr,
            tvdb_id: Some("900001".into()),
            other_ids: Vec::new(),
            imdb_id: Some("tt900001".into()),
            tmdb_id: Some("800001".into()),
            title: None,
            year: None,
        });
        let mut owner = build_series_title("existing-owner");
        owner.external_ids.clear();
        validate_owned_series_import_identity(&candidate, &owner)
            .expect("an owner without provider IDs has no known identity conflict");
        for (source, value) in [("tvdb", "900001"), ("imdb", "tt900001"), ("tmdb", "800001")] {
            owner.external_ids = vec![scryer_domain::ExternalId::new(source, value)];
            validate_owned_series_import_identity(&candidate, &owner)
                .expect("matching known identity permits missing auxiliary provider IDs");
            owner.external_ids[0].value = "different".into();
            assert_eq!(
                validate_owned_series_import_identity(&candidate, &owner)
                    .expect_err("a known provider disagreement still conflicts")
                    .validation_reason()
                    .and_then(crate::LibraryReason::parse),
                Some(crate::LibraryReason::FolderOwnershipConflict)
            );
        }
    }

    #[test]
    fn same_name_titles_stay_distinct_by_year_in_the_scan_index() {
        // A remake and its original share a name (#148). Every by-name lookup
        // must see both and pick by year, and a folder year the catalog does
        // not have must resolve to nothing rather than to the other year's
        // title.
        let existing_titles = vec![
            build_movie_title_named("namesake-1990", "Namesake Film", Some(1990)),
            build_movie_title_named("namesake-2012", "Namesake Film", Some(2012)),
        ];
        let (by_name, _by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);
        assert_eq!(
            by_name
                .get(&crate::title_matching::canonical_lookup_key(
                    "Namesake Film"
                ))
                .map(Vec::len),
            Some(2),
            "both same-name titles are indexed"
        );

        for (year, expected) in [(1990, Some(0)), (2012, Some(1)), (2024, None)] {
            assert_eq!(
                find_existing_movie_title_index(
                    &movie_candidate("Namesake Film", Some(year)),
                    &existing_titles,
                    &by_name,
                    &by_tvdb,
                    &by_imdb,
                    &by_tmdb,
                ),
                expected,
                "Namesake Film ({year})"
            );
        }
        // No year on the folder: any same-name title is acceptable (first wins).
        assert_eq!(
            find_existing_movie_title_index(
                &movie_candidate("Namesake Film", None),
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(0)
        );
    }

    #[test]
    fn same_name_lookup_prefers_the_title_that_owns_the_scanned_folder() {
        // Both same-name titles accept a yearless folder; the one whose owned
        // folder already contains the scanned path must win, or a new file
        // dropped into a title's own folder binds to its sibling and is refused
        // as "already owns another folder". Year still rules the ownership
        // signal out when they disagree.
        let mut original = build_movie_title_named("namesake-1990", "Namesake Film", Some(1990));
        original.folder_path = Some("/library/Namesake Film".to_string());
        let mut remake = build_movie_title_named("namesake-2012", "Namesake Film", Some(2012));
        remake.folder_path = Some("/library/Namesake Film (2012)".to_string());
        // Ordered so the plain "first compatible" answer is the wrong one.
        let existing_titles = vec![remake, original];
        let (by_name, _by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);

        let mut in_original_folder = movie_candidate("Namesake Film", None);
        in_original_folder.file.path = "/library/Namesake Film/Namesake.Film.1080p.mkv".to_string();
        assert_eq!(
            find_existing_movie_title_index(
                &in_original_folder,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(1),
            "the folder owner beats the first same-name title"
        );

        let mut in_neither_folder = movie_candidate("Namesake Film", None);
        in_neither_folder.file.path =
            "/library/Namesake Film - Extended/Namesake.Film.mkv".to_string();
        assert_eq!(
            find_existing_movie_title_index(
                &in_neither_folder,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(0),
            "no owner among the candidates: first compatible"
        );

        let mut wrong_year_in_original_folder = movie_candidate("Namesake Film", Some(2012));
        wrong_year_in_original_folder.file.path =
            "/library/Namesake Film/Namesake.Film.2012.mkv".to_string();
        assert_eq!(
            find_existing_movie_title_index(
                &wrong_year_in_original_folder,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(0),
            "ownership never overrides a year mismatch"
        );

        // Series: the candidate is the folder itself.
        let mut original_show = build_series_title("show-2004");
        original_show.name = "Namesake Show".to_string();
        original_show.year = Some(2004);
        original_show.folder_path = Some("/library/Namesake Show".to_string());
        let mut revival_show = build_series_title("show-2021");
        revival_show.name = "Namesake Show".to_string();
        revival_show.year = Some(2021);
        revival_show.folder_path = Some("/library/Namesake Show (2021)".to_string());
        let existing_series = vec![revival_show, original_show];
        let (by_name, by_tvdb, by_imdb, by_tmdb, by_provider) =
            build_series_title_indexes(&existing_series);
        assert_eq!(
            find_existing_series_title_index(
                &series_candidate("Namesake Show", None),
                &existing_series,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            Some(1),
            "the series that owns the scanned folder wins"
        );
        assert_eq!(
            find_existing_series_title_index(
                &series_candidate("Namesake Show", Some(2021)),
                &existing_series,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            Some(0),
            "year rules the folder owner out"
        );
    }

    #[test]
    fn metadata_match_maps_onto_an_existing_title_only_when_the_year_agrees() {
        // A "Remade Film (1994)" folder while the catalog holds only the 2019
        // remake: the metadata match for 1994 must NOT be absorbed by the 2019
        // title (which then refuses the folder as "already owns another
        // folder"); it is a new title. The same-year match and the canonical-id
        // match still map.
        let mut remake_2019 = build_movie_title_named("remade-2019", "Remade Film", Some(2019));
        remake_2019.external_ids = vec![scryer_domain::ExternalId::new(
            "tvdb".to_string(),
            "tvdb-2019".to_string(),
        )];
        let existing_titles = vec![remake_2019];
        let (by_name, _by_smg, by_tvdb, _, _) = build_movie_title_indexes(&existing_titles);
        let selected = |tvdb_id: &str, year: Option<i32>| MetadataSearchItem {
            is_adult: false,
            tvdb_id: tvdb_id.to_string(),
            smg_id: None,
            primary_source: None,
            external_ids: vec![],
            name: "Remade Film".to_string(),
            year,
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        };

        assert_eq!(
            find_existing_title_index_for_metadata_match(
                &selected("tvdb-1994", Some(1994)),
                &existing_titles,
                &by_name,
                &by_tvdb,
                TEXT_MATCH,
            ),
            None,
            "a different year is a different film"
        );
        assert_eq!(
            find_existing_title_index_for_metadata_match(
                &selected("tvdb-unknown", Some(2019)),
                &existing_titles,
                &by_name,
                &by_tvdb,
                TEXT_MATCH,
            ),
            Some(0),
            "same name, same year"
        );
        assert_eq!(
            find_existing_title_index_for_metadata_match(
                &selected("tvdb-2019", Some(1994)),
                &existing_titles,
                &by_name,
                &by_tvdb,
                TEXT_MATCH,
            ),
            Some(0),
            "the canonical id always wins"
        );
        assert_eq!(
            find_existing_title_index_for_metadata_match(
                &selected("tvdb-unknown", None),
                &existing_titles,
                &by_name,
                &by_tvdb,
                TEXT_MATCH,
            ),
            Some(0),
            "an unknown year cannot contradict"
        );
    }

    const TEXT_MATCH: MetadataMatchNameFallback =
        MetadataMatchNameFallback::ByName { year_hint: None };

    fn yearless_metadata_item(name: &str, tmdb_id: &str) -> MetadataSearchItem {
        MetadataSearchItem {
            is_adult: false,
            tvdb_id: String::new(),
            smg_id: Some(990_001),
            primary_source: Some("tmdb".to_string()),
            external_ids: vec![scryer_domain::ExternalId::new(
                "tmdb".to_string(),
                tmdb_id.to_string(),
            )],
            name: name.to_string(),
            year: None,
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        }
    }

    fn filename_id_hint(
        tmdb_id: &str,
        year: Option<u32>,
    ) -> crate::library_scan_metadata::MetadataIdentityHint {
        crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::Filename,
            imdb_id: None,
            tmdb_id: Some(tmdb_id.to_string()),
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Quiet Meridian".to_string()),
            year,
        }
    }

    #[test]
    fn id_tagged_movie_never_binds_a_same_name_title_by_name() {
        // `Quiet Meridian (2023) {tmdb-900777}/Quiet.Meridian.2023.mkv` while the
        // catalog holds only the 1960 film of the same name, and SMG answers the
        // id lookup with the right film but no year.
        let mut older = build_movie_title_named("meridian-1960", "Quiet Meridian", Some(1960));
        older.external_ids = vec![scryer_domain::ExternalId::new("tmdb", "900111")];
        older.folder_path = Some("/library/Quiet Meridian (1960)".to_string());
        let existing_titles = vec![older];
        let (by_name, by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);

        // A file inside the tagged folder: the id is on the hint only.
        let mut candidate = movie_candidate("Quiet Meridian", Some(2023));
        candidate.file.path =
            "/library/Quiet Meridian (2023) {tmdb-900777}/Quiet.Meridian.2023.mkv".to_string();
        candidate.query_variants = vec![String::new()];
        candidate.identity_hint = Some(filename_id_hint("900777", Some(2023)));
        assert_eq!(candidate.parsed_release.tmdb_id, None);
        assert_eq!(
            find_existing_movie_title_index(
                &candidate,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            None,
            "an unmatched id goes to the metadata lookup"
        );

        // Even a name query variant cannot bind the id-tagged entry by name.
        candidate.query_variants = vec!["Quiet Meridian".to_string()];
        candidate.year_hint = None;
        assert_eq!(
            find_existing_movie_title_index(
                &candidate,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            None,
            "the name pass is closed to an id-tagged entry"
        );

        let fallback =
            MetadataMatchNameFallback::for_candidate(candidate.identity_hint.as_ref(), Some(2023));
        assert_eq!(fallback, MetadataMatchNameFallback::IdOnly);
        assert_eq!(
            find_existing_movie_title_index_for_metadata_match(
                &yearless_metadata_item("Quiet Meridian", "900777"),
                &existing_titles,
                &by_name,
                &by_smg,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                fallback,
            ),
            None,
            "a yearless match with unrelated ids creates a new title"
        );
    }

    #[test]
    fn id_tagged_movie_still_binds_by_its_id() {
        let mut owner = build_movie_title_named("meridian-2023", "Quiet Meridian", Some(2023));
        owner.external_ids = vec![
            scryer_domain::ExternalId::new("tmdb", "900777"),
            scryer_domain::ExternalId::new("imdb", "tt9007770"),
        ];
        let decoy = build_movie_title_named("meridian-1960", "Quiet Meridian", Some(1960));
        let existing_titles = vec![decoy, owner];
        let (by_name, by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);

        let mut candidate = movie_candidate("Quiet Meridian", Some(2023));
        candidate.identity_hint = Some(filename_id_hint("900777", Some(2023)));
        assert_eq!(
            find_existing_movie_title_index(
                &candidate,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(1),
            "the hint's tmdb id binds in the first pass"
        );

        let mut imdb_only = movie_candidate("Quiet Meridian", None);
        imdb_only.identity_hint = Some(crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::Nfo,
            imdb_id: Some("tt9007770".to_string()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: None,
            year: None,
        });
        assert_eq!(
            find_existing_movie_title_index(
                &imdb_only,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
            ),
            Some(1),
            "the hint's imdb id binds in the first pass"
        );

        assert_eq!(
            find_existing_movie_title_index_for_metadata_match(
                &yearless_metadata_item("Quiet Meridian", "900777"),
                &existing_titles,
                &by_name,
                &by_smg,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                MetadataMatchNameFallback::IdOnly,
            ),
            Some(1),
            "the match's tmdb id binds in the metadata pass"
        );
    }

    #[test]
    fn text_matched_movie_uses_its_own_year_when_the_match_has_none() {
        let existing_titles = vec![build_movie_title_named(
            "meridian-1960",
            "Quiet Meridian",
            Some(1960),
        )];
        let (by_name, by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);
        let selected = yearless_metadata_item("Quiet Meridian", "900777");
        let bind = |year_hint: Option<u32>| {
            let candidate = movie_candidate("Quiet Meridian", year_hint);
            find_existing_movie_title_index_for_metadata_match(
                &selected,
                &existing_titles,
                &by_name,
                &by_smg,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                MetadataMatchNameFallback::for_candidate(
                    candidate.identity_hint.as_ref(),
                    candidate.year_hint,
                ),
            )
        };

        assert_eq!(bind(Some(2023)), None, "two known years never bind");
        assert_eq!(bind(Some(1960)), Some(0), "the same year binds");
        assert_eq!(bind(None), Some(0), "both years unknown still binds");

        let mut yearless_title = existing_titles.clone();
        yearless_title[0].year = None;
        let (by_name, by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&yearless_title);
        assert_eq!(
            find_existing_movie_title_index_for_metadata_match(
                &selected,
                &yearless_title,
                &by_name,
                &by_smg,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                MetadataMatchNameFallback::ByName {
                    year_hint: Some(2023)
                },
            ),
            Some(0),
            "a catalog title with no year cannot contradict"
        );
    }

    #[test]
    fn id_tagged_series_never_binds_a_same_name_series_by_name() {
        let mut older = build_series_title("meridian-show-1998");
        older.name = "Quiet Meridian".to_string();
        older.year = Some(1998);
        older.external_ids = vec![scryer_domain::ExternalId::new("tvdb", "700111")];
        let existing_series = vec![older];
        let (by_name, by_tvdb, by_imdb, by_tmdb, by_provider) =
            build_series_title_indexes(&existing_series);

        let mut candidate = series_candidate("Quiet Meridian", None);
        candidate.identity_hint = Some(crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::Filename,
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: Some("700999".to_string()),
            other_ids: Vec::new(),
            title: Some("Quiet Meridian".to_string()),
            year: None,
        });
        assert_eq!(
            find_existing_series_title_index(
                &candidate,
                &existing_series,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            None,
            "an unmatched tvdb tag goes to the metadata lookup"
        );
        let selected = MetadataSearchItem {
            is_adult: false,
            tvdb_id: "700999".to_string(),
            smg_id: None,
            primary_source: Some("tvdb".to_string()),
            external_ids: vec![],
            name: "Quiet Meridian".to_string(),
            year: None,
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        };
        assert_eq!(
            find_existing_series_title_index_for_metadata_match(
                &selected,
                &existing_series,
                &by_name,
                &by_tvdb,
                &by_provider,
                MetadataMatchNameFallback::for_candidate(
                    candidate.identity_hint.as_ref(),
                    candidate.year_hint,
                ),
            ),
            None,
            "a yearless match with an unrelated id creates a new series"
        );

        candidate.identity_hint.as_mut().unwrap().tvdb_id = Some("700111".to_string());
        assert_eq!(
            find_existing_series_title_index(
                &candidate,
                &existing_series,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            ),
            Some(0),
            "the hint's tvdb id still binds"
        );
    }

    #[test]
    fn movie_metadata_match_prefers_smg_id_before_tvdb_id() {
        let mut smg_title = build_movie_title_named("smg-title", "SMG Title", Some(2020));
        smg_title.external_ids = vec![scryer_domain::ExternalId::new(
            "smg".to_string(),
            "901".to_string(),
        )];
        let mut tvdb_title = build_movie_title_named("tvdb-title", "TVDB Title", Some(2020));
        tvdb_title.external_ids = vec![scryer_domain::ExternalId::new(
            "tvdb".to_string(),
            "movie-902".to_string(),
        )];
        let existing_titles = vec![smg_title, tvdb_title];
        let (by_name, by_smg, by_tvdb, by_imdb, by_tmdb) =
            build_movie_title_indexes(&existing_titles);
        let selected = MetadataSearchItem {
            is_adult: false,
            tvdb_id: "movie-902".to_string(),
            smg_id: Some(901),
            primary_source: Some("tmdb".to_string()),
            external_ids: vec![],
            name: "Different Metadata Name".to_string(),
            year: Some(2020),
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        };

        assert_eq!(
            find_existing_movie_title_index_for_metadata_match(
                &selected,
                &existing_titles,
                &by_name,
                &by_smg,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                TEXT_MATCH,
            ),
            Some(0)
        );
    }

    /// TMDB reuses one number for a movie and a series, and an anime title
    /// carries its mapped movies' ids as `tmdb:movie`. A TVDB-less series
    /// result must bind only to a stored TMDB id kinded as a series (or
    /// unkinded), never to the movie one.
    #[test]
    fn series_metadata_match_without_tvdb_id_ignores_movie_kinded_tmdb_ids() {
        let mut anime_with_movie = build_series_title("anime-with-movie");
        anime_with_movie.name = "Anime With Film".to_string();
        anime_with_movie.external_ids = vec![
            scryer_domain::ExternalId::with_kind("tvdb", "series", "77001"),
            scryer_domain::ExternalId::with_kind("tmdb", "movie", "5150"),
        ];
        let mut tmdb_series = build_series_title("tmdb-series");
        tmdb_series.name = "TMDB Series".to_string();
        tmdb_series.external_ids = vec![
            scryer_domain::ExternalId::with_kind("smg", "title", "303"),
            scryer_domain::ExternalId::with_kind("tmdb", "series", "5150"),
        ];
        let existing_titles = vec![anime_with_movie, tmdb_series];
        let (by_name, by_tvdb, _, _, by_provider) = build_series_title_indexes(&existing_titles);
        let selected = MetadataSearchItem {
            is_adult: false,
            tvdb_id: String::new(),
            smg_id: None,
            primary_source: Some("tmdb".to_string()),
            external_ids: vec![scryer_domain::ExternalId::with_kind(
                "tmdb", "series", "5150",
            )],
            name: "Different Metadata Name".to_string(),
            year: None,
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        };

        assert_eq!(
            find_existing_series_title_index_for_metadata_match(
                &selected,
                &existing_titles,
                &by_name,
                &by_tvdb,
                &by_provider,
                TEXT_MATCH,
            ),
            Some(1),
            "the series-kinded TMDB id binds, the movie-kinded one does not"
        );

        let only_the_anime = existing_titles[..1].to_vec();
        let (by_name, by_tvdb, _, _, by_provider) = build_series_title_indexes(&only_the_anime);
        assert_eq!(
            find_existing_series_title_index_for_metadata_match(
                &selected,
                &only_the_anime,
                &by_name,
                &by_tvdb,
                &by_provider,
                TEXT_MATCH,
            ),
            None,
            "a movie-kinded TMDB id alone never binds a series result"
        );
    }

    fn anime_title_with_ids(id: &str, ids: &[(&str, &str)]) -> Title {
        let mut title = build_series_title(id);
        title.name = "Copper Meridian".to_string();
        title.facet = MediaFacet::Anime;
        title.external_ids = ids
            .iter()
            .map(|(source, value)| scryer_domain::ExternalId::new(*source, *value))
            .collect();
        title
    }

    fn anidb_tagged_candidate(anidb_id: &str) -> PreparedSeriesLibraryScanCandidate {
        let mut candidate = series_candidate("Copper Meridian", None);
        candidate.identity_hint = Some(crate::library_scan_metadata::MetadataIdentityHint {
            source: crate::library_scan_metadata::MetadataIdentitySource::Filename,
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: None,
            other_ids: ExternalIdHint::normalized(ExternalIdProvider::AniDb, anidb_id)
                .into_iter()
                .collect(),
            title: Some("Copper Meridian".to_string()),
            year: None,
        });
        candidate
    }

    fn anidb_metadata_item(tvdb_id: &str, anidb_id: &str) -> MetadataSearchItem {
        MetadataSearchItem {
            is_adult: false,
            tvdb_id: tvdb_id.to_string(),
            smg_id: Some(990_100),
            primary_source: Some("anime".to_string()),
            external_ids: vec![scryer_domain::ExternalId::with_kind(
                "anidb", "anime", anidb_id,
            )],
            name: "Another Metadata Name".to_string(),
            year: None,
            auto_match_safe: true,
            auto_match_signals: Vec::new(),
        }
    }

    #[test]
    fn an_anidb_tagged_folder_binds_only_to_the_title_with_that_id() {
        let find = |titles: &[Title], anidb_id: &str| {
            let (by_name, by_tvdb, by_imdb, by_tmdb, by_provider) =
                build_series_title_indexes(titles);
            find_existing_series_title_index(
                &anidb_tagged_candidate(anidb_id),
                titles,
                &by_name,
                &by_tvdb,
                &by_imdb,
                &by_tmdb,
                &by_provider,
            )
        };
        let titles = vec![
            anime_title_with_ids("second", &[("anidb", "70002")]),
            anime_title_with_ids("first", &[("anidb", "70001")]),
        ];

        assert_eq!(find(&titles, "70001"), Some(1));
        assert_eq!(
            find(&titles[..1], "70001"),
            None,
            "the same name under another AniDB id is another title"
        );

        let shared = vec![
            anime_title_with_ids("one", &[("tvdb", "900001"), ("anidb", "70003")]),
            anime_title_with_ids("two", &[("tvdb", "900002"), ("anidb", "70003")]),
        ];
        assert_eq!(
            find(&shared, "70003"),
            None,
            "an id two titles carry names neither"
        );
    }

    #[test]
    fn a_folder_owner_with_another_anidb_id_is_a_conflict() {
        let owner = anime_title_with_ids("owner", &[("anidb", "70002")]);
        let hint = |id: &str| anidb_tagged_candidate(id).identity_hint.unwrap();

        assert!(series_identity_conflicts(&hint("70001"), &owner));
        assert!(!series_identity_conflicts(&hint("70002"), &owner));

        let without_id = anime_title_with_ids("owner", &[("tvdb", "900001")]);
        assert!(
            !series_identity_conflicts(&hint("70001"), &without_id),
            "a missing id is incomplete metadata"
        );
    }

    #[test]
    fn an_anime_metadata_match_binds_by_its_anidb_id() {
        let find = |titles: &[Title], selected: &MetadataSearchItem| {
            let (by_name, by_tvdb, _, _, by_provider) = build_series_title_indexes(titles);
            find_existing_series_title_index_for_metadata_match(
                selected,
                titles,
                &by_name,
                &by_tvdb,
                &by_provider,
                TEXT_MATCH,
            )
        };
        let anime_only = [anime_title_with_ids("anime-only", &[("anidb", "70001")])];

        assert_eq!(
            find(&anime_only, &anidb_metadata_item("", "70001")),
            Some(0)
        );
        assert_eq!(find(&anime_only, &anidb_metadata_item("", "70002")), None);
        assert_eq!(
            find(&anime_only, &anidb_metadata_item("900001", "70001")),
            Some(0),
            "the series gained a TVDB id since the title was added"
        );

        let other_series = [anime_title_with_ids(
            "other-series",
            &[("tvdb", "900002"), ("anidb", "70001")],
        )];
        assert_eq!(
            find(&other_series, &anidb_metadata_item("900001", "70001")),
            None,
            "another TVDB series is never bound by a shared AniDB id"
        );
    }

    #[test]
    fn a_new_title_keeps_anime_ids_only_when_they_are_its_identity() {
        let ids = |selected: &MetadataSearchItem| {
            crate::library_scan_titles::build_new_title_from_metadata_match(
                &MediaFacet::Anime,
                selected,
            )
            .external_ids
            .into_iter()
            .map(|id| format!("{}:{}", id.source, id.value))
            .collect::<Vec<_>>()
        };

        assert_eq!(
            ids(&anidb_metadata_item("", "70001")),
            ["smg:990100", "anidb:70001"]
        );
        assert_eq!(
            ids(&anidb_metadata_item("900001", "70001")),
            ["smg:990100", "tvdb:900001"]
        );
    }

    #[test]
    fn deferred_episodic_title_work_requests_full_file_walk() {
        let work = deferred_episodic_title_work(
            build_series_title("title-1"),
            LibraryScanTitleWalkMode::Full,
            false,
        );

        assert!(work.requires_folder_enumeration());
    }

    #[test]
    fn movie_refresh_directory_without_pre_scanned_files_queues_full_folder_work() {
        let mut queue = CapturingTitleWorkQueue::default();

        assert!(merge_movie_refresh_title_work(
            &mut queue,
            build_movie_title("title-1"),
            movie_refresh_title_work_scope(Some("/library/Movie"), Vec::new()),
            LibraryScanTitleWalkMode::Additive,
            movie_cleanup_context(None, Some("/library/Movie".to_string())),
            false,
        ));

        assert_eq!(queue.queued.len(), 1);
        assert_matches!(queue.queued[0].scope, LibraryScanTitleWorkScope::FullFolder);
    }

    #[test]
    fn merge_library_scan_title_work_preserves_full_walk_requirement() {
        let title = build_series_title("title-1");
        let mut merged_work = HashMap::new();

        assert!(merge_library_scan_title_work(
            &mut merged_work,
            episodic_title_work(
                title.clone(),
                vec![build_library_file("/library/Show/loose.mkv")],
                LibraryScanTitleWalkMode::Full,
                false,
            ),
        ));
        assert_eq!(
            merged_work
                .get("title-1")
                .and_then(LibraryScanTitleWork::discovered_files)
                .map(Vec::len),
            Some(1),
        );

        assert!(merge_library_scan_title_work(
            &mut merged_work,
            deferred_episodic_title_work(title.clone(), LibraryScanTitleWalkMode::Full, false),
        ));
        assert!(
            merged_work
                .get("title-1")
                .expect("merged title work")
                .requires_folder_enumeration()
        );

        assert!(merge_library_scan_title_work(
            &mut merged_work,
            episodic_title_work(
                title,
                vec![build_library_file("/library/Show/another.mkv")],
                LibraryScanTitleWalkMode::Full,
                false,
            ),
        ));
        assert!(
            merged_work
                .get("title-1")
                .expect("merged title work")
                .requires_folder_enumeration()
        );
    }

    #[tokio::test]
    async fn scan_episodic_title_directory_for_progress_metrics_uses_progress_scan_path() {
        let scanner = CountingLibraryScanner::default();
        let folder_path = Path::new("/library/Show");

        let result = scan_episodic_title_directory_for_progress_metrics(
            Arc::new(scanner.clone()),
            folder_path,
        )
        .await
        .expect("scan episodic title directory");

        assert_eq!(scanner.progress_call_count(), 1);
        assert_eq!(scanner.metrics_call_count(), 0);
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, "/library/Show/Episode.mkv");
        assert!(result.files[0].source_signature_scheme.is_none());
        assert!(result.files[0].source_signature_value.is_none());
    }

    #[tokio::test]
    async fn scan_episodic_title_directory_re_walks_an_empty_listing_and_uses_the_real_files() {
        let scanner = SequencedLibraryScanner::new(vec![
            Vec::new(),
            vec![build_library_file("/library/Show/S01E01.mkv")],
        ]);

        let result = scan_episodic_title_directory_for_progress_metrics(
            Arc::new(scanner.clone()),
            Path::new("/library/Show"),
        )
        .await
        .expect("scan episodic title directory");

        assert_eq!(scanner.call_count(), 2);
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, "/library/Show/S01E01.mkv");
    }

    #[tokio::test]
    async fn scan_episodic_title_directory_accepts_a_genuinely_empty_folder_after_one_re_walk() {
        let scanner = SequencedLibraryScanner::new(vec![Vec::new(), Vec::new(), Vec::new()]);

        let result = scan_episodic_title_directory_for_progress_metrics(
            Arc::new(scanner.clone()),
            Path::new("/library/Show"),
        )
        .await
        .expect("scan episodic title directory");

        assert_eq!(scanner.call_count(), 2);
        assert!(result.files.is_empty());
    }

    #[tokio::test]
    async fn scan_episodic_title_directory_does_not_re_walk_a_non_empty_listing() {
        let scanner = SequencedLibraryScanner::new(vec![vec![build_library_file(
            "/library/Show/S01E01.mkv",
        )]]);

        let result = scan_episodic_title_directory_for_progress_metrics(
            Arc::new(scanner.clone()),
            Path::new("/library/Show"),
        )
        .await
        .expect("scan episodic title directory");

        assert_eq!(scanner.call_count(), 1);
        assert_eq!(result.files.len(), 1);
    }
}
