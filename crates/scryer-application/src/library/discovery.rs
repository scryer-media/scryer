use std::collections::HashSet;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::{Instant, UNIX_EPOCH};

use super::*;
use crate::disk::{Disk, DiskError, EntryKind, Listed, PathReading, Visited};
use crate::library::linked_adoption::{self, LinkedFolder, LinkedFolderReason};
#[cfg(test)]
use crate::library_filename_parser::library_title_walk;
#[cfg(test)]
use crate::library_filename_parser::{LibraryQueryEvidence, parse_library_filename};
pub(crate) use crate::library_filename_parser::{
    LibraryTitleWalk, normalize_folder_name, strip_year_suffix,
};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use scryer_domain::is_standalone_video_file as is_video_file;
use unicode_normalization::UnicodeNormalization;

const LIBRARY_SCAN_DISCOVERY_WORK_QUEUE_CAPACITY: usize = 16;
// `_v2` marks the move from SHA-256 to domain-separated BLAKE3. The change
// needs no migration: the freshness check compares the stored scheme to the
// live one, so every `_v1` row reads as changed, is recomputed, and is upserted
// on its next probe. Cost is one extra probe per path on the first pass.
const LIBRARY_PROBE_SIGNATURE_DIRECTORY_SCHEME: &str = "immediate_children_v2";
const LIBRARY_PROBE_SIGNATURE_FILE_SCHEME: &str = "file_snapshot_v2";
pub(crate) const LIBRARY_SCAN_MAX_RECURSIVE_DEPTH: usize = 3;

// Aligned with Sonarr/Radarr special-folder and root-folder exclusion behavior.
const LIBRARY_IGNORED_DIR_NAMES: &[&str] = &[
    "@eadir",
    ".@__thumb",
    "plex versions",
    "$recycle.bin",
    "#recycle",
    "recycler",
    "trash",
    ".trashes",
    "system volume information",
    "lost+found",
    "boot",
    "bootmgr",
    "cache",
    "caches",
    "cachedmessages",
    "msocache",
    "recovery",
    "temporary internet files",
    "windows",
    ".fseventd",
    ".spotlight",
    ".vol",
    ".appledb",
    ".appledesktop",
    ".appledouble",
    ".grab",
];
const LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES: &[&str] = &[
    "extras",
    "extrafanart",
    "backdrops",
    "behind the scenes",
    "deleted scenes",
    "featurette",
    "featurettes",
    "interview",
    "interviews",
    "other",
    "scene",
    "scenes",
    "sample",
    "samples",
    "short",
    "shorts",
    "theme music",
    "trailer",
    "trailers",
];
const LIBRARY_IGNORED_MEDIA_EXTRA_FILE_SUFFIXES: &[&str] = &[
    "trailer",
    "other",
    "behindthescenes",
    "deleted",
    "featurette",
    "interview",
    "scene",
    "short",
];

#[derive(Clone, Debug)]
pub(crate) struct MovieTopLevelEntry {
    pub(crate) path: PathBuf,
    pub(crate) is_dir: bool,
}

#[cfg(test)]
pub(crate) type MovieTopLevelEntryBatchReceiver =
    tokio::sync::mpsc::Receiver<AppResult<Vec<MovieTopLevelEntry>>>;

#[derive(Debug)]
pub(crate) struct TitleFolderBoundary {
    pub(crate) path: PathBuf,
    pub(crate) rejection: Option<String>,
    /// The reason code of a rejection a client tells apart; `None` for the
    /// plain boundary rejections.
    pub(crate) rejection_code: Option<LinkedFolderReason>,
    pub(crate) evidence: Option<DiscoveredBoundaryEvidence>,
    /// Linked folders of this boundary, its own path first when it is one:
    /// converted into real folders of links once a title is matched to it.
    pub(crate) linked: Vec<LinkedFolder>,
}

/// A complete leaf-directory inspection, carried only within one scan.
/// Nested layouts retain the recursive verifier: their folded discovery
/// summaries do not preserve every fact needed by the ownership policy.
#[derive(Clone, Debug)]
pub(crate) struct DiscoveredBoundaryEvidence {
    path: PathBuf,
    episodic: bool,
    stamps: Vec<Option<BoundaryStamp>>,
    media: BoundaryEvidence,
    local: Option<BoundaryEvidence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct BoundaryStamp {
    modified: std::time::SystemTime,
    created: Option<std::time::SystemTime>,
    #[cfg(unix)]
    identity: (u64, u64, i64, i64),
    len: u64,
    directory: bool,
}

/// Filesystem round trips made by boundary inspection, counted per folder in
/// tests so a change that adds probes to the walk fails there.
#[derive(Clone, Copy, Debug)]
pub(crate) enum BoundaryProbe {
    Lstat,
    Open,
    ReadDir,
    Canonicalize,
    /// A read through a link, to tell a linked folder from a linked file.
    Follow,
}

#[cfg(test)]
static BOUNDARY_PROBES: std::sync::LazyLock<
    std::sync::Mutex<std::collections::HashMap<PathBuf, [u32; 5]>>,
> = std::sync::LazyLock::new(Default::default);

/// `[lstat, open, read_dir, canonicalize, follow]` recorded for one folder.
#[cfg(test)]
pub(crate) fn boundary_probes_for(folder: &Path) -> [u32; 5] {
    BOUNDARY_PROBES
        .lock()
        .unwrap()
        .get(folder)
        .copied()
        .unwrap_or_default()
}

#[cfg_attr(not(test), inline(always))]
pub(crate) fn note_boundary_probe(folder: &Path, probe: BoundaryProbe) {
    #[cfg(test)]
    {
        let mut probes = BOUNDARY_PROBES.lock().unwrap();
        probes.entry(folder.to_path_buf()).or_default()[probe as usize] += 1;
    }
    #[cfg(not(test))]
    let _ = (folder, probe);
}

// Size, birth time and mtime alone cannot detect sidecar rewrites that preserve
// timestamps. Keep full inspection on platforms without a change-time stamp.
#[cfg(not(unix))]
async fn boundary_stamps(_path: &Path, _episodic: bool) -> Option<Vec<Option<BoundaryStamp>>> {
    None
}

#[cfg(unix)]
async fn boundary_stamps(path: &Path, episodic: bool) -> Option<Vec<Option<BoundaryStamp>>> {
    // Re-verification has no listing of its own, so it probes every sidecar
    // name: a sidecar created within the directory's timestamp granularity
    // leaves the directory stamp unchanged.
    let mut stamps = vec![lstat_boundary_stamp(path, path, false).await.ok()?];
    for name in boundary_sidecar_names(episodic) {
        stamps.push(
            lstat_boundary_stamp(path, &path.join(name), true)
                .await
                .ok()?,
        );
    }
    stamps.first()?.as_ref().filter(|stamp| stamp.directory)?;
    Some(stamps)
}

fn boundary_sidecar_names(episodic: bool) -> &'static [&'static str] {
    if episodic {
        &["tvshow.nfo", ".plexmatch"]
    } else {
        &["movie.nfo"]
    }
}

#[cfg(unix)]
fn boundary_stamp(meta: &std::fs::Metadata) -> Option<BoundaryStamp> {
    use std::os::unix::fs::MetadataExt;
    Some(BoundaryStamp {
        modified: meta.modified().ok()?,
        created: meta.created().ok(),
        identity: (meta.dev(), meta.ino(), meta.ctime(), meta.ctime_nsec()),
        len: meta.len(),
        directory: meta.is_dir(),
    })
}

/// `Err` when `target` cannot be stamped: a link, a missing directory, or any
/// failure other than a missing sidecar.
#[cfg(unix)]
// disk-guard: boundary stamps keep the raw device, inode and ctime; owner readings do not.
#[allow(clippy::disallowed_methods)]
async fn lstat_boundary_stamp(
    folder: &Path,
    target: &Path,
    sidecar: bool,
) -> Result<Option<BoundaryStamp>, ()> {
    note_boundary_probe(folder, BoundaryProbe::Lstat);
    match tokio::fs::symlink_metadata(target).await {
        Ok(meta) if !meta.file_type().is_symlink() => boundary_stamp(&meta).map(Some).ok_or(()),
        Err(error) if sidecar && error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        _ => Err(()),
    }
}

/// What a frame's own directory listing shows for one sidecar name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListedSidecar {
    Absent,
    File,
    /// Listed under its exact name but not as a regular file.
    Other,
    /// The listing cannot settle it: a name the filesystem may treat as the
    /// same one (case or compatibility folding), an entry whose type could not
    /// be read, or an incomplete listing. Probed by path as before.
    Unresolved,
}

fn note_listed_sidecar(
    listed: &mut [ListedSidecar],
    names: &[&str],
    entry: &std::ffi::OsStr,
    kind: Option<ChildKind>,
) {
    let Some(entry) = entry.to_str() else {
        return;
    };
    for (slot, name) in listed.iter_mut().zip(names) {
        if entry == *name {
            *slot = match kind {
                Some(kind) if kind.is_file() => ListedSidecar::File,
                Some(_) => ListedSidecar::Other,
                None => ListedSidecar::Unresolved,
            };
        } else if *slot == ListedSidecar::Absent && sidecar_name_may_alias(entry, name) {
            *slot = ListedSidecar::Unresolved;
        }
    }
}

/// Whether a case-insensitive or normalizing filesystem could resolve the
/// ASCII sidecar `name` to `entry`. Each character folds to at least one
/// character, so a match is at most four bytes per sidecar character.
fn sidecar_name_may_alias(entry: &str, name: &str) -> bool {
    if entry.is_ascii() {
        return entry.eq_ignore_ascii_case(name);
    }
    entry.len() <= name.len() * 4 && entry.nfkc().collect::<String>().to_lowercase() == name
}

/// The stamps [`boundary_stamps`] would record, taken from what the frame
/// already holds: a sidecar the listing shows absent is not probed, and one
/// already read is stamped from its open handle.
#[cfg(unix)]
async fn listed_boundary_stamps(
    path: &Path,
    episodic: bool,
    directory: BoundaryStamp,
    listed: &[ListedSidecar],
    read_stamps: &mut [Option<SidecarStamp>],
) -> Option<Vec<Option<BoundaryStamp>>> {
    let names = boundary_sidecar_names(episodic);
    let mut stamps = vec![Some(directory)];
    for (index, name) in names.iter().enumerate() {
        let stamp = match (listed[index], read_stamps[index].take()) {
            (ListedSidecar::Absent, _) => Ok(None),
            (_, Some(stamp)) => stamp,
            // Listed but not read: its content is not evidence, so a stamp
            // taken now still detects any later change.
            (_, None) => lstat_boundary_stamp(path, &path.join(name), true).await,
        };
        stamps.push(stamp.ok()?);
    }
    Some(stamps)
}

/// A sidecar's stamp, or `Err` when it cannot be stamped.
type SidecarStamp = Result<Option<BoundaryStamp>, ()>;

fn listed_sidecar_stamp(stamp: ListedSidecarStamp) -> SidecarStamp {
    match stamp {
        ListedSidecarStamp::Missing => Ok(None),
        ListedSidecarStamp::Linked | ListedSidecarStamp::Unstamped => Err(()),
        #[cfg(unix)]
        ListedSidecarStamp::Metadata(meta) => boundary_stamp(&meta).map(Some).ok_or(()),
        #[cfg(not(unix))]
        ListedSidecarStamp::Metadata(_) => Err(()),
    }
}

#[cfg(not(unix))]
async fn listed_boundary_stamps(
    _path: &Path,
    _episodic: bool,
    _directory: BoundaryStamp,
    _listed: &[ListedSidecar],
    _read_stamps: &mut [Option<SidecarStamp>],
) -> Option<Vec<Option<BoundaryStamp>>> {
    None
}

// Only Unix refuses a link and stamps the metadata.
#[cfg_attr(not(unix), allow(dead_code))]
enum ListedSidecarStamp {
    Missing,
    Linked,
    /// On a network share, which gives no change time to stamp.
    Unstamped,
    Metadata(std::fs::Metadata),
}

/// The largest sidecar a boundary walk reads.
const MAX_SIDECAR_BYTES: u64 = 10 * 1024 * 1024;

/// A sidecar on a network share, a link not followed; `None` for one that is
/// not a regular file or is over the limit. One stat, one open and the reads
/// of its bytes. A missing one is the error `NotFound`.
async fn read_share_sidecar(path: &Path) -> std::io::Result<Option<String>> {
    use crate::disk::SmallFile;
    match crate::disk::read_small_file(path, MAX_SIDECAR_BYTES).await? {
        SmallFile::Bytes(bytes) => String::from_utf8(bytes)
            .map(Some)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error)),
        SmallFile::TooLarge | SmallFile::NotAFile => Ok(None),
    }
}

/// Reads a sidecar the directory listing showed as a regular file with one
/// open and the metadata of the open handle, without a separate path probe.
// disk-guard: one no-follow open serves both the read and the stamp from the handle.
#[allow(clippy::disallowed_methods)]
async fn read_listed_sidecar(
    folder: &Path,
    path: &Path,
) -> std::io::Result<(Option<String>, ListedSidecarStamp)> {
    use tokio::io::AsyncReadExt;
    const MAX_BYTES: u64 = MAX_SIDECAR_BYTES;
    if Disk::process().is_on_network_share(path) {
        return match read_share_sidecar(path).await {
            Ok(content) => Ok((content, ListedSidecarStamp::Unstamped)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok((None, ListedSidecarStamp::Missing))
            }
            Err(error) => Err(error),
        };
    }
    note_boundary_probe(folder, BoundaryProbe::Open);
    let mut options = tokio::fs::OpenOptions::new();
    options.read(true);
    // A sidecar replaced by a link after the listing is still not followed.
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW);
    let file = match options.open(path).await {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok((None, ListedSidecarStamp::Missing));
        }
        #[cfg(unix)]
        Err(error) if error.raw_os_error() == Some(libc::ELOOP) => {
            return Ok((None, ListedSidecarStamp::Linked));
        }
        Err(error) => return Err(error),
    };
    let metadata = file.metadata().await?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Ok((None, ListedSidecarStamp::Metadata(metadata)));
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).await?;
    if bytes.len() as u64 > MAX_BYTES {
        return Ok((None, ListedSidecarStamp::Metadata(metadata)));
    }
    String::from_utf8(bytes)
        .map(|content| (Some(content), ListedSidecarStamp::Metadata(metadata)))
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

impl DiscoveredBoundaryEvidence {
    pub(crate) async fn verify(
        &self,
        path: &Path,
        facet: &MediaFacet,
        ids: &[scryer_domain::ExternalId],
    ) -> AppResult<bool> {
        if self.path != path
            || self.episodic != crate::facet_definition(facet).has_episodes
            || boundary_stamps(path, self.episodic).await.as_ref() != Some(&self.stamps)
        {
            return Ok(false);
        }
        let owner = BoundaryEvidence::from_external_ids(ids);
        let folder = BoundaryEvidence::ids_from_name(
            &path.file_name().unwrap_or_default().to_string_lossy(),
        );
        if self.media.conflicts_with(&owner)
            || self.media.conflicts_with(&folder)
            || folder.conflicts_with(&owner)
            || self.local.as_ref().is_some_and(|local| {
                local.conflicts_with(&owner)
                    || self.media.conflicts_with(local)
                    || folder.conflicts_with(local)
            })
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder,
                "media identity conflicts with the proposed title folder",
            ));
        }
        Ok(true)
    }
}

pub(crate) struct TitleFolderBoundaryPolicy {
    pub(crate) facet: MediaFacet,
    pub(crate) stored_folders: Vec<PathBuf>,
    pub(crate) other_roots: Vec<PathBuf>,
}

impl TitleFolderBoundaryPolicy {
    #[cfg(test)]
    fn contains_stored_folder(root: &Path, folder: &Path) -> bool {
        let root = crate::stored_paths::folder_path_identity_key(&path_to_stored_string(root));
        Self::key_contains_folder(root.as_deref(), folder)
    }

    /// Whether `folder` lies strictly inside the folder whose identity key is
    /// `root`, so a walk normalises its root once rather than once per folder.
    fn key_contains_folder(root: Option<&str>, folder: &Path) -> bool {
        let folder = crate::stored_paths::folder_path_identity_key(&path_to_stored_string(folder));
        match (root, folder) {
            (Some(root), Some(folder)) => root != folder && Path::new(&folder).starts_with(root),
            _ => false,
        }
    }

    /// Whether `folder` is the folder whose identity key is `root` or lies
    /// inside it.
    fn key_is_or_contains_folder(root: Option<&str>, folder: &Path) -> bool {
        let folder = crate::stored_paths::folder_path_identity_key(&path_to_stored_string(folder));
        match (root, folder) {
            (Some(root), Some(folder)) => root == folder || Path::new(&folder).starts_with(root),
            _ => false,
        }
    }

    pub(crate) async fn load(
        app: &AppUseCase,
        facet: &MediaFacet,
        library_id: &str,
        root: &Path,
    ) -> AppResult<Self> {
        let titles = app
            .services
            .catalog
            .titles
            .list_delete_preview_info()
            .await?;
        let root_key = crate::stored_paths::folder_path_identity_key(&path_to_stored_string(root));
        let root_key = root_key.as_deref();
        let stored_folders = titles
            .iter()
            .filter(|title| title.library_id == library_id)
            .filter_map(|title| title.folder_path.as_deref())
            .map(stored_path_to_path_buf)
            .filter(|path| Self::key_contains_folder(root_key, path))
            .collect();
        let mut other_roots: Vec<_> = app
            .all_library_root_paths()
            .await?
            .into_iter()
            .map(|root| stored_path_to_path_buf(&root))
            .filter(|path| Self::key_contains_folder(root_key, path))
            .collect();
        other_roots.extend(
            titles
                .into_iter()
                .filter(|title| title.library_id != library_id)
                .filter_map(|title| title.folder_path)
                .map(|path| stored_path_to_path_buf(&path))
                .filter(|path| Self::key_is_or_contains_folder(root_key, path)),
        );
        Ok(Self {
            facet: facet.clone(),
            stored_folders,
            other_roots,
        })
    }
}

/// How one folder a boundary walk meets stands against the recorded title
/// folders of its policy.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct FolderOwnership {
    /// The folder is another library's root or another library's title folder.
    pub(crate) other_root: bool,
    /// The folder is a recorded title folder of this library.
    pub(crate) owned: bool,
    /// A recorded title folder of this library lies strictly inside it.
    pub(crate) contains_owner: bool,
}

/// The policy's folders by identity key, built once per walk, so each folder
/// the walk meets is normalised once and looked up instead of compared with
/// every recorded folder. It answers exactly as [`folder_paths_match`] and
/// [`TitleFolderBoundaryPolicy::contains_stored_folder`] pair by pair do: a
/// folder without an identity key matches nothing.
///
/// [`folder_paths_match`]: crate::stored_paths::folder_paths_match
pub(crate) struct FolderOwnershipIndex {
    other_roots: HashSet<String>,
    stored: HashSet<String>,
    /// Recorded folder keys grouped by their path components, since two keys
    /// can name the same components with different spellings.
    stored_by_components: std::collections::HashMap<PathBuf, Vec<String>>,
    /// Every strict component prefix of a recorded folder key.
    stored_prefixes: HashSet<PathBuf>,
}

impl FolderOwnershipIndex {
    pub(crate) fn new(policy: &TitleFolderBoundaryPolicy) -> Self {
        Self::new_with(policy, crate::stored_paths::folder_path_identity_key)
    }

    pub(crate) fn new_with(
        policy: &TitleFolderBoundaryPolicy,
        key: impl Fn(&str) -> Option<String>,
    ) -> Self {
        let other_roots = policy
            .other_roots
            .iter()
            .filter_map(|path| key(&path_to_stored_string(path)))
            .collect();
        let mut stored = HashSet::new();
        let mut stored_by_components = std::collections::HashMap::<PathBuf, Vec<String>>::new();
        let mut stored_prefixes = HashSet::new();
        for folder in &policy.stored_folders {
            let Some(folder) = key(&path_to_stored_string(folder)) else {
                continue;
            };
            let mut prefix = PathBuf::new();
            stored_prefixes.insert(prefix.clone());
            let components = Path::new(&folder).components().collect::<Vec<_>>();
            for component in &components[..components.len().saturating_sub(1)] {
                prefix.push(component.as_os_str());
                stored_prefixes.insert(prefix.clone());
            }
            let entry = stored_by_components
                .entry(Path::new(&folder).to_path_buf())
                .or_default();
            if !entry.contains(&folder) {
                entry.push(folder.clone());
            }
            stored.insert(folder);
        }
        Self {
            other_roots,
            stored,
            stored_by_components,
            stored_prefixes,
        }
    }

    pub(crate) fn classify(&self, path: &Path) -> FolderOwnership {
        self.classify_with(path, crate::stored_paths::folder_path_identity_key)
    }

    pub(crate) fn classify_with(
        &self,
        path: &Path,
        key: impl Fn(&str) -> Option<String>,
    ) -> FolderOwnership {
        let Some(folder) = key(&path_to_stored_string(path)) else {
            return FolderOwnership::default();
        };
        let components = Path::new(&folder);
        // `Path::starts_with` compares components: a recorded folder lies
        // inside this one when this one's components are a strict prefix of
        // its own, or the same components spelled differently.
        let contains_owner = (components.components().next().is_some()
            && self.stored_prefixes.contains(components))
            || (components.components().next().is_none()
                && !self.stored.is_empty()
                && self.stored.iter().any(|stored| *stored != folder))
            || self
                .stored_by_components
                .get(components)
                .is_some_and(|spellings| spellings.iter().any(|stored| *stored != folder));
        FolderOwnership {
            other_root: self.other_roots.contains(&folder),
            owned: self.stored.contains(&folder),
            contains_owner,
        }
    }
}

pub(crate) async fn episode_folder_patterns(
    app: &AppUseCase,
    facet: &MediaFacet,
) -> AppResult<Vec<regex::Regex>> {
    if !crate::facet_definition(facet).has_episodes {
        return Ok(Vec::new());
    }
    let season = crate::library::rename::normalize_season_folder_template_or_default(
        app.read_setting_string_value(SEASON_FOLDER_TEMPLATE_KEY, Some(facet.as_str()))
            .await?,
    );
    let specials = crate::library::rename::normalize_specials_folder_template_or_default(
        app.read_setting_string_value(SPECIALS_FOLDER_TEMPLATE_KEY, Some(facet.as_str()))
            .await?,
    );
    // Naming changes do not rename existing library directories. Keep the
    // conventional episode layouts recognizable alongside current templates.
    [
        season,
        specials,
        "S{season:00}".into(),
        "Season {season}".into(),
        "Specials".into(),
    ]
    .iter()
    .map(|template| crate::library::rename::episode_folder_discovery_pattern(template))
    .collect()
}

const MAX_UNOWNED_TITLE_DEPTH: usize = 8;

#[derive(Clone, Debug, Default)]
struct BoundaryEvidence {
    has_media: bool,
    title: Option<String>,
    /// IMDb, TMDB and TVDB, which give a title one id each. AniDB, AniList and
    /// MyAnimeList give every cour its own, so different ones under one title
    /// are no contradiction and are not compared here.
    ids: [Option<String>; 3],
    conflict: bool,
    names_differ: bool,
}

impl BoundaryEvidence {
    fn merge(&mut self, other: Self) {
        self.has_media |= other.has_media;
        self.conflict |= other.conflict;
        self.names_differ |= other.names_differ;
        Self::merge_value(&mut self.title, other.title, &mut self.names_differ);
        for (current, incoming) in self.ids.iter_mut().zip(other.ids) {
            Self::merge_value(current, incoming, &mut self.conflict);
        }
    }

    fn merge_value(current: &mut Option<String>, incoming: Option<String>, conflict: &mut bool) {
        if let Some(incoming) = incoming {
            if current.as_ref().is_some_and(|current| current != &incoming) {
                *conflict = true;
                if current.as_ref().is_some_and(|value| incoming < *value) {
                    *current = Some(incoming);
                }
            } else {
                *current = Some(incoming);
            }
        }
    }

    #[cfg(test)]
    fn from_name(name: &str) -> Self {
        let mut evidence = Self::ids_from_name(name);
        evidence.title = Self::title_from_name(name);
        evidence
    }

    /// The external ids a name carries, without its title. Conflict checks
    /// read only these.
    fn ids_from_name(name: &str) -> Self {
        let (walk, conflict) =
            crate::library_filename_parser::library_title_walk_with_id_conflicts(name);
        Self {
            conflict,
            ids: walk.map_or_default(|walk| [walk.imdb_id, walk.tmdb_id, walk.tvdb_id]),
            ..Default::default()
        }
    }

    /// The title a name carries. This runs the full release parser.
    fn title_from_name(name: &str) -> Option<String> {
        #[cfg(test)]
        BOUNDARY_TITLE_PARSES.update(|count| count + 1);
        let name = crate::library_filename_parser::strip_parser_unknown_id_tags(name);
        crate::helpers::parse_usable_release_title(&name)
            .map(|parsed| crate::title_matching::canonical_lookup_key(&parsed.normalized_title))
            .filter(|title| !title.is_empty())
    }

    fn from_external_ids(external_ids: &[scryer_domain::ExternalId]) -> Self {
        let mut identity = Self::default();
        for external in external_ids {
            match external.source.as_str() {
                "imdb" => identity.ids[0] = crate::normalize::normalize_imdb_id(&external.value),
                "tmdb" => identity.ids[1] = crate::normalize::normalize_numeric_id(&external.value),
                "tvdb" => identity.ids[2] = crate::normalize::normalize_numeric_id(&external.value),
                _ => {}
            }
        }
        identity
    }

    fn conflicts_with(&self, other: &Self) -> bool {
        self.conflict
            || other.conflict
            || self
                .ids
                .iter()
                .zip(&other.ids)
                .any(|(a, b)| a.as_ref().zip(b.as_ref()).is_some_and(|(a, b)| a != b))
    }

    #[cfg(test)]
    async fn contradicts_folder(&self, path: &Path, episodic: bool) -> bool {
        let folder = Self::from_name(&path.file_name().unwrap_or_default().to_string_lossy());
        let Ok(local) = boundary_sidecar_evidence(path, episodic).await else {
            return true;
        };
        self.conflicts_with(&folder)
            || local
                .as_ref()
                .is_some_and(|local| self.conflicts_with(local) || folder.conflicts_with(local))
    }
}

#[cfg(test)]
async fn boundary_sidecar_evidence(
    path: &Path,
    episodic: bool,
) -> std::io::Result<Option<BoundaryEvidence>> {
    let unresolved = [ListedSidecar::Unresolved; 2];
    listed_boundary_sidecar_evidence(path, episodic, &unresolved, &mut []).await
}

/// `listed` holds one entry per sidecar name. Each listed regular file that is
/// read records its stamp in `read_stamps` when that slot exists.
async fn listed_boundary_sidecar_evidence(
    path: &Path,
    episodic: bool,
    listed: &[ListedSidecar],
    read_stamps: &mut [Option<SidecarStamp>],
) -> std::io::Result<Option<BoundaryEvidence>> {
    // Keep the existing NFO-before-plexmatch precedence, but preserve I/O
    // failures: an unreadable sidecar is not evidence that identity is absent.
    for (index, name) in boundary_sidecar_names(episodic).iter().enumerate() {
        let read = match listed[index] {
            ListedSidecar::Absent | ListedSidecar::Other => continue,
            ListedSidecar::Unresolved => read_discovery_nfo(&path.join(name)).await,
            ListedSidecar::File => match read_listed_sidecar(path, &path.join(name)).await {
                Ok((content, stamp)) => {
                    if let Some(slot) = read_stamps.get_mut(index) {
                        *slot = Some(listed_sidecar_stamp(stamp));
                    }
                    Ok(content)
                }
                Err(error) => Err(error),
            },
        };
        let content = match read {
            Ok(Some(content)) => content,
            Ok(None) => continue,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        let meta = if *name == ".plexmatch" {
            crate::nfo::parse_plexmatch(&content)
        } else {
            crate::nfo::parse_nfo(&content)
        };
        if !meta.has_external_ids()
            && meta
                .title
                .as_deref()
                .is_none_or(|title| title.trim().is_empty())
        {
            continue;
        }
        return Ok(Some(BoundaryEvidence {
            title: meta
                .title
                .as_deref()
                .map(crate::title_matching::canonical_lookup_key),
            ids: [
                meta.imdb_id
                    .as_deref()
                    .and_then(crate::normalize::normalize_imdb_id),
                meta.tmdb_id
                    .as_deref()
                    .and_then(crate::normalize::normalize_numeric_id),
                meta.tvdb_id
                    .as_deref()
                    .and_then(crate::normalize::normalize_numeric_id),
            ],
            ..Default::default()
        }));
    }
    Ok(None)
}

struct ScanBoundaryOwner<'a> {
    name: &'a str,
    aliases: &'a [String],
    identity: BoundaryEvidence,
}

/// Entries kept from a frame's single directory listing for child traversal
/// and the extras pass: directories, links, and entries whose type could not
/// be read. Plain files are consumed by the frame's own inspection.
struct BoundaryEntries {
    children: Vec<BoundaryChild>,
    next: usize,
    error: Option<String>,
    error_pending: bool,
}

enum BoundaryChild {
    Typed(PathBuf, ChildKind),
    Untyped(tokio::fs::DirEntry),
    /// An entry of a share's listing that carried no kind.
    Unread(PathBuf),
}

/// Why a folder of the boundary walk could not be read: the words, and the
/// reason code where a network share holds it and gave no usable answer.
#[derive(Clone, Debug)]
struct UnreadBoundary {
    text: String,
    share_reason: Option<crate::reason_codes::CarriedReason>,
}

impl std::fmt::Display for UnreadBoundary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

impl UnreadBoundary {
    fn of(path: &Path, error: std::io::Error) -> Self {
        let text = error.to_string();
        let fault = Disk::process().fault_at(path, error);
        let share_reason = crate::fs_safety::share_fault(path, fault)
            .ok()
            .and_then(|unread| {
                crate::reason_codes::CarriedReason::of_validation(&AppError::from(unread))
            });
        Self { text, share_reason }
    }

    fn local(text: String) -> Self {
        Self {
            text,
            share_reason: None,
        }
    }

    /// The error of a walk that stopped at, or could not read, a folder.
    fn into_error(self) -> AppError {
        match self.share_reason {
            Some(reason) => AppError::validation_refused(reason, self.text),
            None => AppError::Repository(self.text),
        }
    }

    /// [`Self::into_error`], naming the folder first.
    fn error_at(&self, path: &Path) -> AppError {
        Self {
            text: format!("{}: {}", path.display(), self.text),
            share_reason: self.share_reason,
        }
        .into_error()
    }
}

/// `error` with the folder named first, its reason code kept.
fn boundary_error_at(path: &Path, error: &AppError) -> AppError {
    let text = format!("{}: {error}", path.display());
    match crate::reason_codes::CarriedReason::of_validation(error) {
        Some(reason) => AppError::validation_refused(reason, text),
        None => AppError::Repository(text),
    }
}

/// A disk failure at `path`: a share's typed refusal, or the error `local`
/// makes of it.
fn disk_error_or(
    path: &Path,
    error: DiskError,
    local: impl FnOnce(DiskError) -> AppError,
) -> AppError {
    match crate::fs_safety::share_failure(path, error) {
        Ok(unread) => unread.into(),
        Err(error) => local(error),
    }
}

/// One folder's listing as the walk reads it: a local one entry by entry, a
/// network share's whole, its entries' kinds with it.
enum BoundaryListing {
    Local(Box<tokio::fs::ReadDir>),
    Share(std::vec::IntoIter<Listed>),
}

enum BoundaryListed {
    Local(tokio::fs::DirEntry),
    Share(Listed),
}

impl BoundaryListing {
    /// A share answers with one list call and one more per further batch; a
    /// share or folder that gives no answer is an error, never empty.
    // disk-guard: the boundary walk reads each entry's type only when it reaches it.
    #[allow(clippy::disallowed_methods)]
    async fn open(path: &Path, on_share: bool) -> std::io::Result<Self> {
        if on_share {
            let listed = Disk::process().list(path).await?;
            return Ok(Self::Share(listed.into_iter()));
        }
        tokio::fs::read_dir(path)
            .await
            .map(|entries| Self::Local(Box::new(entries)))
    }

    async fn next_entry(&mut self) -> std::io::Result<Option<BoundaryListed>> {
        match self {
            Self::Local(entries) => Ok(entries.next_entry().await?.map(BoundaryListed::Local)),
            Self::Share(entries) => Ok(entries.next().map(BoundaryListed::Share)),
        }
    }
}

impl BoundaryListed {
    fn path(&self) -> PathBuf {
        match self {
            Self::Local(entry) => entry.path(),
            Self::Share(entry) => entry.path.clone(),
        }
    }

    fn file_name(&self) -> std::ffi::OsString {
        match self {
            Self::Local(entry) => entry.file_name(),
            Self::Share(entry) => entry.path.file_name().unwrap_or_default().to_os_string(),
        }
    }

    async fn kind(&self) -> std::io::Result<ChildKind> {
        match self {
            Self::Local(entry) => boundary_entry_file_type(entry).await.map(ChildKind::from),
            Self::Share(entry) => {
                entry.reading.kind().map(ChildKind::from).ok_or_else(|| {
                    std::io::Error::other(entry.reading.describe_absence().to_string())
                })
            }
        }
    }

    fn untyped(self) -> BoundaryChild {
        match self {
            Self::Local(entry) => BoundaryChild::Untyped(entry),
            Self::Share(entry) => BoundaryChild::Unread(entry.path),
        }
    }
}

/// What a listed entry is, as the walk reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChildKind {
    Dir,
    Link,
    File,
    Other,
}

impl ChildKind {
    fn is_dir(self) -> bool {
        self == Self::Dir
    }

    fn is_symlink(self) -> bool {
        self == Self::Link
    }

    fn is_file(self) -> bool {
        self == Self::File
    }
}

impl From<std::fs::FileType> for ChildKind {
    fn from(kind: std::fs::FileType) -> Self {
        if kind.is_symlink() {
            Self::Link
        } else if kind.is_dir() {
            Self::Dir
        } else if kind.is_file() {
            Self::File
        } else {
            Self::Other
        }
    }
}

impl From<crate::disk::EntryKind> for ChildKind {
    fn from(kind: crate::disk::EntryKind) -> Self {
        match kind {
            crate::disk::EntryKind::Symlink => Self::Link,
            crate::disk::EntryKind::Directory => Self::Dir,
            crate::disk::EntryKind::File => Self::File,
            crate::disk::EntryKind::Other => Self::Other,
        }
    }
}

impl BoundaryEntries {
    // disk-guard: the boundary walk reads each entry's type only when it reaches it.
    #[allow(clippy::disallowed_methods)]
    async fn next_entry(
        &mut self,
    ) -> std::io::Result<Option<(PathBuf, std::io::Result<ChildKind>)>> {
        let index = self.next;
        if index < self.children.len() {
            self.next += 1;
            return Ok(Some(match &self.children[index] {
                BoundaryChild::Typed(path, kind) => (path.clone(), Ok(*kind)),
                BoundaryChild::Untyped(entry) => {
                    (entry.path(), entry.file_type().await.map(ChildKind::from))
                }
                BoundaryChild::Unread(path) => (
                    path.clone(),
                    Err(std::io::Error::other(
                        "the network share did not say what this entry is",
                    )),
                ),
            }));
        }
        if std::mem::take(&mut self.error_pending)
            && let Some(error) = &self.error
        {
            return Err(std::io::Error::other(error.clone()));
        }
        Ok(None)
    }

    fn rewind(&mut self) {
        self.next = 0;
        self.error_pending = self.error.is_some();
    }
}

struct BoundaryFrame {
    reusable_evidence: Option<DiscoveredBoundaryEvidence>,
    path: PathBuf,
    entries: BoundaryEntries,
    depth: usize,
    season: bool,
    part: bool,
    evidence: BoundaryEvidence,
    has_title_nfo: bool,
    local_identity: Option<BoundaryEvidence>,
    matches_folder: bool,
    matches_parent: bool,
    child_titles: bool,
    blocked: bool,
    inspection_error: Option<UnreadBoundary>,
    rejection_emitted: bool,
    skip_extras: bool,
    deferred_extras: bool,
    extras_pass: bool,
    /// The frame's folder is itself a link.
    linked_self: bool,
    /// The frame was reached through a linked folder above it.
    through_link: bool,
    /// Linked folders this frame stands for: its own path when it is a link,
    /// and each linked season or part folder folded into it.
    links: Vec<LinkedFolder>,
    /// Where the frame's folder resolves, when it was read through a link:
    /// the walk refuses a link that leads back to a folder it is inside.
    resolved: Option<PathBuf>,
}

fn conventional_season(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| {
            crate::library::workflow::scan_title_files::recognize_season_folder_name(name).is_some()
        })
}

/// Disc, disc-structure and anime bonus folders that hold part of their
/// parent title's media rather than another title. Their files stay visible
/// to the per-title walker; only boundary discovery folds them into the parent.
pub(crate) fn is_title_part_folder_name(name: &str) -> bool {
    const FIXED: &[&str] = &[
        "bdmv",
        "video_ts",
        "stream",
        "certificate",
        "ncop",
        "nced",
        "ova",
        "oad",
        "ona",
        "sp",
        "sps",
    ];
    let name = name.trim().to_ascii_lowercase();
    if FIXED.contains(&name.as_str()) {
        return true;
    }
    ["disc", "disk", "cd", "dvd"].iter().any(|prefix| {
        name.strip_prefix(prefix).is_some_and(|rest| {
            let digits = rest.trim_prefix([' ', '_', '-', '.']);
            (1..=2).contains(&digits.len()) && digits.bytes().all(|byte| byte.is_ascii_digit())
        })
    })
}

fn title_part_folder(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_title_part_folder_name)
}

#[cfg(test)]
tokio::task_local! {
    static BOUNDARY_ENTRY_METADATA_FAILURE: PathBuf;
}

#[cfg(test)]
thread_local! {
    static BOUNDARY_TITLE_PARSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    /// Parse every name, as every walk did before titles became on demand.
    static BOUNDARY_ALL_TITLES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

// disk-guard: the boundary walk reads each entry's type only when it reaches it.
#[allow(clippy::disallowed_methods)]
async fn boundary_entry_file_type(
    entry: &tokio::fs::DirEntry,
) -> std::io::Result<std::fs::FileType> {
    #[cfg(test)]
    if BOUNDARY_ENTRY_METADATA_FAILURE
        .try_with(|path| path == &entry.path())
        .unwrap_or(false)
    {
        return Err(std::io::Error::other("injected entry metadata failure"));
    }
    entry.file_type().await
}

// disk-guard: the size limit is checked again on the opened handle.
#[allow(clippy::disallowed_methods)]
pub(crate) async fn read_discovery_nfo(path: &Path) -> std::io::Result<Option<String>> {
    use tokio::io::AsyncReadExt;
    const MAX_BYTES: u64 = MAX_SIDECAR_BYTES;
    if Disk::process().is_on_network_share(path) {
        return read_share_sidecar(path).await;
    }
    let folder = path.parent().unwrap_or(path);
    note_boundary_probe(folder, BoundaryProbe::Lstat);
    let metadata = tokio::fs::symlink_metadata(path).await?;
    if !metadata.is_file() || metadata.len() > MAX_BYTES {
        return Ok(None);
    }
    note_boundary_probe(folder, BoundaryProbe::Open);
    let file = tokio::fs::File::open(path).await?;
    if file.metadata().await?.len() > MAX_BYTES {
        return Ok(None);
    }
    let mut bytes = Vec::new();
    file.take(MAX_BYTES + 1).read_to_end(&mut bytes).await?;
    if bytes.len() as u64 > MAX_BYTES {
        return Ok(None);
    }
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

impl BoundaryFrame {
    fn identity_conflicts(&self) -> bool {
        let folder = BoundaryEvidence::ids_from_name(
            &self.path.file_name().unwrap_or_default().to_string_lossy(),
        );
        self.evidence.conflicts_with(&folder)
            || self.local_identity.as_ref().is_some_and(|identity| {
                self.evidence.conflicts_with(identity) || folder.conflicts_with(identity)
            })
    }

    fn is_episode_container_of(
        &self,
        parent: &Self,
        owner: Option<&ScanBoundaryOwner<'_>>,
    ) -> bool {
        if !self.evidence.has_media
            || self.blocked
            || self.child_titles
            || self.identity_conflicts()
            || self.evidence.conflicts_with(&parent.evidence)
        {
            return false;
        }
        let parent_identity = owner
            .map(|owner| &owner.identity)
            .or(parent.local_identity.as_ref());
        if let Some(child) = self.local_identity.as_ref() {
            let Some(parent) = parent_identity else {
                return false;
            };
            if child.conflicts_with(parent) {
                return false;
            }
            // A sidecar declares a title boundary unless an explicit identity
            // proves it is the same title. Similar names are insufficient.
            return child
                .ids
                .iter()
                .zip(&parent.ids)
                .any(|(a, b)| a.as_ref().zip(b.as_ref()).is_some_and(|(a, b)| a == b));
        }
        if parent_identity
            .as_ref()
            .is_some_and(|identity| self.evidence.conflicts_with(identity))
        {
            return false;
        }
        // A season holds its parent's episodes whatever its files are named.
        if self.season {
            return true;
        }
        let matches_owner = owner.is_some_and(|title| {
            let folder = BoundaryEvidence::title_from_name(
                &self.path.file_name().unwrap_or_default().to_string_lossy(),
            );
            folder.iter().chain(self.evidence.title.iter()).any(|name| {
                std::iter::once(title.name)
                    .chain(title.aliases.iter().map(String::as_str))
                    .any(|alias| crate::title_matching::canonical_lookup_key(alias) == *name)
            })
        });
        if self.matches_folder && !self.matches_parent && !matches_owner {
            return false;
        }
        self.matches_parent || matches_owner || (parent.has_title_nfo && self.evidence.has_media)
    }

    /// `reusable` asks for evidence a later claim may reuse. Folded season and
    /// part frames never yield it, so they are never stamped.
    ///
    /// `settle` lets the frame finish or undo a linked folder conversion cut
    /// short in it. Only a real folder reached from the library root through
    /// real folders settles one; anywhere else a conversion name is skipped.
    ///
    /// `titles` asks for the names of the folder, its parent and its media
    /// files. Only a caller that reads them asks: the release parser is the
    /// costliest step of a walk, and a frame's ids come from the cheap id
    /// scan either way.
    #[allow(clippy::too_many_arguments)]
    async fn open(
        path: PathBuf,
        depth: usize,
        season: bool,
        part: bool,
        episodic: bool,
        reusable: bool,
        titles: bool,
        settle: bool,
        cancel: &tokio_util::sync::CancellationToken,
    ) -> AppResult<Self> {
        #[cfg(test)]
        let titles = titles || BOUNDARY_ALL_TITLES.with(std::cell::Cell::get);
        let folded = season || part;
        let on_share = Disk::process().is_on_network_share(&path);
        // A share gives no change time to stamp, so its evidence is never
        // reused and a later claim inspects the folder again.
        let reusable = reusable && !folded && !on_share;
        // The directory is stamped before it is listed, so any entry change
        // during or after the listing invalidates the evidence.
        #[cfg(unix)]
        let directory_stamp = if reusable {
            lstat_boundary_stamp(&path, &path, false)
                .await
                .ok()
                .flatten()
                .filter(|stamp| stamp.directory)
        } else {
            None
        };
        #[cfg(not(unix))]
        let directory_stamp: Option<BoundaryStamp> = {
            let _ = reusable;
            None
        };
        let mut leaf = !folded;
        note_boundary_probe(&path, BoundaryProbe::ReadDir);
        let mut listing = BoundaryListing::open(&path, on_share)
            .await
            .map_err(|error| UnreadBoundary::of(&path, error).into_error())?;
        let sidecar_names = boundary_sidecar_names(episodic);
        let mut listed = [ListedSidecar::Absent; 2];
        let listed = &mut listed[..sidecar_names.len()];
        let mut children = Vec::new();
        let mut listing_error = None;
        let mut listing_complete = false;
        let mut evidence = BoundaryEvidence::default();

        let folder_name = titles
            .then(|| {
                BoundaryEvidence::title_from_name(
                    &path.file_name().unwrap_or_default().to_string_lossy(),
                )
            })
            .flatten();
        let parent_name = path
            .parent()
            .and_then(Path::file_name)
            .filter(|_| titles)
            .and_then(|name| BoundaryEvidence::title_from_name(&name.to_string_lossy()));
        let mut matches_folder = false;
        let mut matches_parent = false;
        let mut inspection_error = None;
        let mut has_links = false;
        let mut leftovers = Vec::new();
        // Whether this folder's listings show links as plain files, asked
        // when a listed file first needs it.
        let mut links_hidden: Option<bool> = None;
        // Inspect immediate entries from one listing. Only directories, links
        // and untyped entries are kept for child traversal, so the extras pass
        // replays them instead of listing the directory again.
        loop {
            if cancel.is_cancelled() {
                break;
            }
            let entry = match listing.next_entry().await {
                Ok(Some(entry)) => entry,
                Ok(None) => {
                    listing_complete = true;
                    break;
                }
                Err(error) => {
                    let error = error.to_string();
                    inspection_error.get_or_insert_with(|| UnreadBoundary::local(error.clone()));
                    listing_error = Some(error);
                    break;
                }
            };
            let kind = match entry.kind().await {
                Ok(kind) => kind,
                Err(error) => {
                    inspection_error
                        .get_or_insert_with(|| UnreadBoundary::local(error.to_string()));
                    note_listed_sidecar(listed, sidecar_names, &entry.file_name(), None);
                    children.push(entry.untyped());
                    continue;
                }
            };
            let child = entry.path();
            // A listing that shows links as plain files is corrected for an
            // entry whose name does not say it is a file: one read without
            // following, where the folder's listings hide links.
            // A share's own listing names its links.
            let kind = if !on_share
                && kind.is_file()
                && !link_name_is_a_file(&child)
                && *links_hidden.get_or_insert(
                    crate::disk::Disk::process()
                        .listings_hide_links_at(&path)
                        .await,
                ) {
                note_boundary_probe(&path, BoundaryProbe::Lstat);
                crate::disk::Disk::process()
                    .uncached(&child)
                    .await
                    .kind()
                    .map_or(kind, ChildKind::from)
            } else {
                kind
            };
            note_listed_sidecar(listed, sidecar_names, &entry.file_name(), Some(kind));
            if kind.is_dir() {
                crate::import::archive_extraction::note_pass_workspace_parent(&path, &child);
            }
            let media_name = is_allowed_video_path(&child)
                && !should_skip_library_top_level_entry(&child, false)
                && !child
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(is_ignored_media_extra_file_name);
            if (kind.is_symlink() || kind.is_dir())
                && linked_adoption::is_leftover_name(&entry.file_name())
            {
                if let Some(base) =
                    linked_adoption::leftover_base_name(&entry.file_name()).filter(|_| settle)
                    && !leftovers.contains(&base)
                {
                    leftovers.push(base);
                }
                continue;
            }
            if kind.is_symlink() {
                // A link named as media is media evidence, and a link named
                // as a subtitle, artwork or sidecar is none; neither is
                // followed. Only a link whose name says nothing is followed
                // once, to tell a linked folder from a linked file; a hidden
                // one is skipped as the walk skips a hidden folder.
                if !media_name {
                    if link_name_is_a_file(&child)
                        || child
                            .file_name()
                            .and_then(|name| name.to_str())
                            .is_some_and(is_ignored_library_dir_name)
                    {
                        continue;
                    }
                    // What a followed link leads to can change without this
                    // folder changing, so its evidence is never reused.
                    has_links = true;
                    if linked_child_is_folder(&path, &child).await {
                        children.push(BoundaryChild::Typed(child, kind));
                        leaf = false;
                    }
                    continue;
                }
            } else if kind.is_dir() {
                children.push(BoundaryChild::Typed(child.clone(), kind));
                leaf = false;
            }
            if (kind.is_file() || kind.is_symlink()) && media_name {
                let stem = child.file_stem().unwrap_or_default().to_string_lossy();
                let mut file = BoundaryEvidence::ids_from_name(&stem);
                if titles {
                    file.title = BoundaryEvidence::title_from_name(&stem);
                }
                file.has_media = true;
                matches_folder |= file
                    .title
                    .as_ref()
                    .zip(folder_name.as_ref())
                    .is_some_and(|(a, b)| a == b);
                matches_parent |= file
                    .title
                    .as_ref()
                    .zip(parent_name.as_ref())
                    .is_some_and(|(a, b)| a == b);
                evidence.merge(file);
            }
        }
        drop(listing);
        if !leftovers.is_empty() && !cancel.is_cancelled() {
            // A linked folder conversion cut short here is settled by the
            // names Scryer built for it, and the folder it leaves is walked.
            let settled = linked_adoption::settle_interrupted(&path, leftovers).await;
            for base in settled {
                let folder = path.join(&base);
                children.retain(
                    |child| !matches!(child, BoundaryChild::Typed(listed, _) if *listed == folder),
                );
                note_boundary_probe(&path, BoundaryProbe::Lstat);
                let Some(kind) = crate::disk::Disk::process()
                    .uncached(&folder)
                    .await
                    .kind()
                    .map(ChildKind::from)
                else {
                    continue;
                };
                if kind.is_dir()
                    || (kind.is_symlink() && linked_child_is_folder(&path, &folder).await)
                {
                    children.push(BoundaryChild::Typed(folder, kind));
                    leaf = false;
                }
            }
            has_links = true;
        }
        if !listing_complete {
            for slot in listed.iter_mut() {
                if *slot == ListedSidecar::Absent {
                    *slot = ListedSidecar::Unresolved;
                }
            }
        }
        // A linked folder, a followed link or a settled conversion can change
        // what the walk reads without changing this folder, so evidence read
        // with one is never reused. A linked file is read by its name alone.
        let wants_stamps = directory_stamp.is_some()
            && leaf
            && !has_links
            && inspection_error.is_none()
            && !cancel.is_cancelled();
        let mut read_stamps: [Option<SidecarStamp>; 2] = [None, None];
        // A sidecar read by path is stamped before it is read, so a change
        // after the read still invalidates the evidence.
        #[cfg(unix)]
        if wants_stamps {
            for (index, name) in sidecar_names.iter().enumerate() {
                if listed[index] == ListedSidecar::Unresolved {
                    read_stamps[index] =
                        Some(lstat_boundary_stamp(&path, &path.join(name), true).await);
                }
            }
        }
        // Disc and bonus folders fold only media presence into their title,
        // so their sidecars are not read as title identity.
        let local_identity = if part {
            None
        } else {
            match listed_boundary_sidecar_evidence(&path, episodic, listed, &mut read_stamps).await
            {
                Ok(identity) => identity,
                Err(error) => {
                    inspection_error.get_or_insert_with(|| UnreadBoundary::of(&path, error));
                    None
                }
            }
        };
        let has_title_nfo = local_identity.is_some();
        let skip_extras = depth > 0 && (evidence.has_media || has_title_nfo || folded);
        let stamps = match directory_stamp {
            Some(directory)
                if wants_stamps && inspection_error.is_none() && !cancel.is_cancelled() =>
            {
                listed_boundary_stamps(&path, episodic, directory, listed, &mut read_stamps).await
            }
            _ => None,
        };
        let reusable_evidence = stamps.map(|stamps| DiscoveredBoundaryEvidence {
            path: path.clone(),
            episodic,
            stamps,
            media: evidence.clone(),
            local: local_identity.clone(),
        });
        Ok(Self {
            reusable_evidence,
            path,
            entries: BoundaryEntries {
                children,
                next: 0,
                error_pending: listing_error.is_some(),
                error: listing_error,
            },
            depth,
            season,
            part,
            evidence,
            has_title_nfo,
            local_identity,
            matches_folder,
            matches_parent,
            child_titles: false,
            blocked: inspection_error.is_some(),
            inspection_error,
            rejection_emitted: false,
            skip_extras,
            deferred_extras: false,
            extras_pass: false,
            linked_self: false,
            through_link: false,
            links: Vec::new(),
            resolved: None,
        })
    }
}

/// Whether a link's name says it is a file: a video, subtitle, artwork or
/// title sidecar. Such a link is never followed to learn whether it is a
/// folder, here or in a library scan's walk.
pub(crate) fn link_name_is_a_file(path: &Path) -> bool {
    scryer_domain::is_video_file(path)
        || scryer_domain::is_subtitle_file(path)
        || scryer_domain::is_image_file(path)
        || path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("nfo"))
        || path
            .file_name()
            .is_some_and(|name| name.eq_ignore_ascii_case(".plexmatch"))
}

/// Whether the link `child` listed in `folder` leads to a folder: one read
/// through the link. A link whose target cannot be read is kept as a folder
/// so the walk reports it rather than passing over it.
async fn linked_child_is_folder(folder: &Path, child: &Path) -> bool {
    note_boundary_probe(folder, BoundaryProbe::Follow);
    let reading = crate::disk::Disk::process().follow(child).await;
    match reading.kind() {
        Some(kind) => kind == crate::disk::EntryKind::Directory,
        None => reading.exists().is_none(),
    }
}

/// Discover existing title boundaries independently of future naming settings.
/// Only immediate-directory summaries are retained along the active DFS path.
pub(crate) fn stream_title_folder_boundaries(
    root: PathBuf,
    policy: TitleFolderBoundaryPolicy,
    batch_size: usize,
    cancel: tokio_util::sync::CancellationToken,
) -> tokio::sync::mpsc::Receiver<AppResult<Vec<TitleFolderBoundary>>> {
    let (sender, receiver) = tokio::sync::mpsc::channel(LIBRARY_SCAN_DISCOVERY_WORK_QUEUE_CAPACITY);
    tokio::spawn(async move {
        let result =
            discover_title_folder_boundaries(root, policy, batch_size, &cancel, &sender).await;
        if let Err(error) = result {
            tokio::select! { _ = cancel.cancelled() => {}, _ = sender.send(Err(error)) => {} }
        }
    });
    receiver
}

async fn discover_title_folder_boundaries(
    root: PathBuf,
    policy: TitleFolderBoundaryPolicy,
    batch_size: usize,
    cancel: &tokio_util::sync::CancellationToken,
    sender: &tokio::sync::mpsc::Sender<AppResult<Vec<TitleFolderBoundary>>>,
) -> AppResult<()> {
    if batch_size == 0 {
        return Err(AppError::validation_refused(
            crate::LibraryReason::BatchSizeOutOfRange,
            "batch size must be positive",
        ));
    }
    let resolved_root = Disk::process().canonicalize(&root).await.map_err(|error| {
        disk_error_or(&root, error, |error| {
            AppError::Repository(error.words().to_string())
        })
    })?;
    let episodic = crate::facet_definition(&policy.facet).has_episodes;
    let ownership_index = FolderOwnershipIndex::new(&policy);
    let mut root_frame =
        BoundaryFrame::open(root, 0, false, false, episodic, false, false, true, cancel).await?;
    root_frame.resolved = Some(resolved_root.clone());
    let mut stack = vec![root_frame];
    // The library roots as resolved, read when the walk first meets a link.
    let mut resolved_roots: Option<Vec<PathBuf>> = None;
    // The folders the walk reached through links so far, as resolved: a
    // linked folder that leads into one of them, or holds one, is not walked
    // a second time.
    let mut walked_links: Vec<PathBuf> = Vec::new();
    let mut batch = Vec::with_capacity(batch_size.min(256));
    let mut first_io_error = None;
    while let Some(frame) = stack.last_mut() {
        if cancel.is_cancelled() || sender.is_closed() {
            return Ok(());
        }
        if let Some(error) = frame.inspection_error.take() {
            first_io_error.get_or_insert_with(|| error.error_at(&frame.path));
            frame.rejection_emitted = true;
            batch.push(TitleFolderBoundary {
                evidence: None,
                path: frame.path.clone(),
                rejection: Some(format!("cannot inspect title boundary: {error}")),
                rejection_code: None,
                linked: Vec::new(),
            });
            if batch.len() >= batch_size {
                tokio::select! { _ = cancel.cancelled() => return Ok(()), result = sender.send(Ok(std::mem::take(&mut batch))) => if result.is_err() { return Ok(()); } }
            }
        }
        let entry = match frame.entries.next_entry().await {
            Ok(entry) => entry,
            Err(error) => {
                frame.blocked = true;
                first_io_error.get_or_insert_with(|| {
                    AppError::Repository(format!("{}: {error}", frame.path.display()))
                });
                if !frame.rejection_emitted {
                    frame.rejection_emitted = true;
                    batch.push(TitleFolderBoundary {
                        evidence: None,
                        path: frame.path.clone(),
                        rejection: Some(format!("cannot inspect title boundary: {error}")),
                        rejection_code: None,
                        linked: Vec::new(),
                    });
                }
                None
            }
        };
        if let Some((path, kind)) = entry {
            let depth = frame.depth + 1;
            let kind = match kind {
                Ok(kind) => kind,
                Err(error) => {
                    frame.blocked = true;
                    first_io_error.get_or_insert_with(|| {
                        AppError::Repository(format!("{}: {error}", path.display()))
                    });
                    batch.push(TitleFolderBoundary {
                        evidence: None,
                        path,
                        rejection: Some(format!("cannot inspect title boundary: {error}")),
                        rejection_code: None,
                        linked: Vec::new(),
                    });
                    // Flush errors through the same bounded channel below.
                    if !batch.is_empty() {
                        tokio::select! { _ = cancel.cancelled() => return Ok(()), result = sender.send(Ok(std::mem::take(&mut batch))) => if result.is_err() { return Ok(()); } }
                    }
                    continue;
                }
            };
            if !kind.is_dir() && !kind.is_symlink() {
                continue;
            }
            if should_skip_library_top_level_entry(&path, true) {
                continue;
            }
            let ownership = ownership_index.classify(&path);
            if ownership.other_root {
                frame.child_titles = true;
                continue;
            }
            let FolderOwnership {
                owned,
                contains_owner,
                ..
            } = ownership;
            let extra = path.file_name().and_then(|n| n.to_str()).is_some_and(|n| {
                LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES.contains(&n.to_ascii_lowercase().as_str())
            });
            if frame.extras_pass && (!extra || owned || contains_owner) {
                continue;
            }
            if frame.depth > 0 && extra && !owned && !contains_owner {
                if frame.skip_extras {
                    continue;
                }
                // Inspect ordinary children first: only actual season media,
                // not a season-looking organizing name, establishes extras.
                if !frame.extras_pass {
                    frame.deferred_extras = true;
                    continue;
                }
            }
            // A conventional season is evidence inside its parent title, not
            // another title level. Inspect it even at the discovery limit.
            let season = episodic
                && frame.depth > 0
                && frame.depth <= MAX_UNOWNED_TITLE_DEPTH
                && !frame.season
                && !frame.part
                && conventional_season(&path)
                && !contains_owner;
            // Disc and bonus folders hold part of the parent title's media.
            // Root-level buckets with these names stay organizing folders.
            let part = frame.depth > 0
                && (frame.depth <= MAX_UNOWNED_TITLE_DEPTH || frame.season || frame.part)
                && !season
                && title_part_folder(&path)
                && !contains_owner;
            // A recorded title may own a linked folder. It is emitted, never
            // walked, and must still resolve inside this library root. A
            // linked folder no title owns is walked through its link; it is
            // converted into a real folder once a title is matched to it.
            let parent_reached_by_link = frame.linked_self || frame.through_link;
            let parent_resolved = frame.resolved.clone();
            // A recorded title's folder that is itself a link leading out of
            // the root, as one whose conversion failed after the title
            // recorded it: its owner's pass converts it.
            let mut owned_link = None;
            let mut rejection =
                if depth > MAX_UNOWNED_TITLE_DEPTH && !owned && !contains_owner && !season && !part
                {
                    Some("automatic title discovery depth limit reached".to_owned())
                } else if !owned || (!kind.is_symlink() && !parent_reached_by_link) {
                    // An owned folder reached from the root through directories
                    // resolves strictly inside the root without a probe. Unowned
                    // candidates reached through a link are refused when they
                    // are emitted.
                    None
                } else {
                    note_boundary_probe(&path, BoundaryProbe::Canonicalize);
                    match Disk::process().canonicalize(&path).await {
                        Ok(resolved)
                            if resolved != resolved_root
                                && resolved.starts_with(&resolved_root) =>
                        {
                            None
                        }
                        Ok(resolved) if kind.is_symlink() && !parent_reached_by_link => {
                            owned_link = Some(resolved);
                            None
                        }
                        Ok(_) => Some("folder resolves outside its library root".to_owned()),
                        Err(error) => {
                            let words = error.words().to_string();
                            first_io_error.get_or_insert_with(|| {
                                disk_error_or(&path, error, |error| {
                                    AppError::Repository(format!(
                                        "{}: {}",
                                        path.display(),
                                        error.words()
                                    ))
                                })
                            });
                            Some(format!("cannot inspect title boundary: {words}"))
                        }
                    }
                };
            let mut rejection_code = None;
            // A linked folder no title owns is resolved once before it is
            // walked. One that leads into a library root, holds one, or leads
            // back to a folder the walk is inside is refused, not walked; one
            // whose target cannot be read is refused without failing the walk.
            let mut child_resolved = parent_resolved
                .as_ref()
                .and_then(|parent| path.file_name().map(|name| parent.join(name)));
            if rejection.is_none() && !owned && kind.is_symlink() {
                child_resolved = None;
                note_boundary_probe(&path, BoundaryProbe::Canonicalize);
                match Disk::process().canonicalize(&path).await {
                    Err(error) => {
                        rejection_code = Some(LinkedFolderReason::TargetUnavailable);
                        rejection = Some(format!(
                            "the folder this link points at cannot be read: {}",
                            error.words()
                        ));
                    }
                    Ok(resolved) => {
                        let roots = match &resolved_roots {
                            Some(roots) => roots,
                            None => resolved_roots.insert({
                                let mut roots =
                                    linked_adoption::resolve_roots(policy.other_roots.clone())
                                        .await;
                                roots.push(resolved_root.clone());
                                roots
                            }),
                        };
                        if linked_adoption::overlaps_a_root(&resolved, roots) {
                            rejection_code = Some(LinkedFolderReason::TargetInLibrary);
                            rejection = Some(
                                "linked folder points at a library root or a folder inside one"
                                    .to_owned(),
                            );
                        } else if stack.iter().any(|walked| {
                            walked
                                .resolved
                                .as_ref()
                                .is_some_and(|walked| walked.starts_with(&resolved))
                        }) {
                            rejection_code = Some(LinkedFolderReason::TargetInTitleFolder);
                            rejection = Some(
                                "linked folder points back at a folder that holds it".to_owned(),
                            );
                        } else if walked_links.iter().any(|walked| {
                            (walked.starts_with(&resolved) || resolved.starts_with(walked))
                                && !stack
                                    .iter()
                                    .any(|frame| frame.resolved.as_ref() == Some(walked))
                        }) {
                            rejection_code = Some(LinkedFolderReason::TargetInTitleFolder);
                            rejection = Some(
                                "linked folder points at a folder another linked folder here already leads to"
                                    .to_owned(),
                            );
                        } else {
                            walked_links.push(resolved.clone());
                            child_resolved = Some(resolved);
                        }
                    }
                }
            }
            if let Some(rejection) = rejection {
                stack
                    .last_mut()
                    .expect("the walked folder is on the stack")
                    .blocked = true;
                batch.push(TitleFolderBoundary {
                    evidence: None,
                    path,
                    rejection: Some(rejection),
                    rejection_code,
                    linked: Vec::new(),
                });
            } else if owned {
                stack
                    .last_mut()
                    .expect("the walked folder is on the stack")
                    .child_titles = true;
                let linked = owned_link
                    .map(|resolved| {
                        vec![LinkedFolder {
                            path: path.clone(),
                            resolved: Some(resolved),
                        }]
                    })
                    .unwrap_or_default();
                batch.push(TitleFolderBoundary {
                    evidence: None,
                    path,
                    rejection: contains_owner
                        .then(|| "folder contains another recorded title boundary".into()),
                    rejection_code: None,
                    linked,
                });
            } else {
                // Season and part file names are folded into their parent and
                // never compared; every other frame may become a candidate
                // whose names decide it.
                let titles = !season && !part;
                // Only a real folder reached through real folders settles a
                // conversion cut short in it.
                let settle = !kind.is_symlink() && !parent_reached_by_link;
                match BoundaryFrame::open(
                    path.clone(),
                    depth,
                    season,
                    part,
                    episodic,
                    true,
                    titles,
                    settle,
                    cancel,
                )
                .await
                {
                    Ok(mut child) => {
                        // A missing recorded descendant still owns its path;
                        // do not let discovery claim the ancestor around it.
                        child.child_titles |= contains_owner;
                        child.through_link = parent_reached_by_link;
                        child.linked_self = kind.is_symlink();
                        if child.linked_self {
                            child.links.push(LinkedFolder {
                                path,
                                resolved: child_resolved.clone(),
                            });
                        }
                        child.resolved = child_resolved;
                        stack.push(child);
                    }
                    Err(error) if kind.is_symlink() => {
                        stack
                            .last_mut()
                            .expect("the walked folder is on the stack")
                            .blocked = true;
                        batch.push(TitleFolderBoundary {
                            evidence: None,
                            path,
                            rejection: Some(format!(
                                "the folder this link points at cannot be read: {error}"
                            )),
                            rejection_code: Some(LinkedFolderReason::TargetUnavailable),
                            linked: Vec::new(),
                        });
                    }
                    Err(error) => {
                        stack.last_mut().unwrap().blocked = true;
                        first_io_error.get_or_insert_with(|| boundary_error_at(&path, &error));
                        batch.push(TitleFolderBoundary {
                            evidence: None,
                            path,
                            rejection: Some(format!("cannot inspect title boundary: {error}")),
                            rejection_code: None,
                            linked: Vec::new(),
                        });
                    }
                }
            }
        } else {
            if frame.deferred_extras && !frame.extras_pass && !frame.skip_extras {
                frame.extras_pass = true;
                frame.entries.rewind();
                continue;
            }
            let frame = stack.pop().unwrap();
            let Some(parent) = stack.last_mut() else {
                break;
            };
            let folds_links = !(parent.linked_self || parent.through_link);
            if frame.part {
                // Part file names such as `00001` or `NCOP1` are not title
                // identities; fold presence of media only.
                if folds_links {
                    parent.links.extend(frame.links);
                }
                parent.skip_extras |= parent.depth > 0 && frame.evidence.has_media;
                parent.evidence.has_media |= frame.evidence.has_media;
                parent.child_titles |= frame.child_titles;
                parent.blocked |= frame.blocked;
            } else if episodic && parent.depth > 0 && frame.is_episode_container_of(parent, None) {
                if folds_links {
                    parent.links.extend(frame.links);
                }
                parent.skip_extras |= parent.depth > 0 && frame.evidence.has_media;
                parent.evidence.merge(frame.evidence);
                parent.child_titles |= frame.child_titles;
                parent.blocked |= frame.blocked;
            } else {
                let is_candidate = frame.evidence.has_media || frame.has_title_nfo;
                parent.child_titles |= is_candidate || frame.child_titles || frame.blocked;
                if is_candidate && !frame.rejection_emitted {
                    let rejection = if frame.blocked || frame.child_titles {
                        Some("folder contains another title boundary or an unreadable branch; select individual title folders".into())
                    } else if frame.through_link {
                        // Only a linked folder itself is converted into a
                        // real folder; one found inside it is not a title
                        // folder of this library.
                        Some(
                            "folder is inside a linked folder; link the title folder itself".into(),
                        )
                    } else if frame.identity_conflicts() {
                        Some("media identity conflicts with the proposed title folder".into())
                    } else if !episodic && frame.evidence.names_differ {
                        // A flat folder of differently named films is a bucket,
                        // not one movie; claiming it would make the other films
                        // this title's media.
                        Some("folder holds media naming different works; select individual title folders".into())
                    } else {
                        None
                    };
                    batch.push(TitleFolderBoundary {
                        evidence: if rejection.is_none() {
                            frame.reusable_evidence
                        } else {
                            None
                        },
                        path: frame.path,
                        rejection,
                        rejection_code: None,
                        linked: frame.links,
                    });
                }
            }
        }
        if batch.len() >= batch_size {
            tokio::select! { _ = cancel.cancelled() => return Ok(()), result = sender.send(Ok(std::mem::take(&mut batch))) => if result.is_err() { return Ok(()); } }
        }
    }
    if !batch.is_empty() {
        tokio::select! { _ = cancel.cancelled() => return Ok(()), result = sender.send(Ok(batch)) => if result.is_err() { return Ok(()); } }
    }
    match first_io_error {
        Some(error) => Err(error),
        None => Ok(()),
    }
}

struct TitleBoundaryContent {
    has_media: bool,
    has_child_titles: bool,
    /// The folder's own listing held no entries at all.
    listed_nothing: bool,
}

enum EpisodeFolderBoundaryPolicy<'a> {
    Configured(&'a [regex::Regex]),
}

impl EpisodeFolderBoundaryPolicy<'_> {
    fn is_empty(&self) -> bool {
        matches!(self, Self::Configured(patterns) if patterns.is_empty())
    }

    fn matches(&self, name: &str) -> bool {
        let conventional = || {
            crate::library::workflow::scan_title_files::recognize_season_folder_name(name).is_some()
        };
        match self {
            // Scan claims accept conventional season names, so every guard on
            // an existing episodic title accepts them too. Movies carry no
            // episode patterns and recognise no season folders.
            Self::Configured(patterns) => {
                !patterns.is_empty()
                    && (patterns.iter().any(|pattern| pattern.is_match(name)) || conventional())
            }
        }
    }
}

async fn directory_has_direct_media(path: &Path) -> AppResult<bool> {
    Ok(count_series_loose_root_files(path).await? > 0)
}

async fn directory_has_episode_layout(
    path: &Path,
    episode_folders: &EpisodeFolderBoundaryPolicy<'_>,
) -> AppResult<bool> {
    if episode_folders.is_empty() {
        return Ok(false);
    }
    let EpisodeFolderBoundaryPolicy::Configured(patterns) = episode_folders;
    let patterns = patterns.to_vec();
    // Each season folder is checked as the listing reaches it, so the walk
    // stops at the first one holding media. Its open is bounded as the
    // outer open is: the visit runs on a blocking thread, which waits on it.
    let runtime = tokio::runtime::Handle::current();
    let disk = Disk::process();
    let found = disk.visit(path, Ok(false), move |found, entry| {
        let policy = EpisodeFolderBoundaryPolicy::Configured(&patterns);
        *found = entry.and_then(|entry| {
            Ok(entry.kind()? == EntryKind::Directory
                && policy.matches(&entry.name().to_string_lossy())
                && runtime.block_on(loose_root_files(entry.path()))? > 0)
        });
        match found {
            Ok(false) => ControlFlow::Continue(()),
            _ => ControlFlow::Break(()),
        }
    });
    found.await.flatten().map_err(|error| {
        disk_error_or(path, error, |error| AppError::Repository(error.to_string()))
    })
}

/// The entries of `dir` with their kinds, in listing order, up to the first
/// entry whose listing or kind could not be read. That failure comes back
/// beside them, for the caller to raise once the entries before it are done.
async fn listed_kinds(dir: &Path) -> AppResult<(Vec<(PathBuf, EntryKind)>, AppResult<()>)> {
    let disk = Disk::process();
    let visited = disk.visit(dir, (Vec::new(), Ok(())), |(kinds, end), entry| {
        match entry.and_then(|entry| Ok((entry.kind()?, entry))) {
            Ok((kind, entry)) => kinds.push((entry.into_path(), kind)),
            Err(error) => {
                *end = Err(AppError::Repository(error.to_string()));
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    });
    visited
        .await
        .map_err(|error| disk_error_or(dir, error, |error| AppError::Repository(error.to_string())))
}

const MAX_TITLE_PART_NESTING: usize = 4;

async fn inspect_title_boundary_content(
    path: &Path,
    episode_folders: &EpisodeFolderBoundaryPolicy<'_>,
) -> AppResult<TitleBoundaryContent> {
    inspect_title_boundary_children(path, episode_folders, 0).await
}

/// `part_nesting` is zero for the title folder itself and counts recognised
/// disc or bonus folders below it, which fold their media into the title.
async fn inspect_title_boundary_children(
    path: &Path,
    episode_folders: &EpisodeFolderBoundaryPolicy<'_>,
    part_nesting: usize,
) -> AppResult<TitleBoundaryContent> {
    let has_media = directory_has_direct_media(path).await?;
    let (entries, end) = listed_kinds(path).await?;
    let mut content = TitleBoundaryContent {
        has_media,
        has_child_titles: false,
        listed_nothing: entries.is_empty() && end.is_ok(),
    };
    for (child, kind) in entries {
        if kind != EntryKind::Directory
            || should_skip_library_top_level_entry(&child, true)
            || child
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| {
                    LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES.contains(&name.to_ascii_lowercase().as_str())
                })
        {
            continue;
        }
        if part_nesting < MAX_TITLE_PART_NESTING && title_part_folder(&child) {
            let part = Box::pin(inspect_title_boundary_children(
                &child,
                episode_folders,
                part_nesting + 1,
            ))
            .await?;
            content.has_media |= part.has_media;
            content.has_child_titles |= part.has_child_titles;
            continue;
        }
        if directory_has_direct_media(&child).await? {
            let season = part_nesting == 0
                && child
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| episode_folders.matches(name));
            if season {
                content.has_media = true;
            } else {
                content.has_child_titles = true;
            }
        } else if directory_has_episode_layout(&child, episode_folders).await? {
            content.has_child_titles = true;
        }
    }
    end.map(|()| content)
}

pub(crate) async fn ensure_existing_title_boundary(
    path: &Path,
    episode_folders: &[regex::Regex],
) -> AppResult<()> {
    ensure_title_boundary_holding_media_unless(path, episode_folders, false)
        .await
        .map(|_| ())
}

/// Refuse a selected folder that is not one title's folder holding its media.
///
/// With `empty_allowed`, a folder whose listing holds no entries at all is
/// accepted too; one holding anything other than its title's media is not.
/// The answer is whether the folder holds media.
pub(crate) async fn ensure_title_boundary_holding_media_unless(
    path: &Path,
    episode_folders: &[regex::Regex],
    empty_allowed: bool,
) -> AppResult<bool> {
    let content = inspect_title_boundary_content(
        path,
        &EpisodeFolderBoundaryPolicy::Configured(episode_folders),
    )
    .await?;
    if content.has_child_titles || !(content.has_media || (empty_allowed && content.listed_nothing))
    {
        return Err(existing_title_boundary_refusal());
    }
    Ok(content.has_media)
}

pub(crate) fn existing_title_boundary_refusal() -> AppError {
    AppError::validation_refused(
        crate::LibraryReason::SelectedFolderOrganizingFolderMixedTitleLayout,
        "selected folder is an organizing folder or mixed title layout; select the title folder containing its media",
    )
}

/// An import may reserve a destination that already holds stray files or
/// empty subfolders, but never one that holds other titles' folders.
pub(crate) async fn ensure_folder_holds_no_child_titles(
    path: &Path,
    episode_folders: &[regex::Regex],
) -> AppResult<()> {
    let content = inspect_title_boundary_content(
        path,
        &EpisodeFolderBoundaryPolicy::Configured(episode_folders),
    )
    .await?;
    if content.has_child_titles {
        return Err(AppError::validation_refused(
            crate::LibraryReason::FolderNotTitleBoundary,
            "destination folder already contains other title folders; it is an organizing folder, not a title folder",
        ));
    }
    Ok(())
}

pub(crate) async fn ensure_scanned_folder_holds_no_child_titles(
    path: &Path,
    title: &Title,
) -> AppResult<()> {
    verify_scan_boundary(
        path,
        &title.facet,
        ScanBoundaryOwner {
            name: &title.name,
            aliases: &title.aliases,
            identity: BoundaryEvidence::from_external_ids(&title.external_ids),
        },
    )
    .await
}

pub(crate) async fn verify_new_scan_title_boundary(
    path: &Path,
    title: &scryer_domain::NewTitle,
) -> AppResult<()> {
    verify_new_scan_title_boundary_with_evidence(path, title, None).await
}

pub(crate) async fn verify_new_scan_title_boundary_with_evidence(
    path: &Path,
    title: &scryer_domain::NewTitle,
    evidence: Option<&DiscoveredBoundaryEvidence>,
) -> AppResult<()> {
    if let Some(evidence) = evidence
        && evidence
            .verify(path, &title.facet, &title.external_ids)
            .await?
    {
        return Ok(());
    }
    verify_scan_boundary(
        path,
        &title.facet,
        ScanBoundaryOwner {
            name: &title.name,
            aliases: &[],
            identity: BoundaryEvidence::from_external_ids(&title.external_ids),
        },
    )
    .await
}

async fn verify_scan_boundary(
    path: &Path,
    facet: &MediaFacet,
    owner: ScanBoundaryOwner<'_>,
) -> AppResult<()> {
    // Reports on drop so refusals and errors are timed too.
    struct VerifyTiming<'a> {
        path: &'a Path,
        started: std::time::Instant,
        frames_opened: u64,
        entries_seen: u64,
    }
    impl Drop for VerifyTiming<'_> {
        fn drop(&mut self) {
            tracing::debug!(
                path = %self.path.display(),
                frames_opened = self.frames_opened,
                entries_seen = self.entries_seen,
                elapsed_ms = self.started.elapsed().as_secs_f64() * 1000.0,
                "scan boundary verification timing"
            );
        }
    }
    let mut timing = VerifyTiming {
        path,
        started: std::time::Instant::now(),
        frames_opened: 0,
        entries_seen: 0,
    };
    // A folder that is itself a link is verified only while a scan converts
    // it before a title claims it; any other caller refuses it, as it refuses
    // a linked folder inside. One read without following.
    if !linked_adoption::linked_child_accepted(path)
        && Disk::process()
            .uncached(path)
            .await
            .is(crate::disk::EntryKind::Symlink)
    {
        return Err(AppError::validation_refused(
            crate::LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning,
            "linked folder requires explicit ownership resolution before scanning",
        ));
    }
    let episodic = crate::facet_definition(facet).has_episodes;
    let cancel = tokio_util::sync::CancellationToken::new();
    timing.frames_opened += 1;
    let mut stack = vec![
        BoundaryFrame::open(
            path.to_path_buf(),
            0,
            false,
            false,
            episodic,
            false,
            false,
            false,
            &cancel,
        )
        .await?,
    ];
    while let Some(frame) = stack.last_mut() {
        if let Some(error) = frame.inspection_error.take() {
            return Err(error.into_error());
        }
        if frame.evidence.conflicts_with(&owner.identity)
            || frame.identity_conflicts()
            || BoundaryEvidence::ids_from_name(
                &frame.path.file_name().unwrap_or_default().to_string_lossy(),
            )
            .conflicts_with(&owner.identity)
            || frame
                .local_identity
                .as_ref()
                .is_some_and(|identity| identity.conflicts_with(&owner.identity))
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder,
                "media identity conflicts with the proposed title folder",
            ));
        }
        let entry = frame
            .entries
            .next_entry()
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        if let Some((child, kind)) = entry {
            timing.entries_seen += 1;
            let kind = kind.map_err(|error| AppError::Repository(error.to_string()))?;
            if should_skip_library_top_level_entry(&child, true)
                || child
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| {
                        LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES
                            .contains(&name.to_ascii_lowercase().as_str())
                    })
            {
                continue;
            }
            // Only folders and linked folders are listed as children. A
            // linked folder is inspected through its link only when the scan
            // converts it before the title claims it; any other caller
            // refuses it.
            if kind.is_symlink() && !linked_adoption::linked_child_accepted(&child) {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning,
                    "linked folder requires explicit ownership resolution before scanning",
                ));
            }
            if !kind.is_dir() && !kind.is_symlink() {
                continue;
            }
            let depth = frame.depth + 1;
            if depth > MAX_UNOWNED_TITLE_DEPTH {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::AutomaticTitleDiscoveryDepthLimitReached,
                    "automatic title discovery depth limit reached",
                ));
            }
            let season = episodic && !frame.part && conventional_season(&child);
            let part = !season && title_part_folder(&child);
            // Names are compared only for an episodic folder below the title
            // folder. A season's file names reach that comparison only when
            // the season merges into such a folder, never into the title
            // folder itself.
            let titles = episodic && !part && (!season || depth >= 2);
            timing.frames_opened += 1;
            stack.push(
                BoundaryFrame::open(
                    child, depth, season, part, episodic, false, titles, false, &cancel,
                )
                .await?,
            );
        } else {
            let child = stack.pop().unwrap();
            let Some(parent) = stack.last_mut() else {
                break;
            };
            if !(child.evidence.has_media || child.has_title_nfo) {
                continue;
            }
            // Disc and bonus folders hold part of the title's own media;
            // anything else with media below one is another title.
            if child.part {
                parent.evidence.has_media |= child.evidence.has_media;
                continue;
            }
            if parent.part {
                return Err(AppError::validation_refused(crate::LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary, "destination folder contains an independent or unresolved title boundary"
                        ));
            }
            if !episodic || !child.is_episode_container_of(parent, Some(&owner)) {
                return Err(AppError::validation_refused(crate::LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary, "destination folder contains an independent or unresolved title boundary"
                        ));
            }
            parent.evidence.merge(child.evidence);
        }
    }
    Ok(())
}

#[cfg(test)]
fn extract_library_query_evidence(path: &str, library_root: &str) -> LibraryQueryEvidence {
    parse_library_filename(
        &crate::library_filename_parser::LibraryFilenameParseInput::title_only(
            &stored_path_to_path_buf(path),
            Some(stored_path_to_path_buf(library_root).as_path()),
        ),
    )
    .query_evidence
}

#[cfg(test)]
pub(crate) fn extract_library_queries(
    path: &str,
    library_root: &str,
) -> (Vec<String>, Option<u32>) {
    let evidence = extract_library_query_evidence(path, library_root);
    (evidence.queries, evidence.year)
}

pub(crate) fn elapsed_ms_u64(started_at: Instant) -> u64 {
    u64::try_from(started_at.elapsed().as_millis()).unwrap_or(u64::MAX)
}

#[cfg(test)]
pub(crate) async fn list_child_directories(root: &Path) -> AppResult<Vec<PathBuf>> {
    Ok(crate::filesystem_walk::FilesystemWalker::new()
        .list_child_directories(root)?
        .into_iter()
        .filter(|path| !should_skip_library_top_level_entry(path, true))
        .collect())
}

pub(crate) async fn count_series_loose_root_files(root: &Path) -> AppResult<usize> {
    loose_root_files(root).await.map_err(|error| {
        disk_error_or(root, error, |error| AppError::Repository(error.to_string()))
    })
}

async fn loose_root_files(root: &Path) -> Result<usize, DiskError> {
    Disk::process()
        .visit(root, Ok(0), count_loose_root_file)
        .await?
}

/// Count `entry` when it is a loose video file; an entry whose listing or
/// kind could not be read replaces the count with its error and stops.
fn count_loose_root_file(
    count: &mut Result<usize, DiskError>,
    entry: Result<Visited, DiskError>,
) -> ControlFlow<()> {
    let counts = entry.and_then(|entry| {
        let path = entry.path();
        Ok(entry.kind()? == EntryKind::File
            && !should_skip_library_top_level_entry(path, false)
            && !path
                .file_name()
                .and_then(|value| value.to_str())
                .is_some_and(is_ignored_media_extra_file_name)
            && is_allowed_video_path(path))
    });
    let total = std::mem::replace(count, Ok(0));
    *count = total.and_then(|total| Ok(total + usize::from(counts?)));
    match count {
        Ok(_) => ControlFlow::Continue(()),
        Err(_) => ControlFlow::Break(()),
    }
}

#[cfg(test)]
pub(crate) async fn list_movie_top_level_entries(
    root: &Path,
) -> AppResult<Vec<MovieTopLevelEntry>> {
    let mut receiver = stream_movie_top_level_entries_batched(root, 64).await?;
    let mut entries = Vec::new();
    while let Some(batch) = receiver.recv().await {
        entries.extend(batch?);
    }
    entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(entries)
}

#[cfg(test)]
pub(crate) async fn stream_movie_top_level_entries_batched(
    root: &Path,
    batch_size: usize,
) -> AppResult<MovieTopLevelEntryBatchReceiver> {
    let policy = TitleFolderBoundaryPolicy {
        facet: MediaFacet::Movie,
        stored_folders: vec![],
        other_roots: vec![],
    };
    let mut boundaries =
        stream_title_folder_boundaries(root.to_path_buf(), policy, batch_size, Default::default());
    let (sender, receiver) = tokio::sync::mpsc::channel(1);
    tokio::spawn(async move {
        while let Some(batch) = boundaries.recv().await {
            let batch = batch.map(|entries| {
                entries
                    .into_iter()
                    .map(|entry| MovieTopLevelEntry {
                        path: entry.path,
                        is_dir: true,
                    })
                    .collect()
            });
            if sender.send(batch).await.is_err() {
                break;
            }
        }
    });
    Ok(receiver)
}

pub(crate) fn is_ignored_library_dir_name(name: &str) -> bool {
    let trimmed = name.trim();
    let normalized = trimmed.to_ascii_lowercase();
    normalized.starts_with('.')
        || normalized.ends_with(".trickplay")
        || is_mangled_short_dir_name(trimmed)
        || LIBRARY_IGNORED_DIR_NAMES.contains(&normalized.as_str())
}

fn is_mangled_short_dir_name(name: &str) -> bool {
    let Some((stem, suffix)) = name.split_once('~') else {
        return false;
    };
    stem.len() == 6
        && !suffix.is_empty()
        && suffix.len() <= 6
        && stem.chars().all(|ch| ch.is_ascii_alphanumeric())
        && suffix.chars().all(|ch| ch.is_ascii_digit())
}

pub(crate) fn is_ignored_library_file_name(name: &str) -> bool {
    let normalized = name.trim().to_ascii_lowercase();
    normalized == ".ds_store"
        || normalized == "thumbs.db"
        || normalized.starts_with("._")
        || normalized.starts_with(".unmanic")
}

fn normalized_library_name_words(name: &str) -> String {
    name.trim()
        .nfkc()
        .flat_map(char::to_lowercase)
        .map(|ch| if ch.is_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

pub(crate) fn is_trailer_like_library_dir_name(name: &str) -> bool {
    let normalized = normalized_library_name_words(name);

    normalized
        .split_whitespace()
        .any(|token| token == "trailer" || token == "trailers")
}

pub(crate) fn is_ignored_media_subdir_name(name: &str) -> bool {
    let normalized = name.trim().to_ascii_lowercase();
    let normalized_words = normalized_library_name_words(name);
    LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES.contains(&normalized.as_str())
        || LIBRARY_IGNORED_MEDIA_SUBDIR_NAMES.contains(&normalized_words.as_str())
        || is_trailer_like_library_dir_name(name)
}

pub(crate) fn is_ignored_media_extra_file_name(name: &str) -> bool {
    let stem = Path::new(name)
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    LIBRARY_IGNORED_MEDIA_EXTRA_FILE_SUFFIXES
        .iter()
        .any(|suffix| stem.ends_with(&format!("-{suffix}")))
}

pub(crate) fn should_skip_library_top_level_entry(path: &Path, is_dir: bool) -> bool {
    let Some(name) = path
        .file_name()
        .map(|value| value.to_string_lossy().into_owned())
    else {
        return false;
    };

    if is_dir {
        is_ignored_library_dir_name(name.as_str())
    } else {
        is_ignored_library_file_name(name.as_str())
    }
}

pub(crate) fn should_skip_library_subpath(root: &Path, path: &Path, is_dir: bool) -> bool {
    let Some(relative) = path.strip_prefix(root).ok() else {
        return false;
    };

    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let std::path::Component::Normal(name) = component else {
            continue;
        };
        let Some(name) = name.to_str() else {
            continue;
        };
        if ((components.peek().is_some() || is_dir) && is_ignored_library_dir_name(name))
            || is_ignored_library_file_name(name)
        {
            return true;
        }
    }

    false
}

pub(crate) fn should_skip_movie_library_subpath(root: &Path, path: &Path, is_dir: bool) -> bool {
    should_skip_media_library_subpath(root, path, is_dir)
}

pub(crate) fn should_skip_episodic_library_subpath(root: &Path, path: &Path, is_dir: bool) -> bool {
    should_skip_media_library_subpath(root, path, is_dir)
}

fn should_skip_media_library_subpath(root: &Path, path: &Path, is_dir: bool) -> bool {
    if should_skip_library_subpath(root, path, is_dir) {
        return true;
    }

    let Some(relative) = path.strip_prefix(root).ok() else {
        return false;
    };

    let mut components = relative.components().peekable();
    while let Some(component) = components.next() {
        let std::path::Component::Normal(name) = component else {
            continue;
        };
        let Some(name) = name.to_str() else {
            continue;
        };
        if components.peek().is_some() || is_dir {
            if is_ignored_media_subdir_name(name) {
                return true;
            }
        } else if is_ignored_media_extra_file_name(name) {
            return true;
        }
    }

    false
}

/// Movie feature eligibility shared by scanning and ownership resolution.
/// Video samples and the scanner's extras stay in the leftover-file class.
pub(crate) fn is_movie_feature_media_candidate(folder: &Path, path: &Path) -> bool {
    path.strip_prefix(folder).is_ok()
        && is_allowed_video_path(path)
        && !should_skip_movie_library_subpath(folder, path, false)
        && !is_sample_video_candidate(path)
}

pub(crate) fn is_sample_video_candidate(path: &Path) -> bool {
    path.file_stem().map_or_default(|stem| {
        stem.to_string_lossy()
            .to_ascii_lowercase()
            .contains("sample")
    })
}

fn is_allowed_video_path(path: &Path) -> bool {
    is_video_file(path)
}

pub(crate) fn matching_movie_nfo_path(path: &Path) -> Option<String> {
    let is_file = |path: &Path| Disk::process().follow_blocking(path).is(EntryKind::File);
    let same_stem = path.with_extension("nfo");
    if is_file(&same_stem) {
        return Some(path_to_stored_string(&same_stem));
    }

    let parent = path.parent()?;
    let movie_nfo = parent.join("movie.nfo");
    if is_file(&movie_nfo) {
        return Some(path_to_stored_string(&movie_nfo));
    }

    None
}

pub(crate) async fn matching_movie_nfo_path_async(path: &Path) -> Option<String> {
    let same_stem = path.with_extension("nfo");
    if Disk::process().follow(&same_stem).await.is(EntryKind::File) {
        return Some(path_to_stored_string(&same_stem));
    }

    let parent = path.parent()?;
    let movie_nfo = parent.join("movie.nfo");
    if Disk::process().follow(&movie_nfo).await.is(EntryKind::File) {
        return Some(path_to_stored_string(&movie_nfo));
    }

    None
}

pub(crate) fn derive_movie_probe_path(
    root: &Path,
    title: &Title,
    collections: &[Collection],
) -> Option<PathBuf> {
    if let Some(folder_path) = title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(stored_path_to_path_buf)
        .filter(|path| path.starts_with(root))
    {
        return Some(folder_path);
    }

    let mut ordered_paths = collections
        .iter()
        .filter_map(|collection| collection.ordered_path.as_deref())
        .map(stored_path_to_path_buf)
        .filter(|path| path.starts_with(root))
        .collect::<Vec<_>>();
    ordered_paths.sort();
    ordered_paths.dedup();

    let first = ordered_paths.into_iter().next()?;
    if let Some(parent) = first.parent()
        && parent != root
    {
        return Some(parent.to_path_buf());
    }

    Some(first)
}

async fn compute_library_probe_signature(path: &Path) -> AppResult<(String, String)> {
    let path = path.to_path_buf();
    tokio::task::spawn_blocking(move || compute_library_probe_signature_blocking(path))
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?
}

#[derive(Clone, Debug)]
struct PendingLibraryProbe {
    path: String,
    scheme: String,
    value: String,
    now: chrono::DateTime<Utc>,
    stored_probe: Option<LibraryProbeSignature>,
}

pub(crate) enum BackgroundRefreshProbeOutcome<T> {
    Unchanged,
    Changed(T),
}

async fn begin_background_refresh_probe(
    app: &AppUseCase,
    title_id: &str,
    path: &Path,
) -> AppResult<Option<PendingLibraryProbe>> {
    let path_string = path_to_stored_string(path);
    let now = Utc::now();
    let (scheme, value) = compute_library_probe_signature(path).await?;
    let stored_probe = app
        .services
        .library
        .library_probe_signatures
        .get_probe_signature(title_id)
        .await?;
    let unchanged = stored_probe.as_ref().is_some_and(|probe| {
        probe.path == path_string
            && probe.probe_signature_scheme.as_deref() == Some(scheme.as_str())
            && probe.probe_signature_value.as_deref() == Some(value.as_str())
    });

    // An unchanged folder has nothing to record: the stored signature already
    // says so, and nothing reads `last_probed_at` to decide anything, so a
    // refresh of an unchanged library writes no row.
    if unchanged {
        return Ok(None);
    }

    Ok(Some(PendingLibraryProbe {
        path: path_string,
        scheme,
        value,
        now,
        stored_probe,
    }))
}

async fn persist_background_refresh_probe_result(
    app: &AppUseCase,
    title_id: &str,
    probe: PendingLibraryProbe,
    has_delta: bool,
) -> AppResult<()> {
    app.services
        .library
        .library_probe_signatures
        .upsert_probe_signature(&LibraryProbeSignature {
            title_id: title_id.to_string(),
            path: probe.path,
            probe_signature_scheme: Some(probe.scheme),
            probe_signature_value: Some(probe.value),
            last_probed_at: Some(probe.now),
            last_changed_at: has_delta
                .then_some(probe.now)
                .or_else(|| probe.stored_probe.and_then(|stored| stored.last_changed_at)),
        })
        .await
}

pub(crate) async fn run_background_refresh_probe_with_delta<T, Fut>(
    app: &AppUseCase,
    title_id: &str,
    path: &Path,
    scan_and_diff: Fut,
) -> AppResult<BackgroundRefreshProbeOutcome<T>>
where
    Fut: std::future::Future<Output = AppResult<(T, HashSet<String>, HashSet<String>)>>,
{
    let Some(probe) = begin_background_refresh_probe(app, title_id, path).await? else {
        return Ok(BackgroundRefreshProbeOutcome::Unchanged);
    };

    let (payload, discovered_paths, existing_paths) = scan_and_diff.await?;
    let has_delta = discovered_paths != existing_paths;
    persist_background_refresh_probe_result(app, title_id, probe, has_delta).await?;

    if has_delta {
        Ok(BackgroundRefreshProbeOutcome::Changed(payload))
    } else {
        Ok(BackgroundRefreshProbeOutcome::Unchanged)
    }
}

fn compute_library_probe_signature_blocking(path: PathBuf) -> AppResult<(String, String)> {
    let disk = Disk::process();
    let reading = crate::fs_safety::settled_target_blocking(&path)?;
    if reading.exists() != Some(true) {
        return Err(AppError::Repository(format!(
            "failed to inspect {}: {}",
            path.display(),
            reading.absence()
        )));
    }

    if reading.is(EntryKind::Directory) {
        let mut markers = Vec::new();
        // A share's listing carries each file's size and time, the facts a
        // read of the file would give.
        let on_share = disk.is_on_network_share(&path);
        let entries = disk.list_blocking(&path).map_err(|error| {
            disk_error_or(&path, error, |error| {
                AppError::Repository(error.to_string())
            })
        })?;
        for Listed {
            path: child_path,
            reading: listed,
        } in entries
        {
            let followed = match listed.kind() {
                Some(EntryKind::Other) => continue,
                Some(EntryKind::File) if on_share && listed.size().is_some() => listed,
                // A folder that gave no answer must not pass for a changed one.
                Some(EntryKind::Directory) if on_share => {
                    crate::fs_safety::settled_target_blocking(&child_path)?
                }
                Some(_) => disk.follow_blocking(&child_path),
                None => {
                    return Err(AppError::Repository(format!(
                        "failed to inspect filesystem entry {}",
                        child_path.display()
                    )));
                }
            };
            let shown = match listed.kind() {
                Some(EntryKind::Symlink) => followed.kind(),
                kind => kind,
            };
            // A linked folder reads apart from a real one, so a refresh walks
            // a title whose folder holds one and converts it, and walks it
            // again once it is a real folder. The listing already says so.
            let kind = match (shown, listed.kind()) {
                (Some(EntryKind::Directory), Some(EntryKind::Symlink)) => "linkdir",
                (Some(EntryKind::Directory), _) => "dir",
                (Some(EntryKind::File), _) => "file",
                _ => continue,
            };

            if kind != "file" {
                crate::import::archive_extraction::note_pass_workspace_parent(&path, &child_path);
            }
            if should_skip_library_top_level_entry(&child_path, kind != "file") {
                continue;
            }

            let marker = probe_marker(followed);
            let name = child_path
                .file_name()
                .map_or_default(|value| value.to_string_lossy().into_owned());
            markers.push(format!("{name}|{kind}|{marker}"));
        }
        markers.sort();
        let payload = markers.join("\n");
        Ok((
            LIBRARY_PROBE_SIGNATURE_DIRECTORY_SCHEME.to_string(),
            blake3_identity_hex(HashDomain::LibraryProbe, payload),
        ))
    } else {
        Ok((
            LIBRARY_PROBE_SIGNATURE_FILE_SCHEME.to_string(),
            blake3_identity_hex(HashDomain::LibraryProbe, probe_marker(reading)),
        ))
    }
}

/// `modified|len` from a reading that found the path, else `unknown`.
fn probe_marker(reading: PathReading) -> String {
    let (Some(true), Some(len)) = (reading.exists(), reading.size()) else {
        return "unknown".to_string();
    };
    let modified = reading
        .modified()
        .and_then(|value| value.duration_since(UNIX_EPOCH).ok())
        .map(|value| format!("{}:{}", value.as_secs(), value.subsec_nanos()))
        .unwrap_or_else(|| "unknown".to_string());
    format!("{modified}|{len}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// The pairwise ownership answers a boundary walk used to compute for one
    /// folder, written as the walk wrote them, with every identity key counted.
    fn pairwise_ownership(
        policy: &TitleFolderBoundaryPolicy,
        path: &Path,
        key: &dyn Fn(&str) -> Option<String>,
    ) -> FolderOwnership {
        let paths_match = |left: &Path, right: &Path| match (
            key(&path_to_stored_string(left)),
            key(&path_to_stored_string(right)),
        ) {
            (Some(left), Some(right)) => left == right,
            _ => false,
        };
        let contains = |root: &Path, folder: &Path| match (
            key(&path_to_stored_string(root)),
            key(&path_to_stored_string(folder)),
        ) {
            (Some(root), Some(folder)) => root != folder && Path::new(&folder).starts_with(&root),
            _ => false,
        };
        FolderOwnership {
            other_root: policy
                .other_roots
                .iter()
                .any(|other| paths_match(other, path)),
            owned: policy
                .stored_folders
                .iter()
                .any(|stored| paths_match(stored, path)),
            contains_owner: policy
                .stored_folders
                .iter()
                .any(|stored| contains(path, stored)),
        }
    }

    fn ownership_seeds() -> (TitleFolderBoundaryPolicy, Vec<PathBuf>) {
        let decomposed = "Cafe\u{301} Synthetic";
        let composed = "Caf\u{e9} Synthetic";
        let stored = [
            "/media/Show Alpha",
            "/media/Show Alpha/",
            "/media/./Show Beta",
            "/media/Nested/Outer",
            "/media/Nested/Outer/Inner",
            "/media/Case/Mixed Name",
            "/media/Deep/a/b/c/d",
            "relative/owned",
        ]
        .into_iter()
        .map(PathBuf::from)
        .chain([PathBuf::from("/media").join(decomposed)])
        .collect::<Vec<_>>();
        let other_roots = [
            "/media-other",
            "/media/Other Root/",
            "/media/Other/../Elsewhere",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
        let mut entries = [
            "/media",
            "/media/",
            "/media-other",
            "/media-other/Show Alpha",
            "/media/Show Alpha",
            "/media/Show Alpha/",
            "/media/Show Alpha/Season 01",
            "/media/show alpha",
            "/media/Show Beta",
            "/media/./Show Beta",
            "/media/Show Beta/.",
            "/media/Nested",
            "/media/Nested/Outer",
            "/media/Nested/Outer/Inner",
            "/media/Nested/Outer/Inner/Extras",
            "/media/Nested/Outer-Inner",
            "/media/Case",
            "/media/case",
            "/media/Case/Mixed Name",
            "/media/Case/mixed name",
            "/media/Deep",
            "/media/Deep/a",
            "/media/Deep/a/b",
            "/media/Deep/a/b/c",
            "/media/Deep/a/b/c/d",
            "/media/Deep/a/b/c/d/e",
            "/media/Deep/a/bb",
            "/media/Other Root",
            "/media/Elsewhere",
            "/media/Other",
            "relative",
            "relative/owned",
            "relative/owned/sub",
            "/",
            "",
        ]
        .into_iter()
        .map(PathBuf::from)
        .collect::<Vec<_>>();
        entries.push(PathBuf::from("/media").join(composed));
        entries.push(PathBuf::from("/media").join(decomposed));
        entries.push(PathBuf::from("/media").join(composed).join("Season 01"));
        (
            TitleFolderBoundaryPolicy {
                facet: MediaFacet::Series,
                stored_folders: stored,
                other_roots,
            },
            entries,
        )
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn folder_ownership_lookup_matches_the_pairwise_comparisons() {
        let (policy, entries) = ownership_seeds();
        for windows in [false, true] {
            let pairwise_keys = std::cell::Cell::new(0usize);
            let indexed_keys = std::cell::Cell::new(0usize);
            let pairwise_key = |path: &str| {
                pairwise_keys.update(|count| count + 1);
                crate::stored_paths::folder_path_identity_key_for_platform(path, windows)
            };
            let indexed_key = |path: &str| {
                indexed_keys.update(|count| count + 1);
                crate::stored_paths::folder_path_identity_key_for_platform(path, windows)
            };
            let index = FolderOwnershipIndex::new_with(&policy, indexed_key);
            let mut answered = Vec::new();
            for entry in &entries {
                let expected = pairwise_ownership(&policy, entry, &pairwise_key);
                let actual = index.classify_with(entry, indexed_key);
                assert_eq!(actual, expected, "{entry:?} (windows keys: {windows})");
                answered.push(actual);
            }
            // The seeds reach every answer, so agreement is not vacuous.
            assert!(answered.iter().any(|answer| answer.other_root));
            assert!(answered.iter().any(|answer| answer.owned));
            assert!(answered.iter().any(|answer| answer.contains_owner));
            assert!(
                answered
                    .iter()
                    .any(|answer| answer.owned && answer.contains_owner)
            );
            assert!(
                answered
                    .iter()
                    .any(|answer| *answer == FolderOwnership::default())
            );
            let folders = policy.stored_folders.len() + policy.other_roots.len();
            // The pairwise form stops at the first match, so it normalises
            // up to two keys per comparison; the lookup normalises each
            // recorded folder once and each walked folder once.
            let pairwise_bound =
                entries.len() * 2 * (policy.other_roots.len() + 2 * policy.stored_folders.len());
            eprintln!(
                "identity keys per walk (windows keys: {windows}): pairwise {} (bound {pairwise_bound}), lookup {}",
                pairwise_keys.get(),
                indexed_keys.get()
            );
            assert!(pairwise_keys.get() <= pairwise_bound);
            assert_eq!(indexed_keys.get(), folders + entries.len());
            assert!(indexed_keys.get() * 10 < pairwise_keys.get());
        }
        // The policy load normalises its root once and answers as the pairwise
        // comparisons it replaced.
        for root in &entries {
            let root_key =
                crate::stored_paths::folder_path_identity_key(&path_to_stored_string(root));
            for folder in entries.iter().chain(&policy.stored_folders) {
                let contained = TitleFolderBoundaryPolicy::contains_stored_folder(root, folder);
                assert_eq!(
                    TitleFolderBoundaryPolicy::key_contains_folder(root_key.as_deref(), folder),
                    contained,
                    "{root:?} / {folder:?}"
                );
                assert_eq!(
                    TitleFolderBoundaryPolicy::key_is_or_contains_folder(
                        root_key.as_deref(),
                        folder
                    ),
                    contained
                        || crate::stored_paths::folder_paths_match(
                            &path_to_stored_string(root),
                            &path_to_stored_string(folder),
                        ),
                    "{root:?} / {folder:?}"
                );
            }
        }
        // The walk's own key function agrees with the platform it runs on.
        let index = FolderOwnershipIndex::new(&policy);
        for entry in &entries {
            assert_eq!(
                index.classify(entry),
                pairwise_ownership(
                    &policy,
                    entry,
                    &crate::stored_paths::folder_path_identity_key
                )
            );
        }
    }

    #[cfg(windows)]
    #[cfg_attr(unit_test_group = "4", test)]
    fn stored_folder_selection_uses_windows_path_identity() {
        let root = Path::new(r"C:\Media");
        assert!(TitleFolderBoundaryPolicy::contains_stored_folder(
            root,
            Path::new(r"c:\media\Movie"),
        ));
        for excluded in [r"c:\media", r"C:\Media-other\Movie", r"D:\Media\Movie"] {
            assert!(!TitleFolderBoundaryPolicy::contains_stored_folder(
                root,
                Path::new(excluded)
            ));
        }
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", test)]
    fn stored_folder_selection_preserves_case_sensitive_boundaries() {
        assert!(TitleFolderBoundaryPolicy::contains_stored_folder(
            Path::new("/media/"),
            Path::new("/media/./Movie"),
        ));
        assert!(!TitleFolderBoundaryPolicy::contains_stored_folder(
            Path::new("/media"),
            Path::new("/Media/Movie"),
        ));
        for excluded in ["/media", "/media-other/Movie", "/other/Movie"] {
            assert!(!TitleFolderBoundaryPolicy::contains_stored_folder(
                Path::new("/media"),
                Path::new(excluded)
            ));
        }
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn episode_discovery_requires_mandatory_structure() {
        use crate::library::rename::episode_folder_discovery_pattern as pattern;
        for template in [
            "{title}",
            "{tvdb_id}",
            "{title} - {tvdb_id}",
            "{?tvdb_id:Specials {tvdb_id}}",
        ] {
            let pattern = pattern(template).unwrap();
            for name in [
                "Show Alpha",
                "12345",
                "Show Alpha - 12345",
                "Specials 12345",
                "",
            ] {
                assert!(!pattern.is_match(name), "{template}: {name}");
            }
        }
        for (template, name) in [
            ("Season {season}", "Season 1"),
            ("{season:02}", "01"),
            ("Extras", "Extras"),
            ("Specials {tvdb_id}", "Specials 12345"),
        ] {
            assert!(pattern(template).unwrap().is_match(name));
        }
    }

    async fn collect_nested_boundaries(
        root: &Path,
        policy: TitleFolderBoundaryPolicy,
    ) -> Vec<TitleFolderBoundary> {
        let mut receiver =
            stream_title_folder_boundaries(root.into(), policy, 1, Default::default());
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let mut entries = Vec::new();
            while let Some(batch) = receiver.recv().await {
                entries.extend(batch.unwrap());
            }
            entries
        })
        .await
        .unwrap()
    }

    fn discovery_policy(facet: MediaFacet) -> TitleFolderBoundaryPolicy {
        TitleFolderBoundaryPolicy {
            facet,
            stored_folders: vec![],
            other_roots: vec![],
        }
    }

    #[cfg(unix)]
    async fn discovered_leaf_evidence(root: &Path, folder: &Path) -> DiscoveredBoundaryEvidence {
        collect_nested_boundaries(root, discovery_policy(MediaFacet::Movie))
            .await
            .into_iter()
            .find(|boundary| boundary.path == folder)
            .unwrap()
            .evidence
            .expect("complete leaf evidence")
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_reuses_inspection_and_checks_resolved_identity() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Fixture {tmdb-123}/Fixture {tmdb-123}.mkv");
        let folder = root.path().join("Fixture {tmdb-123}");
        let evidence = discovered_leaf_evidence(root.path(), &folder).await;
        let mut title = scryer_domain::NewTitle {
            name: "Fixture".into(),
            facet: MediaFacet::Movie,
            external_ids: vec![scryer_domain::ExternalId::new("tmdb", "123")],
            ..Default::default()
        };
        // A second directory inspection would hit the injected error.
        BOUNDARY_ENTRY_METADATA_FAILURE
            .scope(folder.join("Fixture {tmdb-123}.mkv"), async {
                verify_new_scan_title_boundary_with_evidence(&folder, &title, Some(&evidence))
                    .await
                    .unwrap();
                assert!(
                    verify_new_scan_title_boundary(&folder, &title)
                        .await
                        .is_err()
                );
            })
            .await;
        title.external_ids[0].value = "456".into();
        let error = verify_new_scan_title_boundary_with_evidence(&folder, &title, Some(&evidence))
            .await
            .unwrap_err();
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder)
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_sidecar_changes_force_fresh_validation() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Fixture/Fixture.mkv");
        let folder = root.path().join("Fixture");
        std::fs::write(
            folder.join("movie.nfo"),
            "<movie><uniqueid type=\"tmdb\">123</uniqueid></movie>",
        )
        .unwrap();
        let evidence = discovered_leaf_evidence(root.path(), &folder).await;
        std::fs::write(
            folder.join("movie.nfo"),
            "<movie><uniqueid type=\"tmdb\">456789</uniqueid></movie>",
        )
        .unwrap();
        let title = scryer_domain::NewTitle {
            name: "Fixture".into(),
            facet: MediaFacet::Movie,
            external_ids: vec![scryer_domain::ExternalId::new("tmdb", "123")],
            ..Default::default()
        };
        assert!(
            !evidence
                .verify(&folder, &title.facet, &title.external_ids)
                .await
                .unwrap()
        );
        assert_eq!(
            verify_new_scan_title_boundary_with_evidence(&folder, &title, Some(&evidence))
                .await
                .unwrap_err()
                .validation_reason()
                .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder)
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_replaced_directory_cannot_claim_child_title() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Fixture/Fixture.mkv");
        let folder = root.path().join("Fixture");
        let evidence = discovered_leaf_evidence(root.path(), &folder).await;
        std::fs::rename(&folder, root.path().join("Original")).unwrap();
        write_discovery_fixture(root.path(), "Fixture/Other Title/Other.Title.2024.mkv");
        let title = scryer_domain::NewTitle {
            name: "Fixture".into(),
            facet: MediaFacet::Movie,
            ..Default::default()
        };
        assert!(!evidence.verify(&folder, &title.facet, &[]).await.unwrap());
        assert!(
            verify_new_scan_title_boundary_with_evidence(&folder, &title, Some(&evidence))
                .await
                .is_err()
        );
        assert!(root.path().join("Original/Fixture.mkv").exists());
        assert!(folder.join("Other Title/Other.Title.2024.mkv").exists());
    }

    #[cfg(not(unix))]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_without_change_time_uses_fresh_sidecar_identity() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Fixture/Fixture.mkv");
        let folder = root.path().join("Fixture");
        let nfo = folder.join("movie.nfo");
        std::fs::write(&nfo, "<movie><tmdbid>123</tmdbid></movie>").unwrap();
        let modified = std::fs::metadata(&nfo).unwrap().modified().unwrap();
        let boundary = collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Movie))
            .await
            .into_iter()
            .find(|boundary| boundary.path == folder)
            .unwrap();
        assert!(boundary.evidence.is_none());
        std::fs::write(&nfo, "<movie><tmdbid>456</tmdbid></movie>").unwrap();
        std::fs::File::options()
            .write(true)
            .open(&nfo)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
        let title = scryer_domain::NewTitle {
            name: "Fixture".into(),
            facet: MediaFacet::Movie,
            external_ids: vec![scryer_domain::ExternalId::new("tmdb", "123")],
            ..Default::default()
        };
        assert_eq!(
            verify_new_scan_title_boundary_with_evidence(
                &folder,
                &title,
                boundary.evidence.as_ref()
            )
            .await
            .unwrap_err()
            .validation_reason()
            .and_then(crate::LibraryReason::parse),
            Some(crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder)
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_nested_layout_retains_full_verifier() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Fixture/Disc 1/part.mkv");
        let boundaries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Movie)).await;
        let boundary = boundaries
            .iter()
            .find(|boundary| boundary.path == root.path().join("Fixture"))
            .unwrap();
        assert!(boundary.rejection.is_none());
        assert!(boundary.evidence.is_none());
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_evidence_of_linked_media_files_is_reusable() {
        let plain = tempfile::tempdir().unwrap();
        write_discovery_fixture(plain.path(), "Fixture/Fixture.mkv");
        let linked = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Fixture.mkv");
        std::fs::create_dir(linked.path().join("Fixture")).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("Fixture.mkv"),
            linked.path().join("Fixture/Fixture.mkv"),
        )
        .unwrap();
        let plain_rows =
            collect_nested_boundaries(plain.path(), discovery_policy(MediaFacet::Movie)).await;
        let linked_rows =
            collect_nested_boundaries(linked.path(), discovery_policy(MediaFacet::Movie)).await;
        // A link named as media is read by its name and never followed, so
        // the folder's evidence is as reusable as without it.
        assert_eq!(linked_rows.len(), 1, "{linked_rows:?}");
        assert_eq!(
            linked_rows[0].evidence.is_some(),
            plain_rows[0].evidence.is_some(),
            "{linked_rows:?}"
        );
        assert_eq!(probes_for(&linked.path().join("Fixture"))[4], 0);
    }

    /// A folder a conversion left behind: a real title folder of real season
    /// folders holding links to files kept elsewhere.
    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_rescans_a_converted_folder_without_following_links() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Season 01/Show.Theta.S01E01.mkv");
        std::fs::write(outside.path().join("tvshow.nfo"), SHOW_NFO_111).unwrap();
        std::fs::write(outside.path().join("poster.jpg"), b"poster").unwrap();
        std::fs::write(outside.path().join("Season 01/Show.Theta.S01E01.srt"), b"1").unwrap();
        let show = root.join("Show Theta");
        std::fs::create_dir_all(show.join("Season 01")).unwrap();
        for name in ["tvshow.nfo", "poster.jpg"] {
            std::os::unix::fs::symlink(outside.path().join(name), show.join(name)).unwrap();
        }
        for name in ["Show.Theta.S01E01.mkv", "Show.Theta.S01E01.srt"] {
            std::os::unix::fs::symlink(
                outside.path().join("Season 01").join(name),
                show.join("Season 01").join(name),
            )
            .unwrap();
        }
        for _ in 0..2 {
            let before = [probes_for(&show), probes_for(&show.join("Season 01"))];
            let boundaries =
                collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
            assert_eq!(boundaries.len(), 1, "{boundaries:?}");
            assert!(boundaries[0].rejection.is_none(), "{boundaries:?}");
            assert!(boundaries[0].linked.is_empty(), "{boundaries:?}");
            assert_eq!(probes_since(&show, before[0])[4], 0);
            assert_eq!(probes_since(&show.join("Season 01"), before[1])[4], 0);
        }
    }

    /// The rejection a linked folder at `relative` under `root` gets.
    #[cfg(unix)]
    fn linked_rejection(
        boundaries: &[TitleFolderBoundary],
        path: &Path,
    ) -> Option<LinkedFolderReason> {
        boundaries
            .iter()
            .find(|boundary| boundary.path == path)
            .and_then(|boundary| boundary.rejection_code)
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_refuses_a_linked_folder_into_its_own_library() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        write_discovery_fixture(&root, "Film Alpha (2020)/Film.Alpha.2020.mkv");
        std::os::unix::fs::symlink(
            root.join("Film Alpha (2020)"),
            root.join("Film Beta (2021)"),
        )
        .unwrap();
        let boundaries =
            collect_nested_boundaries(&root, discovery_policy(MediaFacet::Movie)).await;
        assert_eq!(
            linked_rejection(&boundaries, &root.join("Film Beta (2021)")),
            Some(LinkedFolderReason::TargetInLibrary)
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_refuses_a_linked_folder_that_leads_back_up_its_walk() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        write_discovery_fixture(&outside, "Show Theta/Season 01/Show.Theta.S01E01.mkv");
        std::os::unix::fs::symlink(outside.join("Show Theta"), outside.join("Show Theta/Again"))
            .unwrap();
        std::os::unix::fs::symlink(outside.join("Show Theta"), root.join("Show Theta")).unwrap();
        let boundaries =
            collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        assert_eq!(
            linked_rejection(&boundaries, &root.join("Show Theta/Again")),
            Some(LinkedFolderReason::TargetInTitleFolder),
            "{boundaries:?}"
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_refuses_an_unreadable_linked_folder_without_failing_the_walk() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Locked/Film.Gamma.2022.mkv");
        write_discovery_fixture(&root, "Film Alpha (2020)/Film.Alpha.2020.mkv");
        let locked = outside.path().join("Locked");
        std::os::unix::fs::symlink(&locked, root.join("Film Gamma (2022)")).unwrap();
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
        // A share that does not apply modes leaves the folder readable; the
        // walk then reads it as any linked folder.
        let unreadable = std::fs::read_dir(&locked).is_err();
        let mut receiver = stream_title_folder_boundaries(
            root.clone(),
            discovery_policy(MediaFacet::Movie),
            1,
            Default::default(),
        );
        let mut entries = Vec::new();
        let mut failed = None;
        while let Some(batch) =
            tokio::time::timeout(std::time::Duration::from_secs(30), receiver.recv())
                .await
                .unwrap()
        {
            match batch {
                Ok(batch) => entries.extend(batch),
                Err(error) => failed = Some(error),
            }
        }
        std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(failed.is_none(), "{failed:?}");
        let unavailable = linked_rejection(&entries, &root.join("Film Gamma (2022)"))
            == Some(LinkedFolderReason::TargetUnavailable);
        assert_eq!(unavailable, unreadable, "{entries:?}");
        assert!(
            entries
                .iter()
                .any(|entry| entry.path == root.join("Film Alpha (2020)")
                    && entry.rejection.is_none())
        );
    }

    /// Conversion names seen through a link are never settled: what they
    /// belong to is outside the library.
    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_settles_no_conversion_names_reached_through_a_link() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        let show = outside.join("Show Theta");
        write_discovery_fixture(&show, "Season 01/Show.Theta.S01E01.mkv");
        write_discovery_fixture(
            &show,
            ".scryer-linked-staging-Season 02/Show.Theta.S02E01.mkv",
        );
        std::fs::create_dir_all(show.join(".scryer-linked-aside-Season 03")).unwrap();
        std::os::unix::fs::symlink(&show, root.join("Show Theta")).unwrap();
        let mut names_before = std::fs::read_dir(&show)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        names_before.sort();
        collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        let mut names_after = std::fs::read_dir(&show)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect::<Vec<_>>();
        names_after.sort();
        assert_eq!(names_after, names_before);
        assert_eq!(
            std::fs::read(show.join(".scryer-linked-staging-Season 02/Show.Theta.S02E01.mkv"))
                .unwrap(),
            b"synthetic media"
        );
    }

    const FIXTURE_NFO: &[u8] = b"<tvshow><title>Fixture Show</title><tvdbid>123</tvdbid></tvshow>";

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_finds_title_folders_on_a_share_with_one_listing_each() {
        use crate::disk::test_support::{ShareCall, TestShare};
        let share = TestShare::mount();
        share.put_file("tv/Fixture Show/tvshow.nfo", FIXTURE_NFO);
        share.put_file("tv/Fixture Show/Fixture.Show.S01E01.mkv", b"media");
        share.put_file(
            "tv/Network/Fixture Show B/Fixture.Show.B.S01E01.mkv",
            b"media",
        );
        share.put_folder("tv/Empty");
        share.reset_calls();

        let entries =
            collect_nested_boundaries(&share.path("tv"), discovery_policy(MediaFacet::Series))
                .await;

        let found = entries
            .iter()
            .map(|entry| (entry.path.clone(), entry.rejection.clone()))
            .collect::<std::collections::BTreeMap<_, _>>();
        assert_eq!(found.get(&share.path("tv/Fixture Show")), Some(&None));
        assert_eq!(
            found.get(&share.path("tv/Network/Fixture Show B")),
            Some(&None)
        );
        assert!(!found.contains_key(&share.path("tv/Network")));
        // No change time to stamp, so a later claim inspects again.
        assert!(entries.iter().all(|entry| entry.evidence.is_none()));
        // The root, the three folders in it and the nested one.
        assert_eq!(share.calls(ShareCall::List), 5);
        // One sidecar was listed and read; no entry is asked about by name.
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);
        // The sidecar's open, and the one resolve of the library root.
        assert_eq!(share.calls(ShareCall::Stat), 2);
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn discovery_never_reads_an_unanswered_share_folder_as_empty() {
        use crate::disk::test_support::{CallRefusal, ShareCall, TestShare};
        let share = TestShare::mount();
        share.put_file("tv/Fixture Show/Fixture.Show.S01E01.mkv", b"media");
        let cancel = tokio_util::sync::CancellationToken::new();
        let open = async |path: PathBuf| {
            BoundaryFrame::open(path, 0, false, false, true, true, false, false, &cancel).await
        };
        let folder = share.path("tv/Fixture Show");
        assert!(open(folder.clone()).await.unwrap().evidence.has_media);
        assert!(open(share.path("tv/Absent Show")).await.is_err());
        for refusal in [CallRefusal::TimedOut, CallRefusal::AccessDenied] {
            share.refuse(ShareCall::List, Some(refusal));
            assert!(open(folder.clone()).await.is_err());
        }
        share.refuse(ShareCall::List, None);
        assert!(
            open(PathBuf::from("/smb/fixture-absent.invalid/media/tv"))
                .await
                .is_err()
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn share_sidecars_are_read_absent_or_unanswered_and_never_mixed_up() {
        use crate::disk::test_support::{CallRefusal, ShareCall, TestShare};
        let share = TestShare::mount();
        share.put_file("tv/Fixture Show/tvshow.nfo", FIXTURE_NFO);
        share.put_file(
            "tv/Large Show/tvshow.nfo",
            &vec![b' '; MAX_SIDECAR_BYTES as usize + 1],
        );
        let folder = share.path("tv/Fixture Show");
        let sidecar = folder.join("tvshow.nfo");
        let expected = String::from_utf8(FIXTURE_NFO.to_vec()).unwrap();

        share.reset_calls();
        assert_eq!(
            read_discovery_nfo(&sidecar).await.unwrap(),
            Some(expected.clone())
        );
        assert_eq!(share.calls(ShareCall::Stat), 1);
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);
        share.reset_calls();
        let (content, _) = read_listed_sidecar(&folder, &sidecar).await.unwrap();
        assert_eq!(content, Some(expected));
        assert_eq!(share.calls(ShareCall::Stat), 1);
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);

        let absent = share.path("tv/Absent Show/tvshow.nfo");
        assert_eq!(
            read_discovery_nfo(&absent).await.unwrap_err().kind(),
            std::io::ErrorKind::NotFound
        );
        let (content, _) = read_listed_sidecar(&share.path("tv/Absent Show"), &absent)
            .await
            .unwrap();
        assert_eq!(content, None);
        // A folder of that name, and a file past the limit, are no sidecar.
        assert_eq!(read_discovery_nfo(&folder).await.unwrap(), None);
        share.reset_calls();
        let large = share.path("tv/Large Show/tvshow.nfo");
        assert_eq!(read_discovery_nfo(&large).await.unwrap(), None);
        assert_eq!(share.calls(ShareCall::ReadBytes), 0);

        share.refuse(ShareCall::OpenToRead, Some(CallRefusal::TimedOut));
        for error in [
            read_discovery_nfo(&sidecar).await.unwrap_err(),
            read_listed_sidecar(&folder, &sidecar)
                .await
                .err()
                .expect("an unanswered read is an error"),
        ] {
            assert_ne!(error.kind(), std::io::ErrorKind::NotFound);
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_nfo_only_discovery_ignores_empty_organizers() {
        let root = tempfile::tempdir().unwrap();
        assert!(read_discovery_nfo(root.path()).await.unwrap().is_none());
        #[cfg(unix)]
        {
            let link = root.path().join("sidecar-link");
            std::os::unix::fs::symlink(root.path(), &link).unwrap();
            assert!(read_discovery_nfo(&link).await.unwrap().is_none());
            std::fs::remove_file(link).unwrap();
        }
        for relative in ["Flat", "Network/A/Nested", "Mixed", "Mixed/Child"] {
            let folder = root.path().join(relative);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(
                folder.join("tvshow.nfo"),
                "<tvshow><title>Example Show</title><tvdbid>123</tvdbid></tvshow>",
            )
            .unwrap();
        }
        for relative in [
            "Empty",
            "Invalid",
            "Oversized",
            "Oversized [Group]",
            "Season 1",
        ] {
            let folder = root.path().join(relative);
            std::fs::create_dir_all(&folder).unwrap();
            if relative == "Invalid" {
                std::fs::write(folder.join("tvshow.nfo"), "<tvshow></tvshow>").unwrap();
            }
            if relative.starts_with("Oversized") {
                let path = folder.join("tvshow.nfo");
                std::fs::write(&path, "<tvshow><title>Oversized</title></tvshow>").unwrap();
                std::fs::OpenOptions::new()
                    .write(true)
                    .open(path)
                    .unwrap()
                    .set_len(10 * 1024 * 1024 + 1)
                    .unwrap();
            }
            if relative == "Oversized [Group]" {
                std::fs::write(folder.join("Oversized.S01E01.mkv"), b"media").unwrap();
                assert!(
                    boundary_sidecar_evidence(&folder, true)
                        .await
                        .unwrap()
                        .is_none()
                );
            }
        }
        for facet in [MediaFacet::Series, MediaFacet::Anime] {
            let entries = collect_nested_boundaries(root.path(), discovery_policy(facet)).await;
            assert_eq!(entries.len(), 5);
            for relative in ["Flat", "Network/A/Nested", "Mixed/Child"] {
                assert!(
                    entries
                        .iter()
                        .any(|entry| entry.path == root.path().join(relative)
                            && entry.rejection.is_none()),
                    "{relative}"
                );
            }
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.path == root.path().join("Mixed")
                        && entry.rejection.is_some())
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_conflicts_and_mixed_parent_preserve_safe_children() {
        let root = tempfile::tempdir().unwrap();
        for relative in [
            "Mixed/Mixed.S01E01.mkv",
            "Mixed/Child/Child.S01E01.mkv",
            "Wrong/Actual.S01E01.mkv",
            "Conflict/Conflict.S01E01.mkv",
            "Conflict/Other.S01E02.mkv",
            "Ids/Ids.S01E01.{tvdb-123}.mkv",
            "Ids/Ids.S01E02.{tvdb-456}.mkv",
            "Bare/Season 1/S01E01.mkv",
            "Bare/Specials/S00E01.mkv",
            "Empty/Extras/trailer.mkv",
        ] {
            write_discovery_fixture(root.path(), relative);
        }
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Series)).await;
        for relative in ["Mixed", "Ids"] {
            assert!(
                entries
                    .iter()
                    .any(|e| e.path == root.path().join(relative) && e.rejection.is_some()),
                "missing rejection: {relative}"
            );
        }
        // Name disagreement is deferred to title/episode matching; it is not an ID conflict.
        for relative in ["Mixed/Child", "Bare", "Wrong", "Conflict"] {
            assert!(
                entries
                    .iter()
                    .any(|e| e.path == root.path().join(relative) && e.rejection.is_none()),
                "missing accepted boundary: {relative}"
            );
        }
        assert!(!entries.iter().any(|e| e.path == root.path().join("Empty")));
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_decorated_folders_preserve_local_identity_precedence() {
        for (folder, file) in [
            ("Anime Scan [SubsPlease]", "Anime.Scan.S01E01.1080p.WEB-DL"),
            ("Existing Anime [BD]", "Existing.Anime.S01E01.1080p.WEB-DL"),
            (
                "Iron Vale!! [BD]",
                "Iron.Vale!!.S01E01.1080p.BluRay.x264-GRP",
            ),
        ] {
            let root = tempfile::tempdir().unwrap();
            let path = root.path().join(folder);
            std::fs::create_dir(&path).unwrap();
            let evidence = BoundaryEvidence::from_name(file);
            let title = evidence.title.as_ref().expect("usable filename identity");
            std::fs::write(
                path.join("tvshow.nfo"),
                format!("<tvshow><title>{title}</title><tvdbid>123</tvdbid></tvshow>"),
            )
            .unwrap();
            assert!(!evidence.contradicts_folder(&path, true).await, "{folder}");
            let conflicting = BoundaryEvidence::from_name("Other.Show.S01E01.{tvdb-456}");
            assert!(conflicting.contradicts_folder(&path, true).await);
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_sidecar_corroboration_cannot_override_identity_conflicts() {
        let root = tempfile::tempdir().unwrap();
        for (folder, file, nfo, plexmatch) in [
            (
                "Show [Group]",
                "Show.S01E01.{tvdb-456}",
                "<tvshow><title>Show</title><tvdbid>123</tvdbid></tvshow>",
                "",
            ),
            (
                "Show [Group] {tvdb-456}",
                "Show.S01E01",
                "<tvshow><title>Show</title><tvdbid>123</tvdbid></tvshow>",
                "",
            ),
            (
                "Show [Other Group]",
                "Show.S01E01.{tvdb-456}",
                "<tvshow><tvdbid>123</tvdbid></tvshow>",
                "title: Show\ntvdbid: 456\n",
            ),
        ] {
            let path = root.path().join(folder);
            std::fs::create_dir_all(&path).unwrap();
            std::fs::write(path.join("tvshow.nfo"), nfo).unwrap();
            std::fs::write(path.join(".plexmatch"), plexmatch).unwrap();
            let evidence = BoundaryEvidence::from_name(file);
            assert_eq!(evidence.title.as_deref(), Some("show"));
            assert!(evidence.contradicts_folder(&path, true).await, "{folder}");
        }
        let path = root.path().join("Show [Plex Group]");
        std::fs::create_dir(&path).unwrap();
        std::fs::write(path.join(".plexmatch"), "title: Show\ntvdbid: 123\n").unwrap();
        let mut evidence = BoundaryEvidence::from_name("Show.S01E01.{tvdb-123}");
        assert!(!evidence.contradicts_folder(&path, true).await);
        evidence.merge(BoundaryEvidence::from_name("Other.Show.S01E02.{tvdb-123}"));
        assert!(evidence.names_differ);
        assert!(!evidence.contradicts_folder(&path, true).await);
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_movie_sidecar_allows_generic_media_and_preserves_ids() {
        let root = tempfile::tempdir().unwrap();
        let relative = "Spirited Away (2001) Vault";
        write_discovery_fixture(root.path(), &format!("{relative}/vault-movie.mkv"));
        let folder = root.path().join(relative);
        std::fs::write(
            folder.join("movie.nfo"),
            "<movie><title>Spirited Away</title><imdbid>tt0245429</imdbid></movie>",
        )
        .unwrap();
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Movie)).await;
        assert_eq!(entries.len(), 1);
        assert!(entries[0].rejection.is_none());
        assert_eq!(
            std::fs::read(folder.join("vault-movie.mkv")).unwrap(),
            b"synthetic media"
        );
        let conflict = BoundaryEvidence::from_name("Other.{imdb-tt1234567}");
        assert!(conflict.contradicts_folder(&folder, false).await);
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_folder_name_differences_are_not_identity_conflicts() {
        // A decorated movie folder and a series folder whose files use another
        // spelling or a romanised name disagree on names only, never on ids.
        let movies = tempfile::tempdir().unwrap();
        write_discovery_fixture(
            movies.path(),
            "Archive/Lantern Vale (2001) Vault/Lantern Vale (2001).mkv",
        );
        let entries =
            collect_nested_boundaries(movies.path(), discovery_policy(MediaFacet::Movie)).await;
        assert_eq!(entries.len(), 1, "{entries:?}");
        assert_eq!(
            entries[0].path,
            movies.path().join("Archive/Lantern Vale (2001) Vault")
        );
        assert!(entries[0].rejection.is_none(), "{entries:?}");
        verify_scan_boundary(
            &movies.path().join("Archive/Lantern Vale (2001) Vault"),
            &MediaFacet::Movie,
            ScanBoundaryOwner {
                name: "Lantern Vale",
                aliases: &[],
                identity: BoundaryEvidence::from_external_ids(&[scryer_domain::ExternalId::new(
                    "imdb",
                    "tt7654321",
                )]),
            },
        )
        .await
        .unwrap();

        let shows = tempfile::tempdir().unwrap();
        for relative in [
            "Copper Tide - Reprise/Copper Tide Reprise.S01E11.mkv",
            "Copper Tide - Reprise/Akagane no Shio - 05.mkv",
            "Copper Tide - Reprise/Copper Tide Reprise Shared Cour - 06.mkv",
            "Copper Tide - Reprise/Glass Meridian S03 Complete/Copper Tide Reprise.S03E01.mkv",
        ] {
            write_discovery_fixture(shows.path(), relative);
        }
        assert_eq!(
            accepted_boundaries(shows.path(), MediaFacet::Anime).await,
            [PathBuf::from("Copper Tide - Reprise")]
        );
        let aliases = ["Akagane no Shio".to_owned()];
        verify_scan_boundary(
            &shows.path().join("Copper Tide - Reprise"),
            &MediaFacet::Anime,
            ScanBoundaryOwner {
                name: "Copper Tide - Reprise",
                aliases: &aliases,
                identity: BoundaryEvidence::default(),
            },
        )
        .await
        .unwrap();
        assert_eq!(
            std::fs::read(
                shows
                    .path()
                    .join("Copper Tide - Reprise/Akagane no Shio - 05.mkv")
            )
            .unwrap(),
            b"synthetic media"
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_cour_containers_do_not_become_titles_or_swallow_siblings() {
        for reverse in [false, true] {
            let root = tempfile::tempdir().unwrap();
            let mut paths = vec![
                "Studio/Show/Glass Meridian S03 Complete/Show.S03E01.mkv",
                "Studio/Show/Glass Meridian S03 Complete/Show.S03E02.mkv",
                "Studio/Other/Other.S01E01.mkv",
                "Flat/Flat.S01E01.mkv",
            ];
            if reverse {
                paths.reverse();
            }
            for path in paths {
                write_discovery_fixture(root.path(), path);
            }
            let entries =
                collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Anime)).await;
            let mut accepted: Vec<_> = entries
                .iter()
                .filter(|entry| entry.rejection.is_none())
                .map(|entry| entry.path.strip_prefix(root.path()).unwrap().to_path_buf())
                .collect();
            accepted.sort();
            assert_eq!(
                accepted,
                ["Flat", "Studio/Other", "Studio/Show"].map(PathBuf::from)
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_sidecar_conflict_in_season_is_not_absorbed() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Show/Season 1/Show.S01E01.mkv");
        std::fs::write(
            root.path().join("Show/tvshow.nfo"),
            "<tvshow><title>Show</title><tvdbid>123</tvdbid></tvshow>",
        )
        .unwrap();
        std::fs::write(
            root.path().join("Show/Season 1/tvshow.nfo"),
            "<tvshow><title>Other</title><tvdbid>456</tvdbid></tvshow>",
        )
        .unwrap();
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Anime)).await;
        assert!(
            entries
                .iter()
                .any(|entry| entry.path == root.path().join("Show") && entry.rejection.is_some())
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_repeated_ids_reject_conflicts_in_files_and_folders() {
        let root = tempfile::tempdir().unwrap();
        let folders = [
            "File Conflict",
            "Folder Conflict {tvdb-123} {tvdb-456}",
            "Safe {tvdb-123} {tvdb-123}",
        ];
        for (folder, file) in folders.iter().zip([
            "File.Conflict.S01E01.{tvdb-123}.{tvdb-456}.mkv",
            "Folder.Conflict.S01E01.{tvdb-123}.mkv",
            "Safe.S01E01.{tvdb-123}.{tvdb-123}.mkv",
        ]) {
            write_discovery_fixture(root.path(), &format!("{folder}/{file}"));
        }
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Series)).await;
        assert_eq!(entries.len(), folders.len());
        for folder in &folders[..2] {
            let boundary = entries
                .iter()
                .find(|entry| entry.path == root.path().join(folder))
                .unwrap();
            assert!(
                boundary
                    .rejection
                    .as_deref()
                    .is_some_and(|reason| { reason.contains("media identity conflicts") })
            );
        }
        assert!(entries.iter().any(|entry| {
            entry.path == root.path().join(folders[2]) && entry.rejection.is_none()
        }));
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_depth_limit_preserves_deeper_owned_titles() {
        let root = tempfile::tempdir().unwrap();
        let prefix = "A/B/C/D/E/F/G";
        write_discovery_fixture(root.path(), &format!("{prefix}/Allowed/Allowed.2024.mkv"));
        write_discovery_fixture(
            root.path(),
            &format!("{prefix}/H/Too Deep/Too.Deep.2024.mkv"),
        );
        let owned = format!("{prefix}/H/I/J/Owned");
        write_discovery_fixture(root.path(), &format!("{owned}/Arc One/file.mkv"));
        let mut policy = discovery_policy(MediaFacet::Movie);
        policy.stored_folders.push(root.path().join(&owned));
        let entries = collect_nested_boundaries(root.path(), policy).await;
        for path in [format!("{prefix}/Allowed"), owned] {
            assert!(
                entries
                    .iter()
                    .any(|e| e.path == root.path().join(path.as_str()) && e.rejection.is_none()),
                "{path}"
            );
        }
        assert!(entries.iter().any(|e| {
            e.path == root.path().join(format!("{prefix}/H/Too Deep"))
                && e.rejection
                    .as_deref()
                    .is_some_and(|r| r.contains("depth limit"))
        }));
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_cancelled_discovery_closes_without_results() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Show/Show.S01E01.mkv");
        let cancel = tokio_util::sync::CancellationToken::new();
        cancel.cancel();
        let mut receiver = stream_title_folder_boundaries(
            root.path().into(),
            discovery_policy(MediaFacet::Series),
            1,
            cancel,
        );
        assert!(
            tokio::time::timeout(std::time::Duration::from_secs(30), receiver.recv())
                .await
                .unwrap()
                .is_none()
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_at_depth_limit_includes_conventional_season() {
        let root = tempfile::tempdir().unwrap();
        let title = "A/B/C/D/E/F/G/Last Show";
        write_discovery_fixture(
            root.path(),
            &format!("{title}/Season 1/Last.Show.S01E01.mkv"),
        );
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Series)).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, root.path().join(title));
        assert!(entries[0].rejection.is_none());
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_overlapping_ownership_is_not_accepted() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Parent/Child/Child.S01E01.mkv");
        let mut policy = discovery_policy(MediaFacet::Series);
        policy.stored_folders = vec![root.path().join("Parent"), root.path().join("Parent/Child")];
        let entries = collect_nested_boundaries(root.path(), policy).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, root.path().join("Parent"));
        assert!(
            entries[0]
                .rejection
                .as_deref()
                .unwrap()
                .contains("recorded title")
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_missing_owned_descendant_does_not_allow_ancestor_claim() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Parent/Parent.S01E01.mkv");
        let mut policy = discovery_policy(MediaFacet::Series);
        policy
            .stored_folders
            .push(root.path().join("Parent/Missing"));
        let entries = collect_nested_boundaries(root.path(), policy).await;
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].path, root.path().join("Parent"));
        assert!(entries[0].rejection.is_some());
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_entry_metadata_error_preserves_healthy_children() {
        let root = tempfile::tempdir().unwrap();
        let media = [
            "Parent/Parent.S01E01.mkv",
            "Parent/Child/Child.S01E01.mkv",
            "Sibling/Sibling.S01E01.mkv",
        ];
        for relative in media {
            write_discovery_fixture(root.path(), relative);
        }
        for relative in ["Parent", "Parent/Child"] {
            let fault = root.path().join(relative);
            let affected = fault.parent().unwrap().to_path_buf();
            let (sender, mut receiver) = tokio::sync::mpsc::channel(1);
            let cancel = tokio_util::sync::CancellationToken::new();
            let discovery = async {
                let result = BOUNDARY_ENTRY_METADATA_FAILURE
                    .scope(
                        fault,
                        discover_title_folder_boundaries(
                            root.path().into(),
                            discovery_policy(MediaFacet::Series),
                            1,
                            &cancel,
                            &sender,
                        ),
                    )
                    .await;
                if let Err(error) = result {
                    sender.send(Err(error)).await.unwrap();
                }
                drop(sender);
            };
            let collect = async {
                let mut entries = Vec::new();
                let mut terminal_error = None;
                while let Some(batch) = receiver.recv().await {
                    match batch {
                        Ok(batch) => {
                            assert!(terminal_error.is_none());
                            entries.extend(batch);
                        }
                        Err(error) => {
                            assert!(terminal_error.replace(error).is_none());
                        }
                    }
                }
                (entries, terminal_error)
            };
            let (_, (entries, terminal_error)) =
                tokio::time::timeout(std::time::Duration::from_secs(30), async {
                    tokio::join!(discovery, collect)
                })
                .await
                .unwrap();
            assert!(
                terminal_error
                    .expect("discovery must retain its first I/O error")
                    .to_string()
                    .contains("injected entry metadata failure")
            );
            assert_eq!(
                entries
                    .iter()
                    .filter(|entry| entry.path == affected)
                    .count(),
                1,
                "{relative}"
            );
            assert!(!entries.iter().any(|entry| {
                entry.path == root.path().join("Parent") && entry.rejection.is_none()
            }));
            for healthy in ["Parent/Child", "Sibling"] {
                assert!(entries.iter().any(|entry| {
                    entry.path == root.path().join(healthy) && entry.rejection.is_none()
                }));
            }
        }
        for relative in media {
            assert_eq!(
                std::fs::read(root.path().join(relative)).unwrap(),
                b"synthetic media"
            );
        }
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_unreadable_branch_does_not_hide_healthy_sibling() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Blocked/Blocked.S01E01.mkv");
        write_discovery_fixture(root.path(), "Healthy/Healthy.S01E01.mkv");
        let blocked = root.path().join("Blocked");
        let original = std::fs::metadata(&blocked).unwrap().permissions();
        std::fs::set_permissions(&blocked, std::fs::Permissions::from_mode(0o0)).unwrap();
        let unreadable = std::fs::read_dir(&blocked).is_err();
        let mut receiver = stream_title_folder_boundaries(
            root.path().into(),
            discovery_policy(MediaFacet::Series),
            1,
            Default::default(),
        );
        let result = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let mut entries = Vec::new();
            let mut terminal_error = None;
            while let Some(batch) = receiver.recv().await {
                match batch {
                    Ok(batch) => entries.extend(batch),
                    Err(error) => terminal_error = Some(error),
                }
            }
            (entries, terminal_error)
        })
        .await;
        std::fs::set_permissions(&blocked, original).unwrap();
        let (entries, terminal_error) = result.unwrap();
        // Privileged runners can bypass filesystem permissions.
        if unreadable {
            assert!(terminal_error.is_some());
            assert!(
                entries
                    .iter()
                    .any(|e| e.path == blocked && e.rejection.is_some())
            );
        }
        assert!(
            entries
                .iter()
                .any(|e| e.path == root.path().join("Healthy") && e.rejection.is_none())
        );
    }

    fn write_discovery_fixture(root: &Path, relative: &str) {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, b"synthetic media").unwrap();
    }

    /// Discovery output and the outcome of verifying every candidate, as one
    /// comparable transcript.
    async fn boundary_walk_transcript(root: &Path, facet: MediaFacet) -> Vec<String> {
        let mut transcript = Vec::new();
        let boundaries = collect_nested_boundaries(root, discovery_policy(facet.clone())).await;
        let mut folders = Vec::new();
        for boundary in &boundaries {
            transcript.push(format!("{boundary:?}"));
            folders.push(boundary.path.clone());
        }
        let mut stack = vec![root.to_path_buf()];
        while let Some(folder) = stack.pop() {
            for entry in std::fs::read_dir(&folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    folders.push(path.clone());
                    stack.push(path);
                }
            }
        }
        folders.sort();
        folders.dedup();
        for folder in folders {
            let folder_name = folder.file_name().unwrap().to_string_lossy().to_string();
            for (name, ids) in [
                (folder_name.as_str(), vec![]),
                ("Unrelated Fixture Name", vec![]),
                (
                    folder_name.as_str(),
                    vec![scryer_domain::ExternalId::new("tvdb", "100")],
                ),
            ] {
                let title = scryer_domain::NewTitle {
                    name: name.into(),
                    facet: facet.clone(),
                    external_ids: ids,
                    ..Default::default()
                };
                let outcome = verify_new_scan_title_boundary(&folder, &title).await;
                transcript.push(format!(
                    "{} as {name}: {:?}",
                    folder.display(),
                    outcome.map_err(|error| (error.validation_reason(), error.to_string()))
                ));
            }
        }
        transcript
    }

    /// Titles are parsed only where a decision reads them. Every boundary,
    /// rejection, evidence value and verification outcome stays what it was
    /// when every name was parsed.
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn on_demand_titles_leave_every_walk_outcome_unchanged() {
        let series = tempfile::tempdir().unwrap();
        for file in [
            "Alpha Fixture {tvdb-100}/Season 01/Alpha.Fixture.S01E01.mkv",
            "Alpha Fixture {tvdb-100}/Season 02/Alpha.Fixture.S02E01.{tvdb-999}.mkv",
            "Alpha Fixture {tvdb-100}/Alpha.Fixture.S00E01.mkv",
            "Beta Fixture/Season 1/Other.Sample.S01E01.mkv",
            "Gamma Fixture/Bonus Reel/Gamma.Fixture.S00E05.mkv",
            "Delta Fixture/Random Folder/Unrelated.Program.S01E01.mkv",
            "Delta Fixture/Season 01/Delta.Fixture.S01E01.mkv",
            "Shelf/Epsilon Fixture/Season 01/Epsilon.Fixture.S01E01.mkv",
            "Shelf/Epsilon Fixture/Season 01/Nested/Epsilon.Fixture.S01E02.mkv",
            "Zeta Fixture/Season 01/Zeta.Fixture.S01E01.mkv",
            "Zeta Fixture/Zeta Spinoff Fixture/Season 01/Zeta.Spinoff.Fixture.S01E01.mkv",
            "Eta Fixture/Eta.Fixture.S01E01.{tvdb-1}.mkv",
            "Eta Fixture/Eta.Fixture.S01E02.{tvdb-2}.mkv",
            "Theta Fixture/Disc 1/Theta.Fixture.S01E01.mkv",
            "Iota Fixture/Iota Fixture Specials/Season 01/Iota.Fixture.S01E01.mkv",
            "Iota Fixture/Iota Fixture Specials/Season 02/Other.Sample.S02E01.mkv",
            "Kappa Fixture/Kappa Extras/Season 01/Kappa.Fixture.S01E01.{tvdb-7}.mkv",
            "Kappa Fixture/Kappa.Fixture.S01E02.mkv",
            "Lambda.Fixture.S01E01.mkv",
        ] {
            write_discovery_fixture(series.path(), file);
        }
        let movies = tempfile::tempdir().unwrap();
        for file in [
            "Bucket/Alpha.Fixture.2001.1080p.mkv",
            "Bucket/Beta.Sample.Work.2004.720p.mkv",
            "Gamma Film {tmdb-5}/Gamma.Film.2003.{tmdb-6}.mkv",
            "Delta Film/Delta.Film.2004.mkv",
            "Delta Film/Disc 1/Delta.Film.2004.Part1.mkv",
            "Film Shelf/Epsilon Film/Epsilon.Film.2005.mkv",
            "Film Shelf/Epsilon Film/Bonus/Other.Film.2006.mkv",
            "Loose.Film.2007.mkv",
        ] {
            write_discovery_fixture(movies.path(), file);
        }

        for (root, facet) in [
            (series.path(), MediaFacet::Series),
            (series.path(), MediaFacet::Anime),
            (movies.path(), MediaFacet::Movie),
        ] {
            BOUNDARY_ALL_TITLES.with(|all| all.set(true));
            let every_name = boundary_walk_transcript(root, facet.clone()).await;
            BOUNDARY_ALL_TITLES.with(|all| all.set(false));
            let on_demand = boundary_walk_transcript(root, facet.clone()).await;
            assert_eq!(every_name, on_demand, "{facet:?}");
            assert!(every_name.iter().any(|line| line.contains("Err(")));
            assert!(every_name.iter().any(|line| line.contains("Ok(())")));
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn season_and_part_file_names_are_not_parsed() {
        let root = tempfile::tempdir().unwrap();
        for file in [
            "Show Fixture/Season 01/Show.Fixture.S01E01.mkv",
            "Show Fixture/Season 01/Show.Fixture.S01E02.mkv",
            "Show Fixture/Season 02/Show.Fixture.S02E01.mkv",
            "Show Fixture/Disc 1/Show.Fixture.S03E01.mkv",
            "Show Fixture/Show.Fixture.S00E01.mkv",
        ] {
            write_discovery_fixture(root.path(), file);
        }
        let parses = || BOUNDARY_TITLE_PARSES.with(std::cell::Cell::get);
        let before = parses();
        let boundaries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Series)).await;
        let folder = root.path().join("Show Fixture");
        assert!(
            boundaries
                .iter()
                .any(|boundary| boundary.path == folder && boundary.rejection.is_none())
        );
        // The candidate's own name, its parent's name and its one loose file.
        assert_eq!(parses() - before, 3);

        let before = parses();
        let title = scryer_domain::NewTitle {
            name: "Show Fixture".into(),
            facet: MediaFacet::Series,
            ..Default::default()
        };
        verify_new_scan_title_boundary(&folder, &title)
            .await
            .unwrap();
        assert_eq!(
            parses() - before,
            0,
            "verification of a title folder parses no names"
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn a_movie_bucket_of_different_works_is_rejected_not_claimed() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Bucket/Alpha.Fixture.2001.1080p.mkv");
        write_discovery_fixture(root.path(), "Bucket/Beta.Sample.Work.2004.720p.mkv");
        write_discovery_fixture(root.path(), "Stacked/Gamma.Fixture.2003.cd1.mkv");
        write_discovery_fixture(root.path(), "Stacked/Gamma.Fixture.2003.cd2.mkv");
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Movie)).await;
        let bucket = entries
            .iter()
            .find(|entry| entry.path == root.path().join("Bucket"))
            .expect("bucket boundary");
        assert!(bucket.rejection.is_some(), "{entries:?}");
        assert!(bucket.evidence.is_none());
        let stacked = entries
            .iter()
            .find(|entry| entry.path == root.path().join("Stacked"))
            .expect("stacked boundary");
        assert!(stacked.rejection.is_none(), "{entries:?}");
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_organizing_folders_never_become_episode_folders() {
        let root = tempfile::tempdir().unwrap();
        let titles = [
            "Alpha",
            "A/Alpha Two",
            "Example Network/Show Alpha",
            "Example Network/Show Beta",
            "GroupA/Release Show",
            "Other Network/Extras",
            "Season 1/Another Network/Deep Show",
            "Season Organizer/Season 1/Deep Series",
            "Season Organizer/Extras",
        ];
        for title in titles {
            let leaf = Path::new(title).file_name().unwrap().to_str().unwrap();
            write_discovery_fixture(root.path(), &format!("{title}/{leaf}.S01E01.mkv"));
        }
        let entries =
            collect_nested_boundaries(root.path(), discovery_policy(MediaFacet::Series)).await;
        assert!(entries.iter().all(|entry| entry.rejection.is_none()));
        let mut accepted: Vec<_> = entries.iter().map(|entry| entry.path.clone()).collect();
        accepted.sort();
        let mut expected = titles.map(|title| root.path().join(title)).to_vec();
        expected.sort();
        assert_eq!(accepted, expected);
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_custom_seasons_use_corroborating_identity() {
        let root = tempfile::tempdir().unwrap();
        for relative in [
            "Network/Custom/Arc One/Custom.S01E01.mkv",
            "Network/Conventional/Season 1/Conventional.S01E01.mkv",
        ] {
            write_discovery_fixture(root.path(), relative);
        }
        for owned in [false, true] {
            let mut policy = discovery_policy(MediaFacet::Series);
            if owned {
                policy
                    .stored_folders
                    .push(root.path().join("Network/Custom"));
            }
            let entries = collect_nested_boundaries(root.path(), policy).await;
            assert!(entries.iter().any(|entry| entry.path
                == root.path().join("Network/Conventional")
                && entry.rejection.is_none()));
            assert!(
                entries
                    .iter()
                    .any(|entry| entry.path == root.path().join("Network/Custom")
                        && entry.rejection.is_none())
            );
            assert!(
                !entries
                    .iter()
                    .any(|entry| entry.path == root.path().join("Network/Custom/Arc One"))
            );
        }
    }

    async fn accepted_boundaries(root: &Path, facet: MediaFacet) -> Vec<PathBuf> {
        let entries = collect_nested_boundaries(root, discovery_policy(facet)).await;
        assert!(
            entries.iter().all(|entry| entry.rejection.is_none()),
            "{entries:?}"
        );
        let mut accepted: Vec<_> = entries
            .into_iter()
            .map(|entry| entry.path.strip_prefix(root).unwrap().to_path_buf())
            .collect();
        accepted.sort();
        accepted
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn title_part_folder_names_are_recognised() {
        for name in [
            "Disc 1",
            "disc2",
            "DISK 3",
            "Disk_4",
            "CD1",
            "cd 2",
            "DVD1",
            "dvd-2",
            "BDMV",
            "VIDEO_TS",
            "STREAM",
            "CERTIFICATE",
            "NCOP",
            "nced",
            "OVA",
            "OAD",
            "ONA",
            "ona",
            "SP",
            "SPs",
        ] {
            assert!(is_title_part_folder_name(name), "{name}");
        }
        for name in [
            "Disc",
            "Discovery",
            "CD",
            "cd123",
            "Disc One",
            "Season 1",
            "Extras",
            "OVA Show",
            "Spectrum",
        ] {
            assert!(!is_title_part_folder_name(name), "{name}");
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_disc_and_bonus_folders_fold_into_parent_title() {
        let movies = tempfile::tempdir().unwrap();
        for relative in [
            "Movie Alpha (2020)/Disc 1/00001.mkv",
            "Movie Alpha (2020)/Disc 2/00002.mkv",
            "Movie Beta (2021)/CD1/part.avi",
            "Movie Gamma (2022)/BDMV/STREAM/00001.m2ts",
            "Collection/Movie Delta (2023)/Disc 1/NCOP1.mkv",
        ] {
            write_discovery_fixture(movies.path(), relative);
        }
        assert_eq!(
            accepted_boundaries(movies.path(), MediaFacet::Movie).await,
            [
                "Collection/Movie Delta (2023)",
                "Movie Alpha (2020)",
                "Movie Beta (2021)",
                "Movie Gamma (2022)",
            ]
            .map(PathBuf::from)
        );

        let shows = tempfile::tempdir().unwrap();
        for relative in [
            "Show Alpha/NCOP/NCOP1.mkv",
            "Show Alpha/NCED/NCED1.mkv",
            "Show Alpha/Season 1/Show.Alpha.S01E01.mkv",
            "Show Beta/OVA/OVA1.mkv",
            "Show Beta/SPs/SP1.mkv",
            "Show Gamma/ONA/ONA1.mkv",
            "Show Gamma/Show.Gamma.S01E01.mkv",
            "OVA/Real Title/Real.Title.S01E01.mkv",
        ] {
            write_discovery_fixture(shows.path(), relative);
        }
        assert_eq!(
            accepted_boundaries(shows.path(), MediaFacet::Anime).await,
            ["OVA/Real Title", "Show Alpha", "Show Beta", "Show Gamma"].map(PathBuf::from)
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn existing_title_boundary_accepts_disc_and_bonus_folders() {
        let root = tempfile::tempdir().unwrap();
        for relative in [
            "Movie Alpha/Disc 1/a.mkv",
            "Movie Alpha/Disc 2/b.mkv",
            "Movie Beta/BDMV/STREAM/00001.m2ts",
            "Show Alpha/NCOP/NCOP1.mkv",
            "Show Alpha/Season 1/Show.Alpha.S01E01.mkv",
            "Mixed/Disc 1/Other Title/other.mkv",
        ] {
            write_discovery_fixture(root.path(), relative);
        }
        let patterns =
            [
                crate::library::rename::episode_folder_discovery_pattern("Season {season}")
                    .unwrap(),
            ];
        for (relative, episode_folders) in [
            ("Movie Alpha", &[][..]),
            ("Movie Beta", &[][..]),
            ("Show Alpha", &patterns[..]),
        ] {
            ensure_existing_title_boundary(&root.path().join(relative), episode_folders)
                .await
                .unwrap_or_else(|error| panic!("{relative}: {error}"));
            verify_scan_boundary(
                &root.path().join(relative),
                &MediaFacet::Anime,
                ScanBoundaryOwner {
                    name: relative,
                    aliases: &[],
                    identity: BoundaryEvidence::default(),
                },
            )
            .await
            .unwrap_or_else(|error| panic!("{relative}: {error}"));
        }
        assert!(
            ensure_existing_title_boundary(&root.path().join("Mixed"), &[])
                .await
                .is_err()
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn existing_title_boundary_accepts_conventional_season_with_other_template() {
        let root = tempfile::tempdir().unwrap();
        write_discovery_fixture(root.path(), "Show/Series 1/Show.S01E01.mkv");
        write_discovery_fixture(
            root.path(),
            "Organizer/Show Two/Series 1/Show.Two.S01E01.mkv",
        );
        let patterns =
            [
                crate::library::rename::episode_folder_discovery_pattern("Arc {season:00}")
                    .unwrap(),
            ];
        ensure_existing_title_boundary(&root.path().join("Show"), &patterns)
            .await
            .unwrap();
        ensure_folder_holds_no_child_titles(&root.path().join("Show"), &patterns)
            .await
            .unwrap();
        assert!(
            ensure_existing_title_boundary(&root.path().join("Organizer"), &patterns)
                .await
                .is_err()
        );
        // Movies recognise no season folders.
        assert!(
            ensure_existing_title_boundary(&root.path().join("Show"), &[])
                .await
                .is_err()
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_owned_layouts_survive_template_changes() {
        let root = tempfile::tempdir().unwrap();
        for relative in ["Series/S01/episode.mkv", "Movie/Disc 1/movie.mkv"] {
            let path = root.path().join(relative);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"owned media").unwrap();
        }
        let policy = TitleFolderBoundaryPolicy {
            facet: MediaFacet::Series,
            stored_folders: vec![root.path().join("Series"), root.path().join("Movie")],
            other_roots: vec![],
        };
        let mut receiver =
            stream_title_folder_boundaries(root.path().into(), policy, 1, Default::default());
        let accepted = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let mut accepted = Vec::new();
            while let Some(batch) = receiver.recv().await {
                for entry in batch.unwrap() {
                    assert!(entry.rejection.is_none());
                    accepted.push(entry.path);
                }
            }
            accepted
        })
        .await
        .unwrap();
        assert_eq!(accepted.len(), 2);
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_linked_folder_is_walked_and_reported_as_linked() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("movie.mkv"), b"outside").unwrap();
        std::os::unix::fs::symlink(outside.path(), root.path().join("Linked")).unwrap();
        let policy = TitleFolderBoundaryPolicy {
            facet: MediaFacet::Movie,
            stored_folders: vec![],
            other_roots: vec![],
        };
        let mut receiver =
            stream_title_folder_boundaries(root.path().into(), policy, 1, Default::default());
        let batch = tokio::time::timeout(std::time::Duration::from_secs(30), receiver.recv())
            .await
            .unwrap()
            .unwrap()
            .unwrap();
        assert_eq!(batch.len(), 1);
        assert_eq!(batch[0].path, root.path().join("Linked"));
        assert_eq!(batch[0].rejection, None);
        // The link is resolved once by the walk, and carried to the
        // conversion so it does not resolve it again.
        assert_eq!(
            batch[0].linked,
            vec![LinkedFolder {
                path: root.path().join("Linked"),
                resolved: Some(std::fs::canonicalize(outside.path()).unwrap()),
            }]
        );
        assert!(batch[0].evidence.is_none());
        assert!(
            std::fs::symlink_metadata(root.path().join("Linked"))
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            std::fs::read(outside.path().join("movie.mkv")).unwrap(),
            b"outside"
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_owned_linked_folder_is_emitted_without_rejection() {
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        // An owned link must lead inside its root; one no title owns must
        // lead outside every root.
        write_discovery_fixture(root.path(), ".store/Linked Target/Linked.S01E01.mkv");
        write_discovery_fixture(outside.path(), "Linked Target/Linked.S01E01.mkv");
        let link = root.path().join("Network/Linked Show");
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        for owned in [true, false] {
            let _ = std::fs::remove_file(&link);
            let target = if owned {
                root.path().join(".store")
            } else {
                outside.path().to_path_buf()
            };
            std::os::unix::fs::symlink(target.join("Linked Target"), &link).unwrap();
            let mut policy = discovery_policy(MediaFacet::Series);
            if owned {
                policy.stored_folders.push(link.clone());
            }
            let entries = collect_nested_boundaries(root.path(), policy).await;
            assert_eq!(entries.len(), 1, "{entries:?}");
            assert_eq!(entries[0].path, link);
            assert!(entries[0].rejection.is_none(), "{entries:?}");
            // An owned linked folder is emitted unwalked and stays as it is;
            // one no title owns is walked and reported for conversion.
            if owned {
                assert!(entries[0].linked.is_empty());
            } else {
                assert_eq!(
                    entries[0]
                        .linked
                        .iter()
                        .map(|linked| linked.path.clone())
                        .collect::<Vec<_>>(),
                    vec![link.clone()]
                );
            }
        }
        assert_eq!(
            std::fs::read(outside.path().join("Linked Target/Linked.S01E01.mkv")).unwrap(),
            b"synthetic media"
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_boundaries_keep_siblings_separate_and_stored_depth_authoritative() {
        let root = tempfile::tempdir().unwrap();
        let paths = [
            "E/Emberfall/Emberfall.2024.mkv",
            "E/Echo/Echo.2023.mkv",
            "Legacy/movie.mkv",
            "Flat/Flat.2022.mkv",
        ];
        let mut before = Vec::new();
        for path in paths {
            let path = root.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"fixture media").unwrap();
            before.push((path.clone(), blake3::hash(&std::fs::read(path).unwrap())));
        }
        let policy = TitleFolderBoundaryPolicy {
            facet: MediaFacet::Movie,
            stored_folders: vec![root.path().join("Legacy")],
            other_roots: vec![],
        };
        let mut receiver =
            stream_title_folder_boundaries(root.path().into(), policy, 1, Default::default());
        let results = tokio::time::timeout(std::time::Duration::from_secs(30), async {
            let mut results = Vec::new();
            while let Some(batch) = receiver.recv().await {
                results.extend(batch.unwrap());
            }
            results
        })
        .await
        .unwrap();
        let mut accepted = results
            .iter()
            .filter(|entry| entry.rejection.is_none())
            .map(|entry| entry.path.strip_prefix(root.path()).unwrap().to_path_buf())
            .collect::<Vec<_>>();
        accepted.sort();
        assert_eq!(
            accepted,
            vec![
                PathBuf::from("E/Echo"),
                PathBuf::from("E/Emberfall"),
                PathBuf::from("Flat"),
                PathBuf::from("Legacy")
            ]
        );
        assert!(results.iter().all(|entry| entry.rejection.is_none()));
        for (path, hash) in before {
            assert_eq!(blake3::hash(&std::fs::read(path).unwrap()), hash);
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn nested_title_boundaries_use_conventional_seasons_and_skip_other_roots() {
        let root = tempfile::tempdir().unwrap();
        for path in [
            "E/Emberfall/Series 01/Emberfall.S01E01.mkv",
            "E/Echo/Special Episodes/Echo.S00E01.mkv",
            "Other/Hidden/movie.mkv",
        ] {
            let path = root.path().join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, b"media").unwrap();
        }
        let policy = TitleFolderBoundaryPolicy {
            facet: MediaFacet::Series,
            stored_folders: vec![],
            other_roots: vec![root.path().join("Other")],
        };
        let mut receiver =
            stream_title_folder_boundaries(root.path().into(), policy, 1, Default::default());
        let mut accepted = Vec::new();
        tokio::time::timeout(std::time::Duration::from_secs(30), async {
            while let Some(batch) = receiver.recv().await {
                accepted.extend(
                    batch
                        .unwrap()
                        .into_iter()
                        .filter(|entry| entry.rejection.is_none())
                        .map(|entry| entry.path),
                );
            }
        })
        .await
        .unwrap();
        accepted.sort();
        assert_eq!(
            accepted,
            vec![root.path().join("E/Echo"), root.path().join("E/Emberfall")]
        );
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn library_title_walk_extracts_simple_title_year_and_ids() {
        let walk = library_title_walk(
            "Correct Movie (2024) [imdb:(tt6263850)] {tmdbid=12345} tvdb://67890 2160p",
        )
        .expect("title walk");

        assert_eq!(walk.title.as_deref(), Some("Correct Movie"));
        assert_eq!(walk.year, Some(2024));
        assert_eq!(walk.imdb_id.as_deref(), Some("tt6263850"));
        assert_eq!(walk.tmdb_id.as_deref(), Some("12345"));
        assert_eq!(walk.tvdb_id.as_deref(), Some("67890"));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn library_title_walk_rejects_numeric_only_imdb_values() {
        let walk = library_title_walk("Mislabelled Movie (2024) [imdbid=438631]")
            .expect("title/year should still parse");

        assert_eq!(walk.title.as_deref(), Some("Mislabelled Movie"));
        assert_eq!(walk.year, Some(2024));
        assert_eq!(walk.imdb_id, None);
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn library_title_walk_preserves_max_inside_title() {
        let walk = library_title_walk("Sand Kettle Fury Road (2015) 2160p").expect("title walk");

        assert_eq!(walk.title.as_deref(), Some("Sand Kettle Fury Road"));
        assert_eq!(walk.year, Some(2015));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn library_title_walk_extracts_tvdb_uri_from_series_folder() {
        let walk = library_title_walk("Fathomline (2021) tvdb://366972").expect("title walk");

        assert_eq!(walk.title.as_deref(), Some("Fathomline"));
        assert_eq!(walk.year, Some(2021));
        assert_eq!(walk.tvdb_id.as_deref(), Some("366972"));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn ignored_library_dir_name_skips_mangled_short_names() {
        for name in ["D061DC~9", "ABC123~1", "abcdef~12"] {
            assert!(
                is_ignored_library_dir_name(name),
                "{name} should be ignored as a mangled short name"
            );
        }

        for name in ["Canonical Show", "Season 01", "Show~Archive", "ABCDEF"] {
            assert!(
                !is_ignored_library_dir_name(name),
                "{name} should remain a valid library directory"
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn list_child_directories_skips_library_junk_directories() {
        let dir = tempfile::tempdir().expect("tempdir");
        tokio::fs::create_dir_all(dir.path().join("Show A"))
            .await
            .expect("show a");
        tokio::fs::create_dir_all(dir.path().join("Canonical Show"))
            .await
            .expect("canonical show dir");
        tokio::fs::create_dir_all(dir.path().join("D061DC~9"))
            .await
            .expect("mangled short name dir");
        tokio::fs::create_dir_all(dir.path().join("@eaDir"))
            .await
            .expect("@eaDir");
        tokio::fs::create_dir_all(dir.path().join(".stfolder"))
            .await
            .expect(".stfolder");
        tokio::fs::create_dir_all(dir.path().join("Show A.trickplay"))
            .await
            .expect(".trickplay");

        let child_dirs = list_child_directories(dir.path())
            .await
            .expect("child dirs");

        assert_eq!(
            child_dirs,
            vec![dir.path().join("Canonical Show"), dir.path().join("Show A"),]
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn list_movie_top_level_entries_skips_junk_entries() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_discovery_fixture(dir.path(), "Movie A/Movie.A.2024.mkv");
        write_discovery_fixture(dir.path(), "Extras/Extras.2024.mkv");
        write_discovery_fixture(dir.path(), "Only Extras/Only.Extras.2024-trailer.mkv");
        std::fs::create_dir_all(dir.path().join("Empty")).unwrap();
        tokio::fs::create_dir_all(dir.path().join("Movie A"))
            .await
            .expect("movie dir");
        tokio::fs::create_dir_all(dir.path().join("@eaDir"))
            .await
            .expect("@eaDir");
        tokio::fs::create_dir_all(dir.path().join("Extras"))
            .await
            .expect("extras movie dir");
        tokio::fs::write(dir.path().join("Movie.B.2024.mkv"), b"video")
            .await
            .expect("movie file");
        tokio::fs::write(dir.path().join("Movie.B.2024-trailer.mkv"), b"video")
            .await
            .expect("movie trailer file");
        tokio::fs::write(dir.path().join(".DS_Store"), b"junk")
            .await
            .expect(".DS_Store");

        let entries = list_movie_top_level_entries(dir.path())
            .await
            .expect("movie entries");

        assert_eq!(
            entries
                .iter()
                .map(|entry| entry
                    .path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string())
                .collect::<Vec<_>>(),
            vec!["Extras".to_string(), "Movie A".to_string(),]
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn stream_movie_top_level_entries_batched_skips_extra_suffix_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        write_discovery_fixture(dir.path(), "Movie A/Movie.A.2024.mkv");
        write_discovery_fixture(dir.path(), "Only Extras/Only.Extras.2024-trailer.mkv");
        tokio::fs::create_dir_all(dir.path().join("Movie A"))
            .await
            .expect("movie dir");
        tokio::fs::write(dir.path().join("Movie.B.2024.mkv"), b"video")
            .await
            .expect("movie file");
        tokio::fs::write(dir.path().join("Movie.B.2024-trailer.mkv"), b"video")
            .await
            .expect("movie trailer file");

        let mut receiver = stream_movie_top_level_entries_batched(dir.path(), 1)
            .await
            .expect("movie entry stream");
        let mut entries = Vec::new();
        while let Some(batch) = receiver.recv().await {
            entries.extend(batch.expect("movie entry batch"));
        }

        entries.sort_by(|left, right| left.path.cmp(&right.path));
        assert_eq!(
            entries
                .iter()
                .map(|entry| entry
                    .path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .to_string())
                .collect::<Vec<_>>(),
            vec!["Movie A".to_string()]
        );
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_movie_library_subpath_allows_sample_leaf_files() {
        let root = Path::new("/library");
        let path = Path::new("/library/Movie Title/Sample.2024.BluRay.mkv");

        assert!(!should_skip_movie_library_subpath(root, path, false));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn movie_feature_media_eligibility_preserves_samples_and_extras_as_leftovers() {
        let folder = Path::new("/library/Movie Title");
        for relative in ["movie.mkv", "Short.Film.2024.MP4", "alternate.2160p.iso"] {
            assert!(
                is_movie_feature_media_candidate(folder, &folder.join(relative)),
                "{relative}"
            );
        }
        for relative in [
            "sample.mkv",
            "movie-sample-1080p.mkv",
            "movie-trailer.mkv",
            "movie-featurette.mkv",
            "extras/bonus.mkv",
            "deleted scenes/scene.mkv",
            "movie.nfo",
            "movie.en.srt",
            "poster.jpg",
        ] {
            assert!(
                !is_movie_feature_media_candidate(folder, &folder.join(relative)),
                "{relative}"
            );
        }
        assert!(!is_movie_feature_media_candidate(
            folder,
            Path::new("/library/Other/movie.mkv")
        ));
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", test)]
    fn movie_feature_media_eligibility_keeps_non_utf8_movie_identity() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let folder = Path::new("/library/Movie");
        assert!(is_movie_feature_media_candidate(
            folder,
            Path::new(OsStr::from_bytes(b"/library/Movie/feature-\xFF.mkv"))
        ));
        assert!(!is_movie_feature_media_candidate(
            folder,
            Path::new(OsStr::from_bytes(b"/library/Movie/sample-\xFF.mkv"))
        ));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_movie_library_subpath_skips_extra_suffix_leaf_files() {
        let root = Path::new("/library");

        for path in [
            Path::new("/library/Movie Title/Movie.Title-trailer.mkv"),
            Path::new("/library/Movie Title/Movie.Title-other.mkv"),
            Path::new("/library/Movie Title/Movie.Title-behindthescenes.mkv"),
            Path::new("/library/Movie Title/Movie.Title-deleted.mkv"),
            Path::new("/library/Movie Title/Movie.Title-featurette.mkv"),
            Path::new("/library/Movie Title/Movie.Title-interview.mkv"),
            Path::new("/library/Movie Title/Movie.Title-scene.mkv"),
            Path::new("/library/Movie Title/Movie.Title-short.mkv"),
        ] {
            assert!(
                should_skip_movie_library_subpath(root, path, false),
                "expected extra suffix file to be skipped: {}",
                path.display()
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_movie_library_subpath_skips_sonarr_radarr_extra_subdirectories() {
        let root = Path::new("/library");

        for path in [
            Path::new("/library/Movie Title/extras/foo.mkv"),
            Path::new("/library/Movie Title/extrafanart/foo.mkv"),
            Path::new("/library/Movie Title/backdrops/foo.mkv"),
            Path::new("/library/Movie Title/behind the scenes/foo.mkv"),
            Path::new("/library/Movie Title/deleted scenes/foo.mkv"),
            Path::new("/library/Movie Title/featurette/foo.mkv"),
            Path::new("/library/Movie Title/featurettes/foo.mkv"),
            Path::new("/library/Movie Title/interview/foo.mkv"),
            Path::new("/library/Movie Title/interviews/foo.mkv"),
            Path::new("/library/Movie Title/other/foo.mkv"),
            Path::new("/library/Movie Title/scene/foo.mkv"),
            Path::new("/library/Movie Title/scenes/foo.mkv"),
            Path::new("/library/Movie Title/sample/foo.mkv"),
            Path::new("/library/Movie Title/samples/foo.mkv"),
            Path::new("/library/Movie Title/short/foo.mkv"),
            Path::new("/library/Movie Title/shorts/foo.mkv"),
            Path::new("/library/Movie Title/theme.music/foo.mkv"),
            Path::new("/library/Movie Title/theme music/foo.mkv"),
            Path::new("/library/Movie Title/theme-music/foo.mkv"),
            Path::new("/library/Movie Title/theme_music/foo.mkv"),
            Path::new("/library/Movie Title/Trailers/foo.mkv"),
            Path::new("/library/Movie Title/Movie Trailers/foo.mkv"),
            Path::new("/library/Movie Title/12 Tides a Shore (Trailers)/foo.mkv"),
        ] {
            assert!(
                should_skip_movie_library_subpath(root, path, false),
                "expected movie extra folder to be skipped: {}",
                path.display()
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_episodic_library_subpath_skips_sonarr_radarr_extra_subdirectories() {
        let root = Path::new("/library/Anime Show");

        for path in [
            Path::new("/library/Anime Show/extras/foo.mkv"),
            Path::new("/library/Anime Show/Featurettes/foo.mkv"),
            Path::new("/library/Anime Show/Movie Trailers/foo.mkv"),
            Path::new("/library/Anime Show/12 Tides a Shore (Trailers)/foo.mkv"),
            Path::new("/library/Anime Show/theme.music/foo.mkv"),
            Path::new("/library/Anime Show/theme-music/foo.mkv"),
            Path::new("/library/Anime Show/theme_music/foo.mkv"),
        ] {
            assert!(
                should_skip_episodic_library_subpath(root, path, false),
                "expected episodic extra folder to be skipped: {}",
                path.display()
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_media_library_subpath_allows_root_named_extras() {
        let root = Path::new("/library/Extras");

        assert!(!should_skip_movie_library_subpath(
            root,
            Path::new("/library/Extras/Movie.Title.2024.mkv"),
            false,
        ));
        assert!(!should_skip_episodic_library_subpath(
            root,
            Path::new("/library/Extras/Season 1/Episode.S01E01.mkv"),
            false,
        ));
        assert!(should_skip_episodic_library_subpath(
            root,
            Path::new("/library/Extras/Season 1/Extras/Bonus.mkv"),
            false,
        ));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_episodic_library_subpath_allows_sample_leaf_files() {
        let root = Path::new("/library/Anime Show");
        let path = Path::new("/library/Anime Show/Sample.2024.BluRay.mkv");

        assert!(!should_skip_episodic_library_subpath(root, path, false));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_episodic_library_subpath_skips_extra_suffix_leaf_files() {
        let root = Path::new("/library/Anime Show");
        let path = Path::new("/library/Anime Show/Episode.S01E01-trailer.mkv");

        assert!(should_skip_episodic_library_subpath(root, path, false));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_library_subpath_for_trickplay_directories() {
        let root = Path::new("/library");
        let path = Path::new("/library/Show Name/Show.Name.S01E01.trickplay");

        assert!(should_skip_library_subpath(root, path, true));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn should_skip_arr_special_and_recycle_directories() {
        for path in [
            Path::new("/library/$RECYCLE.BIN"),
            Path::new("/library/#recycle"),
            Path::new("/library/recycler"),
            Path::new("/library/trash"),
            Path::new("/library/.Trashes"),
            Path::new("/library/System Volume Information"),
            Path::new("/library/lost+found"),
            Path::new("/library/Windows"),
            Path::new("/library/Cache"),
            Path::new("/library/.grab"),
            Path::new("/library/.AppleDouble"),
        ] {
            assert!(
                should_skip_library_top_level_entry(path, true),
                "expected special folder to be skipped: {}",
                path.display()
            );
        }

        let root = Path::new("/library");
        for path in [
            Path::new("/library/Movie Title/$RECYCLE.BIN/foo.mkv"),
            Path::new("/library/Movie Title/#recycle/foo.mkv"),
            Path::new("/library/Movie Title/lost+found/foo.mkv"),
            Path::new("/library/Movie Title/trash/foo.mkv"),
        ] {
            assert!(
                should_skip_movie_library_subpath(root, path, false),
                "expected nested special folder to be skipped: {}",
                path.display()
            );
        }
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", test)]
    fn should_not_skip_non_utf8_top_level_entries() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(b"/library/\xFFMovie.mkv"));
        assert!(!should_skip_library_top_level_entry(path, false));
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn derive_movie_probe_path_ignores_stale_folder_path_from_other_root() {
        let root = Path::new("/Volumes/Media/Movies");
        let title = Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-1".into(),
            name: "Existing Movie".into(),
            facet: MediaFacet::Movie,
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec![],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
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
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: Some("/Volumes/Archive/Movies/Existing Movie".into()),
        };
        let collections = vec![Collection {
            id: "collection-1".into(),
            title_id: title.id.clone(),
            collection_type: CollectionType::Movie,
            collection_index: "1".into(),
            label: None,
            ordered_path: Some(
                "/Volumes/Media/Movies/Existing Movie/Existing.Movie.2024.2160p.WEB-DL.mkv".into(),
            ),
            narrative_order: None,
            first_episode_number: None,
            last_episode_number: None,
            monitored: true,
            created_at: Utc::now(),
        }];

        assert_eq!(
            derive_movie_probe_path(root, &title, &collections),
            Some(PathBuf::from("/Volumes/Media/Movies/Existing Movie"))
        );
    }

    fn probes_for(folder: &Path) -> [u32; 5] {
        boundary_probes_for(folder)
    }

    fn probes_since(folder: &Path, before: [u32; 5]) -> [u32; 5] {
        let after = probes_for(folder);
        std::array::from_fn(|index| after[index] - before[index])
    }

    type BoundaryRow = (String, Option<String>, bool);

    fn boundary_rows(root: &Path, rows: &[TitleFolderBoundary]) -> Vec<BoundaryRow> {
        rows.iter()
            .map(|row| {
                (
                    row.path
                        .strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .into_owned(),
                    row.rejection.clone(),
                    row.evidence.is_some(),
                )
            })
            .collect()
    }

    fn row(path: &str, rejection: Option<&str>, evidence: bool) -> BoundaryRow {
        (path.into(), rejection.map(str::to_owned), evidence)
    }

    async fn scan_verify_outcome(
        folder: &Path,
        name: &str,
        facet: MediaFacet,
        ids: &[(&str, &str)],
    ) -> Result<(), String> {
        let title = scryer_domain::NewTitle {
            name: name.into(),
            facet,
            external_ids: ids
                .iter()
                .map(|(source, value)| scryer_domain::ExternalId::new(*source, *value))
                .collect(),
            ..Default::default()
        };
        verify_new_scan_title_boundary(folder, &title)
            .await
            .map_err(|error| {
                error
                    .validation_reason()
                    .map_or_else(|| "unreasoned".to_owned(), str::to_owned)
            })
    }

    fn write_sidecar(folder: &Path, name: &str, content: &str) {
        std::fs::create_dir_all(folder).unwrap();
        std::fs::write(folder.join(name), content).unwrap();
    }

    const SHOW_NFO_111: &str = "<tvshow><title>Show Beta</title><tvdbid>111</tvdbid></tvshow>";

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_show_with_seasons_results_and_probes() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        write_discovery_fixture(&root, "Show Alpha/Season 01/Show.Alpha.S01E01.mkv");
        write_discovery_fixture(&root, "Show Alpha/Season 02/Show.Alpha.S02E01.mkv");
        let show = root.join("Show Alpha");
        let season = show.join("Season 01");
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        assert_eq!(
            boundary_rows(&root, &rows),
            vec![row("Show Alpha", None, false)]
        );
        let discovered = (probes_for(&show), probes_for(&season));
        let before = (probes_for(&show), probes_for(&season));
        assert_eq!(
            scan_verify_outcome(&show, "Show Alpha", MediaFacet::Series, &[]).await,
            Ok(())
        );
        let verified = (
            probes_since(&show, before.0),
            probes_since(&season, before.1),
        );
        // [lstat, open, read_dir, canonicalize, follow]: the show is stamped once for
        // reusable evidence; the folded season is listed and nothing else.
        assert_eq!(discovered, ([1, 0, 1, 0, 0], [0, 0, 1, 0, 0]));
        assert_eq!(verified, ([0, 0, 1, 0, 0], [0, 0, 1, 0, 0]));
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_show_sidecars_results_and_probes() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let beta = root.join("Show Beta");
        write_discovery_fixture(&root, "Show Beta/Show.Beta.S01E01.mkv");
        write_sidecar(&beta, "tvshow.nfo", SHOW_NFO_111);
        write_sidecar(&beta, ".plexmatch", "title: Show Beta\ntvdbid: 111\n");
        let gamma = root.join("Show Gamma");
        write_discovery_fixture(&root, "Show Gamma/Season 1/Show.Gamma.S01E01.mkv");
        write_sidecar(&gamma, ".plexmatch", "title: Show Gamma\ntvdbid: 222\n");
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        let mut rows = boundary_rows(&root, &rows);
        rows.sort();
        assert_eq!(
            rows,
            vec![row("Show Beta", None, true), row("Show Gamma", None, false)]
        );
        let discovered = (probes_for(&beta), probes_for(&gamma));
        let before = (probes_for(&beta), probes_for(&gamma));
        let conflict = Err(
            crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder
                .code()
                .into(),
        );
        for (folder, name, id, expected) in [
            (&beta, "Show Beta", "111", Ok(())),
            (&beta, "Show Beta", "999", conflict.clone()),
            (&gamma, "Show Gamma", "222", Ok(())),
            (&gamma, "Show Gamma", "333", conflict.clone()),
        ] {
            assert_eq!(
                scan_verify_outcome(folder, name, MediaFacet::Series, &[("tvdb", id)]).await,
                expected,
                "{name} {id}"
            );
        }
        let verified = (
            probes_since(&beta, before.0),
            probes_since(&gamma, before.1),
        );
        // Listed sidecars are opened once each; an unread `.plexmatch` beside
        // a usable `tvshow.nfo` is stamped only for the reusable leaf.
        assert_eq!(discovered, ([2, 1, 1, 0, 0], [1, 1, 1, 0, 0]));
        assert_eq!(verified, ([0, 2, 2, 0, 0], [0, 2, 2, 0, 0]));
    }

    const PASS_WORKSPACE_NAME: &str = ".scryer-ax-0123456789abcdef";

    /// A movie library with one title folder holding `hidden`, if any.
    fn movie_library_with_hidden(hidden: Option<&str>) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(dir.path()).unwrap();
        write_discovery_fixture(&root, "Harbor Lights (2001)/Harbor.Lights.2001.mkv");
        let title = root.join("Harbor Lights (2001)");
        if let Some(hidden) = hidden {
            std::fs::create_dir(title.join(hidden)).unwrap();
        }
        (dir, root, title)
    }

    fn noted_under(root: &Path) -> Vec<PathBuf> {
        crate::import::archive_extraction::noted_pass_workspace_folders_for_test(root)
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn a_boundary_walk_notes_a_folder_holding_a_pass_workspace_and_returns_the_same_rows() {
        let mut outcomes = Vec::new();
        let mut workspace_library = None;
        // Any subfolder ends a folder's reusable leaf evidence, so the walk
        // is compared with one holding another hidden folder.
        for hidden in [Some(".synthetic-hidden"), Some(PASS_WORKSPACE_NAME)] {
            let (dir, root, title) = movie_library_with_hidden(hidden);
            let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Movie)).await;
            let verified =
                scan_verify_outcome(&title, "Harbor Lights", MediaFacet::Movie, &[]).await;
            outcomes.push((hidden, boundary_rows(&root, &rows), verified));
            if hidden == Some(PASS_WORKSPACE_NAME) {
                workspace_library = Some((dir, root, title));
            } else {
                assert!(noted_under(&root).is_empty(), "{hidden:?} notes nothing");
            }
        }
        let (_, other_rows, other_verified) = &outcomes[0];
        let (_, workspace_rows, workspace_verified) = &outcomes[1];
        assert_eq!(workspace_rows, other_rows, "the walk returns the same rows");
        assert_eq!(workspace_verified, other_verified);
        let (_dir, root, title) = workspace_library.unwrap();
        #[cfg(feature = "runtime-archives")]
        assert_eq!(noted_under(&root), vec![title]);
        #[cfg(not(feature = "runtime-archives"))]
        {
            let _ = title;
            assert!(
                noted_under(&root).is_empty(),
                "without archive support nothing is noted"
            );
        }
    }

    #[cfg_attr(unit_test_group = "4", test)]
    fn a_probe_signature_notes_a_folder_holding_a_pass_workspace_and_stays_the_same() {
        let (_dir, root, title) = movie_library_with_hidden(None);
        let without = compute_library_probe_signature_blocking(title.clone()).unwrap();
        assert!(noted_under(&root).is_empty());
        std::fs::create_dir(title.join(PASS_WORKSPACE_NAME)).unwrap();

        let with = compute_library_probe_signature_blocking(title.clone()).unwrap();

        assert_eq!(with, without, "the workspace leaves the signature alone");
        #[cfg(feature = "runtime-archives")]
        assert_eq!(noted_under(&root), vec![title]);
        #[cfg(not(feature = "runtime-archives"))]
        {
            let _ = title;
            assert!(
                noted_under(&root).is_empty(),
                "without archive support nothing is noted"
            );
        }
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_movie_nfo_results_and_probes() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let delta = root.join("Film Delta (2001)");
        write_discovery_fixture(&root, "Film Delta (2001)/Film.Delta.2001.mkv");
        write_sidecar(
            &delta,
            "movie.nfo",
            "<movie><uniqueid type=\"tmdb\">222</uniqueid></movie>",
        );
        let eta = root.join("Film Eta (2002)");
        write_discovery_fixture(&root, "Film Eta (2002)/Film.Eta.2002.mkv");
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Movie)).await;
        let mut sorted = boundary_rows(&root, &rows);
        sorted.sort();
        assert_eq!(
            sorted,
            vec![
                row("Film Delta (2001)", None, true),
                row("Film Eta (2002)", None, true)
            ]
        );
        let discovered = (probes_for(&delta), probes_for(&eta));
        let evidence = |folder: &Path| {
            rows.iter()
                .find(|row| row.path == folder)
                .and_then(|row| row.evidence.clone())
                .unwrap()
        };
        let before = (probes_for(&delta), probes_for(&eta));
        let tmdb = |value: &str| vec![scryer_domain::ExternalId::new("tmdb", value)];
        assert!(
            evidence(&delta)
                .verify(&delta, &MediaFacet::Movie, &tmdb("222"))
                .await
                .unwrap()
        );
        assert!(
            evidence(&delta)
                .verify(&delta, &MediaFacet::Movie, &tmdb("333"))
                .await
                .is_err()
        );
        assert!(
            evidence(&eta)
                .verify(&eta, &MediaFacet::Movie, &tmdb("333"))
                .await
                .unwrap()
        );
        let verified = (probes_since(&delta, before.0), probes_since(&eta, before.1));
        assert_eq!(discovered, ([1, 1, 1, 0, 0], [1, 0, 1, 0, 0]));
        // Evidence re-verification still stamps the directory and every
        // sidecar name: two checks of one folder, one of the other.
        assert_eq!(verified, ([4, 0, 0, 0, 0], [2, 0, 0, 0, 0]));
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_nested_child_title_still_refuses() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        write_discovery_fixture(&root, "Show Epsilon/Show.Epsilon.S01E01.mkv");
        write_discovery_fixture(&root, "Show Epsilon/Other Zeta/Other.Zeta.S01E01.mkv");
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        assert_eq!(
            boundary_rows(&root, &rows),
            vec![
                row("Show Epsilon/Other Zeta", None, true),
                row(
                    "Show Epsilon",
                    Some(
                        "folder contains another title boundary or an unreadable branch; select individual title folders"
                    ),
                    false
                ),
            ]
        );
        assert_eq!(
            scan_verify_outcome(
                &root.join("Show Epsilon"),
                "Show Epsilon",
                MediaFacet::Series,
                &[]
            )
            .await,
            Err(
                crate::LibraryReason::DestinationFolderContainsIndependentUnresolvedTitleBoundary
                    .code()
                    .into()
            )
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_evidence_sidecar_added_changed_removed_invalidates() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let nfo = |id: &str| format!("<movie><uniqueid type=\"tmdb\">{id}</uniqueid></movie>");
        for name in ["Film Added", "Film Changed", "Film Removed", "Film Kept"] {
            write_discovery_fixture(
                &root,
                &format!("{name}/{}.2003.mkv", name.replace(' ', ".")),
            );
        }
        for name in ["Film Changed", "Film Removed", "Film Kept"] {
            write_sidecar(&root.join(name), "movie.nfo", &nfo("123"));
        }
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Movie)).await;
        let evidence = |name: &str| {
            rows.iter()
                .find(|row| row.path == root.join(name))
                .and_then(|row| row.evidence.clone())
                .unwrap()
        };
        let (added, changed, removed, kept) = (
            evidence("Film Added"),
            evidence("Film Changed"),
            evidence("Film Removed"),
            evidence("Film Kept"),
        );
        write_sidecar(&root.join("Film Added"), "movie.nfo", &nfo("123"));
        let changed_nfo = root.join("Film Changed/movie.nfo");
        let modified = std::fs::metadata(&changed_nfo).unwrap().modified().unwrap();
        std::fs::write(&changed_nfo, nfo("456")).unwrap();
        std::fs::File::options()
            .write(true)
            .open(&changed_nfo)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(modified))
            .unwrap();
        std::fs::remove_file(root.join("Film Removed/movie.nfo")).unwrap();
        let ids = vec![scryer_domain::ExternalId::new("tmdb", "123")];
        for (name, evidence, expected) in [
            ("Film Added", &added, false),
            ("Film Changed", &changed, false),
            ("Film Removed", &removed, false),
            ("Film Kept", &kept, true),
        ] {
            assert_eq!(
                evidence
                    .verify(&root.join(name), &MediaFacet::Movie, &ids)
                    .await
                    .unwrap(),
                expected,
                "{name}"
            );
        }
    }

    /// A title folder that is itself a link is refused by any check of it
    /// but the scan that converts it.
    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn scan_verify_refuses_a_title_folder_that_is_itself_a_link() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        let outside = std::fs::canonicalize(outside.path()).unwrap();
        write_discovery_fixture(&outside, "Film Kappa (2026)/Film.Kappa.2026.mkv");
        let link = root.join("Film Kappa (2026)");
        std::os::unix::fs::symlink(outside.join("Film Kappa (2026)"), &link).unwrap();

        assert_eq!(
            scan_verify_outcome(&link, "Film Kappa", MediaFacet::Movie, &[]).await,
            Err(
                crate::LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning
                    .code()
                    .into()
            )
        );
        assert_eq!(
            linked_adoption::adopting(
                vec![linked_adoption::LinkedFolder::unresolved(link.clone())],
                &Default::default(),
                scan_verify_outcome(&link, "Film Kappa", MediaFacet::Movie, &[]),
            )
            .await
            .0,
            Ok(())
        );
        assert_eq!(
            std::fs::read_link(&link).unwrap(),
            outside.join("Film Kappa (2026)")
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_symlinks_results() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Season 1/Show.Theta.S01E01.mkv");
        write_discovery_fixture(&root, "Show Theta/Show.Theta.S02E01.mkv");
        std::os::unix::fs::symlink(
            outside.path().join("Season 1"),
            root.join("Show Theta/Season 1"),
        )
        .unwrap();
        write_discovery_fixture(&root, "Show Iota/Show.Iota.S01E01.mkv");
        std::fs::write(outside.path().join("iota.nfo"), SHOW_NFO_111).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("iota.nfo"),
            root.join("Show Iota/tvshow.nfo"),
        )
        .unwrap();
        let boundaries =
            collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        let mut rows = boundary_rows(&root, &boundaries);
        rows.sort();
        // A linked season folds into its title like a real one, and a linked
        // sidecar neither blocks its folder nor is read as its identity.
        // Evidence read through a link is never reused.
        assert_eq!(
            rows,
            vec![
                row("Show Iota", None, false),
                row("Show Theta", None, false)
            ]
        );
        let linked = |name: &str| {
            boundaries
                .iter()
                .find(|boundary| boundary.path == root.join(name))
                .unwrap()
                .linked
                .clone()
        };
        let theta_links = linked("Show Theta");
        assert_eq!(
            theta_links
                .iter()
                .map(|linked| linked.path.clone())
                .collect::<Vec<_>>(),
            vec![root.join("Show Theta/Season 1")]
        );
        assert!(linked("Show Iota").is_empty());
        // Only the scan that converts the linked season accepts it; any
        // other check of the folder refuses it.
        assert_eq!(
            scan_verify_outcome(
                &root.join("Show Theta"),
                "Show Theta",
                MediaFacet::Series,
                &[]
            )
            .await,
            Err(
                crate::LibraryReason::LinkedFolderRequiresExplicitOwnershipResolutionBeforeScanning
                    .code()
                    .into()
            )
        );
        assert_eq!(
            linked_adoption::adopting(
                theta_links,
                &Default::default(),
                scan_verify_outcome(
                    &root.join("Show Theta"),
                    "Show Theta",
                    MediaFacet::Series,
                    &[]
                ),
            )
            .await
            .0,
            Ok(())
        );
        assert_eq!(
            scan_verify_outcome(
                &root.join("Show Iota"),
                "Show Iota",
                MediaFacet::Series,
                &[("tvdb", "999")]
            )
            .await,
            Ok(())
        );
        // Nothing behind either link was changed.
        assert_eq!(
            std::fs::read(outside.path().join("Season 1/Show.Theta.S01E01.mkv")).unwrap(),
            b"synthetic media"
        );
        assert_eq!(
            std::fs::read_to_string(outside.path().join("iota.nfo")).unwrap(),
            SHOW_NFO_111
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_linked_files_are_media_evidence_with_probes() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Example.Film.Alpha.2026.1080p.mkv");
        write_discovery_fixture(outside.path(), "Fixture.Show.S01E01.mkv");
        std::fs::write(outside.path().join("movie.nfo"), "<movie/>").unwrap();
        let film = root.join("Movies/Example Film Alpha (2026)");
        std::fs::create_dir_all(&film).unwrap();
        // A link named as media is read without following it; any other
        // link is followed once to tell a linked folder from a linked file.
        std::os::unix::fs::symlink(
            outside.path().join("Example.Film.Alpha.2026.1080p.mkv"),
            film.join("Example.Film.Alpha.2026.1080p.mkv"),
        )
        .unwrap();
        std::os::unix::fs::symlink(outside.path().join("movie.nfo"), film.join("movie.nfo"))
            .unwrap();
        let before = probes_for(&film);
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Movie)).await;
        assert_eq!(
            boundary_rows(&root, &rows),
            vec![row("Movies/Example Film Alpha (2026)", None, false)]
        );
        // [lstat, open, read_dir, canonicalize, follow]: neither link is
        // followed and the media link is read by its name. The folder's
        // evidence may be reused, so the folder is stamped. A listing that
        // shows links has the linked sidecar stamped as a link, which is not
        // read; one that shows it as a plain file has it opened without
        // following, as any listed sidecar is: one round trip either way.
        let hidden = crate::disk::Disk::process()
            .listings_hide_links_at(&film)
            .await;
        assert_eq!(
            probes_since(&film, before),
            if hidden {
                [1, 1, 1, 0, 0]
            } else {
                [2, 0, 1, 0, 0]
            }
        );
        assert_eq!(
            scan_verify_outcome(&film, "Example Film Alpha", MediaFacet::Movie, &[]).await,
            Ok(())
        );

        let shows = tempfile::tempdir().unwrap();
        let shows = std::fs::canonicalize(shows.path()).unwrap();
        let season = shows.join("Fixture Show/Season 01");
        std::fs::create_dir_all(&season).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("Fixture.Show.S01E01.mkv"),
            season.join("Fixture.Show.S01E01.mkv"),
        )
        .unwrap();
        let before = probes_for(&season);
        let rows = collect_nested_boundaries(&shows, discovery_policy(MediaFacet::Series)).await;
        assert_eq!(
            boundary_rows(&shows, &rows),
            vec![row("Fixture Show", None, false)]
        );
        assert_eq!(probes_since(&season, before), [0, 0, 1, 0, 0]);
        assert_eq!(
            scan_verify_outcome(
                &shows.join("Fixture Show"),
                "Fixture Show",
                MediaFacet::Series,
                &[]
            )
            .await,
            Ok(())
        );
    }

    #[cfg(unix)]
    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_finishes_a_linked_folder_conversion_cut_short() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let outside = tempfile::tempdir().unwrap();
        write_discovery_fixture(outside.path(), "Fixture Show/Fixture.Show.S01E01.mkv");
        write_discovery_fixture(&root, "Neighbour Show/Neighbour.Show.S01E01.mkv");
        // Cut short between the renames: the folder link is set aside and
        // the filled folder has not yet taken its name.
        std::os::unix::fs::symlink(
            outside.path().join("Fixture Show"),
            root.join(".scryer-linked-aside-Fixture Show"),
        )
        .unwrap();
        let staging = root.join(".scryer-linked-staging-Fixture Show");
        std::fs::create_dir(&staging).unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("Fixture Show/Fixture.Show.S01E01.mkv"),
            staging.join("Fixture.Show.S01E01.mkv"),
        )
        .unwrap();

        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        let mut rows = boundary_rows(&root, &rows);
        rows.sort();

        assert_eq!(
            rows,
            vec![
                // The settled folder holds only links to files, so its
                // evidence is reusable like any real folder's.
                row("Fixture Show", None, true),
                row("Neighbour Show", None, true)
            ]
        );
        let mut names = std::fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        assert_eq!(names, vec!["Fixture Show", "Neighbour Show"]);
        assert!(
            std::fs::symlink_metadata(root.join("Fixture Show"))
                .unwrap()
                .is_dir()
        );
        assert_eq!(
            std::fs::read(root.join("Fixture Show/Fixture.Show.S01E01.mkv")).unwrap(),
            b"synthetic media"
        );
        assert_eq!(
            std::fs::read(root.join("Neighbour Show/Neighbour.Show.S01E01.mkv")).unwrap(),
            b"synthetic media"
        );
        assert_eq!(
            std::fs::read(outside.path().join("Fixture Show/Fixture.Show.S01E01.mkv")).unwrap(),
            b"synthetic media"
        );
    }

    #[cfg_attr(unit_test_group = "4", tokio::test)]
    async fn boundary_walk_case_variant_sidecar_follows_the_filesystem() {
        let root = tempfile::tempdir().unwrap();
        let root = std::fs::canonicalize(root.path()).unwrap();
        let kappa = root.join("Show Kappa");
        write_discovery_fixture(&root, "Show Kappa/Show.Kappa.S01E01.mkv");
        write_sidecar(&kappa, "TVSHOW.NFO", SHOW_NFO_111);
        let resolves = std::fs::symlink_metadata(kappa.join("tvshow.nfo")).is_ok();
        let rows = collect_nested_boundaries(&root, discovery_policy(MediaFacet::Series)).await;
        assert_eq!(
            boundary_rows(&root, &rows),
            vec![row("Show Kappa", None, true)]
        );
        assert_eq!(
            scan_verify_outcome(&kappa, "Show Kappa", MediaFacet::Series, &[("tvdb", "999")]).await,
            if resolves {
                Err(
                    crate::LibraryReason::MediaIdentityConflictsProposedTitleFolder
                        .code()
                        .into(),
                )
            } else {
                Ok(())
            }
        );
    }
}
