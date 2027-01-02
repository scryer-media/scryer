use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use scryer_domain::{ExternalId, MediaFacet};
use tokio_util::sync::CancellationToken;
use unicode_normalization::UnicodeNormalization;

use crate::disk::{Disk, EntryKind};
use crate::library::library::library_scan_cancel_requested;
use crate::library_discovery::{
    LibraryTitleWalk, MovieTopLevelEntry, is_sample_video_candidate, matching_movie_nfo_path_async,
    normalize_folder_name, strip_year_suffix,
};
use crate::library_filename_parser::{
    LibraryFilenameParseInput, parse_library_filename, strip_parser_unknown_id_tags,
};
use crate::library_scan_coordinator::LibraryScanCoordinator;
use crate::library_scan_unmatched::{AnimeIdLookupReason, LibraryScanReason};
use crate::nfo::{NfoMetadata, NfoRootKind, parse_nfo, parse_plexmatch};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{
    AdultSearchResults, AdultTitles, AppError, AppResult, ExternalIdHint, ExternalIdLookup,
    ExternalIdProvider, LibraryFile, LibraryScanHint, LibraryScanHintFacet, LibraryScanHintSet,
    LibraryScanHintSource, LibraryScanUnmatchedSearchAttempt, LibraryScanner, MetadataGateway,
    MetadataSearchItem, MetadataSearchQuery, TitleExternalRef, TitleResolution,
    await_cancellable_app_result,
};

pub(crate) const METADATA_TYPE_MOVIE: &str = "movie";
pub(crate) const METADATA_TYPE_SERIES: &str = "series";

/// The metadata search type that identifies a title of `facet`.
///
/// Anime is searched as a series: the gateway's anime search returns only the
/// series it has classified as anime, so an anime it has not classified is
/// missing from it. The library a title is matched into decides its facet, not
/// the search it was found with.
pub(crate) fn metadata_search_type(facet: &MediaFacet) -> &'static str {
    match crate::facet_definition(facet).metadata_entity {
        crate::MetadataEntity::Movie => METADATA_TYPE_MOVIE,
        crate::MetadataEntity::Series => METADATA_TYPE_SERIES,
    }
}

pub(crate) const LIBRARY_SCAN_METADATA_SEARCH_BATCH_SIZE: usize = 50;
const MOVIE_ENTRY_PREP_CONCURRENCY: usize = 8;
const RADARR_MOVIE_NFO_MAX_BYTES: u64 = 10 * 1024 * 1024;
const PLEXMATCH_MAX_BYTES: u64 = 1024 * 1024;
/// A show NFO carries cast, ratings and sometimes an episode guide, which stays
/// within a few megabytes; anything past this is not one and reads as absent.
const TVSHOW_NFO_MAX_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum MetadataIdentitySource {
    ExternalImportRadarr,
    ExternalImportSonarr,
    Nfo,
    Plexmatch,
    Filename,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct MetadataIdentityHint {
    pub(crate) source: MetadataIdentitySource,
    pub(crate) imdb_id: Option<String>,
    pub(crate) tmdb_id: Option<String>,
    pub(crate) tvdb_id: Option<String>,
    /// Ids of every other provider the metadata gateway finds a title by.
    pub(crate) other_ids: Vec<ExternalIdHint>,
    pub(crate) title: Option<String>,
    pub(crate) year: Option<u32>,
}

impl MetadataIdentityHint {
    pub(crate) fn has_external_ids(&self) -> bool {
        self.imdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.tvdb_id.is_some()
            || !self.other_ids.is_empty()
    }

    /// Whether the hint names a TVDB, IMDb or TMDB id.
    pub(crate) fn has_primary_ids(&self) -> bool {
        self.imdb_id.is_some() || self.tmdb_id.is_some() || self.tvdb_id.is_some()
    }

    pub(crate) fn is_external_import_hint(&self) -> bool {
        matches!(
            self.source,
            MetadataIdentitySource::ExternalImportRadarr
                | MetadataIdentitySource::ExternalImportSonarr
        )
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct BatchMetadataSearchKey {
    type_hint: &'static str,
    query: String,
    year: Option<i32>,
    imdb_id: Option<String>,
    tmdb_id: Option<String>,
    tvdb_id: Option<String>,
    other_ids: Vec<ExternalIdHint>,
}

impl BatchMetadataSearchKey {
    pub(crate) fn new(
        type_hint: &'static str,
        query: &str,
        year: Option<u32>,
        identity_hint: Option<&MetadataIdentityHint>,
    ) -> Option<Self> {
        let trimmed = query.trim();
        if trimmed.is_empty() && !identity_hint.is_some_and(MetadataIdentityHint::has_external_ids)
        {
            return None;
        }

        Some(Self {
            type_hint,
            query: trimmed.to_string(),
            year: year.map(|value| value as i32),
            imdb_id: identity_hint.and_then(|hint| hint.imdb_id.clone()),
            tmdb_id: identity_hint.and_then(|hint| hint.tmdb_id.clone()),
            tvdb_id: identity_hint.and_then(|hint| hint.tvdb_id.clone()),
            other_ids: identity_hint.map_or_default(|hint| hint.other_ids.clone()),
        })
    }

    pub(crate) fn has_external_id(&self) -> bool {
        self.imdb_id.is_some()
            || self.tmdb_id.is_some()
            || self.tvdb_id.is_some()
            || !self.other_ids.is_empty()
    }

    /// Whether the title search takes none of the key's ids, so the title
    /// resolver has to be asked for one it takes.
    fn needs_id_resolution(&self) -> bool {
        self.has_external_id() && !self.search_query(None).has_external_id()
    }

    /// Whether the gateway may create a series from this key's AniDB or
    /// MyAnimeList id, and so can say why it has none yet. It creates nothing
    /// from those ids when the key also names a TMDB id.
    fn may_create_anime_series(&self) -> bool {
        self.type_hint == METADATA_TYPE_SERIES
            && self.tmdb_id.is_none()
            && self.anime_source_ids().next().is_some()
    }

    fn anime_source_ids(&self) -> impl Iterator<Item = &ExternalIdHint> {
        self.other_ids.iter().filter(|id| {
            matches!(
                id.provider,
                ExternalIdProvider::AniDb | ExternalIdProvider::Mal
            )
        })
    }

    /// The search request for this key. `resolved` is the id the title
    /// resolver gave for a key that [needs one](Self::needs_id_resolution).
    fn search_query(&self, resolved: Option<&ExternalIdHint>) -> MetadataSearchQuery {
        let mut query = MetadataSearchQuery {
            query: self.query.clone(),
            type_hint: self.type_hint.to_string(),
            year: self.year,
            imdb_id: self.imdb_id.clone(),
            tmdb_id: self.tmdb_id.clone(),
            tvdb_id: self.tvdb_id.clone(),
            other_ids: Vec::new(),
        };
        for id in self.other_ids.iter().chain(resolved) {
            match id.provider {
                ExternalIdProvider::Imdb => query.imdb_id = Some(id.value.clone()),
                ExternalIdProvider::Tmdb => query.tmdb_id = Some(id.value.clone()),
                ExternalIdProvider::Tvdb => query.tvdb_id = Some(id.value.clone()),
                ExternalIdProvider::AniDb
                | ExternalIdProvider::AniList
                | ExternalIdProvider::Mal
                | ExternalIdProvider::Trakt
                | ExternalIdProvider::Simkl
                | ExternalIdProvider::Kitsu
                | ExternalIdProvider::Smg
                | ExternalIdProvider::TvMaze
                | ExternalIdProvider::TvRage
                | ExternalIdProvider::Douban => {
                    if id.provider.lookup() == ExternalIdLookup::Search {
                        query.other_ids.push(id.clone());
                    }
                }
            }
        }
        query
    }
}

type SharedMetadataSearchItems = Arc<Vec<MetadataSearchItem>>;

/// What the gateway answered for each lookup a scan made.
#[derive(Clone, Debug, Default)]
pub(crate) struct MetadataSearchResults {
    items: HashMap<BatchMetadataSearchKey, SharedMetadataSearchItems>,
    /// Why a lookup by an AniDB or MyAnimeList id found nothing, for those the
    /// gateway gave a reason for.
    anime_id_reasons: HashMap<BatchMetadataSearchKey, AnimeIdLookupReason>,
}

impl MetadataSearchResults {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub(crate) fn contains_key(&self, key: &BatchMetadataSearchKey) -> bool {
        self.items.contains_key(key)
    }

    pub(crate) fn get(&self, key: &BatchMetadataSearchKey) -> Option<&SharedMetadataSearchItems> {
        self.items.get(key)
    }

    pub(crate) fn insert(&mut self, key: BatchMetadataSearchKey, items: SharedMetadataSearchItems) {
        self.items.insert(key, items);
    }

    pub(crate) fn extend(&mut self, other: Self) {
        self.items.extend(other.items);
        self.anime_id_reasons.extend(other.anime_id_reasons);
    }

    fn anime_id_reason(&self, key: &BatchMetadataSearchKey) -> Option<AnimeIdLookupReason> {
        self.anime_id_reasons.get(key).copied()
    }
}

impl FromIterator<(BatchMetadataSearchKey, SharedMetadataSearchItems)> for MetadataSearchResults {
    fn from_iter<I>(items: I) -> Self
    where
        I: IntoIterator<Item = (BatchMetadataSearchKey, SharedMetadataSearchItems)>,
    {
        Self {
            items: items.into_iter().collect(),
            anime_id_reasons: HashMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MetadataLookupBatchStats {
    pub(crate) logical_lookups: usize,
    pub(crate) executed_requests: usize,
    pub(crate) coalesced_requests: usize,
}

impl MetadataLookupBatchStats {
    fn absorb(&mut self, other: Self) {
        self.logical_lookups = self.logical_lookups.saturating_add(other.logical_lookups);
        self.executed_requests = self
            .executed_requests
            .saturating_add(other.executed_requests);
        self.coalesced_requests = self
            .coalesced_requests
            .saturating_add(other.coalesced_requests);
    }
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct MovieLibraryScanCandidate {
    pub(crate) selected_metadata: Option<MetadataSearchItem>,
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) struct SeriesLibraryScanCandidate {
    pub(crate) nfo_meta: Option<crate::nfo::NfoMetadata>,
    pub(crate) query: String,
    pub(crate) selected_metadata: Option<MetadataSearchItem>,
    pub(crate) metadata_lookup_error: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct PreparedMovieLibraryScanCandidate {
    pub(crate) boundary_evidence: Option<crate::library_discovery::DiscoveredBoundaryEvidence>,
    /// Linked folders discovery found for this candidate, converted into
    /// real folders of links once a title is matched to it.
    pub(crate) linked_folders: Vec<crate::library::linked_adoption::LinkedFolder>,
    /// The title folder discovery accepted for this candidate, when it holds
    /// linked folders: a refused conversion is recorded under it.
    pub(crate) linked_boundary: Option<PathBuf>,
    pub(crate) file: LibraryFile,
    pub(crate) representative_is_directory: bool,
    pub(crate) discovered_files: Vec<LibraryFile>,
    pub(crate) parsed_release: crate::ParsedReleaseMetadata,
    pub(crate) nfo_meta: Option<crate::nfo::NfoMetadata>,
    pub(crate) identity_hint: Option<MetadataIdentityHint>,
    pub(crate) query: String,
    pub(crate) year_hint: Option<u32>,
    /// Ordered year hints to try for this candidate, primary first. Normally a
    /// single entry (`year_hint`); when the filename year and the folder year
    /// disagree it also carries the folder year and a year-less retry so a
    /// mislabelled filename still auto-matches.
    pub(crate) year_hint_variants: Vec<Option<u32>>,
    pub(crate) query_variants: Vec<String>,
    pub(crate) search_candidates: Vec<String>,
    pub(crate) metadata_lookup_attempted: bool,
}

/// Ordered year hints for a movie metadata lookup: the primary hint first,
/// then the folder-derived year, then a year-less retry. Only produced when
/// the two years are both known and disagree; otherwise the primary hint is
/// the only variant so no additional gateway requests are issued.
pub(crate) fn movie_year_hint_variants(
    primary_year_hint: Option<u32>,
    folder_year: Option<u32>,
) -> Vec<Option<u32>> {
    match (primary_year_hint, folder_year) {
        (Some(primary), Some(folder)) if primary != folder => {
            vec![Some(primary), Some(folder), None]
        }
        _ => vec![primary_year_hint],
    }
}

/// The ordered year hints a movie candidate should be looked up with, falling
/// back to the primary hint alone so every batch-key producer and consumer
/// walks the same list.
pub(crate) fn movie_candidate_year_hint_variants(
    candidate: &PreparedMovieLibraryScanCandidate,
) -> Vec<Option<u32>> {
    if candidate.year_hint_variants.is_empty() {
        vec![candidate.year_hint]
    } else {
        candidate.year_hint_variants.clone()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PreparedSeriesLibraryScanCandidate {
    pub(crate) folder_path: PathBuf,
    /// Linked folders discovery found for this candidate, converted into
    /// real folders of links once a title is matched to it.
    pub(crate) linked_folders: Vec<crate::library::linked_adoption::LinkedFolder>,
    pub(crate) folder_name: Option<String>,
    pub(crate) nfo_meta: Option<crate::nfo::NfoMetadata>,
    pub(crate) identity_hint: Option<MetadataIdentityHint>,
    pub(crate) query: String,
    pub(crate) year_hint: Option<u32>,
    pub(crate) search_candidates: Vec<String>,
    pub(crate) title_match_candidates: Vec<String>,
    pub(crate) metadata_lookup_attempted: bool,
}

impl PreparedSeriesLibraryScanCandidate {
    pub(crate) fn item_path(&self) -> String {
        path_to_stored_string(&self.folder_path)
    }
}

pub(crate) async fn read_valid_movie_nfo_metadata(
    nfo_path: Option<&str>,
) -> Option<crate::nfo::NfoMetadata> {
    let path = stored_path_to_path_buf(nfo_path?);
    let content = read_small_file(&path, RADARR_MOVIE_NFO_MAX_BYTES).await?;
    let (root_kind, meta) = crate::nfo::parse_nfo_with_root_kind(&content);
    if root_kind != NfoRootKind::Movie
        && !(root_kind == NfoRootKind::Other && meta.has_external_ids())
    {
        return None;
    }

    Some(meta)
}

async fn read_tvshow_nfo_metadata(folder: PathBuf) -> Option<crate::nfo::NfoMetadata> {
    let content = read_small_file(&folder.join("tvshow.nfo"), TVSHOW_NFO_MAX_BYTES).await?;
    Some(parse_nfo(&content))
}

async fn read_plexmatch_metadata(folder: Option<PathBuf>) -> Option<NfoMetadata> {
    let content = read_small_file(&folder?.join(".plexmatch"), PLEXMATCH_MAX_BYTES).await?;
    let meta = parse_plexmatch(&content);
    (!meta.is_empty()).then_some(meta)
}

/// The text of the regular file at `path`, following links, when it is at
/// most `max_bytes` long and can be read.
async fn read_small_file(path: &Path, max_bytes: u64) -> Option<String> {
    let disk = Disk::process();
    let reading = disk.follow(path).await;
    if !reading.is(EntryKind::File) || reading.size().is_some_and(|len| len > max_bytes) {
        return None;
    }
    disk.read_to_string(path).await.ok()
}

fn normalized_non_empty(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn metadata_identity_hint_from_nfo(
    source: MetadataIdentitySource,
    meta: &NfoMetadata,
    fallback_year: Option<u32>,
) -> Option<MetadataIdentityHint> {
    let hint = MetadataIdentityHint {
        source,
        imdb_id: meta
            .imdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_imdb_id),
        tmdb_id: meta
            .tmdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id),
        tvdb_id: meta
            .tvdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id),
        other_ids: meta
            .anidb_id
            .as_deref()
            .filter(|_| !meta.has_external_ids())
            .and_then(|id| ExternalIdHint::normalized(ExternalIdProvider::AniDb, id))
            .into_iter()
            .collect(),
        title: normalized_non_empty(meta.title.as_deref()),
        year: meta.year.map(|value| value as u32).or(fallback_year),
    };
    (hint.has_external_ids() || hint.title.is_some()).then_some(hint)
}

/// The series title inside a folder named like a release, such as
/// `[Group] Title (BD 1080p HEVC) [Dual-Audio]`. Such a folder's own text, tags
/// and all, finds nothing in a metadata search.
///
/// Only a name with a bracketed block and technical release tags counts, and
/// only where the plain `Title (Year)` reading gave no title, or gave one that
/// still starts with the group's tag. A name with an id is searched by the id.
/// Every other folder is searched by its own text.
///
/// A leading bracket followed by the year is the title, not a group:
/// `[Title] (Year) [1080p]`.
fn release_named_folder_title(
    folder_name: &str,
    walk: Option<&LibraryTitleWalk>,
    parsed: &crate::ParsedReleaseMetadata,
) -> Option<String> {
    if walk.is_some_and(|walk| {
        walk.has_external_ids()
            || walk
                .title
                .as_deref()
                .is_some_and(|title| !title.trim_start().starts_with('['))
    }) {
        return None;
    }
    let has_bracketed_block = [('[', ']'), ('(', ')')].iter().any(|(open, close)| {
        folder_name
            .split_once(*open)
            .is_some_and(|(_, rest)| rest.contains(*close))
    });
    let has_release_tags = parsed.quality.is_some()
        || parsed.source.is_some()
        || parsed.video_codec.is_some()
        || parsed.video_encoding.is_some()
        || parsed.audio.is_some()
        || !parsed.audio_codecs.is_empty()
        || parsed.audio_channels.is_some()
        || parsed.is_dual_audio
        || parsed.is_remux
        || parsed.is_bd_disk;
    if !has_bracketed_block || !has_release_tags {
        return None;
    }
    if let Some(title) = bracketed_title_before_year(folder_name) {
        return Some(title);
    }
    if !crate::helpers::has_usable_release_title_signal(parsed) {
        return None;
    }
    parsed
        .normalized_title_variants
        .iter()
        .find_map(|title| normalized_non_empty(Some(title.as_str())))
        .or_else(|| normalized_non_empty(Some(parsed.normalized_title.as_str())))
}

/// The text of a leading `[...]` that a bracketed year follows directly.
fn bracketed_title_before_year(folder_name: &str) -> Option<String> {
    let (title, rest) = folder_name
        .trim_start()
        .strip_prefix('[')?
        .split_once(']')?;
    let rest = rest.trim_start();
    let (year, _) = match rest.strip_prefix('(') {
        Some(rest) => rest.split_once(')')?,
        None => rest.strip_prefix('[')?.split_once(']')?,
    };
    let year = year.trim();
    (year.len() == 4
        && year
            .parse::<u32>()
            .is_ok_and(|year| (1900..2100).contains(&year)))
    .then(|| normalized_non_empty(Some(title)))
    .flatten()
}

fn metadata_identity_hint_from_filename(
    parsed: &crate::ParsedReleaseMetadata,
    fallback_query: &str,
    fallback_year: Option<u32>,
) -> Option<MetadataIdentityHint> {
    let title = normalized_non_empty(Some(fallback_query))
        .or_else(|| normalized_non_empty(Some(parsed.normalized_title.as_str())));
    let hint = MetadataIdentityHint {
        source: MetadataIdentitySource::Filename,
        imdb_id: parsed
            .imdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_imdb_id),
        tmdb_id: parsed
            .tmdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id),
        tvdb_id: parsed
            .tvdb_id
            .as_deref()
            .and_then(crate::normalize::normalize_numeric_id),
        other_ids: Vec::new(),
        title,
        year: parsed.year.map(|value| value as u32).or(fallback_year),
    };
    (hint.has_external_ids() || hint.title.is_some()).then_some(hint)
}

fn metadata_identity_hint_from_title_walk(
    walk: Option<&LibraryTitleWalk>,
) -> Option<MetadataIdentityHint> {
    let walk = walk?;
    let hint = MetadataIdentityHint {
        source: MetadataIdentitySource::Filename,
        imdb_id: walk.imdb_id.clone(),
        tmdb_id: walk.tmdb_id.clone(),
        tvdb_id: walk.tvdb_id.clone(),
        other_ids: walk.other_ids.clone(),
        title: normalized_non_empty(walk.title.as_deref()),
        year: walk.year,
    };
    (hint.has_external_ids() || hint.title.is_some()).then_some(hint)
}

fn metadata_identity_hint_from_library_scan_hint(
    hint: Option<&LibraryScanHint>,
) -> Option<MetadataIdentityHint> {
    let hint = hint?;
    let mut identity_hint = MetadataIdentityHint {
        source: match hint.source {
            LibraryScanHintSource::ExternalImportRadarr => {
                MetadataIdentitySource::ExternalImportRadarr
            }
            LibraryScanHintSource::ExternalImportSonarr => {
                MetadataIdentitySource::ExternalImportSonarr
            }
        },
        imdb_id: None,
        tmdb_id: None,
        tvdb_id: None,
        other_ids: Vec::new(),
        title: None,
        year: None,
    };

    for id in &hint.ids {
        match id.provider {
            ExternalIdProvider::Imdb => identity_hint.imdb_id = Some(id.value.clone()),
            ExternalIdProvider::Tmdb => identity_hint.tmdb_id = Some(id.value.clone()),
            ExternalIdProvider::Tvdb => identity_hint.tvdb_id = Some(id.value.clone()),
            ExternalIdProvider::AniDb
            | ExternalIdProvider::AniList
            | ExternalIdProvider::Mal
            | ExternalIdProvider::Trakt
            | ExternalIdProvider::Simkl
            | ExternalIdProvider::Kitsu
            | ExternalIdProvider::Smg
            | ExternalIdProvider::TvMaze
            | ExternalIdProvider::TvRage
            | ExternalIdProvider::Douban => match id.provider.lookup() {
                ExternalIdLookup::Search | ExternalIdLookup::Resolve => {
                    identity_hint.other_ids.push(id.clone());
                }
                ExternalIdLookup::Unsupported => {}
            },
        }
    }

    identity_hint.has_external_ids().then_some(identity_hint)
}

fn external_import_identity_hint_for_scan_path(
    scan_hints: Option<&LibraryScanHintSet>,
    facet: LibraryScanHintFacet,
    leaf_key: Option<&str>,
    full_path_key: Option<&str>,
) -> Option<MetadataIdentityHint> {
    let scan_hint = scan_hints?.hint_for_scan_path(facet, leaf_key?, full_path_key)?;
    metadata_identity_hint_from_library_scan_hint(Some(scan_hint))
}

struct MetadataIdentityHintSelection<'a> {
    library_scan_hint: Option<&'a LibraryScanHint>,
    nfo_meta: Option<&'a NfoMetadata>,
    plexmatch_meta: Option<&'a NfoMetadata>,
    file_walk: Option<&'a LibraryTitleWalk>,
    folder_walk: Option<&'a LibraryTitleWalk>,
    parsed: &'a crate::ParsedReleaseMetadata,
    fallback_query: &'a str,
    fallback_year: Option<u32>,
}

fn select_metadata_identity_hint(
    selection: MetadataIdentityHintSelection<'_>,
) -> Option<MetadataIdentityHint> {
    let MetadataIdentityHintSelection {
        library_scan_hint,
        nfo_meta,
        plexmatch_meta,
        file_walk,
        folder_walk,
        parsed,
        fallback_query,
        fallback_year,
    } = selection;

    let sidecar_hint = nfo_meta
        .and_then(|meta| {
            metadata_identity_hint_from_nfo(MetadataIdentitySource::Nfo, meta, fallback_year)
        })
        .or_else(|| {
            plexmatch_meta.and_then(|meta| {
                metadata_identity_hint_from_nfo(
                    MetadataIdentitySource::Plexmatch,
                    meta,
                    fallback_year,
                )
            })
        });
    let (sidecar_id_hint, sidecar_title_hint) = match sidecar_hint {
        Some(hint) if hint.has_external_ids() => (Some(hint), None),
        hint => (None, hint),
    };

    // A sidecar whose only id is an AniDB one yields to a folder or file name
    // that carries a TVDB, IMDb or TMDB id.
    let (sidecar_id_hint, sidecar_anime_hint) = match sidecar_id_hint {
        Some(hint) if !hint.has_primary_ids() => (None, Some(hint)),
        hint => (hint, None),
    };

    metadata_identity_hint_from_library_scan_hint(library_scan_hint)
        .or(sidecar_id_hint)
        .or_else(|| {
            sidecar_anime_hint.map(|sidecar| {
                [file_walk, folder_walk]
                    .into_iter()
                    .flatten()
                    .find(|walk| {
                        walk.imdb_id.is_some() || walk.tmdb_id.is_some() || walk.tvdb_id.is_some()
                    })
                    .and_then(|walk| metadata_identity_hint_from_title_walk(Some(walk)))
                    .unwrap_or(sidecar)
            })
        })
        // A walk that carries an external id wins over one that only produced a
        // title. `Quiet Meridian (2019) {tmdb-900001}/Quiet Meridian (2019)
        // Bluray-1080p.mkv` parses a title out of the file name and the id out
        // of the folder; taking the file walk first would drop the id and send
        // the candidate to a title-text search, which is how a tagged folder
        // ended up bound to a different film with the same name. The same holds
        // against a sidecar that names a title and no id.
        .or_else(|| {
            [file_walk, folder_walk]
                .into_iter()
                .flatten()
                .find(|walk| walk.has_external_ids())
                .and_then(|walk| metadata_identity_hint_from_title_walk(Some(walk)))
        })
        .or(sidecar_title_hint)
        .or_else(|| metadata_identity_hint_from_title_walk(file_walk))
        .or_else(|| metadata_identity_hint_from_title_walk(folder_walk))
        .or_else(|| metadata_identity_hint_from_filename(parsed, fallback_query, fallback_year))
}

fn push_unique_batch_metadata_search(
    searches: &mut Vec<BatchMetadataSearchKey>,
    seen: &mut HashSet<BatchMetadataSearchKey>,
    type_hint: &'static str,
    query: &str,
    year: Option<u32>,
    identity_hint: Option<&MetadataIdentityHint>,
) {
    let Some(key) = BatchMetadataSearchKey::new(type_hint, query, year, identity_hint) else {
        return;
    };

    if seen.insert(key.clone()) {
        searches.push(key);
    }
}

fn summarize_metadata_search_item(item: &MetadataSearchItem) -> String {
    match item.year {
        Some(year) => format!("{} ({year})", item.name),
        None => item.name.clone(),
    }
}

pub(crate) fn build_library_scan_unmatched_search_attempts(
    type_hint: &'static str,
    search_candidates: &[String],
    year_hint_variants: &[Option<u32>],
    identity_hint: Option<&MetadataIdentityHint>,
    batch_search_results: &MetadataSearchResults,
) -> Vec<LibraryScanUnmatchedSearchAttempt> {
    let primary_year_hint = year_hint_variants.first().copied().flatten();

    year_hint_variants
        .iter()
        .flat_map(|year_hint| {
            search_candidates
                .iter()
                .filter_map(move |search_candidate| {
                    let key = BatchMetadataSearchKey::new(
                        type_hint,
                        search_candidate,
                        *year_hint,
                        identity_hint,
                    )?;
                    let results = batch_search_results
                        .get(&key)
                        .map_or(&[][..], |items| items.as_slice());

                    Some(LibraryScanUnmatchedSearchAttempt {
                        query: unmatched_search_attempt_query_label(
                            search_candidate,
                            *year_hint,
                            primary_year_hint,
                            identity_hint,
                        ),
                        result_count: results.len(),
                        top_results: results
                            .iter()
                            .take(3)
                            .map(summarize_metadata_search_item)
                            .collect(),
                        adult_results: AdultSearchResults {
                            count: results.iter().filter(|item| item.is_adult).count(),
                            top_results: results
                                .iter()
                                .take(3)
                                .enumerate()
                                .filter(|(_, item)| item.is_adult)
                                .map(|(index, _)| index)
                                .collect(),
                        },
                    })
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

/// Attempts made with the primary year hint keep the bare query text so the
/// persisted payload is unchanged for the common single-year case. Retries
/// with a different (or absent) year are labelled so the pending-import UI
/// shows what was actually tried.
///
/// The id-anchored attempt carries an empty query by design, which would leave
/// the operator staring at a blank row; it is labelled with the ids that were
/// asked for instead, so a failed lookup names the id that failed.
fn unmatched_search_attempt_query_label(
    search_candidate: &str,
    year_hint: Option<u32>,
    primary_year_hint: Option<u32>,
    identity_hint: Option<&MetadataIdentityHint>,
) -> String {
    if search_candidate.trim().is_empty()
        && let Some(label) = identity_hint.and_then(external_id_hint_label)
    {
        return label;
    }

    if year_hint == primary_year_hint {
        return search_candidate.to_string();
    }

    match year_hint {
        Some(year) => format!("{search_candidate} ({year})"),
        None => format!("{search_candidate} (no year)"),
    }
}

/// `tmdb-272878 imdb-tt0000000`-style label for the external ids a hint carries,
/// matching the `{tmdb-NNN}` folder-tag spelling operators already recognise.
pub(crate) fn external_id_hint_label(identity_hint: &MetadataIdentityHint) -> Option<String> {
    let label = [
        (ExternalIdProvider::Tmdb, identity_hint.tmdb_id.as_deref()),
        (ExternalIdProvider::Imdb, identity_hint.imdb_id.as_deref()),
        (ExternalIdProvider::Tvdb, identity_hint.tvdb_id.as_deref()),
    ]
    .into_iter()
    .chain(
        identity_hint
            .other_ids
            .iter()
            .map(|id| (id.provider, Some(id.value.as_str()))),
    )
    .filter_map(|(provider, value)| {
        let value = value?.trim();
        (!value.is_empty()).then(|| format!("{}-{value}", provider.as_str()))
    })
    .collect::<Vec<_>>()
    .join(" ");

    (!label.is_empty()).then_some(label)
}

pub(crate) fn library_scan_unmatched_reason_code(
    identity_hint: Option<&MetadataIdentityHint>,
    search_attempts: &[LibraryScanUnmatchedSearchAttempt],
) -> LibraryScanReason {
    if search_attempts
        .iter()
        .all(|attempt| attempt.result_count == 0)
    {
        if identity_hint.is_some_and(MetadataIdentityHint::has_external_ids) {
            return LibraryScanReason::MetadataIdLookupUnresolved;
        }
        LibraryScanReason::NoMetadataSearchResults
    } else {
        LibraryScanReason::NoAcceptableMetadataMatch
    }
}

pub(crate) async fn execute_batch_metadata_searches(
    metadata_gateway: Arc<dyn MetadataGateway>,
    search_keys: Vec<BatchMetadataSearchKey>,
    metadata_language: &str,
    cancel_token: Option<&CancellationToken>,
) -> AppResult<MetadataSearchResults> {
    if search_keys.is_empty() {
        return Ok(MetadataSearchResults::new());
    }

    let Some(resolved_ids) =
        resolve_search_key_ids(metadata_gateway.as_ref(), &search_keys, cancel_token).await?
    else {
        return Ok(MetadataSearchResults::new());
    };
    // A key whose only ids name no title the gateway knows has no search: the
    // empty result leaves it unmatched by id, never by its text.
    let queries = search_keys
        .iter()
        .enumerate()
        .map(|(index, key)| {
            let resolved = resolved_ids.get(&index);
            (resolved.is_some() || !key.needs_id_resolution()).then(|| key.search_query(resolved))
        })
        .collect::<Vec<_>>();

    let mut movie_queries_without_external_id = Vec::new();
    let mut movie_queries_with_external_id = Vec::new();
    let mut series_queries = Vec::new();
    for (key, query) in search_keys.iter().zip(&queries) {
        let Some(query) = query.clone() else {
            continue;
        };
        match key.type_hint {
            METADATA_TYPE_MOVIE if key.has_external_id() => {
                movie_queries_with_external_id.push(query);
            }
            METADATA_TYPE_MOVIE => movie_queries_without_external_id.push(query),
            _ => series_queries.push(query),
        }
    }

    let mut batched_results = HashMap::new();
    for (queries, create_missing) in [
        (movie_queries_without_external_id, false),
        (movie_queries_with_external_id, true),
    ] {
        if queries.is_empty() {
            continue;
        }
        let Some(movie_results) = await_cancellable_app_result(
            cancel_token,
            metadata_gateway.search_titles_batch(
                &queries,
                METADATA_TYPE_MOVIE,
                metadata_language,
                create_missing,
                // The files are already the operator's; an adult title has
                // to be found for them to be matched.
                AdultTitles::Include,
            ),
        )
        .await?
        else {
            return Ok(MetadataSearchResults::new());
        };
        batched_results.extend(movie_results);
    }

    // Series go through the title surface too: a series SMG knows only from
    // TMDB has no TVDB id and is found nowhere else. Queries that carry an
    // external id may ask SMG to create the series, exactly like movies.
    let (series_queries_with_external_id, series_queries_without_external_id): (Vec<_>, Vec<_>) =
        series_queries
            .into_iter()
            .partition(MetadataSearchQuery::has_external_id);
    for (queries, create_missing) in [
        (series_queries_without_external_id, false),
        (series_queries_with_external_id, true),
    ] {
        if queries.is_empty() {
            continue;
        }
        let Some(series_results) = await_cancellable_app_result(
            cancel_token,
            metadata_gateway.search_titles_batch(
                &queries,
                METADATA_TYPE_SERIES,
                metadata_language,
                create_missing,
                // The files are already the operator's; an adult title has
                // to be found for them to be matched.
                AdultTitles::Include,
            ),
        )
        .await?
        else {
            return Ok(MetadataSearchResults::new());
        };
        batched_results.extend(series_results);
    }

    let mut results = MetadataSearchResults::new();
    for (key, query) in search_keys.into_iter().zip(queries) {
        let items = query
            .and_then(|query| batched_results.get(&query).cloned())
            .unwrap_or_default();
        results.insert(key, Arc::new(items));
    }

    results.anime_id_reasons =
        unanswered_anime_id_reasons(metadata_gateway.as_ref(), &results, cancel_token).await?;
    Ok(results)
}

/// Why the gateway has no series for each anime id it left unanswered.
///
/// The search answers such an id with an empty list whatever the cause, so the
/// title resolver is asked, in one request for all of them and in none when
/// every id was answered. That request failing leaves those lookups unanswered
/// for now; it does not fail the rest of the batch.
async fn unanswered_anime_id_reasons(
    metadata_gateway: &dyn MetadataGateway,
    results: &MetadataSearchResults,
    cancel_token: Option<&CancellationToken>,
) -> AppResult<HashMap<BatchMetadataSearchKey, AnimeIdLookupReason>> {
    let (keys, refs): (Vec<_>, Vec<_>) = results
        .items
        .iter()
        .filter(|(key, items)| items.is_empty() && key.may_create_anime_series())
        .map(|(key, _)| {
            let external_ids = key
                .tvdb_id
                .iter()
                .map(|id| ExternalId::new(ExternalIdProvider::Tvdb.as_str(), id.as_str()))
                .chain(key.anime_source_ids().map(resolver_external_id))
                .collect();
            (
                key,
                TitleExternalRef {
                    smg_id: None,
                    external_ids,
                },
            )
        })
        .unzip();
    if refs.is_empty() {
        return Ok(HashMap::new());
    }
    let resolutions = match await_cancellable_app_result(
        cancel_token,
        metadata_gateway.resolve_titles(&refs, METADATA_TYPE_SERIES, true),
    )
    .await
    {
        Ok(Some(resolutions)) => resolutions,
        Ok(None) => return Ok(HashMap::new()),
        Err(error) => {
            tracing::warn!(
                %error,
                ids = keys.len(),
                "library scan could not ask why anime ids are unresolved"
            );
            return Ok(keys
                .into_iter()
                .map(|key| (key.clone(), AnimeIdLookupReason::GatewayUnavailable))
                .collect());
        }
    };
    Ok(resolutions
        .iter()
        .filter(|resolution| !resolution.resolved)
        .filter_map(|resolution| {
            let key = *keys.get(resolution.ref_index)?;
            let reason = AnimeIdLookupReason::from_resolution(resolution.reason)?;
            Some((key.clone(), reason))
        })
        .collect())
}

/// The gateway's reason for having no series behind a candidate's anime id.
pub(crate) fn series_id_lookup_reason(
    candidate: &PreparedSeriesLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
) -> Option<AnimeIdLookupReason> {
    candidate.search_candidates.iter().find_map(|query| {
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_SERIES,
            query,
            candidate.year_hint,
            candidate.identity_hint.as_ref(),
        )?;
        batch_search_results.anime_id_reason(&key)
    })
}

/// The searchable id behind each key whose own ids the title search does not
/// take, by the key's position. Asked in one request per title type, and in
/// none when no key needs it. `None` when the scan was cancelled.
async fn resolve_search_key_ids(
    metadata_gateway: &dyn MetadataGateway,
    search_keys: &[BatchMetadataSearchKey],
    cancel_token: Option<&CancellationToken>,
) -> AppResult<Option<HashMap<usize, ExternalIdHint>>> {
    let mut resolved_ids = HashMap::new();
    // Facets searched as the same title type share one request. The ids kept
    // from it depend only on that type, so the first such facet stands for all.
    let mut asked_types: Vec<&'static str> = Vec::new();
    for definition in crate::facet_definitions() {
        let facet = &definition.facet;
        let type_hint = metadata_search_type(facet);
        if asked_types.contains(&type_hint) {
            continue;
        }
        asked_types.push(type_hint);
        let (indexes, refs): (Vec<_>, Vec<_>) = search_keys
            .iter()
            .enumerate()
            .filter(|(_, key)| key.type_hint == type_hint && key.needs_id_resolution())
            .map(|(index, key)| {
                let external_ids = key.other_ids.iter().map(resolver_external_id).collect();
                (
                    index,
                    TitleExternalRef {
                        smg_id: None,
                        external_ids,
                    },
                )
            })
            .unzip();
        if refs.is_empty() {
            continue;
        }
        let Some(resolutions) = await_cancellable_app_result(
            cancel_token,
            metadata_gateway.resolve_titles(&refs, type_hint, false),
        )
        .await?
        else {
            return Ok(None);
        };
        for resolution in resolutions {
            if let Some(&index) = indexes.get(resolution.ref_index)
                && let Some(id) = searchable_id_of_resolution(&resolution, facet)
            {
                resolved_ids.insert(index, id);
            }
        }
    }
    Ok(Some(resolved_ids))
}

fn resolver_external_id(id: &ExternalIdHint) -> ExternalId {
    let source = id.provider.as_str();
    match id.provider {
        // The gateway resolves its own ids only when they are of kind `title`.
        ExternalIdProvider::Smg => ExternalId::with_kind(source, "title", id.value.as_str()),
        ExternalIdProvider::Imdb
        | ExternalIdProvider::Tmdb
        | ExternalIdProvider::Tvdb
        | ExternalIdProvider::AniDb
        | ExternalIdProvider::AniList
        | ExternalIdProvider::Mal
        | ExternalIdProvider::Trakt
        | ExternalIdProvider::Simkl
        | ExternalIdProvider::Kitsu
        | ExternalIdProvider::TvMaze
        | ExternalIdProvider::TvRage
        | ExternalIdProvider::Douban => ExternalId::new(source, id.value.as_str()),
    }
}

/// The id a resolved title is searched by: the one of the provider the title is
/// built from when it has it, then TVDB, TMDB or IMDb, then an anime id.
fn searchable_id_of_resolution(
    resolution: &TitleResolution,
    facet: &MediaFacet,
) -> Option<ExternalIdHint> {
    if !resolution.resolved {
        return None;
    }
    let id_of = |provider: ExternalIdProvider| {
        resolution
            .external_ids
            .iter()
            .filter(|id| crate::normalize::external_id_kind_fits_facet(id, facet))
            .filter(|id| ExternalIdProvider::parse(&id.source) == Some(provider))
            .find_map(|id| ExternalIdHint::normalized(provider, &id.value))
    };
    ExternalIdProvider::parse(&resolution.primary_source)
        .into_iter()
        .chain([
            ExternalIdProvider::Tvdb,
            ExternalIdProvider::Tmdb,
            ExternalIdProvider::Imdb,
            ExternalIdProvider::AniDb,
            ExternalIdProvider::Mal,
            ExternalIdProvider::AniList,
        ])
        .filter(|provider| provider.lookup() == ExternalIdLookup::Search)
        .find_map(id_of)
}

pub(crate) fn build_movie_metadata_batch_stats(
    candidates: &[PreparedMovieLibraryScanCandidate],
) -> (Vec<BatchMetadataSearchKey>, MetadataLookupBatchStats) {
    let mut stats = MetadataLookupBatchStats::default();
    let mut total_requested_searches = 0usize;
    let mut batch_searches = Vec::new();
    let mut seen_batch_searches = HashSet::new();

    for candidate in candidates {
        if !candidate.metadata_lookup_attempted {
            continue;
        }

        stats.logical_lookups = stats.logical_lookups.saturating_add(1);
        total_requested_searches = total_requested_searches.saturating_add(
            candidate
                .search_candidates
                .len()
                .saturating_mul(candidate.year_hint_variants.len().max(1)),
        );
        for year_hint in movie_candidate_year_hint_variants(candidate) {
            for search_candidate in &candidate.search_candidates {
                push_unique_batch_metadata_search(
                    &mut batch_searches,
                    &mut seen_batch_searches,
                    METADATA_TYPE_MOVIE,
                    search_candidate,
                    year_hint,
                    candidate.identity_hint.as_ref(),
                );
            }
        }
    }

    stats.executed_requests = batch_searches.len();
    stats.coalesced_requests = total_requested_searches.saturating_sub(stats.executed_requests);
    (batch_searches, stats)
}

pub(crate) fn build_series_metadata_batch_stats(
    candidates: &[PreparedSeriesLibraryScanCandidate],
) -> (Vec<BatchMetadataSearchKey>, MetadataLookupBatchStats) {
    let mut stats = MetadataLookupBatchStats::default();
    let mut batch_searches = Vec::new();
    let mut seen_batch_searches = HashSet::new();

    for candidate in candidates {
        if !candidate.metadata_lookup_attempted {
            continue;
        }

        stats.logical_lookups = stats.logical_lookups.saturating_add(1);
        for search_candidate in &candidate.search_candidates {
            push_unique_batch_metadata_search(
                &mut batch_searches,
                &mut seen_batch_searches,
                METADATA_TYPE_SERIES,
                search_candidate,
                candidate.year_hint,
                candidate.identity_hint.as_ref(),
            );
        }
    }

    stats.executed_requests = batch_searches.len();
    stats.coalesced_requests = stats
        .logical_lookups
        .saturating_sub(stats.executed_requests);
    (batch_searches, stats)
}

pub(crate) fn movie_candidate_batch_search_keys(
    candidate: &PreparedMovieLibraryScanCandidate,
) -> AppResult<Vec<BatchMetadataSearchKey>> {
    let year_hint_variants = movie_candidate_year_hint_variants(candidate);
    let mut keys = Vec::with_capacity(candidate.search_candidates.len() * year_hint_variants.len());

    for year_hint in year_hint_variants {
        for search_candidate in &candidate.search_candidates {
            keys.push(
                BatchMetadataSearchKey::new(
                    METADATA_TYPE_MOVIE,
                    search_candidate,
                    year_hint,
                    candidate.identity_hint.as_ref(),
                )
                .ok_or_else(|| {
                    AppError::Repository(format!(
                        "movie metadata lookup key unexpectedly missing for query '{}'",
                        search_candidate
                    ))
                })?,
            );
        }
    }

    Ok(keys)
}

pub(crate) fn series_candidate_batch_search_keys(
    candidate: &PreparedSeriesLibraryScanCandidate,
) -> AppResult<Vec<BatchMetadataSearchKey>> {
    if !candidate.metadata_lookup_attempted {
        return Ok(Vec::new());
    }

    candidate
        .search_candidates
        .iter()
        .map(|search_candidate| {
            BatchMetadataSearchKey::new(
                METADATA_TYPE_SERIES,
                search_candidate,
                candidate.year_hint,
                candidate.identity_hint.as_ref(),
            )
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "series metadata lookup key unexpectedly missing for query '{}'",
                    search_candidate
                ))
            })
        })
        .collect()
}

pub(crate) fn build_title_match_candidates(queries: &[String]) -> Vec<String> {
    let mut title_match_candidates = Vec::new();
    let mut title_match_seen = HashSet::new();

    for query in queries {
        let title_match_key = crate::title_matching::canonical_lookup_key(query);
        if !title_match_key.is_empty() && title_match_seen.insert(title_match_key.clone()) {
            title_match_candidates.push(title_match_key);
        }
    }

    title_match_candidates
}

fn expand_search_candidates(queries: &[String]) -> Vec<String> {
    let mut search_candidates = Vec::new();
    let mut seen = HashSet::new();

    for query in queries {
        for variant in crate::title_matching::search_variants(query) {
            let dedupe_key = variant
                .nfkc()
                .flat_map(char::to_lowercase)
                .collect::<String>();
            if dedupe_key.trim().is_empty() || !seen.insert(dedupe_key) {
                continue;
            }
            search_candidates.push(variant);
        }
    }

    search_candidates
}

pub(crate) fn split_ready_metadata_candidates<T, F>(
    candidates: Vec<T>,
    search_results: &MetadataSearchResults,
    mut candidate_keys: F,
) -> AppResult<(Vec<T>, Vec<T>)>
where
    F: FnMut(&T) -> AppResult<Vec<BatchMetadataSearchKey>>,
{
    let mut ready = Vec::new();
    let mut pending = Vec::new();

    for candidate in candidates {
        let keys = candidate_keys(&candidate)?;
        if metadata_candidate_has_auto_safe_result(&keys, search_results)
            || keys.iter().all(|key| search_results.contains_key(key))
        {
            ready.push(candidate);
        } else {
            pending.push(candidate);
        }
    }

    Ok((ready, pending))
}

fn metadata_candidate_has_auto_safe_result(
    keys: &[BatchMetadataSearchKey],
    search_results: &MetadataSearchResults,
) -> bool {
    keys.iter()
        .filter_map(|key| search_results.get(key))
        .any(|items| items.iter().any(|item| item.auto_match_safe))
}

pub(crate) fn next_metadata_search_chunk<T, F>(
    candidates: &[T],
    search_results: &MetadataSearchResults,
    max_keys: usize,
    mut candidate_keys: F,
) -> AppResult<Vec<BatchMetadataSearchKey>>
where
    F: FnMut(&T) -> AppResult<Vec<BatchMetadataSearchKey>>,
{
    let mut chunk = Vec::new();
    let mut seen = HashSet::new();

    for candidate in candidates {
        if chunk.len() >= max_keys {
            break;
        }

        let Some(key) = candidate_keys(candidate)?
            .into_iter()
            .find(|key| !search_results.contains_key(key) && seen.insert(key.clone()))
        else {
            continue;
        };

        chunk.push(key);
    }

    Ok(chunk)
}

fn count_candidates_with_metadata_lookup<T, F>(
    candidates: &[T],
    mut candidate_keys: F,
) -> AppResult<usize>
where
    F: FnMut(&T) -> AppResult<Vec<BatchMetadataSearchKey>>,
{
    let mut count = 0usize;

    for candidate in candidates {
        if !candidate_keys(candidate)?.is_empty() {
            count = count.saturating_add(1);
        }
    }

    Ok(count)
}

#[expect(
    clippy::too_many_arguments,
    reason = "batched metadata resolution coordinates gateway, progress, and candidate state explicitly"
)]
pub(crate) async fn resolve_refresh_metadata_batches<T, BuildStats, CandidateKeys>(
    metadata_gateway: Arc<dyn MetadataGateway>,
    metadata_language: &str,
    coordinator: &LibraryScanCoordinator,
    unresolved_candidates: Vec<T>,
    metadata_lookup_stats: &mut MetadataLookupBatchStats,
    build_stats: BuildStats,
    candidate_keys: CandidateKeys,
    empty_chunk_message: &'static str,
    cancel_token: Option<&CancellationToken>,
) -> AppResult<(Vec<Vec<T>>, MetadataSearchResults)>
where
    BuildStats: Fn(&[T]) -> (Vec<BatchMetadataSearchKey>, MetadataLookupBatchStats),
    CandidateKeys: Fn(&T) -> AppResult<Vec<BatchMetadataSearchKey>> + Copy,
{
    let (_searches, batch_lookup_stats) = build_stats(&unresolved_candidates);
    metadata_lookup_stats.absorb(batch_lookup_stats);

    if unresolved_candidates.is_empty() {
        return Ok((Vec::new(), MetadataSearchResults::new()));
    }

    if batch_lookup_stats.logical_lookups > 0 {
        coordinator
            .add_metadata_total(batch_lookup_stats.logical_lookups)
            .await;
        coordinator.mark_metadata_total_known().await;
    }
    coordinator.publish_progress().await;

    let mut pending_candidates = unresolved_candidates;
    let mut ready_batches = Vec::new();
    let mut batch_search_results = MetadataSearchResults::new();

    while !pending_candidates.is_empty() {
        let (ready_candidates, still_pending) = split_ready_metadata_candidates(
            pending_candidates,
            &batch_search_results,
            candidate_keys,
        )?;
        pending_candidates = still_pending;

        if !ready_candidates.is_empty() {
            let ready_lookup_count =
                count_candidates_with_metadata_lookup(&ready_candidates, candidate_keys)?;
            if ready_lookup_count > 0 {
                coordinator
                    .mark_metadata_completed_and_publish(ready_lookup_count)
                    .await;
            }
            ready_batches.push(ready_candidates);
            continue;
        }

        if library_scan_cancel_requested(cancel_token) {
            break;
        }

        let search_chunk = next_metadata_search_chunk(
            &pending_candidates,
            &batch_search_results,
            LIBRARY_SCAN_METADATA_SEARCH_BATCH_SIZE,
            candidate_keys,
        )?;
        if search_chunk.is_empty() {
            return Err(AppError::Repository(empty_chunk_message.into()));
        }

        batch_search_results.extend(
            execute_batch_metadata_searches(
                metadata_gateway.clone(),
                search_chunk,
                metadata_language,
                cancel_token,
            )
            .await?,
        );
    }

    Ok((ready_batches, batch_search_results))
}

#[cfg(test)]
pub(crate) async fn prepare_movie_library_scan_candidates(
    files: &[LibraryFile],
    library_path: &str,
) -> AppResult<Vec<PreparedMovieLibraryScanCandidate>> {
    let mut prepare_set = tokio::task::JoinSet::new();

    for (index, file) in files.iter().cloned().enumerate() {
        let library_path = library_path.to_string();
        prepare_set.spawn(async move {
            Ok::<_, AppError>((
                index,
                prepare_movie_library_scan_candidate(file, library_path).await?,
            ))
        });
    }

    let mut prepared_results = vec![None; prepare_set.len()];
    while let Some(result) = prepare_set.join_next().await {
        let (index, candidate) =
            result.map_err(|error| AppError::Repository(error.to_string()))??;
        prepared_results[index] = Some(candidate);
    }

    Ok(prepared_results.into_iter().flatten().collect())
}

pub(crate) async fn prepare_series_library_scan_candidates(
    folders: &[PathBuf],
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<Vec<PreparedSeriesLibraryScanCandidate>> {
    let mut prepare_set = tokio::task::JoinSet::new();

    for (index, folder) in folders.iter().cloned().enumerate() {
        let scan_hints = scan_hints.cloned();
        prepare_set.spawn(async move {
            Ok::<_, AppError>((
                index,
                prepare_series_library_scan_candidate(folder, scan_hints.as_ref()).await?,
            ))
        });
    }

    let mut prepared_results = vec![None; prepare_set.len()];
    while let Some(result) = prepare_set.join_next().await {
        let (index, candidate) =
            result.map_err(|error| AppError::Repository(error.to_string()))??;
        prepared_results[index] = Some(candidate);
    }

    Ok(prepared_results.into_iter().flatten().collect())
}

pub(crate) fn select_movie_metadata_from_batch_results(
    candidate: &PreparedMovieLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
) -> AppResult<Option<MetadataSearchItem>> {
    if !candidate.metadata_lookup_attempted {
        return Ok(None);
    }

    // Year hints are the outer loop on purpose: every query variant is tried
    // with the primary year before the folder year, and only then without a
    // year at all.
    for year_hint in movie_candidate_year_hint_variants(candidate) {
        for search_candidate in &candidate.search_candidates {
            let key = BatchMetadataSearchKey::new(
                METADATA_TYPE_MOVIE,
                search_candidate,
                year_hint,
                candidate.identity_hint.as_ref(),
            )
            .ok_or_else(|| {
                AppError::Repository("movie metadata lookup key unexpectedly missing".to_string())
            })?;
            let results_for_query = batch_search_results.get(&key).ok_or_else(|| {
                AppError::Repository(format!(
                    "movie metadata lookup result missing for query '{}'",
                    search_candidate
                ))
            })?;

            if let Some(best) = select_safe_batch_match(results_for_query.as_ref()) {
                return Ok(with_metadata_match_fallback_name(
                    best,
                    movie_candidate_fallback_title(candidate),
                ));
            }
        }
    }

    Ok(None)
}

pub(crate) fn select_series_metadata_from_batch_results(
    candidate: &PreparedSeriesLibraryScanCandidate,
    batch_search_results: &MetadataSearchResults,
) -> AppResult<Option<MetadataSearchItem>> {
    if !candidate.metadata_lookup_attempted {
        return Ok(None);
    }

    for search_candidate in &candidate.search_candidates {
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_SERIES,
            search_candidate,
            candidate.year_hint,
            candidate.identity_hint.as_ref(),
        )
        .ok_or_else(|| {
            AppError::Repository("series metadata lookup key unexpectedly missing".to_string())
        })?;
        let results_for_query = batch_search_results.get(&key).ok_or_else(|| {
            AppError::Repository(format!(
                "series metadata lookup result missing for query '{}'",
                search_candidate
            ))
        })?;

        if let Some(best) = select_safe_batch_match(results_for_query.as_ref()) {
            return Ok(with_metadata_match_fallback_name(
                best,
                series_candidate_fallback_title(candidate),
            ));
        }
    }

    Ok(None)
}

fn select_safe_batch_match(results: &[MetadataSearchItem]) -> Option<MetadataSearchItem> {
    results.first().filter(|item| item.auto_match_safe).cloned()
}

fn with_metadata_match_fallback_name(
    mut item: MetadataSearchItem,
    fallback: Option<&str>,
) -> Option<MetadataSearchItem> {
    if item.name.trim().is_empty() {
        item.name = fallback?.trim().to_string();
    }
    (!item.name.trim().is_empty()).then_some(item)
}

fn movie_candidate_fallback_title(candidate: &PreparedMovieLibraryScanCandidate) -> Option<&str> {
    candidate
        .identity_hint
        .as_ref()
        .and_then(|hint| hint.title.as_deref())
        .or_else(|| {
            candidate
                .nfo_meta
                .as_ref()
                .and_then(|nfo| nfo.title.as_deref())
        })
        .or_else(|| non_empty_str(candidate.query.as_str()))
        .or_else(|| non_empty_str(candidate.file.display_name.as_str()))
}

fn series_candidate_fallback_title(candidate: &PreparedSeriesLibraryScanCandidate) -> Option<&str> {
    candidate
        .identity_hint
        .as_ref()
        .and_then(|hint| hint.title.as_deref())
        .or_else(|| {
            candidate
                .nfo_meta
                .as_ref()
                .and_then(|nfo| nfo.title.as_deref())
        })
        .or_else(|| non_empty_str(candidate.query.as_str()))
        .or_else(|| candidate.folder_name.as_deref().and_then(non_empty_str))
}

fn non_empty_str(value: &str) -> Option<&str> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then_some(trimmed)
}

#[cfg(test)]
async fn prepare_movie_library_scan_candidate(
    file: LibraryFile,
    library_path: String,
) -> AppResult<PreparedMovieLibraryScanCandidate> {
    build_prepared_movie_library_scan_candidate(file.clone(), false, vec![file], library_path, None)
        .await
}

pub(crate) async fn prepare_movie_library_scan_entries(
    library_scanner: Arc<dyn LibraryScanner>,
    entries: &[MovieTopLevelEntry],
    library_path: &str,
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<Vec<PreparedMovieLibraryScanCandidate>> {
    let mut prepared_results = vec![None; entries.len()];

    for (chunk_index, entry_chunk) in entries.chunks(MOVIE_ENTRY_PREP_CONCURRENCY).enumerate() {
        let mut prepare_set = tokio::task::JoinSet::new();
        let chunk_start = chunk_index * MOVIE_ENTRY_PREP_CONCURRENCY;

        for (offset, entry) in entry_chunk.iter().cloned().enumerate() {
            let index = chunk_start + offset;
            let library_path = library_path.to_string();
            let library_scanner = library_scanner.clone();
            let scan_hints = scan_hints.cloned();
            prepare_set.spawn(async move {
                Ok::<_, AppError>((
                    index,
                    prepare_movie_library_scan_entry(
                        library_scanner,
                        entry,
                        library_path,
                        scan_hints.as_ref(),
                    )
                    .await?,
                ))
            });
        }

        while let Some(result) = prepare_set.join_next().await {
            let (index, candidate) =
                result.map_err(|error| AppError::Repository(error.to_string()))??;
            prepared_results[index] = Some(candidate);
        }
    }

    Ok(prepared_results.into_iter().flatten().collect())
}

async fn prepare_movie_library_scan_entry(
    library_scanner: Arc<dyn LibraryScanner>,
    entry: MovieTopLevelEntry,
    library_path: String,
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<PreparedMovieLibraryScanCandidate> {
    match prepare_movie_candidate_evidence(library_scanner, entry, library_path, scan_hints).await?
    {
        MovieCandidateEvidence::Candidate {
            mut candidate,
            inline_inventory,
        } => {
            if let Some(files) = inline_inventory {
                candidate.discovered_files = files;
            }
            Ok(*candidate)
        }
    }
}

/// Evidence-only movie candidate preparation for the streaming scan pipeline.
///
/// Reads only title-level signals: the direct children of the entry (one
/// shallow listing), sidecars (`movie.nfo`, same-stem NFO, `.plexmatch`), and
/// filename/folder-name hints. The recursive inventory walk runs separately;
/// candidates produced here carry an empty `discovered_files` list and the
/// pipeline attaches the real file list at match/inventory rendezvous.
///
/// Folders without direct-child video still produce title evidence from the
/// folder name and sidecars. Recursive inventory runs downstream so empty
/// title folders can be adopted and nested layouts can still count files.
pub(crate) enum MovieCandidateEvidence {
    Candidate {
        candidate: Box<PreparedMovieLibraryScanCandidate>,
        /// Present when evidence gathering already produced the exact
        /// inventory (top-level movie files and root-level movie files).
        inline_inventory: Option<Vec<LibraryFile>>,
    },
}

pub(crate) async fn prepare_movie_candidate_evidence(
    library_scanner: Arc<dyn LibraryScanner>,
    entry: MovieTopLevelEntry,
    library_path: String,
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<MovieCandidateEvidence> {
    let entry_path = path_to_stored_string(&entry.path);

    if !entry.is_dir {
        let file = LibraryFile {
            path: entry_path.clone(),
            display_name: entry
                .path
                .file_stem()
                .map_or_default(|stem| stem.to_string_lossy().into_owned())
                .trim()
                .to_string(),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        };
        let mut representative = file.clone();
        representative.nfo_path =
            matching_movie_nfo_path_async(&stored_path_to_path_buf(&file.path)).await;
        let candidate = build_prepared_movie_library_scan_candidate(
            representative,
            false,
            Vec::new(),
            library_path,
            scan_hints,
        )
        .await?;
        return Ok(MovieCandidateEvidence::Candidate {
            candidate: Box::new(candidate),
            inline_inventory: Some(vec![file]),
        });
    }

    let mut children = library_scanner
        .scan_directory_children(entry_path.as_str())
        .await?;
    children.sort_by(|left, right| left.path.cmp(&right.path));

    if children.is_empty() {
        let file = build_movie_folder_representative_file(&entry).await;
        let candidate = build_prepared_movie_library_scan_candidate(
            file,
            true,
            Vec::new(),
            library_path,
            scan_hints,
        )
        .await?;
        return Ok(MovieCandidateEvidence::Candidate {
            candidate: Box::new(candidate),
            inline_inventory: None,
        });
    }

    let file = build_movie_entry_representative_file(&entry, &children).await?;
    let candidate = build_prepared_movie_library_scan_candidate(
        file,
        false,
        Vec::new(),
        library_path,
        scan_hints,
    )
    .await?;
    Ok(MovieCandidateEvidence::Candidate {
        candidate: Box::new(candidate),
        inline_inventory: None,
    })
}

async fn build_movie_folder_representative_file(entry: &MovieTopLevelEntry) -> LibraryFile {
    let path = path_to_stored_string(&entry.path);
    let display_name = entry
        .path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.clone())
        .trim()
        .to_string();
    LibraryFile {
        path: path.clone(),
        display_name,
        nfo_path: directory_movie_nfo_path(&entry.path, &path).await,
        size_bytes: None,
        source_signature_scheme: None,
        source_signature_value: None,
    }
}

async fn build_movie_entry_representative_file(
    entry: &MovieTopLevelEntry,
    discovered_files: &[LibraryFile],
) -> AppResult<LibraryFile> {
    if !entry.is_dir {
        let mut file = discovered_files
            .first()
            .cloned()
            .ok_or_else(|| AppError::Repository("movie entry unexpectedly had no files".into()))?;
        file.nfo_path = matching_movie_nfo_path_async(&stored_path_to_path_buf(&file.path)).await;
        return Ok(file);
    }

    let primary_candidate = detect_primary_movie_entry_file(&entry.path, discovered_files).await?;
    let mut file = if let Some(primary_path) = primary_candidate.as_ref() {
        discovered_files
            .iter()
            .find(|candidate| &candidate.path == primary_path)
            .cloned()
            .unwrap_or_else(|| discovered_files[0].clone())
    } else {
        discovered_files[0].clone()
    };

    file.nfo_path = directory_movie_nfo_path(&entry.path, &file.path).await;
    Ok(file)
}

async fn same_stem_movie_nfo_path(path: &Path) -> Option<String> {
    let same_stem = path.with_extension("nfo");
    if Disk::process().follow(&same_stem).await.is(EntryKind::File) {
        return Some(path_to_stored_string(&same_stem));
    }

    None
}

async fn directory_movie_nfo_path(entry_path: &Path, file_path: &str) -> Option<String> {
    let file_path_buf = stored_path_to_path_buf(file_path);
    if let Some(nfo_path) = same_stem_movie_nfo_path(&file_path_buf).await {
        return Some(nfo_path);
    }

    // Associate the folder-level movie.nfo with the entry's representative file
    // unconditionally, matching the background-refresh path
    // (matching_movie_nfo_path). The previous `primary_candidate == file_path`
    // gate silently dropped the NFO (and its external ids) whenever the
    // representative fell back to discovered_files[0] or primary detection
    // returned None, leaving titles to a slow, id-less text search.
    let movie_nfo = entry_path.join("movie.nfo");
    if Disk::process().follow(&movie_nfo).await.is(EntryKind::File) {
        return Some(path_to_stored_string(&movie_nfo));
    }

    None
}

async fn detect_primary_movie_entry_file(
    entry_path: &Path,
    discovered_files: &[LibraryFile],
) -> AppResult<Option<String>> {
    let immediate_files = discovered_files
        .iter()
        .filter(|file| stored_path_to_path_buf(&file.path).parent() == Some(entry_path))
        .map(|file| file.path.clone())
        .collect::<Vec<_>>();

    if immediate_files.len() == 1 {
        let path = immediate_files[0].clone();
        return Ok((!is_sample_video_candidate(&stored_path_to_path_buf(&path))).then_some(path));
    }

    if immediate_files.is_empty() {
        return Ok(None);
    }

    let mut non_sample_videos = Vec::new();
    for path in immediate_files {
        if is_sample_video_candidate(&stored_path_to_path_buf(&path)) {
            continue;
        }
        non_sample_videos.push(path);
    }

    Ok((non_sample_videos.len() == 1).then(|| non_sample_videos[0].clone()))
}

async fn build_prepared_movie_library_scan_candidate(
    file: LibraryFile,
    representative_is_directory: bool,
    discovered_files: Vec<LibraryFile>,
    library_path: String,
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<PreparedMovieLibraryScanCandidate> {
    let leaf_key = crate::library_scan_file_leaf_key(&file.path);
    let full_path_key = crate::library_scan_file_full_path_key(&file.path);
    if let Some(identity_hint) = external_import_identity_hint_for_scan_path(
        scan_hints,
        LibraryScanHintFacet::Movie,
        leaf_key.as_deref(),
        full_path_key.as_deref(),
    ) {
        return Ok(PreparedMovieLibraryScanCandidate {
            boundary_evidence: None,
            linked_folders: Vec::new(),
            linked_boundary: None,
            file,
            representative_is_directory,
            discovered_files,
            parsed_release: crate::ParsedReleaseMetadata::default(),
            nfo_meta: None,
            identity_hint: Some(identity_hint),
            query: String::new(),
            year_hint: None,
            year_hint_variants: vec![None],
            query_variants: Vec::new(),
            search_candidates: vec![String::new()],
            metadata_lookup_attempted: true,
        });
    }

    let nfo_meta = read_valid_movie_nfo_metadata(file.nfo_path.as_deref()).await;
    let file_path = stored_path_to_path_buf(&file.path);
    let library_root = stored_path_to_path_buf(&library_path);
    // A folder representative stands for the title folder itself. Whatever
    // sits above it is an organizing folder (an alphabetical bucket under a
    // nested template, or the library root), never title evidence.
    let filename_parse = parse_library_filename(&if representative_is_directory {
        LibraryFilenameParseInput::title_folder(file_path.as_path())
    } else {
        LibraryFilenameParseInput::title_only(file_path.as_path(), Some(library_root.as_path()))
    });
    let parsed_release = filename_parse.parsed_release.clone();
    let query_evidence = filename_parse.query_evidence;
    let query_variants = query_evidence.queries.clone();
    let extracted_year_hint = query_evidence.year;
    let fallback_query = query_variants.first().cloned().unwrap_or_default();
    let local_identity_hint = select_metadata_identity_hint(MetadataIdentityHintSelection {
        library_scan_hint: None,
        nfo_meta: nfo_meta.as_ref(),
        plexmatch_meta: None,
        file_walk: query_evidence.file_walk.as_ref(),
        folder_walk: query_evidence.folder_walk.as_ref(),
        parsed: &parsed_release,
        fallback_query: &fallback_query,
        fallback_year: extracted_year_hint,
    });
    let identity_hint = if local_identity_hint
        .as_ref()
        .is_some_and(MetadataIdentityHint::has_external_ids)
    {
        local_identity_hint
    } else {
        external_import_identity_hint_for_scan_path(
            scan_hints,
            LibraryScanHintFacet::Movie,
            leaf_key.as_deref(),
            full_path_key.as_deref(),
        )
        .or(local_identity_hint)
    };

    let external_import_identity_only = identity_hint
        .as_ref()
        .is_some_and(|hint| hint.is_external_import_hint() && hint.has_external_ids());
    let query = if external_import_identity_only {
        String::new()
    } else {
        identity_hint
            .as_ref()
            .and_then(|hint| hint.title.clone())
            .unwrap_or_else(|| fallback_query.clone())
            .trim()
            .to_string()
    };
    let year_hint = if external_import_identity_only {
        None
    } else {
        identity_hint
            .as_ref()
            .and_then(|hint| hint.year)
            .or(extracted_year_hint)
    };

    let mut search_candidates = Vec::new();
    let has_external_ids = identity_hint
        .as_ref()
        .is_some_and(MetadataIdentityHint::has_external_ids);
    let metadata_lookup_attempted = has_external_ids || !query.trim().is_empty();
    // A candidate anchored on a real external id resolves by id, so the year
    // retries would only add gateway traffic. Retry years only for the
    // text-matched case, where a filename year that disagrees with the folder
    // year is what blocks the auto-match.
    let year_hint_variants = if has_external_ids {
        vec![year_hint]
    } else {
        movie_year_hint_variants(year_hint, query_evidence.folder_year)
    };

    if metadata_lookup_attempted {
        // An external id (folder/filename walk, NFO, plexmatch, arr-import) is
        // authoritative, so the only lookup is the empty-query, id-anchored one
        // (SMG resolves by id only when the query is empty). There is
        // deliberately no title-text fallback: SMG answers a text query with the
        // film it already knows and flags it auto-match-safe, so a folder
        // carrying `{tmdb-272878}` used to bind to a same-named or similarly
        // named film SMG had not been asked about. Without the fallback the item
        // stays unmatched with an id-specific reason, and the next scan retries
        // the id (SMG creates unknown ids a batch at a time).
        if has_external_ids {
            search_candidates.push(String::new());
        } else {
            let raw_queries = query_variants
                .iter()
                .cloned()
                .chain(std::iter::once(query.clone()))
                .collect::<Vec<_>>();
            search_candidates.extend(expand_search_candidates(&raw_queries));
        }
    }

    Ok(PreparedMovieLibraryScanCandidate {
        boundary_evidence: None,
        linked_folders: Vec::new(),
        linked_boundary: None,
        file,
        representative_is_directory,
        discovered_files,
        parsed_release,
        nfo_meta,
        identity_hint,
        query,
        year_hint,
        year_hint_variants,
        query_variants,
        search_candidates,
        metadata_lookup_attempted,
    })
}

pub(crate) async fn prepare_series_library_scan_candidate(
    folder: PathBuf,
    scan_hints: Option<&LibraryScanHintSet>,
) -> AppResult<PreparedSeriesLibraryScanCandidate> {
    let folder_name = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned());

    let Some(folder_name_value) = folder_name.clone() else {
        return Ok(PreparedSeriesLibraryScanCandidate {
            folder_path: folder,
            linked_folders: Vec::new(),
            folder_name: None,
            nfo_meta: None,
            identity_hint: None,
            query: String::new(),
            year_hint: None,
            search_candidates: Vec::new(),
            title_match_candidates: Vec::new(),
            metadata_lookup_attempted: false,
        });
    };

    let folder_path = folder.to_string_lossy();
    let folder_key = crate::library_scan_folder_leaf_key(folder_path.as_ref());
    let full_path_key = crate::library_scan_folder_full_path_key(folder_path.as_ref());
    if let Some(identity_hint) = external_import_identity_hint_for_scan_path(
        scan_hints,
        LibraryScanHintFacet::Series,
        folder_key.as_deref(),
        full_path_key.as_deref(),
    ) {
        return Ok(PreparedSeriesLibraryScanCandidate {
            folder_path: folder,
            linked_folders: Vec::new(),
            folder_name,
            nfo_meta: None,
            identity_hint: Some(identity_hint),
            query: String::new(),
            year_hint: None,
            search_candidates: vec![String::new()],
            title_match_candidates: Vec::new(),
            metadata_lookup_attempted: true,
        });
    }

    let nfo_meta = read_tvshow_nfo_metadata(folder.clone()).await;
    let plexmatch_meta = read_plexmatch_metadata(Some(folder.clone())).await;
    let clean_name = normalize_folder_name(&strip_parser_unknown_id_tags(&folder_name_value));
    let (fallback_query, extracted_year_hint) = strip_year_suffix(&clean_name);
    let filename_parse =
        parse_library_filename(&LibraryFilenameParseInput::title_folder(folder.as_path()));
    let mut folder_walk = filename_parse.query_evidence.file_walk.clone();
    let release_title = release_named_folder_title(
        &folder_name_value,
        folder_walk.as_ref(),
        &filename_parse.parsed_release,
    );
    if let (Some(walk), Some(title)) = (folder_walk.as_mut(), release_title.as_ref()) {
        walk.title = Some(title.clone());
    }
    let fallback_query = release_title
        .or_else(|| folder_walk.as_ref().and_then(|walk| walk.title.clone()))
        .unwrap_or(fallback_query)
        .trim()
        .to_string();
    let extracted_year_hint = folder_walk
        .as_ref()
        .and_then(|walk| walk.year)
        .or(extracted_year_hint);
    let parsed_release = filename_parse.parsed_release;
    let local_identity_hint = select_metadata_identity_hint(MetadataIdentityHintSelection {
        library_scan_hint: None,
        nfo_meta: nfo_meta.as_ref(),
        plexmatch_meta: plexmatch_meta.as_ref(),
        file_walk: None,
        folder_walk: folder_walk.as_ref(),
        parsed: &parsed_release,
        fallback_query: &fallback_query,
        fallback_year: extracted_year_hint,
    });
    let identity_hint = if local_identity_hint
        .as_ref()
        .is_some_and(MetadataIdentityHint::has_external_ids)
    {
        local_identity_hint
    } else {
        external_import_identity_hint_for_scan_path(
            scan_hints,
            LibraryScanHintFacet::Series,
            folder_key.as_deref(),
            full_path_key.as_deref(),
        )
        .or(local_identity_hint)
    };
    let external_import_identity_only = identity_hint
        .as_ref()
        .is_some_and(|hint| hint.is_external_import_hint() && hint.has_external_ids());
    let query = if external_import_identity_only {
        String::new()
    } else {
        identity_hint
            .as_ref()
            .and_then(|hint| hint.title.clone())
            .unwrap_or_else(|| fallback_query.clone())
            .trim()
            .to_string()
    };
    let year_hint = if external_import_identity_only {
        None
    } else {
        identity_hint
            .as_ref()
            .and_then(|hint| hint.year)
            .or(extracted_year_hint)
    };

    let has_external_ids = identity_hint
        .as_ref()
        .is_some_and(MetadataIdentityHint::has_external_ids);
    let metadata_lookup_attempted = has_external_ids || !query.is_empty();
    let (search_candidates, title_match_candidates) = if metadata_lookup_attempted {
        let raw_queries = if external_import_identity_only {
            vec![String::new()]
        } else {
            vec![query.clone()]
        };
        let mut search_candidates = Vec::new();
        // Same rule as the movie path: an external id is authoritative, so the
        // id-anchored lookup is the only metadata search. A title-text fallback
        // would let SMG answer with a different show it already knows, flagged
        // auto-match-safe, and bind the folder to it.
        if has_external_ids {
            search_candidates.push(String::new());
        } else {
            search_candidates.extend(expand_search_candidates(&raw_queries));
        }
        let title_match_candidates = build_title_match_candidates(&raw_queries);
        (search_candidates, title_match_candidates)
    } else {
        (Vec::new(), Vec::new())
    };

    Ok(PreparedSeriesLibraryScanCandidate {
        folder_path: folder,
        linked_folders: Vec::new(),
        folder_name,
        nfo_meta,
        identity_hint,
        query,
        year_hint,
        search_candidates,
        title_match_candidates,
        metadata_lookup_attempted,
    })
}

#[cfg(test)]
pub(crate) async fn preload_movie_library_scan_candidates(
    metadata_gateway: Arc<dyn MetadataGateway>,
    files: &[LibraryFile],
    library_path: &str,
) -> AppResult<(Vec<MovieLibraryScanCandidate>, MetadataLookupBatchStats)> {
    let prepared_candidates = prepare_movie_library_scan_candidates(files, library_path).await?;
    let (batch_searches, stats) = build_movie_metadata_batch_stats(&prepared_candidates);
    let batch_search_results =
        execute_batch_metadata_searches(metadata_gateway, batch_searches, "eng", None).await?;
    let mut results = Vec::with_capacity(prepared_candidates.len());

    for candidate in prepared_candidates {
        let selected_metadata =
            select_movie_metadata_from_batch_results(&candidate, &batch_search_results)?;

        results.push(MovieLibraryScanCandidate { selected_metadata });
    }

    Ok((results, stats))
}

#[cfg(test)]
pub(crate) async fn preload_series_library_scan_candidates(
    metadata_gateway: Arc<dyn MetadataGateway>,
    folders: &[PathBuf],
) -> AppResult<(Vec<SeriesLibraryScanCandidate>, MetadataLookupBatchStats)> {
    let prepared_candidates = prepare_series_library_scan_candidates(folders, None).await?;
    let (batch_searches, stats) = build_series_metadata_batch_stats(&prepared_candidates);
    let batch_search_results =
        execute_batch_metadata_searches(metadata_gateway, batch_searches, "eng", None).await;
    let batch_search_error = batch_search_results.as_ref().err().map(ToString::to_string);
    let batch_search_results = batch_search_results.unwrap_or_default();
    let mut results = Vec::with_capacity(prepared_candidates.len());

    for candidate in prepared_candidates {
        let (selected_metadata, metadata_lookup_error) = if candidate.metadata_lookup_attempted {
            if let Some(error) = batch_search_error.as_ref() {
                (None, Some(error.clone()))
            } else {
                (
                    select_series_metadata_from_batch_results(&candidate, &batch_search_results)?,
                    None,
                )
            }
        } else {
            (None, None)
        };

        results.push(SeriesLibraryScanCandidate {
            nfo_meta: candidate.nfo_meta,
            query: candidate.query,
            selected_metadata,
            metadata_lookup_error,
        });
    }

    Ok((results, stats))
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    use super::*;
    use crate::library_discovery::extract_library_queries;
    use crate::{
        BulkMetadataResult, LibraryFileBatchReceiver, MovieMetadata, MultiMetadataSearchResult,
        RichMetadataSearchItem, TitleResolutionReason,
    };
    use async_trait::async_trait;
    use std::assert_matches;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    type CountingSearchResults =
        Arc<Mutex<HashMap<(String, String), Result<Vec<MetadataSearchItem>, String>>>>;

    #[derive(Clone, Default)]
    struct CountingMetadataGateway {
        search_results: CountingSearchResults,
        search_calls: Arc<Mutex<Vec<(String, String)>>>,
    }

    impl CountingMetadataGateway {
        fn search_key(type_hint: &str, query: &str) -> (String, String) {
            (type_hint.to_string(), query.trim().to_ascii_uppercase())
        }

        fn set_search_results(
            &self,
            type_hint: &str,
            query: &str,
            results: Vec<MetadataSearchItem>,
        ) {
            self.search_results
                .lock()
                .unwrap()
                .insert(Self::search_key(type_hint, query), Ok(results));
        }

        fn set_search_error(&self, type_hint: &str, query: &str, message: &str) {
            self.search_results
                .lock()
                .unwrap()
                .insert(Self::search_key(type_hint, query), Err(message.to_string()));
        }

        fn search_call_count(&self, type_hint: &str, query: &str) -> usize {
            let normalized_key = Self::search_key(type_hint, query);
            self.search_calls
                .lock()
                .unwrap()
                .iter()
                .filter(|logged_key| *logged_key == &normalized_key)
                .count()
        }
    }

    #[async_trait]
    impl MetadataGateway for CountingMetadataGateway {
        async fn search_tvdb(
            &self,
            query: &str,
            type_hint: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<MetadataSearchItem>> {
            let key = Self::search_key(type_hint, query);
            self.search_calls.lock().unwrap().push(key.clone());
            match self
                .search_results
                .lock()
                .unwrap()
                .get(&key)
                .cloned()
                .unwrap_or_else(|| Ok(Vec::new()))
            {
                Ok(results) => Ok(results),
                Err(message) => Err(AppError::Repository(message)),
            }
        }

        async fn search_tvdb_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _language: &str,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            let mut results = HashMap::new();

            for query in queries {
                let key = Self::search_key(&query.type_hint, &query.query);
                self.search_calls.lock().unwrap().push(key.clone());
                let value = match self
                    .search_results
                    .lock()
                    .unwrap()
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| Ok(Vec::new()))
                {
                    Ok(items) => items,
                    Err(message) => return Err(AppError::Repository(message)),
                };
                results.insert(query.clone(), value);
            }

            Ok(results)
        }

        async fn search_titles_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _kind: &str,
            language: &str,
            _create_missing: bool,
            _adult_titles: AdultTitles,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            self.search_tvdb_batch(queries, language).await
        }

        async fn search_tvdb_rich(
            &self,
            _query: &str,
            _type_hint: &str,
            _limit: i32,
            _language: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<RichMetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_multi(
            &self,
            _query: &str,
            _limit: i32,
            _language: &str,
        ) -> AppResult<MultiMetadataSearchResult> {
            panic!("unused in test")
        }

        async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
            panic!("unused in test")
        }

        async fn get_metadata_bulk(
            &self,
            _movie_tvdb_ids: &[i64],
            _series_tvdb_ids: &[i64],
            _language: &str,
        ) -> AppResult<BulkMetadataResult> {
            panic!("unused in test")
        }
    }

    type DelayedScanResponses = Arc<Mutex<HashMap<String, (u64, Vec<LibraryFile>)>>>;

    #[derive(Clone, Default)]
    struct DelayedLibraryScanner {
        responses: DelayedScanResponses,
        scan_library_calls: Arc<std::sync::atomic::AtomicUsize>,
        scan_directory_calls: Arc<std::sync::atomic::AtomicUsize>,
    }

    impl DelayedLibraryScanner {
        fn set_response(&self, root: &str, delay_ms: u64, files: Vec<LibraryFile>) {
            self.responses
                .lock()
                .unwrap()
                .insert(root.to_string(), (delay_ms, files));
        }

        fn scan_library_call_count(&self) -> usize {
            self.scan_library_calls
                .load(std::sync::atomic::Ordering::SeqCst)
        }

        fn scan_directory_call_count(&self) -> usize {
            self.scan_directory_calls
                .load(std::sync::atomic::Ordering::SeqCst)
        }
    }

    #[derive(Clone)]
    struct DelayedBatchMetadataGateway {
        delay: Duration,
    }

    impl DelayedBatchMetadataGateway {
        fn new(delay: Duration) -> Self {
            Self { delay }
        }
    }

    #[async_trait]
    impl MetadataGateway for DelayedBatchMetadataGateway {
        async fn search_tvdb(
            &self,
            _query: &str,
            _type_hint: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<MetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _language: &str,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            tokio::time::sleep(self.delay).await;
            Ok(queries
                .iter()
                .cloned()
                .map(|query| (query, Vec::new()))
                .collect())
        }

        async fn search_titles_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _kind: &str,
            language: &str,
            _create_missing: bool,
            _adult_titles: AdultTitles,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            self.search_tvdb_batch(queries, language).await
        }

        async fn search_tvdb_rich(
            &self,
            _query: &str,
            _type_hint: &str,
            _limit: i32,
            _language: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<RichMetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_multi(
            &self,
            _query: &str,
            _limit: i32,
            _language: &str,
        ) -> AppResult<MultiMetadataSearchResult> {
            panic!("unused in test")
        }

        async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
            panic!("unused in test")
        }

        async fn get_metadata_bulk(
            &self,
            _movie_tvdb_ids: &[i64],
            _series_tvdb_ids: &[i64],
            _language: &str,
        ) -> AppResult<BulkMetadataResult> {
            panic!("unused in test")
        }
    }

    #[async_trait]
    impl LibraryScanner for DelayedLibraryScanner {
        async fn scan_library(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
            self.scan_library_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.scan_files(root).await
        }

        async fn scan_directory(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
            self.scan_directory_calls
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            self.scan_files(root).await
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
    }

    impl DelayedLibraryScanner {
        async fn scan_files(&self, root: &str) -> AppResult<Vec<LibraryFile>> {
            let (delay_ms, files) = self
                .responses
                .lock()
                .unwrap()
                .get(root)
                .cloned()
                .unwrap_or_default();
            if delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(delay_ms)).await;
            }
            Ok(files)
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

    fn build_prepared_movie_candidate(
        search_candidates: &[&str],
    ) -> PreparedMovieLibraryScanCandidate {
        PreparedMovieLibraryScanCandidate {
            boundary_evidence: None,
            linked_folders: Vec::new(),
            linked_boundary: None,
            file: build_library_file("/library/Movie/Movie.mkv"),
            representative_is_directory: false,
            discovered_files: vec![build_library_file("/library/Movie/Movie.mkv")],
            parsed_release: crate::ParsedReleaseMetadata::default(),
            nfo_meta: None,
            identity_hint: None,
            query: search_candidates
                .first()
                .copied()
                .unwrap_or_default()
                .to_string(),
            year_hint: None,
            year_hint_variants: vec![None],
            query_variants: search_candidates
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
            search_candidates: search_candidates
                .iter()
                .map(|value| (*value).to_string())
                .collect(),
            metadata_lookup_attempted: !search_candidates.is_empty(),
        }
    }

    #[test]
    fn select_metadata_identity_hint_prefers_nfo_over_plexmatch_and_filename() {
        let nfo = NfoMetadata {
            imdb_id: Some("tt1234567".into()),
            title: Some("NFO Title".into()),
            year: Some(2022),
            ..Default::default()
        };
        let plexmatch = NfoMetadata {
            imdb_id: Some("tt7654321".into()),
            title: Some("Plexmatch Title".into()),
            year: Some(2021),
            ..Default::default()
        };
        let parsed = crate::ParsedReleaseMetadata {
            imdb_id: Some("tt9999999".into()),
            normalized_title: "Filename Title".into(),
            year: Some(2020),
            ..Default::default()
        };

        let hint = select_metadata_identity_hint(MetadataIdentityHintSelection {
            library_scan_hint: None,
            nfo_meta: Some(&nfo),
            plexmatch_meta: Some(&plexmatch),
            file_walk: None,
            folder_walk: None,
            parsed: &parsed,
            fallback_query: "Filename Title",
            fallback_year: Some(2020),
        })
        .expect("identity hint");

        assert_eq!(hint.source, MetadataIdentitySource::Nfo);
        assert_eq!(hint.imdb_id.as_deref(), Some("tt1234567"));
        assert_eq!(hint.title.as_deref(), Some("NFO Title"));
        assert_eq!(hint.year, Some(2022));
    }

    #[test]
    fn select_metadata_identity_hint_falls_through_empty_nfo_to_plexmatch() {
        let empty_nfo = NfoMetadata::default();
        let plexmatch = NfoMetadata {
            tmdb_id: Some("438631".into()),
            title: Some("Plexmatch Title".into()),
            ..Default::default()
        };
        let parsed = crate::ParsedReleaseMetadata {
            normalized_title: "Filename Title".into(),
            ..Default::default()
        };

        let hint = select_metadata_identity_hint(MetadataIdentityHintSelection {
            library_scan_hint: None,
            nfo_meta: Some(&empty_nfo),
            plexmatch_meta: Some(&plexmatch),
            file_walk: None,
            folder_walk: None,
            parsed: &parsed,
            fallback_query: "Filename Title",
            fallback_year: None,
        })
        .expect("identity hint");

        assert_eq!(hint.source, MetadataIdentitySource::Plexmatch);
        assert_eq!(hint.tmdb_id.as_deref(), Some("438631"));
        assert_eq!(hint.title.as_deref(), Some("Plexmatch Title"));
    }

    #[test]
    fn select_metadata_identity_hint_prefers_arr_hint_over_nfo_and_filename() {
        let scan_hint = LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportRadarr,
            facet: LibraryScanHintFacet::Movie,
            path_key: path_to_stored_string(Path::new("/movies/The Lantern Supremacy (2004)")),
            full_path_key: None,
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tmdb,
                value: "2502".to_string(),
            }],
        };
        let nfo = NfoMetadata {
            tvdb_id: Some("2502".into()),
            title: Some("Pelton".into()),
            ..Default::default()
        };
        let parsed = crate::ParsedReleaseMetadata {
            normalized_title: "Pelton".into(),
            year: Some(1970),
            ..Default::default()
        };

        let hint = select_metadata_identity_hint(MetadataIdentityHintSelection {
            library_scan_hint: Some(&scan_hint),
            nfo_meta: Some(&nfo),
            plexmatch_meta: None,
            file_walk: None,
            folder_walk: None,
            parsed: &parsed,
            fallback_query: "Pelton",
            fallback_year: Some(1970),
        })
        .expect("identity hint");

        assert_eq!(hint.source, MetadataIdentitySource::ExternalImportRadarr);
        assert_eq!(hint.tmdb_id.as_deref(), Some("2502"));
        assert_eq!(hint.tvdb_id, None);
        assert_eq!(hint.title, None);
    }

    #[test]
    fn select_safe_batch_match_trusts_smg_auto_match_safe() {
        let pelton_tvdb_signal = MetadataSearchItem {
            is_adult: false,
            tvdb_id: "2502".to_string(),
            smg_id: None,
            primary_source: None,
            external_ids: vec![],
            name: "Pelton".to_string(),
            year: Some(1970),
            auto_match_safe: true,
            auto_match_signals: vec!["external_id:tvdb".to_string()],
        };

        assert_eq!(
            select_safe_batch_match(&[pelton_tvdb_signal]).map(|item| item.name),
            Some("Pelton".to_string())
        );
    }

    #[tokio::test]
    async fn folder_representative_never_queries_its_organizing_folder() {
        let folder = Path::new("/movies/Z/Zqvx Empty Placeholder (1999)");
        let file = LibraryFile {
            path: path_to_stored_string(folder),
            display_name: "Zqvx Empty Placeholder (1999)".to_string(),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        };

        let candidate = build_prepared_movie_library_scan_candidate(
            file,
            true,
            Vec::new(),
            path_to_stored_string(Path::new("/movies")),
            None,
        )
        .await
        .expect("candidate");

        assert!(
            candidate
                .query_variants
                .iter()
                .any(|query| query == "Zqvx Empty Placeholder"),
            "queries: {:?}",
            candidate.query_variants
        );
        assert!(
            !candidate.query_variants.iter().any(|query| query == "Z"),
            "the alphabetical bucket leaked into the queries: {:?}",
            candidate.query_variants
        );
        assert_eq!(candidate.year_hint, Some(1999));
    }

    #[tokio::test]
    async fn arr_hint_only_movie_candidate_uses_id_only_batch_search() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let nfo_path = tempdir.path().join("movie.nfo");
        std::fs::write(
            &nfo_path,
            r#"<movie><title>Noisy NFO Title</title><year>1901</year><tvdbid>1</tvdbid></movie>"#,
        )
        .expect("write misleading movie nfo");
        let file_path = path_to_stored_string(Path::new("/scryer/Pelton (1970)/Pelton.1970.mkv"));
        let arr_file_path = r"D:\Movies\Pelton (1970)\Pelton.1970.mkv";
        let file = LibraryFile {
            path: file_path.clone(),
            display_name: "Pelton.1970".to_string(),
            nfo_path: Some(path_to_stored_string(&nfo_path)),
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        };
        let mut scan_hints = LibraryScanHintSet::new();
        scan_hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportRadarr,
            facet: LibraryScanHintFacet::Movie,
            path_key: crate::library_scan_file_leaf_key(arr_file_path).expect("leaf key"),
            full_path_key: None,
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tmdb,
                value: "2502".to_string(),
            }],
        });

        let candidate = build_prepared_movie_library_scan_candidate(
            file.clone(),
            false,
            vec![file],
            path_to_stored_string(Path::new("/movies")),
            Some(&scan_hints),
        )
        .await
        .expect("candidate");

        assert!(candidate.metadata_lookup_attempted);
        assert_eq!(candidate.query, "");
        assert_eq!(candidate.year_hint, None);
        assert!(candidate.nfo_meta.is_none());
        assert!(candidate.query_variants.is_empty());
        assert_eq!(candidate.search_candidates, vec![String::new()]);
        assert_eq!(
            candidate
                .identity_hint
                .as_ref()
                .and_then(|hint| hint.tmdb_id.as_deref()),
            Some("2502")
        );

        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("id-only key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "2502".to_string(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "The Lantern Supremacy".to_string(),
                year: Some(2004),
                auto_match_safe: true,
                auto_match_signals: vec!["external_id:tmdb".to_string()],
            }]),
        );

        assert_eq!(
            select_movie_metadata_from_batch_results(&candidate, &results)
                .expect("metadata selection")
                .map(|item| item.name),
            Some("The Lantern Supremacy".to_string())
        );
    }

    #[tokio::test]
    async fn arr_series_folder_hint_matches_leaf_folder_across_roots() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Fathomline (2021)");
        std::fs::create_dir_all(&folder).expect("create folder");
        std::fs::write(
            folder.join("tvshow.nfo"),
            r#"<tvshow><title>Noisy NFO Title</title><year>1901</year><tvdbid>1</tvdbid></tvshow>"#,
        )
        .expect("write misleading tvshow nfo");
        std::fs::write(
            folder.join(".plexmatch"),
            "title: Noisy Plexmatch Title\ntvdbid: 2\n",
        )
        .expect("write misleading plexmatch");
        let mut scan_hints = LibraryScanHintSet::new();
        scan_hints.push(LibraryScanHint {
            source: LibraryScanHintSource::ExternalImportSonarr,
            facet: LibraryScanHintFacet::Series,
            path_key: crate::library_scan_folder_leaf_key(r"D:\Series\Fathomline (2021)")
                .expect("leaf key"),
            full_path_key: None,
            ids: vec![ExternalIdHint {
                provider: ExternalIdProvider::Tvdb,
                value: "366972".to_string(),
            }],
        });

        let candidate = prepare_series_library_scan_candidate(folder, Some(&scan_hints))
            .await
            .expect("candidate");

        assert_eq!(candidate.query, "");
        assert_eq!(candidate.year_hint, None);
        assert!(candidate.nfo_meta.is_none());
        assert_eq!(candidate.search_candidates, vec![String::new()]);
        assert!(candidate.title_match_candidates.is_empty());
        assert_eq!(
            candidate
                .identity_hint
                .as_ref()
                .and_then(|hint| hint.tvdb_id.as_deref()),
            Some("366972")
        );
    }

    #[tokio::test]
    async fn read_valid_movie_nfo_metadata_accepts_url_only_id_sidecar() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let nfo_path = tempdir.path().join("movie.nfo");
        std::fs::write(&nfo_path, "https://www.imdb.com/title/tt1234567/").expect("write nfo");

        let meta = read_valid_movie_nfo_metadata(Some(&path_to_stored_string(&nfo_path)))
            .await
            .expect("URL-only NFO should be usable metadata");

        assert_eq!(meta.imdb_id.as_deref(), Some("tt1234567"));
    }

    #[tokio::test]
    async fn prepare_movie_candidate_evidence_uses_empty_folder_sidecar_without_recursive_scan() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let root = tempdir.path().join("movies");
        let folder = root.join("scan-item-folder (2024)");
        std::fs::create_dir_all(&folder).expect("create movie folder");
        let nfo_path = folder.join("movie.nfo");
        std::fs::write(
            &nfo_path,
            r#"<movie><title>Sidecar Item</title><tvdbid>12345</tvdbid></movie>"#,
        )
        .expect("write movie nfo");

        let scanner = DelayedLibraryScanner::default();
        scanner.set_response(path_to_stored_string(&folder).as_str(), 0, Vec::new());

        let evidence = prepare_movie_candidate_evidence(
            Arc::new(scanner.clone()),
            MovieTopLevelEntry {
                path: folder.clone(),
                is_dir: true,
            },
            path_to_stored_string(&root),
            None,
        )
        .await
        .expect("prepare empty folder movie evidence");

        let MovieCandidateEvidence::Candidate {
            candidate,
            inline_inventory,
        } = evidence;
        assert!(inline_inventory.is_none());
        assert_eq!(scanner.scan_directory_call_count(), 1);
        assert_eq!(candidate.file.path, path_to_stored_string(&folder));
        assert_eq!(
            candidate.file.nfo_path.as_deref(),
            Some(path_to_stored_string(&nfo_path).as_str())
        );

        let keys = movie_candidate_batch_search_keys(&candidate).expect("movie search keys");
        assert_eq!(keys.first().map(|key| key.query.as_str()), Some(""));
        assert_eq!(
            keys.first().and_then(|key| key.tvdb_id.as_deref()),
            Some("12345")
        );
    }

    #[tokio::test]
    async fn a_tvshow_nfo_past_the_size_limit_reads_as_missing() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let ordinary = tempdir.path().join("Harbor Lantern");
        std::fs::create_dir(&ordinary).expect("create ordinary folder");
        let nfo = r#"<tvshow><title>Harbor Lantern</title><tvdbid>900011</tvdbid></tvshow>"#;
        std::fs::write(ordinary.join("tvshow.nfo"), nfo).expect("write ordinary nfo");

        let meta = read_tvshow_nfo_metadata(ordinary.clone())
            .await
            .expect("an ordinary tvshow.nfo is read");
        assert_eq!(meta.tvdb_id.as_deref(), Some("900011"));

        let oversized = tempdir.path().join("Harbor Lantern Oversized");
        std::fs::create_dir(&oversized).expect("create oversized folder");
        let file = std::fs::File::create(oversized.join("tvshow.nfo")).expect("create nfo");
        std::io::Write::write_all(&mut &file, nfo.as_bytes()).expect("write nfo head");
        file.set_len(TVSHOW_NFO_MAX_BYTES + 1).expect("extend nfo");
        drop(file);

        assert!(read_tvshow_nfo_metadata(oversized).await.is_none());
    }

    #[tokio::test]
    async fn read_valid_movie_nfo_metadata_rejects_tvshow_root() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let nfo_path = tempdir.path().join("movie.nfo");
        std::fs::write(
            &nfo_path,
            r#"<tvshow><title>Wrong Root</title><tvdbid>12345</tvdbid></tvshow>"#,
        )
        .expect("write nfo");

        let meta = read_valid_movie_nfo_metadata(Some(&path_to_stored_string(&nfo_path))).await;

        assert!(meta.is_none());
    }

    fn nightfall_tvshow_nfo_fixture() -> &'static str {
        r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?>
<tvshow>
  <plot>Nightfall!! follows the remnant wardens of a ruined sky-kingdom as they try to stop a shard-born eclipse from swallowing the last inhabited cities.</plot>
  <outline>Nightfall!! follows the remnant wardens of a ruined sky-kingdom as they try to stop a shard-born eclipse from swallowing the last inhabited cities.</outline>
  <lockdata>false</lockdata>
  <dateadded>2026-04-21 04:22:41</dateadded>
  <title>Nightfall!!</title>
  <originaltitle>Nightfall!! Kage no Requiem</originaltitle>
  <trailer>plugin://plugin.video.youtube/play/?video_id=_Iqc-dG8peA</trailer>
  <trailer>plugin://plugin.video.youtube/play/?video_id=Vt4zSf3CfRA</trailer>
  <rating>5</rating>
  <year>2022</year>
  <mpaa>TV-MA</mpaa>
  <collectionnumber>156898</collectionnumber>
  <imdb_id>tt17736234</imdb_id>
  <tmdbid>156898</tmdbid>
  <premiered>1992-08-25</premiered>
  <releasedate>1992-08-25</releasedate>
  <enddate>1993-06-25</enddate>
  <runtime>25</runtime>
  <genre>Anime</genre>
  <genre>magic</genre>
  <genre>stereotypes</genre>
  <genre>super power</genre>
  <genre>violence</genre>
  <studio />
  <studio>Netflix</studio>
  <tag>anime</tag>
  <tag>based on manga</tag>
  <tag>combat</tag>
  <tag>dark fantasy</tag>
  <tag>ecchi</tag>
  <tag>heavy metal</tag>
  <tag>magic</tag>
  <tag>original net animation (ona)</tag>
  <tag>remake</tag>
  <tag>seinen</tag>
  <anidbid>10</anidbid>
  <tvdbid>415677</tvdbid>
  <tvdbslugid>nightfall-2022</tvdbslugid>
  <art>
    <poster>/config/metadata/library/df/df254e34942e2f83823ce24206a65630/poster.jpg</poster>
    <fanart>/config/metadata/library/df/df254e34942e2f83823ce24206a65630/backdrop.jpg</fanart>
  </art>
  <id>415677</id>
  <episodeguide>
    <url cache="415677.xml">http://www.thetvdb.com/api/1D62F2F90030C444/series/415677/all/en.zip</url>
  </episodeguide>
  <season>-1</season>
  <episode>-1</episode>
  <status>Ended</status>
</tvshow>"#
    }

    #[test]
    fn extract_library_queries_uses_movie_title_variants_for_root_files() {
        let (queries, year) = extract_library_queries(
            "/library/Mon.Phare.A.K.A.My.Lighthouse.2020.1080p.BluRay.mkv",
            "/library",
        );

        assert_eq!(year, Some(2020));
        assert_eq!(
            queries,
            vec![
                "MON PHARE AKA MY LIGHTHOUSE".to_string(),
                "MON PHARE".to_string(),
                "MY LIGHTHOUSE".to_string()
            ]
        );
    }

    #[test]
    fn extract_library_queries_prefers_simple_file_title_walk() {
        let (queries, year) = extract_library_queries(
            "/Volumes/Media/Movies/Feranki A Sand Max Saga (2024)/Feranki A Sand Max Saga (2024) Remux-2160p.mkv",
            "/Volumes/Media/Movies",
        );

        assert_eq!(
            queries.first().map(String::as_str),
            Some("Feranki A Sand Max Saga")
        );
        assert!(queries.iter().any(|query| query == "FERANKI A SAND"));
        assert_eq!(year, Some(2024));
    }

    #[test]
    fn extract_library_queries_keeps_release_style_names_on_release_parser_path() {
        let (queries, year) = extract_library_queries(
            "/library/Example.Movie.2024.MAX.WEB-DL.2160p-GRP.mkv",
            "/library",
        );

        assert_eq!(queries.first().map(String::as_str), Some("EXAMPLE MOVIE"));
        assert!(!queries.iter().any(|query| query == "Example Movie"));
        assert_eq!(year, Some(2024));
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_uses_simple_title_walk() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("Fathomline (2021)");
        std::fs::create_dir_all(&folder).expect("create series folder");

        let candidate = prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepared candidate");

        assert_eq!(candidate.query, "Fathomline");
        assert_eq!(candidate.year_hint, Some(2021));
        assert_eq!(
            candidate.search_candidates.first().map(String::as_str),
            Some("Fathomline")
        );
    }

    async fn series_folder_query(name: &str) -> (String, Option<u32>) {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join(name);
        std::fs::create_dir_all(&folder).expect("create series folder");
        let candidate = prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepared candidate");
        (candidate.query, candidate.year_hint)
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_searches_the_title_of_a_release_named_folder() {
        for (name, title, year) in [
            (
                "[Harborsub] Quiet Lantern (BD 1080p HEVC Opus EAC-3 Atmos) [Dual-Audio] v2",
                "QUIET LANTERN",
                None,
            ),
            (
                "[Harborsub] Quiet Lantern (2021) [BD 1080p HEVC] [Dual-Audio]",
                "QUIET LANTERN",
                Some(2021),
            ),
            (
                "Quiet Lantern (BD 1080p HEVC) [Dual-Audio]",
                "QUIET LANTERN",
                None,
            ),
            // The brackets belong to the title when the year follows them.
            (
                "[Quiet Lantern] (2023) [1080p]",
                "Quiet Lantern",
                Some(2023),
            ),
            (
                "[Quiet Lantern] (2023) 1080p WEB-DL x265",
                "Quiet Lantern",
                Some(2023),
            ),
        ] {
            assert_eq!(
                series_folder_query(name).await,
                (title.to_string(), year),
                "{name}"
            );
        }
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_keeps_the_query_of_other_folder_shapes() {
        for (name, query, year) in [
            ("Quiet Lantern", "Quiet Lantern", None),
            ("Quiet Lantern (2021)", "Quiet Lantern", Some(2021)),
            ("Quiet Lantern [2021]", "Quiet Lantern", Some(2021)),
            ("Quiet Lantern (US)", "Quiet Lantern (US)", None),
            ("Quiet Lantern Part [II]", "Quiet Lantern Part [II]", None),
            (
                "[Harborsub] Quiet Lantern",
                "[Harborsub] Quiet Lantern",
                None,
            ),
            ("Rascal!! (2022)", "Rascal!!", Some(2022)),
        ] {
            assert_eq!(
                series_folder_query(name).await,
                (query.to_string(), year),
                "{name}"
            );
        }
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_keeps_the_id_of_a_dotted_folder() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("14.27.85 (2016) {tvdb-900021}");
        std::fs::create_dir_all(&folder).expect("create series folder");

        let candidate = prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepared candidate");

        let identity = candidate.identity_hint.as_ref().expect("identity hint");
        assert_eq!(identity.tvdb_id.as_deref(), Some("900021"));
        assert_eq!(candidate.year_hint, Some(2016));
        assert_eq!(candidate.search_candidates, vec![String::new()]);
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_reads_a_dotted_folder_without_an_id() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("Dr. Quillfeather (2019)");
        std::fs::create_dir_all(&folder).expect("create series folder");

        let candidate = prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepared candidate");

        assert_eq!(candidate.query, "Dr Quillfeather");
        assert_eq!(candidate.year_hint, Some(2019));
    }

    #[tokio::test]
    async fn prepare_series_folder_candidate_uses_title_and_year_hint_shape() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("Rascal!! (2022)");
        std::fs::create_dir_all(&folder).expect("create series folder");

        let candidate = prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepared candidate");

        assert_eq!(candidate.query, "Rascal!!");
        assert_eq!(candidate.year_hint, Some(2022));
        assert_eq!(
            candidate.search_candidates.first().map(String::as_str),
            Some("Rascal!!")
        );
        assert!(
            !candidate
                .search_candidates
                .iter()
                .any(|query| query == "Rascal!! (2022)")
        );

        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_SERIES,
            "Rascal!!",
            Some(2022),
            candidate.identity_hint.as_ref(),
        )
        .expect("series key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "415677".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Rascal!! (2022)".into(),
                year: Some(2022),
                auto_match_safe: true,
                auto_match_signals: vec![
                    "exact_title_year_hint".into(),
                    "exact_year".into(),
                    "score_gap_clear".into(),
                ],
            }]),
        );

        let selected = select_series_metadata_from_batch_results(&candidate, &results)
            .expect("series batch selection")
            .expect("safe year-hint match");
        assert_eq!(selected.tvdb_id, "415677");
    }

    #[test]
    fn extract_library_queries_uses_parent_folder_when_filename_is_placeholder() {
        let (queries, year) =
            extract_library_queries("/library/My Lighthouse (2020)/movie.mkv", "/library");

        assert_eq!(queries, vec!["MY LIGHTHOUSE".to_string()]);
        assert_eq!(year, Some(2020));
    }

    #[test]
    fn extract_library_queries_uses_parent_folder_when_filename_is_obfuscated() {
        let (queries, year) = extract_library_queries(
            "/library/Harbor.Pilot.And.The.Silent.Harbors.Part1.2010.720p.BluRay.DTS.x264-LEGION-Obfuscated/aUUKqrO833LbSr7VlByumnR24y7ULADpVJ7K0FTnPhPMqpp0KIIaLSLYXJmyjm.mkv",
            "/library",
        );

        assert_eq!(
            queries,
            vec!["HARBOR PILOT AND THE SILENT HARBORS PART 1".to_string()]
        );
        assert_eq!(year, Some(2010));
    }

    #[test]
    fn extract_library_queries_keeps_raw_parent_folder_title_when_parser_is_lossy() {
        let (queries, year) = extract_library_queries(
            "/library/The Harbor King 1½ (2004)/The Harbor King 1½ (2004) Bluray-1080p.mkv",
            "/library",
        );

        assert_eq!(year, Some(2004));
        assert!(queries.iter().any(|query| query == "The Harbor King 1½"));
    }

    #[test]
    fn extract_library_queries_keeps_raw_human_folder_title_without_explicit_year_suffix() {
        let (queries, year) = extract_library_queries(
            "/library/The Harbor King 1½/The Harbor King 1½ Bluray-1080p.mkv",
            "/library",
        );

        assert_eq!(year, None);
        assert!(queries.iter().any(|query| query == "The Harbor King 1½"));
    }

    #[test]
    fn extract_library_queries_keeps_raw_parent_folder_title_when_context_parse_supplies_year() {
        let (queries, year) = extract_library_queries(
            "/library/The Harbor King 1½ 2004/The Harbor King 1½ Bluray-1080p.mkv",
            "/library",
        );

        assert_eq!(year, Some(2004));
        assert!(queries.iter().any(|query| query == "The Harbor King 1½"));
    }

    #[test]
    fn extract_library_queries_prefers_release_year_over_stale_folder_year() {
        let (queries, year) = extract_library_queries(
            "/library/Glass Harbor (2020)/Glass.Harbor.2021.2160p.BluRay.REMUX.HEVC.DTS-HD.MA.TrueHD.7.1.Atmos-FGT.mkv",
            "/library",
        );

        assert_eq!(queries, vec!["GLASS HARBOR".to_string()]);
        assert_eq!(year, Some(2021));
    }

    #[test]
    fn extract_library_queries_prefers_filename_over_parent_folder_for_nested_movie() {
        let (queries, year) = extract_library_queries(
            "/library/Glass Harbor (2020)/Glass.Harbor.Part.Two.2024.2160p.WEB-DL.H265-GRP.mkv",
            "/library",
        );

        assert_eq!(
            queries,
            vec!["GLASS HARBOR TWO".to_string(), "GLASS HARBOR".to_string()]
        );
        assert_eq!(year, Some(2024));
    }

    #[test]
    fn extract_library_queries_keeps_full_circuit_breakers_crash_the_grid_title() {
        let (queries, year) = extract_library_queries(
            "/library/Circuit Breakers Crash the Grid 2 (2018)/Circuit Breakers Crash the Grid 2.mkv",
            "/library",
        );

        assert_eq!(
            queries,
            vec!["CIRCUIT BREAKERS CRASH THE GRID 2".to_string()]
        );
        assert_eq!(year, Some(2018));
    }

    #[cfg(unix)]
    #[test]
    fn extract_library_queries_uses_lossy_non_utf8_stem() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(
            b"/library/Glass.Harbor.\xFF.2021.2160p.WEB-DL.mkv",
        ));
        let stored_path = path_to_stored_string(path);
        let (queries, year) = extract_library_queries(&stored_path, "/library");

        assert!(!queries.is_empty());
        assert!(queries.iter().any(|query| query.contains("GLASS HARBOR")));
        assert_eq!(year, Some(2021));
    }

    #[test]
    fn build_title_match_candidates_deduplicates_canonical_queries() {
        let raw_candidates = vec![
            "Glass Harbor".to_string(),
            "Glass.Harbor".to_string(),
            "LANTERN, The".to_string(),
        ];

        assert_eq!(
            build_title_match_candidates(&raw_candidates),
            vec!["glass harbor".to_string(), "the lantern".to_string()]
        );
    }

    fn year_retry_search_item(auto_match_safe: bool) -> MetadataSearchItem {
        MetadataSearchItem {
            is_adult: false,
            tvdb_id: "movie-harborlight".into(),
            smg_id: None,
            primary_source: None,
            external_ids: vec![],
            name: "Harborlight Divide".into(),
            year: Some(1999),
            auto_match_safe,
            auto_match_signals: vec!["exact_title".into()],
        }
    }

    #[tokio::test]
    async fn movie_candidate_retries_folder_year_when_filename_year_disagrees() {
        let file = build_library_file(
            "/library/Movies/Harborlight Divide (1999)/Harborlight Divide (2005).mkv",
        );
        let candidate = prepare_movie_library_scan_candidate(file, "/library/Movies".to_string())
            .await
            .expect("prepared movie candidate");

        assert_eq!(candidate.year_hint, Some(2005));
        assert_eq!(
            candidate.year_hint_variants,
            vec![Some(2005), Some(1999), None]
        );

        let (keys, stats) = build_movie_metadata_batch_stats(std::slice::from_ref(&candidate));
        assert_eq!(stats.executed_requests, keys.len());
        assert_eq!(
            stats.executed_requests + stats.coalesced_requests,
            candidate.search_candidates.len() * 3
        );
        assert!(keys.iter().any(|key| key.year == Some(2005)));
        assert!(keys.iter().any(|key| key.year == Some(1999)));
        assert!(keys.iter().any(|key| key.year.is_none()));

        // SMG returns the same title for every year here but only marks it
        // auto-match safe for the folder year (or with no year at all).
        let results: MetadataSearchResults = keys
            .into_iter()
            .map(|key| {
                let auto_match_safe = key.year != Some(2005);
                (key, Arc::new(vec![year_retry_search_item(auto_match_safe)]))
            })
            .collect();

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("folder-year retry auto-match");

        assert_eq!(selected.tvdb_id, "movie-harborlight");
    }

    #[tokio::test]
    async fn movie_candidate_with_agreeing_years_issues_no_extra_requests() {
        let file = build_library_file(
            "/library/Movies/Harborlight Divide (1999)/Harborlight Divide (1999).mkv",
        );
        let candidate = prepare_movie_library_scan_candidate(file, "/library/Movies".to_string())
            .await
            .expect("prepared movie candidate");

        assert_eq!(candidate.year_hint, Some(1999));
        assert_eq!(candidate.year_hint_variants, vec![Some(1999)]);

        let (keys, stats) = build_movie_metadata_batch_stats(std::slice::from_ref(&candidate));

        assert!(keys.iter().all(|key| key.year == Some(1999)));
        assert_eq!(stats.executed_requests, keys.len());
        assert_eq!(
            stats.executed_requests + stats.coalesced_requests,
            candidate.search_candidates.len()
        );
    }

    #[tokio::test]
    async fn unmatched_search_attempts_record_year_retry_variants() {
        let file = build_library_file(
            "/library/Movies/Harborlight Divide (1999)/Harborlight Divide (2005).mkv",
        );
        let candidate = prepare_movie_library_scan_candidate(file, "/library/Movies".to_string())
            .await
            .expect("prepared movie candidate");
        let (keys, _stats) = build_movie_metadata_batch_stats(std::slice::from_ref(&candidate));
        let results: MetadataSearchResults = keys
            .into_iter()
            .map(|key| (key, Arc::new(Vec::new())))
            .collect();

        let attempts = build_library_scan_unmatched_search_attempts(
            METADATA_TYPE_MOVIE,
            &candidate.search_candidates,
            &movie_candidate_year_hint_variants(&candidate),
            candidate.identity_hint.as_ref(),
            &results,
        );

        assert_eq!(attempts.len(), candidate.search_candidates.len() * 3);
        let primary = candidate
            .search_candidates
            .first()
            .expect("at least one search candidate");
        assert!(attempts.iter().any(|attempt| attempt.query == *primary));
        assert!(
            attempts
                .iter()
                .any(|attempt| attempt.query == format!("{primary} (1999)"))
        );
        assert!(
            attempts
                .iter()
                .any(|attempt| attempt.query == format!("{primary} (no year)"))
        );
        assert_eq!(
            library_scan_unmatched_reason_code(candidate.identity_hint.as_ref(), &attempts),
            LibraryScanReason::NoMetadataSearchResults
        );
    }

    #[test]
    fn select_movie_metadata_from_batch_results_uses_smg_auto_match_safe_signal() {
        let candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        let key = BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Glass Harbor", None, None)
            .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("safe auto-match");

        assert_eq!(selected.tvdb_id, "movie-1");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_rejects_unsafe_top_result() {
        let candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        let key = BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Glass Harbor", None, None)
            .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: false,
                auto_match_signals: vec!["exact_title".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection");

        assert!(selected.is_none());
    }

    #[test]
    fn select_movie_metadata_from_batch_results_trusts_smg_safe_with_identity_hint() {
        let mut candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Nfo,
            imdb_id: Some("tt1234567".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Glass Harbor".into()),
            year: Some(2021),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "Glass Harbor",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("SMG-safe auto-match");

        assert_eq!(selected.tvdb_id, "movie-1");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_trusts_smg_safe_provider_signal() {
        let mut candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Nfo,
            imdb_id: Some("tt1234567".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Glass Harbor".into()),
            year: Some(2021),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "Glass Harbor",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec![
                    "external_id:tvdb".into(),
                    "exact_title".into(),
                    "exact_year".into(),
                ],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("SMG-safe auto-match");

        assert_eq!(selected.tvdb_id, "movie-1");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_trusts_smg_safe_without_external_signal() {
        let mut candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Filename,
            imdb_id: Some("tt1234567".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Glass Harbor".into()),
            year: Some(2021),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "Glass Harbor",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("SMG-safe auto-match");

        assert_eq!(selected.tvdb_id, "movie-1");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_accepts_external_signal_for_id_hint() {
        let mut candidate = build_prepared_movie_candidate(&["Glass Harbor"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Nfo,
            imdb_id: Some("tt1234567".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Glass Harbor".into()),
            year: Some(2021),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "Glass Harbor",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec!["external_id:imdb".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("ID-backed safe auto-match");

        assert_eq!(selected.tvdb_id, "movie-1");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_trusts_smg_safe_with_conflicting_local_evidence() {
        let mut candidate = build_prepared_movie_candidate(&["The Lantern Supremacy"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Nfo,
            imdb_id: None,
            tmdb_id: None,
            tvdb_id: Some("2502".into()),
            other_ids: Vec::new(),
            title: Some("The Lantern Supremacy".into()),
            year: Some(2004),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "The Lantern Supremacy",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "2502".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Pelton".into(),
                year: Some(1970),
                auto_match_safe: true,
                auto_match_signals: vec!["external_id:tvdb".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("SMG-safe auto-match");

        assert_eq!(selected.tvdb_id, "2502");
    }

    #[test]
    fn select_movie_metadata_from_batch_results_accepts_external_id_with_title_nuance() {
        let mut candidate = build_prepared_movie_candidate(&["Feranki A Sand Kettle Saga"]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Filename,
            imdb_id: Some("tt12037194".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Feranki A Sand Kettle Saga".into()),
            year: Some(2024),
        });
        let key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "Feranki A Sand Kettle Saga",
            None,
            candidate.identity_hint.as_ref(),
        )
        .expect("metadata search key");
        let mut results = MetadataSearchResults::new();
        results.insert(
            key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "157390".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Feranki: A Sand Kettle Saga".into(),
                year: Some(2024),
                auto_match_safe: true,
                auto_match_signals: vec!["external_id:imdb".into()],
            }]),
        );

        let selected = select_movie_metadata_from_batch_results(&candidate, &results)
            .expect("movie batch selection")
            .expect("SMG-safe auto-match");

        assert_eq!(selected.tvdb_id, "157390");
    }

    #[test]
    fn next_metadata_search_chunk_limits_movie_batch_keys() {
        let candidates = vec![
            build_prepared_movie_candidate(&["Alpha", "Beta"]),
            build_prepared_movie_candidate(&["Gamma"]),
        ];

        let chunk = next_metadata_search_chunk(
            &candidates,
            &MetadataSearchResults::new(),
            2,
            movie_candidate_batch_search_keys,
        )
        .expect("next metadata search chunk");

        assert_eq!(
            chunk,
            vec![
                BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Alpha", None, None)
                    .expect("alpha key"),
                BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Gamma", None, None)
                    .expect("gamma key"),
            ]
        );
    }

    #[test]
    fn movie_candidate_batch_search_keys_populates_exact_id_fields() {
        let mut candidate = build_prepared_movie_candidate(&[""]);
        candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::ExternalImportRadarr,
            imdb_id: Some("tt0123456".into()),
            tmdb_id: Some("98765".into()),
            tvdb_id: Some("54321".into()),
            other_ids: Vec::new(),
            title: None,
            year: None,
        });
        candidate.metadata_lookup_attempted = true;

        let keys = movie_candidate_batch_search_keys(&candidate).expect("movie search keys");

        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].query, "");
        assert_eq!(keys[0].type_hint, METADATA_TYPE_MOVIE);
        assert_eq!(keys[0].imdb_id.as_deref(), Some("tt0123456"));
        assert_eq!(keys[0].tmdb_id.as_deref(), Some("98765"));
        assert_eq!(keys[0].tvdb_id.as_deref(), Some("54321"));
    }

    #[test]
    fn series_candidate_batch_search_keys_populates_exact_id_fields() {
        let candidate = PreparedSeriesLibraryScanCandidate {
            folder_path: PathBuf::from("/library/Series"),
            linked_folders: Vec::new(),
            folder_name: Some("Series".into()),
            nfo_meta: None,
            identity_hint: Some(MetadataIdentityHint {
                source: MetadataIdentitySource::ExternalImportSonarr,
                imdb_id: Some("tt7654321".into()),
                tmdb_id: Some("12345".into()),
                tvdb_id: Some("67890".into()),
                other_ids: Vec::new(),
                title: None,
                year: None,
            }),
            query: String::new(),
            year_hint: None,
            search_candidates: vec![String::new()],
            title_match_candidates: Vec::new(),
            metadata_lookup_attempted: true,
        };

        let keys = series_candidate_batch_search_keys(&candidate).expect("series search keys");

        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].query, "");
        assert_eq!(keys[0].type_hint, METADATA_TYPE_SERIES);
        assert_eq!(keys[0].imdb_id.as_deref(), Some("tt7654321"));
        assert_eq!(keys[0].tmdb_id.as_deref(), Some("12345"));
        assert_eq!(keys[0].tvdb_id.as_deref(), Some("67890"));
    }

    #[test]
    fn next_metadata_search_chunk_preserves_same_title_with_distinct_ids() {
        let mut alpha_one = build_prepared_movie_candidate(&[""]);
        alpha_one.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::ExternalImportRadarr,
            imdb_id: Some("tt0000001".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: None,
            year: None,
        });
        alpha_one.metadata_lookup_attempted = true;
        let mut alpha_two = build_prepared_movie_candidate(&[""]);
        alpha_two.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::ExternalImportRadarr,
            imdb_id: Some("tt0000002".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: None,
            year: None,
        });
        alpha_two.metadata_lookup_attempted = true;

        let chunk = next_metadata_search_chunk(
            &[alpha_one, alpha_two],
            &MetadataSearchResults::new(),
            50,
            movie_candidate_batch_search_keys,
        )
        .expect("next metadata search chunk");

        assert_eq!(chunk.len(), 2);
        assert_eq!(chunk[0].imdb_id.as_deref(), Some("tt0000001"));
        assert_eq!(chunk[1].imdb_id.as_deref(), Some("tt0000002"));
    }

    #[test]
    fn split_ready_metadata_candidates_waits_for_all_movie_search_results() {
        let ready_candidate = build_prepared_movie_candidate(&["Alpha", "Beta"]);
        let pending_candidate = build_prepared_movie_candidate(&["Gamma"]);
        let mut search_results = MetadataSearchResults::new();
        search_results.insert(
            BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Alpha", None, None)
                .expect("alpha key"),
            Arc::new(Vec::new()),
        );
        search_results.insert(
            BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Beta", None, None).expect("beta key"),
            Arc::new(Vec::new()),
        );

        let (ready, pending) = split_ready_metadata_candidates(
            vec![ready_candidate.clone(), pending_candidate.clone()],
            &search_results,
            movie_candidate_batch_search_keys,
        )
        .expect("split ready metadata candidates");

        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].query, ready_candidate.query);
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].query, pending_candidate.query);
    }

    #[test]
    fn split_ready_metadata_candidates_waits_when_exact_id_result_is_not_safe() {
        let mut pending_candidate = build_prepared_movie_candidate(&["", "Alpha"]);
        pending_candidate.identity_hint = Some(MetadataIdentityHint {
            source: MetadataIdentitySource::Nfo,
            imdb_id: Some("tt1234567".into()),
            tmdb_id: None,
            tvdb_id: None,
            other_ids: Vec::new(),
            title: Some("Alpha".into()),
            year: Some(2024),
        });
        pending_candidate.metadata_lookup_attempted = true;
        let exact_key = BatchMetadataSearchKey::new(
            METADATA_TYPE_MOVIE,
            "",
            None,
            pending_candidate.identity_hint.as_ref(),
        )
        .expect("exact id key");
        let mut search_results = MetadataSearchResults::new();
        search_results.insert(
            exact_key,
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "12345".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Wrong Alpha".into(),
                year: Some(2024),
                auto_match_safe: false,
                auto_match_signals: vec!["external_id_conflict".into()],
            }]),
        );

        let (ready, pending) = split_ready_metadata_candidates(
            vec![pending_candidate],
            &search_results,
            movie_candidate_batch_search_keys,
        )
        .expect("split ready metadata candidates");

        assert!(ready.is_empty());
        assert_eq!(pending.len(), 1);
        let fallback_chunk = next_metadata_search_chunk(
            &pending,
            &search_results,
            50,
            movie_candidate_batch_search_keys,
        )
        .expect("fallback search chunk");
        assert_eq!(fallback_chunk.len(), 1);
        assert_eq!(fallback_chunk[0].query, "Alpha");
    }

    #[test]
    fn split_ready_metadata_candidates_accepts_first_non_empty_movie_result() {
        let ready_candidate = build_prepared_movie_candidate(&["Alpha", "Beta"]);
        let pending_candidate = build_prepared_movie_candidate(&["Gamma"]);
        let mut search_results = MetadataSearchResults::new();
        search_results.insert(
            BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Alpha", None, None)
                .expect("alpha key"),
            Arc::new(vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "12345".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Alpha".into(),
                year: Some(2024),
                auto_match_safe: true,
                auto_match_signals: vec!["external_id:imdb".into()],
            }]),
        );

        let (ready, pending) = split_ready_metadata_candidates(
            vec![ready_candidate.clone(), pending_candidate.clone()],
            &search_results,
            movie_candidate_batch_search_keys,
        )
        .expect("split ready metadata candidates");

        assert_eq!(ready.len(), 1);
        assert_eq!(ready[0].query, ready_candidate.query);
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].query, pending_candidate.query);
    }

    #[tokio::test]
    async fn read_valid_movie_nfo_metadata_accepts_movie_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("movie.nfo");
        std::fs::write(
            &path,
            r#"<movie><title>Test Movie Title</title><tvdbid>123456</tvdbid></movie>"#,
        )
        .expect("write nfo");

        let metadata = read_valid_movie_nfo_metadata(Some(path.to_string_lossy().as_ref()))
            .await
            .expect("movie nfo");
        assert_eq!(metadata.title.as_deref(), Some("Test Movie Title"));
        assert_eq!(metadata.tvdb_id.as_deref(), Some("123456"));
    }

    #[tokio::test]
    async fn read_valid_movie_nfo_metadata_accepts_movie_root_with_xml_declaration() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("movie.nfo");
        std::fs::write(
            &path,
            r#"<?xml version="1.0" encoding="utf-8" standalone="yes"?>
<movie>
  <title>Harbor Hound</title>
  <originaltitle>Harbor Hound</originaltitle>
  <sorttitle>Harbor Hound</sorttitle>
  <year>1997</year>
  <imdbid>tt0118570</imdbid>
  <tvdbid>5794</tvdbid>
  <tmdbid>20737</tmdbid>
  <id>tt0118570</id>
  <fileinfo>
    <streamdetails>
      <video>
        <codec>hevc</codec>
        <width>1920</width>
        <height>1080</height>
      </video>
      <audio>
        <codec>aac</codec>
        <language>eng</language>
      </audio>
    </streamdetails>
  </fileinfo>
</movie>%"#,
        )
        .expect("write nfo");

        let metadata = read_valid_movie_nfo_metadata(Some(path.to_string_lossy().as_ref()))
            .await
            .expect("movie nfo");
        assert_eq!(metadata.title.as_deref(), Some("Harbor Hound"));
        assert_eq!(metadata.year, Some(1997));
        assert_eq!(metadata.imdb_id.as_deref(), Some("tt0118570"));
        assert_eq!(metadata.tvdb_id.as_deref(), Some("5794"));
        assert_eq!(metadata.tmdb_id.as_deref(), Some("20737"));
    }

    #[tokio::test]
    async fn read_valid_movie_nfo_metadata_rejects_tvshow_roots() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("movie.nfo");
        std::fs::write(
            &path,
            r#"<tvshow><title>Silver Horizon</title><tvdbid>81189</tvdbid></tvshow>"#,
        )
        .expect("write nfo");

        assert!(
            read_valid_movie_nfo_metadata(Some(path.to_string_lossy().as_ref()))
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn preload_movie_library_scan_candidates_coalesces_duplicate_queries() {
        let gateway = CountingMetadataGateway::default();
        gateway.set_search_results(
            METADATA_TYPE_MOVIE,
            "Glass Harbor",
            vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Glass Harbor".into(),
                year: Some(2021),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        );

        let files = vec![
            build_library_file("/library/Glass Harbor (2021)/Glass.Harbor.2021.2160p.BluRay.mkv"),
            build_library_file("/elsewhere/Glass Harbor (2021)/Glass.Harbor.2021.1080p.WEB-DL.mkv"),
        ];

        let (candidates, stats) =
            preload_movie_library_scan_candidates(Arc::new(gateway.clone()), &files, "/library")
                .await
                .expect("movie preload should succeed");

        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_MOVIE, "Glass Harbor"),
            1
        );
        assert_eq!(stats.logical_lookups, 2);
        assert_eq!(stats.executed_requests, 1);
        assert_eq!(stats.coalesced_requests, 1);
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|candidate| {
            candidate
                .selected_metadata
                .as_ref()
                .map(|item| item.tvdb_id.as_str())
                == Some("movie-1")
        }));
    }

    #[tokio::test]
    async fn preload_movie_library_scan_candidates_reuses_shared_fallback_queries() {
        let gateway = CountingMetadataGateway::default();
        gateway.set_search_results(METADATA_TYPE_MOVIE, "MON PHARE AKA MY LIGHTHOUSE", vec![]);
        gateway.set_search_results(METADATA_TYPE_MOVIE, "MON PHARE", vec![]);
        gateway.set_search_results(
            METADATA_TYPE_MOVIE,
            "MY LIGHTHOUSE",
            vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "movie-2".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "My Lighthouse".into(),
                year: Some(2020),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        );

        let files = vec![
            build_library_file("/library/Mon.Phare.A.K.A.My.Lighthouse.2020.1080p.BluRay.mkv"),
            build_library_file("/library/My.Lighthouse.2020.720p.WEB-DL.mkv"),
        ];

        let (candidates, stats) =
            preload_movie_library_scan_candidates(Arc::new(gateway.clone()), &files, "/library")
                .await
                .expect("movie preload should succeed");

        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_MOVIE, "MY LIGHTHOUSE"),
            1
        );
        assert_eq!(stats.logical_lookups, 2);
        assert_eq!(stats.executed_requests, 3);
        assert_eq!(stats.coalesced_requests, 1);
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|candidate| {
            candidate
                .selected_metadata
                .as_ref()
                .map(|item| item.tvdb_id.as_str())
                == Some("movie-2")
        }));
    }

    #[tokio::test]
    async fn preload_movie_library_scan_candidates_preserves_error_behavior_for_shared_requests() {
        let gateway = CountingMetadataGateway::default();
        gateway.set_search_error(METADATA_TYPE_MOVIE, "Glass Harbor", "rate limited");

        let files = vec![
            build_library_file("/library/Glass Harbor (2021)/Glass.Harbor.2021.2160p.BluRay.mkv"),
            build_library_file("/elsewhere/Glass Harbor (2021)/Glass.Harbor.2021.1080p.WEB-DL.mkv"),
        ];

        let error =
            preload_movie_library_scan_candidates(Arc::new(gateway.clone()), &files, "/library")
                .await
                .expect_err("movie preload should fail on shared request error");

        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_MOVIE, "Glass Harbor"),
            1
        );
        assert_matches!(
            error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } | AppError::RepositoryFailed { message, .. } if message == "rate limited"
        );
    }

    #[tokio::test]
    async fn preload_series_library_scan_candidates_coalesces_duplicate_queries() {
        let gateway = CountingMetadataGateway::default();
        gateway.set_search_results(
            METADATA_TYPE_SERIES,
            "Silver Horizon",
            vec![MetadataSearchItem {
                is_adult: false,
                tvdb_id: "series-1".into(),
                smg_id: None,
                primary_source: None,
                external_ids: vec![],
                name: "Silver Horizon".into(),
                year: Some(2018),
                auto_match_safe: true,
                auto_match_signals: vec!["exact_title".into(), "exact_year".into()],
            }],
        );

        let folders = vec![
            PathBuf::from("/library-a/Silver Horizon (2018)"),
            PathBuf::from("/library-b/Silver Horizon (2018)"),
        ];

        let (candidates, stats) =
            preload_series_library_scan_candidates(Arc::new(gateway.clone()), &folders)
                .await
                .expect("series preload should succeed");

        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_SERIES, "Silver Horizon"),
            1
        );
        assert_eq!(stats.logical_lookups, 2);
        assert_eq!(stats.executed_requests, 1);
        assert_eq!(stats.coalesced_requests, 1);
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().all(|candidate| {
            candidate
                .selected_metadata
                .as_ref()
                .map(|item| item.tvdb_id.as_str())
                == Some("series-1")
        }));
    }

    #[tokio::test]
    async fn prepare_movie_candidate_ignores_plexmatch_hint() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("The Lantern Supremacy (2004)");
        std::fs::create_dir_all(&folder).expect("create movie dir");
        let movie_path = folder.join("The Lantern Supremacy (2004) Remux-1080p.mkv");
        std::fs::write(&movie_path, b"movie").expect("write movie");
        std::fs::write(
            folder.join(".plexmatch"),
            "title: Pelton\nyear: 1970\ntvdbid: 2502\n",
        )
        .expect("write plexmatch");

        let candidate = prepare_movie_library_scan_candidate(
            LibraryFile {
                path: path_to_stored_string(&movie_path),
                display_name: "The Lantern Supremacy (2004) Remux-1080p".into(),
                nfo_path: None,
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            },
            path_to_stored_string(tempdir.path()),
        )
        .await
        .expect("prepare movie candidate");

        assert_eq!(candidate.query, "The Lantern Supremacy");
        assert_eq!(candidate.year_hint, Some(2004));
        assert!(candidate.identity_hint.as_ref().is_none_or(|hint| {
            hint.tvdb_id.as_deref() != Some("2502")
                && hint.title.as_deref() != Some("Pelton")
                && hint.year != Some(1970)
        }));
    }

    #[tokio::test]
    async fn prepare_series_library_scan_candidates_prefers_tvshow_nfo_identity_for_nightfall_fixture()
     {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Nightfall!! (2022)");
        std::fs::create_dir_all(&folder).expect("create show dir");
        std::fs::write(folder.join("tvshow.nfo"), nightfall_tvshow_nfo_fixture())
            .expect("write tvshow.nfo");

        let candidates =
            prepare_series_library_scan_candidates(std::slice::from_ref(&folder), None)
                .await
                .expect("prepare series candidates");

        assert_eq!(candidates.len(), 1);
        let candidate = &candidates[0];
        assert_eq!(candidate.query, "Nightfall!!");
        assert_eq!(candidate.year_hint, Some(2022));
        assert_eq!(
            candidate
                .nfo_meta
                .as_ref()
                .and_then(|meta| meta.tvdb_id.as_deref()),
            Some("415677")
        );
        assert!(candidate.metadata_lookup_attempted);
        // The tvshow.nfo carries a tvdb id, so the scan does an empty-query,
        // id-anchored lookup and nothing else (SMG resolves by id only when the
        // query is empty). This test used to assert the title variants followed
        // as fallback; that fallback is exactly what let SMG answer with a
        // different, already-known show and bind the folder to it, so the
        // expectation now pins the id-only search.
        assert_eq!(candidate.search_candidates, vec![String::new()]);
    }

    #[tokio::test]
    async fn preload_series_library_scan_candidates_rejects_wrong_year_match_for_nightfall_fixture()
    {
        let gateway = CountingMetadataGateway::default();
        let wrong_year_match = vec![MetadataSearchItem {
            is_adult: false,
            tvdb_id: "wrong-series".into(),
            smg_id: None,
            primary_source: None,
            external_ids: vec![],
            name: "Nightfall".into(),
            year: Some(2009),
            auto_match_safe: false,
            auto_match_signals: vec![],
        }];
        gateway.set_search_results(
            METADATA_TYPE_SERIES,
            "Nightfall!!",
            wrong_year_match.clone(),
        );
        gateway.set_search_results(METADATA_TYPE_SERIES, "nightfall", wrong_year_match);

        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Nightfall!! (2022)");
        std::fs::create_dir_all(&folder).expect("create show dir");
        std::fs::write(
            folder.join("tvshow.nfo"),
            r#"<tvshow><title>Nightfall!!</title><year>2022</year></tvshow>"#,
        )
        .expect("write tvshow.nfo");

        let (candidates, stats) =
            preload_series_library_scan_candidates(Arc::new(gateway.clone()), &[folder])
                .await
                .expect("series preload should succeed");

        assert_eq!(stats.logical_lookups, 1);
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].query, "Nightfall!!");
        assert_eq!(
            candidates[0]
                .nfo_meta
                .as_ref()
                .and_then(|meta| meta.year)
                .map(|value| value as u32),
            Some(2022)
        );
        assert!(candidates[0].selected_metadata.is_none());
    }

    #[tokio::test]
    async fn preload_series_library_scan_candidates_preserves_error_behavior_for_shared_requests() {
        let gateway = CountingMetadataGateway::default();
        gateway.set_search_error(
            METADATA_TYPE_SERIES,
            "Silver Horizon",
            "series rate limited",
        );

        let folders = vec![
            PathBuf::from("/library-a/Silver Horizon (2018)"),
            PathBuf::from("/library-b/Silver Horizon (2018)"),
        ];

        let (candidates, stats) =
            preload_series_library_scan_candidates(Arc::new(gateway.clone()), &folders)
                .await
                .expect("series preload should degrade gracefully");

        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_SERIES, "Silver Horizon"),
            1
        );
        assert_eq!(stats.logical_lookups, 2);
        assert_eq!(stats.executed_requests, 1);
        assert_eq!(stats.coalesced_requests, 1);
        assert!(candidates.iter().all(|candidate| {
            candidate.metadata_lookup_error.as_deref() == Some("repository: series rate limited")
                && candidate.selected_metadata.is_none()
        }));
    }

    #[tokio::test]
    async fn prepare_movie_directory_entry_uses_shallow_evidence_candidate() {
        let scanner = DelayedLibraryScanner::default();
        scanner.set_response(
            "/library/Fast Movie",
            0,
            vec![build_library_file(
                "/library/Fast Movie/Fast.Movie.2024.mkv",
            )],
        );

        let entry = MovieTopLevelEntry {
            path: PathBuf::from("/library/Fast Movie"),
            is_dir: true,
        };

        let prepared = prepare_movie_library_scan_entry(
            Arc::new(scanner.clone()),
            entry,
            "/library".to_string(),
            None,
        )
        .await
        .expect("prepare movie directory entry");

        assert_eq!(prepared.file.display_name, "Fast.Movie.2024");
        assert!(!prepared.representative_is_directory);
        assert!(prepared.discovered_files.is_empty());
        assert_eq!(scanner.scan_directory_call_count(), 1);
        assert_eq!(scanner.scan_library_call_count(), 0);
    }

    #[tokio::test]
    async fn prepare_movie_directory_entry_keeps_empty_folder_candidate() {
        let scanner = DelayedLibraryScanner::default();
        scanner.set_response("/library/Empty Movie (2024)", 0, Vec::new());

        let entry = MovieTopLevelEntry {
            path: PathBuf::from("/library/Empty Movie (2024)"),
            is_dir: true,
        };

        let prepared = prepare_movie_library_scan_entry(
            Arc::new(scanner.clone()),
            entry,
            "/library".to_string(),
            None,
        )
        .await
        .expect("prepare empty movie directory entry");

        assert_eq!(prepared.file.path, "/library/Empty Movie (2024)");
        assert_eq!(prepared.file.display_name, "Empty Movie (2024)");
        assert!(prepared.representative_is_directory);
        assert!(prepared.discovered_files.is_empty());
        assert_eq!(scanner.scan_directory_call_count(), 1);
        assert_eq!(scanner.scan_library_call_count(), 0);
    }

    #[tokio::test]
    async fn prepare_movie_directory_entry_keeps_the_id_of_a_dotted_empty_folder() {
        let path = "/library/Glass Tide Vol. 2 (2024) {tmdb-900031}";
        let scanner = DelayedLibraryScanner::default();
        scanner.set_response(path, 0, Vec::new());

        let prepared = prepare_movie_library_scan_entry(
            Arc::new(scanner),
            MovieTopLevelEntry {
                path: PathBuf::from(path),
                is_dir: true,
            },
            "/library".to_string(),
            None,
        )
        .await
        .expect("prepare dotted movie directory entry");

        assert!(prepared.representative_is_directory);
        let identity = prepared.identity_hint.as_ref().expect("identity hint");
        assert_eq!(identity.tmdb_id.as_deref(), Some("900031"));
        assert_eq!(identity.title.as_deref(), Some("Glass Tide Vol 2"));
        assert_eq!(prepared.year_hint, Some(2024));
    }

    // Paused clock: the gateway, the cancel trigger and the bound are all
    // virtual timers, so the cancel always lands at 25 ms, before the 150 ms
    // bound and the 500 ms gateway answer, however loaded the runner is.
    #[tokio::test(start_paused = true)]
    async fn execute_batch_metadata_searches_returns_quickly_after_cancel() {
        let gateway = Arc::new(DelayedBatchMetadataGateway::new(Duration::from_millis(500)));
        let cancel_token = CancellationToken::new();
        let search_keys = vec![
            BatchMetadataSearchKey::new(METADATA_TYPE_MOVIE, "Glass Harbor", None, None)
                .expect("metadata search key"),
        ];

        let cancel_handle = {
            let cancel_token = cancel_token.clone();
            tokio::spawn(async move {
                tokio::time::sleep(Duration::from_millis(25)).await;
                cancel_token.cancel();
            })
        };

        let result = tokio::time::timeout(
            Duration::from_millis(150),
            execute_batch_metadata_searches(gateway, search_keys, "eng", Some(&cancel_token)),
        )
        .await
        .expect("metadata search should stop waiting after cancel")
        .expect("canceled metadata search should not fail");

        cancel_handle.await.expect("cancel trigger task");
        assert!(
            result.is_empty(),
            "canceled metadata search should drop late results"
        );
    }

    #[test]
    fn sample_video_candidate_requires_sample_name_signal() {
        assert!(is_sample_video_candidate(Path::new(
            "/library/Movie/sample-featurette.mkv"
        )));
        assert!(!is_sample_video_candidate(Path::new(
            "/library/Movie/Short.Film.2024.mkv"
        )));
    }

    #[cfg(unix)]
    #[test]
    fn sample_video_candidate_detects_non_utf8_name_signal() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        assert!(is_sample_video_candidate(Path::new(OsStr::from_bytes(
            b"/library/Movie/sample-\xFFfeaturette.mkv"
        ))));
    }

    #[tokio::test]
    async fn detect_primary_movie_entry_file_keeps_small_non_sample_video() {
        let dir = tempfile::tempdir().expect("tempdir");
        let movie_dir = dir.path().join("Short Film (2024)");
        tokio::fs::create_dir_all(&movie_dir)
            .await
            .expect("movie dir");
        let movie_path = movie_dir.join("Short.Film.2024.mkv");
        tokio::fs::write(&movie_path, b"tiny-but-real")
            .await
            .expect("movie file");

        let discovered_files = vec![LibraryFile {
            path: movie_path.to_string_lossy().to_string(),
            display_name: "Short.Film.2024".to_string(),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        }];

        let primary = detect_primary_movie_entry_file(&movie_dir, &discovered_files)
            .await
            .expect("primary");

        assert_eq!(
            primary.as_deref(),
            Some(movie_path.to_string_lossy().as_ref())
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn detect_primary_movie_entry_file_ignores_encoded_non_utf8_sample_video() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let movie_dir = Path::new("/library/Short Film (2024)");
        let sample_path = Path::new(OsStr::from_bytes(
            b"/library/Short Film (2024)/sample-\xFFfeaturette.mkv",
        ));
        let movie_path = Path::new(OsStr::from_bytes(
            b"/library/Short Film (2024)/Short.Film.\xFF2024.mkv",
        ));
        let discovered_files = vec![
            LibraryFile {
                path: path_to_stored_string(sample_path),
                display_name: "sample-\u{FFFD}featurette".to_string(),
                nfo_path: None,
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            },
            LibraryFile {
                path: path_to_stored_string(movie_path),
                display_name: "Short.Film.\u{FFFD}2024".to_string(),
                nfo_path: None,
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            },
        ];

        let primary = detect_primary_movie_entry_file(movie_dir, &discovered_files)
            .await
            .expect("primary");

        assert_eq!(
            primary.as_deref(),
            Some(path_to_stored_string(movie_path).as_str())
        );
    }

    #[tokio::test]
    async fn directory_movie_nfo_path_finds_folder_movie_nfo_without_same_stem() {
        let dir = tempfile::tempdir().expect("tempdir");
        let movie_dir = dir.path().join("Aurelia (1997)");
        tokio::fs::create_dir_all(&movie_dir)
            .await
            .expect("movie dir");
        let movie_path = movie_dir.join("Aurelia (1997) Bluray-1080p.mkv");
        tokio::fs::write(&movie_path, b"movie")
            .await
            .expect("movie file");
        let movie_nfo = movie_dir.join("movie.nfo");
        tokio::fs::write(&movie_nfo, b"<movie><title>Aurelia</title></movie>")
            .await
            .expect("movie nfo");

        // No same-stem `<file>.nfo` exists, so the folder-level movie.nfo must be
        // associated unconditionally (the old primary-candidate gate dropped it).
        let resolved =
            directory_movie_nfo_path(&movie_dir, &path_to_stored_string(&movie_path)).await;

        assert_eq!(
            resolved.as_deref(),
            Some(path_to_stored_string(&movie_nfo).as_str())
        );
    }

    #[tokio::test]
    async fn prepare_movie_candidate_leads_with_id_anchored_lookup_for_nfo_ids() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Aurelia (1997)");
        std::fs::create_dir_all(&folder).expect("create movie dir");
        let movie_path = folder.join("Aurelia (1997) Bluray-1080p.mkv");
        std::fs::write(&movie_path, b"movie").expect("write movie");
        let movie_nfo = folder.join("movie.nfo");
        std::fs::write(
            &movie_nfo,
            r#"<movie><title>Aurelia</title><year>1997</year><imdbid>tt0118617</imdbid><tvdbid>933</tvdbid><tmdbid>9444</tmdbid></movie>"#,
        )
        .expect("write movie nfo");

        let candidate = prepare_movie_library_scan_candidate(
            LibraryFile {
                path: path_to_stored_string(&movie_path),
                display_name: "Aurelia (1997) Bluray-1080p".into(),
                nfo_path: Some(path_to_stored_string(&movie_nfo)),
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            },
            path_to_stored_string(tempdir.path()),
        )
        .await
        .expect("prepare movie candidate");

        let identity = candidate.identity_hint.as_ref().expect("identity hint");
        assert_eq!(identity.tvdb_id.as_deref(), Some("933"));
        assert_eq!(identity.imdb_id.as_deref(), Some("tt0118617"));
        assert_eq!(identity.tmdb_id.as_deref(), Some("9444"));
        // The NFO ids drive an empty-query, id-anchored lookup and nothing
        // else. This test used to require title-text variants after it; they
        // are gone on purpose, because SMG answers a text query with whatever
        // same-named film it already knows and flags it auto-match-safe.
        assert_eq!(candidate.search_candidates, vec![String::new()]);
    }

    fn tagged_movie_library_file(movie_path: &Path) -> LibraryFile {
        LibraryFile {
            path: path_to_stored_string(movie_path),
            display_name: movie_path
                .file_stem()
                .map_or_default(|stem| stem.to_string_lossy().into_owned()),
            nfo_path: None,
            size_bytes: None,
            source_signature_scheme: None,
            source_signature_value: None,
        }
    }

    fn safe_metadata_search_item(name: &str, year: i32, tvdb_id: &str) -> MetadataSearchItem {
        MetadataSearchItem {
            is_adult: false,
            tvdb_id: tvdb_id.into(),
            smg_id: None,
            primary_source: None,
            external_ids: vec![],
            name: name.into(),
            year: Some(year),
            auto_match_safe: true,
            auto_match_signals: vec![],
        }
    }

    /// A folder tagged `{tmdb-NNN}` must never be answered by a title-text
    /// search. SMG resolves an unknown id by creating it, but only so many per
    /// batch request, so the id lookup legitimately comes back empty; the old
    /// text fallback then took SMG's safe hit for the film it already knew and
    /// bound the folder to the wrong title.
    #[tokio::test]
    async fn movie_folder_tmdb_id_never_falls_back_to_a_title_text_search() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Quiet Meridian (2019) {tmdb-900001}");
        std::fs::create_dir_all(&folder).expect("create movie dir");
        let movie_path = folder.join("Quiet Meridian (2019) Bluray-1080p.mkv");
        std::fs::write(&movie_path, b"movie").expect("write movie");
        let file = tagged_movie_library_file(&movie_path);
        let library_path = path_to_stored_string(tempdir.path());

        let candidate = prepare_movie_library_scan_candidate(file.clone(), library_path.clone())
            .await
            .expect("prepare movie candidate");

        let identity = candidate.identity_hint.as_ref().expect("identity hint");
        assert_eq!(identity.tmdb_id.as_deref(), Some("900001"));
        assert_eq!(candidate.search_candidates, vec![String::new()]);

        let keys = movie_candidate_batch_search_keys(&candidate).expect("movie search keys");
        assert_eq!(keys.len(), 1);
        assert!(keys[0].query.is_empty());
        assert_eq!(keys[0].tmdb_id.as_deref(), Some("900001"));

        let gateway = CountingMetadataGateway::default();
        // SMG has not created tmdb-900001 yet, but it does know a same-named
        // 1994 film and would answer the text query with it.
        gateway.set_search_results(METADATA_TYPE_MOVIE, "", Vec::new());
        gateway.set_search_results(
            METADATA_TYPE_MOVIE,
            "Quiet Meridian",
            vec![safe_metadata_search_item("Quiet Meridian", 1994, "900002")],
        );

        let (candidates, _stats) = preload_movie_library_scan_candidates(
            Arc::new(gateway.clone()),
            std::slice::from_ref(&file),
            &library_path,
        )
        .await
        .expect("preload movie candidates");

        assert_eq!(candidates.len(), 1);
        assert!(
            candidates[0].selected_metadata.is_none(),
            "an unresolved id must not fall through to a same-named film: {:?}",
            candidates[0].selected_metadata
        );
        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_MOVIE, "Quiet Meridian"),
            0,
            "the title text must not even be asked for"
        );

        let (unmatched_keys, _stats) =
            build_movie_metadata_batch_stats(std::slice::from_ref(&candidate));
        let results: MetadataSearchResults = unmatched_keys
            .into_iter()
            .map(|key| (key, Arc::new(Vec::new())))
            .collect();
        let attempts = build_library_scan_unmatched_search_attempts(
            METADATA_TYPE_MOVIE,
            &candidate.search_candidates,
            &movie_candidate_year_hint_variants(&candidate),
            candidate.identity_hint.as_ref(),
            &results,
        );
        assert_eq!(attempts.len(), 1);
        // The pending-import row names the id that failed, not a blank query.
        assert_eq!(attempts[0].query, "tmdb-900001");
        assert_eq!(
            library_scan_unmatched_reason_code(candidate.identity_hint.as_ref(), &attempts),
            LibraryScanReason::MetadataIdLookupUnresolved
        );
    }

    /// Regression guard: when SMG does resolve the id, the id-anchored lookup
    /// still returns the right film.
    #[tokio::test]
    async fn movie_folder_tmdb_id_still_matches_when_the_id_resolves() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Quiet Meridian (2019) {tmdb-900001}");
        std::fs::create_dir_all(&folder).expect("create movie dir");
        let movie_path = folder.join("Quiet Meridian (2019) Bluray-1080p.mkv");
        std::fs::write(&movie_path, b"movie").expect("write movie");
        let file = tagged_movie_library_file(&movie_path);
        let library_path = path_to_stored_string(tempdir.path());

        let gateway = CountingMetadataGateway::default();
        gateway.set_search_results(
            METADATA_TYPE_MOVIE,
            "",
            vec![safe_metadata_search_item("Quiet Meridian", 2019, "900001")],
        );

        let (candidates, _stats) = preload_movie_library_scan_candidates(
            Arc::new(gateway.clone()),
            std::slice::from_ref(&file),
            &library_path,
        )
        .await
        .expect("preload movie candidates");

        let selected = candidates[0]
            .selected_metadata
            .as_ref()
            .expect("id-anchored match");
        assert_eq!(selected.name, "Quiet Meridian");
        assert_eq!(selected.year, Some(2019));
    }

    /// Each resolve the gateway was asked for: the metadata type and its refs.
    type ResolvedRefs = Arc<Mutex<Vec<(String, Vec<TitleExternalRef>)>>>;

    /// Answers a search by the AniDB or TVDB id it carries, and resolves Trakt
    /// id 77 to a series with TVDB id 900031.
    #[derive(Clone, Default)]
    struct IdLookupGateway {
        searches: Arc<Mutex<Vec<MetadataSearchQuery>>>,
        /// The adult choice of every search, in order.
        adult_choices: Arc<Mutex<Vec<AdultTitles>>>,
        resolved_refs: ResolvedRefs,
    }

    #[async_trait]
    impl MetadataGateway for IdLookupGateway {
        async fn search_tvdb(
            &self,
            _query: &str,
            _type_hint: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<MetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_batch(
            &self,
            _queries: &[MetadataSearchQuery],
            _language: &str,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            panic!("unused in test")
        }

        async fn search_titles_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _kind: &str,
            _language: &str,
            _create_missing: bool,
            adult_titles: AdultTitles,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            self.adult_choices.lock().unwrap().push(adult_titles);
            self.searches.lock().unwrap().extend_from_slice(queries);
            Ok(queries
                .iter()
                .map(|query| {
                    let name =
                        if query.other_ids.iter().any(|id| {
                            id.provider == ExternalIdProvider::AniDb && id.value == "4321"
                        }) {
                            Some("Copper Vale")
                        } else if query.tvdb_id.as_deref() == Some("900031") {
                            Some("Lantern Reach")
                        } else {
                            None
                        };
                    let items = name
                        .map(|name| safe_metadata_search_item(name, 2019, "900031"))
                        .into_iter()
                        .collect();
                    (query.clone(), items)
                })
                .collect())
        }

        async fn resolve_titles(
            &self,
            refs: &[TitleExternalRef],
            kind: &str,
            create_missing: bool,
        ) -> AppResult<Vec<TitleResolution>> {
            assert!(!create_missing);
            self.resolved_refs
                .lock()
                .unwrap()
                .push((kind.to_string(), refs.to_vec()));
            Ok(refs
                .iter()
                .enumerate()
                .map(|(ref_index, reference)| {
                    let resolved = reference.external_ids == [ExternalId::new("trakt", "77")];
                    TitleResolution {
                        ref_index,
                        resolved,
                        smg_id: resolved.then_some(5),
                        kind: kind.to_string(),
                        primary_source: "tvdb".to_string(),
                        redirected_from: None,
                        created: false,
                        external_ids: if resolved {
                            vec![
                                ExternalId::with_kind("tmdb", "movie", "9"),
                                ExternalId::with_kind("tvdb", "series", "900031"),
                            ]
                        } else {
                            Vec::new()
                        },
                        reason: crate::TitleResolutionReason::Unknown,
                    }
                })
                .collect())
        }

        async fn search_tvdb_rich(
            &self,
            _query: &str,
            _type_hint: &str,
            _limit: i32,
            _language: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<RichMetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_multi(
            &self,
            _query: &str,
            _limit: i32,
            _language: &str,
        ) -> AppResult<MultiMetadataSearchResult> {
            panic!("unused in test")
        }

        async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
            panic!("unused in test")
        }

        async fn get_metadata_bulk(
            &self,
            _movie_tvdb_ids: &[i64],
            _series_tvdb_ids: &[i64],
            _language: &str,
        ) -> AppResult<BulkMetadataResult> {
            panic!("unused in test")
        }
    }

    async fn series_folder_candidate(
        name: &str,
        nfo: Option<&str>,
    ) -> PreparedSeriesLibraryScanCandidate {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join(name);
        std::fs::create_dir_all(&folder).expect("create series dir");
        if let Some(nfo) = nfo {
            std::fs::write(folder.join("tvshow.nfo"), nfo).expect("write nfo");
        }
        prepare_series_library_scan_candidate(folder, None)
            .await
            .expect("prepare series candidate")
    }

    fn series_candidate_key(
        candidate: &PreparedSeriesLibraryScanCandidate,
    ) -> BatchMetadataSearchKey {
        assert_eq!(candidate.search_candidates, vec![String::new()]);
        BatchMetadataSearchKey::new(
            METADATA_TYPE_SERIES,
            "",
            candidate.year_hint,
            candidate.identity_hint.as_ref(),
        )
        .expect("search key")
    }

    #[tokio::test]
    async fn series_folder_id_tags_match_by_id_through_the_gateway() {
        let gateway = IdLookupGateway::default();
        let anidb = series_folder_candidate("Copper Vale [anidb-4321]", None).await;
        let trakt = series_folder_candidate("Lantern Reach [trakt-77]", None).await;
        let unknown = series_folder_candidate("Hollow Pier [kitsu-88]", None).await;

        let results = execute_batch_metadata_searches(
            Arc::new(gateway.clone()),
            [&anidb, &trakt, &unknown]
                .map(series_candidate_key)
                .to_vec(),
            "eng",
            None,
        )
        .await
        .expect("batch search");

        let name_of = |candidate| {
            select_series_metadata_from_batch_results(candidate, &results)
                .expect("selection")
                .map(|item| item.name)
        };
        assert_eq!(name_of(&anidb).as_deref(), Some("Copper Vale"));
        assert_eq!(name_of(&trakt).as_deref(), Some("Lantern Reach"));
        assert_eq!(name_of(&unknown), None);

        // Ids the search does not take are resolved in one request, and an
        // unresolved one is never searched for by its text.
        let resolved_refs = gateway.resolved_refs.lock().unwrap().clone();
        assert_eq!(resolved_refs.len(), 1);
        assert_eq!(resolved_refs[0].0, METADATA_TYPE_SERIES);
        assert_eq!(resolved_refs[0].1.len(), 2);
        let searches = gateway.searches.lock().unwrap().clone();
        assert_eq!(searches.len(), 2);
        assert!(searches.iter().all(|query| query.query.is_empty()));
        assert_eq!(
            searches[0].other_ids,
            vec![ExternalIdHint {
                provider: ExternalIdProvider::AniDb,
                value: "4321".to_string(),
            }]
        );
        assert_eq!(searches[1].tvdb_id.as_deref(), Some("900031"));
        assert!(searches[1].other_ids.is_empty());

        assert_eq!(
            unknown
                .identity_hint
                .as_ref()
                .and_then(external_id_hint_label)
                .as_deref(),
            Some("kitsu-88")
        );
    }

    #[tokio::test]
    async fn a_scan_search_includes_adult_titles_of_both_kinds() {
        let gateway = IdLookupGateway::default();
        let key = |kind| {
            BatchMetadataSearchKey::new(kind, "Quiet Meridian", Some(2019), None)
                .expect("search key")
        };

        execute_batch_metadata_searches(
            Arc::new(gateway.clone()),
            vec![key(METADATA_TYPE_MOVIE), key(METADATA_TYPE_SERIES)],
            "eng",
            None,
        )
        .await
        .expect("batch search");

        assert_eq!(
            *gateway.adult_choices.lock().unwrap(),
            [AdultTitles::Include, AdultTitles::Include]
        );
    }

    #[tokio::test]
    async fn searchable_id_tags_ask_the_resolver_for_nothing() {
        let gateway = IdLookupGateway::default();
        let candidate = series_folder_candidate("Copper Vale [anidb-4321] [trakt-77]", None).await;
        execute_batch_metadata_searches(
            Arc::new(gateway.clone()),
            vec![series_candidate_key(&candidate)],
            "eng",
            None,
        )
        .await
        .expect("batch search");

        assert!(gateway.resolved_refs.lock().unwrap().is_empty());
        assert_eq!(gateway.searches.lock().unwrap()[0].other_ids.len(), 1);
    }

    /// Answers no search, and gives each AniDB id its own reason. An id it has
    /// no reason for is `not_found`; with `resolver_down` it answers nothing.
    #[derive(Clone, Default)]
    struct UnfilledAnimeGateway {
        resolver_down: bool,
        resolved_refs: Arc<Mutex<Vec<Vec<TitleExternalRef>>>>,
    }

    #[async_trait]
    impl MetadataGateway for UnfilledAnimeGateway {
        async fn search_tvdb(
            &self,
            _query: &str,
            _type_hint: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<MetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_batch(
            &self,
            _queries: &[MetadataSearchQuery],
            _language: &str,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            panic!("unused in test")
        }

        async fn search_titles_batch(
            &self,
            queries: &[MetadataSearchQuery],
            _kind: &str,
            _language: &str,
            _create_missing: bool,
            _adult_titles: AdultTitles,
        ) -> AppResult<HashMap<MetadataSearchQuery, Vec<MetadataSearchItem>>> {
            Ok(queries
                .iter()
                .map(|query| (query.clone(), Vec::new()))
                .collect())
        }

        async fn resolve_titles(
            &self,
            refs: &[TitleExternalRef],
            kind: &str,
            create_missing: bool,
        ) -> AppResult<Vec<TitleResolution>> {
            assert!(create_missing);
            assert_eq!(kind, METADATA_TYPE_SERIES);
            self.resolved_refs.lock().unwrap().push(refs.to_vec());
            if self.resolver_down {
                return Err(AppError::Repository("gateway down".to_string()));
            }
            Ok(refs
                .iter()
                .enumerate()
                .map(|(ref_index, reference)| TitleResolution {
                    ref_index,
                    resolved: false,
                    smg_id: None,
                    kind: kind.to_string(),
                    primary_source: String::new(),
                    redirected_from: None,
                    created: false,
                    external_ids: Vec::new(),
                    reason: match reference.external_ids[0].value.as_str() {
                        "101" => TitleResolutionReason::AnimePending,
                        "102" => TitleResolutionReason::AniDbUnknown,
                        _ => TitleResolutionReason::NotFound,
                    },
                })
                .collect())
        }

        async fn search_tvdb_rich(
            &self,
            _query: &str,
            _type_hint: &str,
            _limit: i32,
            _language: &str,
            _year: Option<i32>,
        ) -> AppResult<Vec<RichMetadataSearchItem>> {
            panic!("unused in test")
        }

        async fn search_tvdb_multi(
            &self,
            _query: &str,
            _limit: i32,
            _language: &str,
        ) -> AppResult<MultiMetadataSearchResult> {
            panic!("unused in test")
        }

        async fn get_movie(&self, _tvdb_id: i64, _language: &str) -> AppResult<MovieMetadata> {
            panic!("unused in test")
        }

        async fn get_metadata_bulk(
            &self,
            _movie_tvdb_ids: &[i64],
            _series_tvdb_ids: &[i64],
            _language: &str,
        ) -> AppResult<BulkMetadataResult> {
            panic!("unused in test")
        }
    }

    #[tokio::test]
    async fn an_unanswered_anime_id_carries_the_gateways_reason() {
        let gateway = UnfilledAnimeGateway::default();
        // A bare id folder has no text of its own and is still looked up.
        let pending = series_folder_candidate("{anidb-101}", None).await;
        let unknown = series_folder_candidate("Hollow Pier {anidb-102}", None).await;
        let other = series_folder_candidate("Copper Vale {mal-103}", None).await;
        let tmdb = series_folder_candidate("Lantern Reach {tmdb-104} {anidb-104}", None).await;
        assert!(pending.metadata_lookup_attempted);

        let results = execute_batch_metadata_searches(
            Arc::new(gateway.clone()),
            [&pending, &unknown, &other, &tmdb]
                .map(series_candidate_key)
                .to_vec(),
            "eng",
            None,
        )
        .await
        .expect("batch search");

        assert_eq!(
            [&pending, &unknown, &other, &tmdb]
                .map(|candidate| series_id_lookup_reason(candidate, &results)),
            [
                Some(AnimeIdLookupReason::Pending),
                Some(AnimeIdLookupReason::AnidbIdUnknown),
                None,
                None,
            ]
        );
        // One request for all of them; an id beside a TMDB id is not asked for.
        let refs = gateway.resolved_refs.lock().unwrap().clone();
        assert_eq!(refs.len(), 1);
        assert_eq!(refs[0].len(), 3);
    }

    #[tokio::test]
    async fn a_failed_reason_lookup_holds_the_folder_and_keeps_the_batch() {
        let gateway = UnfilledAnimeGateway {
            resolver_down: true,
            ..Default::default()
        };
        let anime = series_folder_candidate("{anidb-101}", None).await;
        let ordinary = series_folder_candidate("Harbor Lantern {tvdb-900011}", None).await;

        let results = execute_batch_metadata_searches(
            Arc::new(gateway),
            [&anime, &ordinary].map(series_candidate_key).to_vec(),
            "eng",
            None,
        )
        .await
        .expect("the batch survives");

        assert_eq!(
            series_id_lookup_reason(&anime, &results),
            Some(AnimeIdLookupReason::GatewayUnavailable)
        );
        assert_eq!(series_id_lookup_reason(&ordinary, &results), None);
    }

    #[tokio::test]
    async fn a_sidecar_with_only_an_anidb_id_yields_to_a_tvdb_folder_tag() {
        let anidb_only = "<tvshow><title>Copper Vale</title>\
             <uniqueid type=\"anidb\" default=\"true\">4321</uniqueid></tvshow>";

        let untagged = series_folder_candidate("Copper Vale", Some(anidb_only)).await;
        let hint = untagged.identity_hint.as_ref().expect("identity hint");
        assert_eq!(hint.source, MetadataIdentitySource::Nfo);
        assert_eq!(
            hint.other_ids,
            vec![ExternalIdHint {
                provider: ExternalIdProvider::AniDb,
                value: "4321".to_string(),
            }]
        );

        let tagged = series_folder_candidate("Copper Vale {tvdb-900031}", Some(anidb_only)).await;
        let hint = tagged.identity_hint.as_ref().expect("identity hint");
        assert_eq!(hint.tvdb_id.as_deref(), Some("900031"));
        assert!(hint.other_ids.is_empty());

        let both = "<tvshow><title>Copper Vale</title><tvdbid>900031</tvdbid>\
             <anidbid>4321</anidbid></tvshow>";
        let both = series_folder_candidate("Copper Vale", Some(both)).await;
        let hint = both.identity_hint.as_ref().expect("identity hint");
        assert_eq!(hint.tvdb_id.as_deref(), Some("900031"));
        assert!(hint.other_ids.is_empty());
    }

    #[tokio::test]
    async fn a_folder_id_tag_beats_a_sidecar_that_names_only_a_title() {
        let title_only = "<tvshow><title>Copper Vale</title></tvshow>";
        let tagged = series_folder_candidate("Copper Vale [anidb-4321]", Some(title_only)).await;
        assert!(series_candidate_key(&tagged).has_external_id());

        let with_id = "<tvshow><title>Copper Vale</title><tvdbid>900031</tvdbid></tvshow>";
        let sidecar = series_folder_candidate("Copper Vale [anidb-4321]", Some(with_id)).await;
        let hint = sidecar.identity_hint.expect("identity hint");
        assert_eq!(hint.source, MetadataIdentitySource::Nfo);
        assert_eq!(hint.tvdb_id.as_deref(), Some("900031"));
    }

    #[tokio::test]
    async fn an_unsupported_id_tag_leaves_a_clean_title_search() {
        let candidate = series_folder_candidate("Copper Vale [tvmaze-55]", None).await;
        assert!(
            candidate
                .identity_hint
                .as_ref()
                .is_none_or(|hint| !hint.has_external_ids())
        );
        assert!(!candidate.search_candidates.is_empty());
        assert!(
            candidate
                .search_candidates
                .iter()
                .all(|query| query.eq_ignore_ascii_case("Copper Vale")),
            "{:?}",
            candidate.search_candidates
        );
    }

    /// Regression guard for the ordinary path: with no external id there is
    /// nothing authoritative to anchor on, so the text variants and the
    /// year retries stay exactly as they were.
    #[tokio::test]
    async fn movie_folder_without_external_ids_keeps_its_text_fallback() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Quiet Meridian (2019)");
        std::fs::create_dir_all(&folder).expect("create movie dir");
        let movie_path = folder.join("Quiet Meridian (2018) Bluray-1080p.mkv");
        std::fs::write(&movie_path, b"movie").expect("write movie");

        let candidate = prepare_movie_library_scan_candidate(
            tagged_movie_library_file(&movie_path),
            path_to_stored_string(tempdir.path()),
        )
        .await
        .expect("prepare movie candidate");

        assert!(
            candidate
                .identity_hint
                .as_ref()
                .is_none_or(|hint| !hint.has_external_ids())
        );
        assert!(
            !candidate.search_candidates.is_empty()
                && candidate
                    .search_candidates
                    .iter()
                    .all(|value| !value.trim().is_empty()),
            "text variants are the only lookup without an id: {:?}",
            candidate.search_candidates
        );
        // Filename year and folder year disagree, so the year retries stand.
        assert_eq!(
            movie_candidate_year_hint_variants(&candidate),
            vec![Some(2018), Some(2019), None]
        );
    }

    /// Series parity for the tvdb case: an id-tagged folder is id-only too.
    #[tokio::test]
    async fn series_folder_tvdb_id_never_falls_back_to_a_title_text_search() {
        let tempdir = tempfile::tempdir().expect("tempdir");
        let folder = tempdir.path().join("Harbor Lantern (2018) {tvdb-900011}");
        std::fs::create_dir_all(&folder).expect("create series dir");

        let candidate = prepare_series_library_scan_candidate(folder.clone(), None)
            .await
            .expect("prepare series candidate");

        let identity = candidate.identity_hint.as_ref().expect("identity hint");
        assert_eq!(identity.tvdb_id.as_deref(), Some("900011"));
        assert_eq!(candidate.search_candidates, vec![String::new()]);

        let gateway = CountingMetadataGateway::default();
        gateway.set_search_results(METADATA_TYPE_SERIES, "", Vec::new());
        gateway.set_search_results(
            METADATA_TYPE_SERIES,
            "Harbor Lantern",
            vec![safe_metadata_search_item("Harbor Lantern", 2004, "900012")],
        );

        let (candidates, _stats) =
            preload_series_library_scan_candidates(Arc::new(gateway.clone()), &[folder])
                .await
                .expect("preload series candidates");

        assert!(
            candidates[0].selected_metadata.is_none(),
            "an unresolved tvdb id must not fall through to a same-named show: {:?}",
            candidates[0].selected_metadata
        );
        assert_eq!(
            gateway.search_call_count(METADATA_TYPE_SERIES, "Harbor Lantern"),
            0,
            "the title text must not even be asked for"
        );
    }
}
