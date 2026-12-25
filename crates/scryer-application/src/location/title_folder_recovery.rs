//! Evidence-based repair of root ownership. Recovery never disposes of sources.

mod execute;
#[cfg(test)]
mod tests;

use super::model::*;
use crate::disk::{Disk, EntryKind, Mark, NameRead, PathFaultCause, PathReading, Visited};
use crate::fs_safety::{ShareUnread, settled_reading, share_failure, share_not_connected};
use crate::stored_paths::{folder_paths_match, path_to_stored_string, stored_path_to_path_buf};
use crate::title_folder_rules::{
    path_is_strictly_within, stored_path_is_inside_folder, title_folder_from_media_paths,
};
use crate::{AppError, AppResult, AppUseCase};
use scryer_domain::{LibraryRoot, Title};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

pub const RECOVERY_VERSION: &str = "title-folder-recovery-v1";
const MAX_DISCOVERY_ENTRIES: usize = 100_000;
pub const MAX_CATALOG_ROWS: usize = 250_000;
/// Name prefix of the staging copy a recovery attempt writes beside its
/// destination.
const RECOVERY_STAGING_PREFIX: &str = ".scry-rc-";
/// What releases before [`RECOVERY_STAGING_PREFIX`] wrote; still recognised.
const LEGACY_RECOVERY_STAGING_PREFIX: &str = ".scryer-recovery-";

fn is_recovery_staging_name(name: &str) -> bool {
    name.starts_with(RECOVERY_STAGING_PREFIX) || name.starts_with(LEGACY_RECOVERY_STAGING_PREFIX)
}

/// Whether a stored path passes through a same-path upgrade's staged
/// replacement or a recovery attempt's staging copy, under either spelling.
fn path_is_in_staging(path: &str) -> bool {
    path.split('/').skip(1).any(|component| {
        crate::is_upgrade_replacement_name(component) || is_recovery_staging_name(component)
    })
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoveryOwner {
    pub id: String,
    pub library_id: String,
    pub folder_path: Option<String>,
    pub revision: Option<chrono::DateTime<chrono::Utc>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoveryMedia {
    pub id: String,
    pub title_id: String,
    pub file_path: String,
    pub size_bytes: i64,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoveryCatalog {
    pub roots: Vec<LibraryRoot>,
    pub owners: Vec<RecoveryOwner>,
    pub media: Vec<RecoveryMedia>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct RecoveryFile {
    pub media: RecoveryMedia,
    pub destination: String,
    pub source_version: Option<String>,
    pub expected_hash: Option<String>,
    /// The source was missing with no full hash recorded, in a library that
    /// keeps the full-hash job off, so the destination was found by the
    /// source's file name and catalog length instead of its content.
    #[serde(default)]
    pub matched_by_name_and_size: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct RecoveryPlan {
    pub version: String,
    pub title: Title,
    pub owner_revision: Option<chrono::DateTime<chrono::Utc>>,
    pub roots: Vec<LibraryRoot>,
    pub expected_media: Vec<RecoveryMedia>,
    pub destination_root: Option<LibraryRoot>,
    pub destination: Option<String>,
    #[serde(default)]
    pub generated_destination: bool,
    pub files: Vec<RecoveryFile>,
    pub unresolved: Option<String>,
}

pub fn eligible(folder: Option<&str>, roots: &[LibraryRoot]) -> bool {
    folder
        .filter(|s| !s.trim().is_empty())
        .is_some_and(|folder| {
            roots.iter().any(|root| {
                folder_paths_match(folder, &root.path)
                    || path_is_strictly_within(&root.path, folder)
            })
        })
}

fn fail(reason: &'static str, message: impl Into<String>) -> AppError {
    AppError::validation_refused(reason, message)
}

// Filesystem and serialization diagnostics are relayed at this boundary; no
// application condition is inferred from the external sentence.
fn relay_failure(message: String) -> AppError {
    AppError::Validation(message)
}

/// A disk failure relayed in its own words, with the reason code the disk
/// gave it.
fn relay_disk_failure(error: &crate::disk::DiskError) -> AppError {
    AppError::validation_refused(error.reason(), error.to_string())
}

/// A folder that could not be listed: on a share the typed refusal, on a
/// local disk the failure in its own words.
fn relay_listing_failure(directory: &Path, error: crate::disk::DiskError) -> AppError {
    match share_failure(directory, error) {
        Ok(unread) => unread.into(),
        Err(error) => relay_failure(error.to_string()),
    }
}

/// A reading that does not say what is at a path, relayed as its reason, with
/// the reason code the reading carries: why it could not be taken, when the
/// disk said, else what it lacks.
fn unreadable(reading: PathReading) -> AppError {
    match reading
        .unreachable_cause()
        .or_else(|| reading.unknown_reason())
    {
        Some(reason) => AppError::validation_refused(reason, reading.describe_absence()),
        None => relay_failure(reading.absence().to_owned()),
    }
}

/// Up to `budget` entries of `directory` in listing order, each with what
/// `read` takes from it, reading no further than an entry `read` breaks on.
/// One more entry stops the listing with `limit`, and an entry the listing
/// failed on stops it with that failure; the stop comes back beside the
/// entries, for the caller to raise once those are done.
async fn listed<T: Send + 'static>(
    directory: &Path,
    budget: usize,
    limit: (&'static str, &'static str),
    mut read: impl FnMut(&Visited) -> ControlFlow<T, T> + Send + 'static,
) -> AppResult<(Vec<(PathBuf, T)>, AppResult<()>)> {
    let disk = Disk::process();
    let listing = directory.to_path_buf();
    let visit = disk.visit(
        directory,
        (Vec::new(), Ok(())),
        move |(entries, end), entry| {
            let entry = match entry {
                Ok(entry) if entries.len() < budget => entry,
                stopped => {
                    *end = Err(match stopped {
                        Ok(_) => fail(limit.0, limit.1),
                        Err(error) => relay_listing_failure(&listing, error),
                    });
                    return ControlFlow::Break(());
                }
            };
            let (taken, flow) = match read(&entry) {
                ControlFlow::Continue(taken) => (taken, ControlFlow::Continue(())),
                ControlFlow::Break(taken) => (taken, ControlFlow::Break(())),
            };
            entries.push((entry.into_path(), taken));
            flow
        },
    );
    visit
        .await
        .map_err(|error| relay_listing_failure(directory, error))
}

fn path_key(path: &str) -> String {
    crate::stored_paths::folder_path_identity_key(path).unwrap_or_else(|| path.to_owned())
}

fn overlaps(left: &str, right: &str) -> bool {
    folder_paths_match(left, right)
        || path_is_strictly_within(left, right)
        || path_is_strictly_within(right, left)
}

/// Shared by planning and the transactional recheck. Invalid ancestor claims
/// are not evidence that another title owns these exact files.
pub fn validate_catalog(plan: &RecoveryPlan, catalog: &RecoveryCatalog) -> AppResult<()> {
    if plan.version != RECOVERY_VERSION || plan.roots != catalog.roots {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_ROOTS_CHANGED,
            "Library roots changed; recovery needs a new plan",
        ));
    }
    let owner = catalog
        .owners
        .iter()
        .find(|o| o.id == plan.title.id)
        .ok_or_else(|| {
            fail(
                crate::error_reasons::location::RECOVERY_TITLE_NOT_FOUND,
                "The title no longer exists",
            )
        })?;
    if owner.library_id != plan.title.library_id
        || owner.folder_path != plan.title.folder_path
        || owner.revision != plan.owner_revision
    {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_OWNERSHIP_CHANGED,
            "Title ownership changed; originals preserved",
        ));
    }
    let mut media: Vec<_> = catalog
        .media
        .iter()
        .filter(|m| m.title_id == plan.title.id)
        .cloned()
        .collect();
    media.sort_by(|a, b| a.id.cmp(&b.id));
    if media != plan.expected_media {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_TRACKED_MEDIA_CHANGED,
            "Tracked media changed; originals preserved",
        ));
    }
    let destination = plan.destination.as_deref().ok_or_else(|| {
        fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_UNPROVEN,
            "No proven destination",
        )
    })?;
    let root = plan.destination_root.as_ref().ok_or_else(|| {
        fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_ROOT_UNPROVEN,
            "No proven destination root",
        )
    })?;
    if root.library_id != plan.title.library_id
        || !path_is_strictly_within(destination, &root.path)
        || eligible(Some(destination), &catalog.roots)
    {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_BOUNDARY_INVALID,
            "Recovery destination is not a valid title folder",
        ));
    }
    for other in &catalog.owners {
        if other.id != plan.title.id
            && let Some(folder) = other.folder_path.as_deref()
            && !eligible(Some(folder), &catalog.roots)
            && overlaps(destination, folder)
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_DESTINATION_OWNERSHIP_CONFLICT,
                "Another title owns an overlapping destination folder",
            ));
        }
    }
    for media in &catalog.media {
        if media.title_id != plan.title.id
            && (stored_path_is_inside_folder(destination, &media.file_path)
                || plan
                    .files
                    .iter()
                    .any(|f| folder_paths_match(&f.media.file_path, &media.file_path)))
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_FILE_OWNERSHIP_CONFLICT,
                "Another title tracks a source or destination file",
            ));
        }
        if plan
            .files
            .iter()
            .any(|f| f.media.id != media.id && folder_paths_match(&f.destination, &media.file_path))
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_DESTINATION_RECORD_CONFLICT,
                "A destination is already associated with another media record",
            ));
        }
    }
    let mut destinations = BTreeSet::new();
    for file in &plan.files {
        if !path_is_strictly_within(&file.destination, destination)
            || !destinations.insert(path_key(&file.destination))
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_DESTINATION_PATH_INVALID,
                "Recovery file destinations collide or escape the title folder",
            ));
        }
    }
    Ok(())
}

/// Whether a network share, connected now, holds `path`. Reads the mounts
/// alone.
fn on_share(path: &Path) -> bool {
    Disk::process().is_on_network_share(path)
}

/// Reject links in every existing component, including Windows junctions.
/// Missing final components are allowed only for a destination about to be created.
pub(crate) async fn inspect_path(path: &Path, allow_missing: bool) -> AppResult<()> {
    inspect(path, allow_missing).await.map(|_| ())
}

/// [`inspect_path`] of a local path whose version is read next; that read
/// inspects a path on a share itself.
async fn inspect_before_version(path: &Path) -> AppResult<()> {
    if on_share(path) {
        return Ok(());
    }
    inspect_path(path, false).await
}

/// What an inspection that refused nothing learned of the path itself.
enum Inspected {
    /// A local path; the walk keeps none of its reads.
    Local,
    /// The server says nothing is at the path, or at a folder above it.
    ShareMissing,
    ShareFound(NameRead),
}

/// Why a path on a share was not accepted.
enum ShareStop {
    /// One of its components below the start is a link.
    Link,
    Unread(ShareUnread),
}

/// Read each component of `path` below `above`, a folder on a mounted share,
/// refusing the first that is a link, and answer with the read of the last;
/// `None` when one of them is not there. The server's own folder is no link
/// of the share's, so the walk starts below it. Round trips: one per
/// component; one of `above` itself when `path` is `above`.
async fn walk_share(above: &Path, path: &Path) -> Result<Option<NameRead>, ShareStop> {
    let disk = Disk::process();
    let mut current = above.to_path_buf();
    let mut below = path
        .strip_prefix(above)
        .unwrap_or(Path::new(""))
        .components();
    let mut next = below.next();
    loop {
        if let Some(component) = next {
            current.push(component);
        }
        next = below.next();
        let read = match disk.read_name(&current).await {
            Ok(read) => read,
            Err(fault) if fault.cause() == PathFaultCause::Missing => return Ok(None),
            Err(fault) => return Err(ShareStop::Unread(ShareUnread::new(&current, fault))),
        };
        if read.kind == EntryKind::Symlink {
            return Err(ShareStop::Link);
        }
        if next.is_none() {
            return Ok(Some(read));
        }
    }
}

impl From<ShareStop> for AppError {
    fn from(stop: ShareStop) -> Self {
        match stop {
            ShareStop::Link => fail(
                crate::error_reasons::location::RECOVERY_SYMLINK_FORBIDDEN,
                "Recovery does not follow symbolic links",
            ),
            ShareStop::Unread(unread) => unread.into(),
        }
    }
}

/// Inspect `path`, on a mounted share, below `above`, a folder of the same
/// share the caller has settled. Links above it are the caller's to judge.
/// `None` when nothing is there.
pub(crate) async fn inspect_share_path_below(
    above: &Path,
    path: &Path,
) -> AppResult<Option<NameRead>> {
    Ok(walk_share(above, path).await?)
}

async fn inspect(path: &Path, allow_missing: bool) -> AppResult<Inspected> {
    if !path.is_absolute() {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_NATIVE_ABSOLUTE_PATH_REQUIRED,
            "Recovery requires an absolute native filesystem path",
        ));
    }
    let Some(share) = Disk::process().network_share_root_of(path) else {
        return inspect_local(path, allow_missing)
            .await
            .map(|()| Inspected::Local);
    };
    let is_dots = |component| {
        matches!(
            component,
            std::path::Component::ParentDir | std::path::Component::CurDir
        )
    };
    if path.components().any(is_dots) {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN,
            "Recovery does not follow dot-segment paths",
        ));
    }
    match walk_share(&share, path).await? {
        Some(read) => Ok(Inspected::ShareFound(read)),
        None if allow_missing => Ok(Inspected::ShareMissing),
        None => Err(fail(
            crate::error_reasons::location::RECOVERY_PATH_UNAVAILABLE,
            format!(
                "Recovery path is unavailable: nothing is at {}",
                path.display()
            ),
        )),
    }
}

#[allow(clippy::disallowed_methods)] // disk-guard: Windows reparse attribute
async fn inspect_local(path: &Path, allow_missing: bool) -> AppResult<()> {
    let mut current = PathBuf::new();
    for component in path.components() {
        if matches!(
            component,
            std::path::Component::ParentDir | std::path::Component::CurDir
        ) {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_DOT_SEGMENT_PATH_FORBIDDEN,
                "Recovery does not follow dot-segment paths",
            ));
        }
        current.push(component);
        // A Windows prefix alone is no folder: `C:` names the drive's current
        // folder, and `\\?\C:` the volume device, whose handle answers no
        // file information. The root after it is the first entry to read.
        if matches!(component, std::path::Component::Prefix(_)) {
            continue;
        }
        match tokio::fs::symlink_metadata(&current).await {
            Ok(meta) => {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if meta.file_attributes() & 0x400 != 0 {
                        return Err(fail(
                            crate::error_reasons::location::RECOVERY_REPARSE_POINT_FORBIDDEN,
                            "Recovery does not follow reparse points",
                        ));
                    }
                }
                if meta.file_type().is_symlink() {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_SYMLINK_FORBIDDEN,
                        "Recovery does not follow symbolic links",
                    ));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                // Nothing is known of a file whose share is not connected.
                if let Some(unread) = share_not_connected(path).await {
                    return Err(unread.into());
                }
                if allow_missing {
                    return Ok(());
                }
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_PATH_UNAVAILABLE,
                    format!("Recovery path is unavailable: {e}"),
                ));
            }
            Err(e) => {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_PATH_UNAVAILABLE,
                    format!("Recovery path is unavailable: {e}"),
                ));
            }
        }
    }
    Ok(())
}

/// The fields a recovery version puts before the file's own version: on
/// unix the device, file number and change time; on Windows the volume and
/// file index.
#[cfg(unix)]
const RECOVERY_IDENTITY_FIELDS: usize = 4;
#[cfg(not(unix))]
const RECOVERY_IDENTITY_FIELDS: usize = 2;

/// Starts the recovery version of a file on a network share; the disk
/// service's stored mark follows. No version of a local file starts so.
const SHARE_VERSION_PREFIX: &str = "share:";

/// The recovery version of a file on a share, from its inspection's own read.
/// Refused where the server gives no file number that can be told again:
/// a local file's version always carries one.
fn share_file_version(read: &NameRead) -> AppResult<String> {
    if read.kind != EntryKind::File {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_REGULAR_FILE_REQUIRED,
            "Recovery requires a regular file",
        ));
    }
    if !read.mark.still_marks(&read.mark) {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_FILE_IDENTITY_UNAVAILABLE,
            "Filesystem identity is unavailable",
        ));
    }
    Ok(format!("{SHARE_VERSION_PREFIX}{}", read.mark.to_stored()))
}

/// The mark in a share file's recovery version; `None` for a local file's.
fn share_version_mark(version: &str) -> Option<Mark> {
    Mark::from_stored(version.strip_prefix(SHARE_VERSION_PREFIX)?)
}

/// Whether a source and a destination with these versions are one file. Two
/// names of one local file read alike whole; on a share the server's file
/// numbers say it.
fn versions_name_one_file(source: &str, destination: &str) -> bool {
    source == destination
        || share_version_mark(source)
            .zip(share_version_mark(destination))
            .is_some_and(|(source, destination)| source.still_marks(&destination))
}

/// A recovery receipt's version of the regular file at `path`: its file
/// numbers, then [`super::resolution::file_version`]. The spelling is the
/// one every earlier build wrote, so receipts of either age read alike; they
/// are compared only by [`recovery_version_holds`]. The unix numbers are the
/// disk service's read, taken from the version itself.
///
/// Probes: [`inspect_path`]'s, one read of the name, and on Windows one read
/// of its file numbers. On a network share, [`inspect_path`]'s alone, and
/// the version is [`share_file_version`]'s.
async fn recovery_file_version(path: &Path) -> AppResult<String> {
    if let Inspected::ShareFound(read) = inspect(path, false).await? {
        return share_file_version(&read);
    }
    let mark = crate::disk::Disk::process()
        .fingerprint(path)
        .await
        .map_err(|reading| relay_failure(reading.absence().to_string()))?;
    if mark.kind() != Some(EntryKind::File) {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_REGULAR_FILE_REQUIRED,
            "Recovery requires a regular file",
        ));
    }
    let version = super::resolution::file_version_of(path, &mark)?;
    #[cfg(unix)]
    let identity = {
        let fields: Vec<&str> = version.split(':').collect();
        match (fields.first(), fields.get(1), fields.get(5), fields.get(6)) {
            (Some(device), Some(file), Some(changed), Some(changed_ns)) => {
                format!("{device}:{file}:{changed}:{changed_ns}")
            }
            _ => {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_FILE_IDENTITY_UNAVAILABLE,
                    "Filesystem identity is unavailable",
                ));
            }
        }
    };
    #[cfg(windows)]
    let identity = {
        let numbers = crate::disk::Disk::process()
            .windows_file_numbers(path)
            .await;
        let (volume, index) = numbers.ok_or_else(|| {
            fail(
                crate::error_reasons::location::RECOVERY_FILE_IDENTITY_UNAVAILABLE,
                "Filesystem identity is unavailable",
            )
        })?;
        format!("{volume}:{index}")
    };
    #[cfg(not(any(unix, windows)))]
    return Err(fail(
        crate::error_reasons::location::RECOVERY_FILE_IDENTITY_UNSUPPORTED,
        "Filesystem identity is unsupported",
    ));
    #[cfg(any(unix, windows))]
    Ok(format!("{identity}:{version}"))
}

/// Whether a recovery version read now, `actual`, still holds `recorded`.
/// The leading file numbers are set aside: numbers only ever say the same
/// file, never another. The file's own version is then held as every stored
/// version is, by [`super::resolution::version_still_holds`]: read whole
/// where its numbers say one file, by length and modification time where
/// they do not. A file on a share has to be the same file by its numbers and
/// read alike whole: there is no second evidence to fall back on. No probe.
pub(super) fn recovery_version_holds(actual: &str, recorded: &str) -> bool {
    if [actual, recorded]
        .iter()
        .any(|version| version.starts_with(SHARE_VERSION_PREFIX))
    {
        return share_version_mark(recorded)
            .zip(share_version_mark(actual))
            .is_some_and(|(then, now)| {
                then.still_marks(&now) && then.compare(&now).is_untouched()
            });
    }
    let own_version = |version: &'_ str| -> Option<String> {
        let mut fields = version.splitn(RECOVERY_IDENTITY_FIELDS + 1, ':');
        for _ in 0..RECOVERY_IDENTITY_FIELDS {
            fields.next()?;
        }
        fields.next().map(str::to_string)
    };
    match (own_version(actual), own_version(recorded)) {
        (Some(actual), Some(recorded)) => {
            super::resolution::version_still_holds(&actual, &recorded)
        }
        _ => false,
    }
}

/// Whether the file at `path`, read now, still holds the recovery version
/// `recorded`; see [`recovery_version_holds`]. Probes:
/// [`recovery_file_version`]'s.
pub(super) async fn recovery_file_holds(path: &Path, recorded: &str) -> AppResult<bool> {
    Ok(recovery_version_holds(
        &recovery_file_version(path).await?,
        recorded,
    ))
}

fn unambiguous_layout(folder: &str, media: &str) -> bool {
    let folder = stored_path_to_path_buf(folder);
    let media = stored_path_to_path_buf(media);
    let Some(parent) = media.parent() else {
        return false;
    };
    if parent == folder {
        return true;
    }
    if parent.parent() != Some(folder.as_path()) {
        return false;
    }
    let Some(name) = parent.file_name().and_then(|n| n.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower == "specials"
        || lower
            .strip_prefix("season ")
            .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn external_ids_match(title: &Title, ids: &[(&str, Option<String>)]) -> bool {
    let mut matched = false;
    for (source, value) in ids {
        let Some(value) = value else { continue };
        let known: Vec<_> = title
            .external_ids
            .iter()
            .filter(|id| {
                id.source.eq_ignore_ascii_case(source)
                    && crate::normalize::external_id_kind_fits_facet(id, &title.facet)
            })
            .collect();
        if known.is_empty() {
            continue;
        }
        if known.iter().any(|id| id.value.eq_ignore_ascii_case(value)) {
            matched = true;
        } else {
            return false;
        }
    }
    matched
}

async fn folder_matches(title: &Title, path: &Path) -> AppResult<bool> {
    folder_identity_matches(title, path, false).await
}

/// `path` was inspected by the caller, or listed as a folder.
async fn folder_identity_matches(
    title: &Title,
    path: &Path,
    require_consistency: bool,
) -> AppResult<bool> {
    let parsed = crate::library_filename_parser::parse_library_filename(
        &crate::library_filename_parser::LibraryFilenameParseInput::title_folder(path),
    );
    // The scan takes a folder's ids from its title walk, so an id only the walk
    // reads counts here too.
    let walk = parsed.query_evidence.file_walk.unwrap_or_default();
    let parsed = parsed.parsed_release;
    let mut ids = vec![
        ("tvdb", parsed.tvdb_id.or(walk.tvdb_id)),
        ("tmdb", parsed.tmdb_id.or(walk.tmdb_id)),
        ("imdb", parsed.imdb_id.or(walk.imdb_id)),
    ];
    let mut identity_errors = Vec::new();
    for name in ["tvshow.nfo", "movie.nfo"] {
        let file = path.join(name);
        let content: AppResult<Option<String>> = async {
            let reading = settled_reading(&file).await?;
            match reading.exists() {
                Some(true)
                    if reading.is(EntryKind::File)
                        && reading.size().is_some_and(|len| len <= 1024 * 1024) =>
                {
                    // On a share the caller inspected the folder, and the
                    // reading says the name itself is no link.
                    if !on_share(&file) {
                        inspect_path(&file, false).await?;
                    }
                    Disk::process()
                        .read_to_string(&file)
                        .await
                        .map(Some)
                        .map_err(|e| relay_failure(e.to_string()))
                }
                Some(true) => Err(fail(
                    crate::error_reasons::location::RECOVERY_IDENTITY_SIDECAR_INVALID,
                    "Identity sidecar is unsupported or too large",
                )),
                Some(false) => Ok(None),
                None => Err(unreadable(reading)),
            }
        }
        .await;
        match content {
            Ok(Some(content)) => {
                let meta = crate::nfo::parse_nfo(&content);
                ids.extend([
                    ("tvdb", meta.tvdb_id),
                    ("tmdb", meta.tmdb_id),
                    ("imdb", meta.imdb_id),
                ]);
            }
            Ok(None) => {}
            Err(error) => identity_errors.push(error),
        }
    }
    let relevant = require_consistency
        || ids
            .iter()
            .any(|id| external_ids_match(title, std::slice::from_ref(id)));
    if let Some(error) = identity_errors.into_iter().next() {
        return if relevant { Err(error) } else { Ok(false) };
    }
    // Two sources naming different IDs are ambiguous even when one matches.
    for source in ["tvdb", "tmdb", "imdb"] {
        let values: BTreeSet<_> = ids
            .iter()
            .filter(|(s, _)| *s == source)
            .filter_map(|(_, v)| v.as_deref())
            .collect();
        if values.len() > 1 {
            return if relevant {
                Err(fail(
                    crate::error_reasons::location::RECOVERY_IDENTITY_EVIDENCE_CONFLICT,
                    "Folder identity evidence conflicts",
                ))
            } else {
                Ok(false)
            };
        }
    }
    if require_consistency
        && ids.iter().any(|(source, value)| {
            value.as_ref().is_some_and(|value| {
                let known: Vec<_> = title
                    .external_ids
                    .iter()
                    .filter(|id| {
                        id.source.eq_ignore_ascii_case(source)
                            && crate::normalize::external_id_kind_fits_facet(id, &title.facet)
                    })
                    .collect();
                !known.is_empty() && !known.iter().any(|id| id.value.eq_ignore_ascii_case(value))
            })
        })
    {
        return Err(fail(
            crate::error_reasons::location::RECOVERY_FOLDER_TITLE_IDENTITY_MISMATCH,
            "Tracked folder identity contradicts the title",
        ));
    }
    Ok(external_ids_match(title, &ids))
}

/// The version of a planned source that is there with its catalog length;
/// `None` when the disk or the server says it is gone, and an error when
/// neither is known.
async fn planned_source_version(source: &Path, size: u64) -> AppResult<Option<String>> {
    let changed = || {
        fail(
            crate::error_reasons::location::RECOVERY_SOURCE_CHANGED,
            "Source size or type changed",
        )
    };
    if on_share(source) {
        return match inspect(source, true).await? {
            Inspected::ShareFound(read) if read.kind != EntryKind::File || read.size != size => {
                Err(changed())
            }
            Inspected::ShareFound(read) => share_file_version(&read).map(Some),
            Inspected::ShareMissing => Ok(None),
            // The share was disconnected between the two looks at the mounts.
            Inspected::Local => Err(fail(
                crate::error_reasons::location::RECOVERY_PATH_UNAVAILABLE,
                "Recovery path is unavailable",
            )),
        };
    }
    let reading = settled_reading(source).await?;
    match reading.exists() {
        Some(true) => {
            inspect_path(source, false).await?;
            if !reading.is(EntryKind::File) || reading.size() != Some(size) {
                return Err(changed());
            }
            recovery_file_version(source).await.map(Some)
        }
        Some(false) => Ok(None),
        None => Err(unreadable(reading)),
    }
}

/// What is at a generated destination; `None` when the disk or the server
/// says nothing is. On a share this is an inspection of the path too.
async fn generated_destination_kind(path: &Path) -> AppResult<Option<EntryKind>> {
    if on_share(path) {
        match inspect(path, true).await? {
            Inspected::ShareFound(read) => return Ok(Some(read.kind)),
            Inspected::ShareMissing => return Ok(None),
            Inspected::Local => {}
        }
    }
    let reading = settled_reading(path).await?;
    match reading.exists() {
        Some(false) => Ok(None),
        Some(true) => Ok(reading.kind()),
        None => Err(unreadable(reading)),
    }
}

/// What identifies a missing source's file in the destination.
enum MissingSourceMatch<'a> {
    /// Its recorded full hash; every file of its length is read.
    FullHash(&'a str),
    /// Its file name, for a library that keeps the full-hash job off and
    /// recorded no hash. Nothing is read.
    Name(&'a std::ffi::OsStr),
}

async fn locate_hashed_destination(
    folder: &Path,
    size: u64,
    wanted: MissingSourceMatch<'_>,
    recycle: Option<&str>,
) -> AppResult<PathBuf> {
    let mut pending = vec![folder.to_path_buf()];
    let mut found = None;
    let mut seen = 0usize;
    // A share's listing says what each entry is and how long it is, so only
    // the first folder is inspected there.
    let listing_answers = on_share(folder);
    while let Some(directory) = pending.pop() {
        if !listing_answers || directory == folder {
            inspect_path(&directory, false).await?;
        }
        let limit = (
            crate::error_reasons::location::RECOVERY_CONTENT_DISCOVERY_LIMIT_REACHED,
            "Content discovery limit reached",
        );
        let budget = MAX_DISCOVERY_ENTRIES - seen;
        let (entries, end) = listed(&directory, budget, limit, move |entry| {
            ControlFlow::Continue(listing_answers.then(|| (entry.kind(), entry.len())))
        })
        .await?;
        seen += entries.len();
        for (path, facts) in entries {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            if name == ".scryer-recycle"
                || name == crate::ARCHIVE_EXTRACTION_DIR_NAME
                || crate::is_upgrade_replacement_name(&name)
                || is_recovery_staging_name(&name)
            {
                continue;
            }
            if recycle
                .is_some_and(|r| stored_path_is_inside_folder(r, &path_to_stored_string(&path)))
            {
                continue;
            }
            let (kind, length) = match facts {
                Some((kind, length)) => {
                    let kind = kind.map_err(|error| relay_disk_failure(&error))?;
                    if kind == EntryKind::Symlink {
                        return Err(ShareStop::Link.into());
                    }
                    let length = length.map_err(|error| relay_disk_failure(&error))?;
                    (Some(kind), Some(length))
                }
                None => {
                    inspect_path(&path, false).await?;
                    let reading = settled_reading(&path).await?;
                    if reading.exists().is_none() {
                        return Err(unreadable(reading));
                    }
                    (reading.kind(), reading.size())
                }
            };
            if kind == Some(EntryKind::Directory) {
                pending.push(path);
                continue;
            }
            if kind != Some(EntryKind::File) || length != Some(size) {
                continue;
            }
            let hash = match wanted {
                MissingSourceMatch::Name(wanted_name) => {
                    if path.file_name() == Some(wanted_name) {
                        if found.is_some() {
                            return Err(fail(
                                crate::error_reasons::location::RECOVERY_DESTINATION_NAME_SIZE_AMBIGUOUS,
                                "Multiple destination files match the missing source's name and size",
                            ));
                        }
                        found = Some(path);
                    }
                    continue;
                }
                MissingSourceMatch::FullHash(hash) => hash,
            };
            // The disk hash service reads the candidate whole through one
            // handle and tells a file that changed while it was read; file
            // numbers take no part. Probes: its own, one stat when a hash it
            // keeps still fits and an open, two stats of the handle and the
            // whole read otherwise.
            let proof = match Disk::process()
                .full_hash(crate::disk::HashAsk::new(&path))
                .await
            {
                crate::disk::FullHashAnswer::Changed => {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_DESTINATION_CHANGED,
                        "Destination changed during content discovery",
                    ));
                }
                answer => match answer.into_known() {
                    Some(known) => known,
                    None => {
                        return Err(fail(
                            crate::error_reasons::location::RECOVERY_PATH_UNAVAILABLE,
                            format!(
                                "Recovery path is unavailable: {} could not be read whole",
                                path.display()
                            ),
                        ));
                    }
                },
            };
            if proof.blake3 == hash {
                if found.is_some() {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_DESTINATION_HASH_AMBIGUOUS,
                        "Multiple destination files match the missing source hash",
                    ));
                }
                found = Some(path);
            }
        }
        end?;
    }
    found.ok_or_else(|| match wanted {
        MissingSourceMatch::FullHash(_) => fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_HASH_NOT_FOUND,
            "No destination matches the missing source's full-content hash",
        ),
        MissingSourceMatch::Name(_) => fail(
            crate::error_reasons::location::RECOVERY_DESTINATION_NAME_SIZE_NOT_FOUND,
            "No destination file has the missing source's name and size",
        ),
    })
}

impl AppUseCase {
    pub(crate) async fn plan_title_folder_recovery(
        &self,
        title: &Title,
    ) -> AppResult<RecoveryPlan> {
        let catalog = self
            .services
            .library
            .location_operations
            .recovery_catalog()
            .await?;
        let mut expected_media: Vec<_> = catalog
            .media
            .iter()
            .filter(|m| m.title_id == title.id)
            .cloned()
            .collect();
        expected_media.sort_by(|a, b| a.id.cmp(&b.id));
        let mut plan = RecoveryPlan {
            version: RECOVERY_VERSION.into(),
            title: title.clone(),
            owner_revision: catalog
                .owners
                .iter()
                .find(|o| o.id == title.id)
                .and_then(|o| o.revision),
            roots: catalog.roots.clone(),
            expected_media,
            destination_root: None,
            destination: None,
            generated_destination: false,
            files: Vec::new(),
            unresolved: None,
        };
        if let Err(error) = self.populate_recovery_plan(&mut plan, &catalog).await {
            plan.unresolved = Some(error.to_string());
            plan.files.clear();
        }
        Ok(plan)
    }

    async fn populate_recovery_plan(
        &self,
        plan: &mut RecoveryPlan,
        catalog: &RecoveryCatalog,
    ) -> AppResult<()> {
        if !eligible(plan.title.folder_path.as_deref(), &catalog.roots) {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_ROOT_CORRUPTION_REQUIRED,
                "Title ownership is not a root corruption case",
            ));
        }
        if let Some(reason) = self.active_work_blocking_a_move(&plan.title).await? {
            return Err(fail(crate::error_reasons::location::OWNERSHIP_BUSY, reason));
        }
        let roots: Vec<_> = catalog
            .roots
            .iter()
            .filter(|r| r.library_id == plan.title.library_id)
            .cloned()
            .collect();
        if roots.is_empty() {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_ROOTS_REQUIRED,
                "Title library has no configured roots",
            ));
        }
        let tracked = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&plan.title.id)
            .await?;
        let custom_recycle = self
            .read_setting_string_value_for_scope(
                crate::SETTINGS_SCOPE_MEDIA,
                "recycle_bin.path",
                None,
            )
            .await?;
        let live: Vec<_> = tracked
            .iter()
            .filter(|m| {
                let path = m.file_path.replace('\\', "/");
                !path.contains("/.scryer-recycle/")
                    && !path_is_in_staging(&path)
                    && !custom_recycle
                        .as_ref()
                        .is_some_and(|r| stored_path_is_inside_folder(r, &m.file_path))
            })
            .collect();
        let root_paths: Vec<_> = roots.iter().map(|r| r.path.clone()).collect();
        let implied =
            title_folder_from_media_paths(&root_paths, live.iter().map(|m| m.file_path.as_str()));
        let mut candidates = BTreeMap::<String, String>::new();
        if let Some(implied) = implied
            && live
                .iter()
                .all(|m| unambiguous_layout(&implied, &m.file_path))
        {
            let folder = stored_path_to_path_buf(&implied);
            if on_share(&folder) {
                inspect_path(&folder, true).await?;
            }
            folder_identity_matches(&plan.title, &folder, true).await?;
            candidates.insert(path_key(&implied), implied);
        }
        let mut seen = 0usize;
        for root in &roots {
            let path = stored_path_to_path_buf(&root.path);
            inspect_path(&path, false).await?;
            let limit = (
                crate::error_reasons::location::RECOVERY_FOLDER_DISCOVERY_LIMIT_REACHED,
                "Folder discovery limit reached; no automatic repair",
            );
            let budget = MAX_DISCOVERY_ENTRIES - seen;
            let entries = listed(&path, budget, limit, |entry| match entry.kind() {
                Ok(kind) => ControlFlow::Continue(Ok(kind)),
                Err(error) => ControlFlow::Break(Err(error)),
            });
            let (entries, end) = entries.await?;
            seen += entries.len();
            for (folder, kind) in entries {
                if kind.map_err(|error| relay_failure(error.to_string()))? != EntryKind::Directory {
                    continue;
                }
                let stored = path_to_stored_string(&folder);
                let name = folder.file_name().unwrap_or_default();
                let name = name.to_string_lossy().to_ascii_lowercase();
                // Scryer's own working folders, under the long or short spelling.
                if name.starts_with(".scryer-")
                    || name.starts_with(".scry-")
                    || custom_recycle.as_ref().is_some_and(|recycle| {
                        folder_paths_match(recycle, &stored)
                            || stored_path_is_inside_folder(recycle, &stored)
                    })
                {
                    continue;
                }
                // On a share the root was inspected and its listing says this
                // is a folder and no link.
                if !on_share(&folder) {
                    inspect_path(&folder, false).await?;
                }
                if folder_matches(&plan.title, &folder).await? {
                    let folder = path_to_stored_string(&folder);
                    candidates.insert(path_key(&folder), folder);
                }
            }
            end?;
        }
        if candidates.len() > 1 {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_FOLDER_IDENTITY_AMBIGUOUS,
                "Multiple folders identify this title",
            ));
        }
        let destination = if let Some(folder) = candidates.into_values().next() {
            folder
        } else {
            plan.generated_destination = true;
            if live.is_empty() {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_FOLDER_OWNERSHIP_UNPROVEN,
                    "No media or exact-ID folder establishes ownership",
                ));
            }
            let root = roots
                .iter()
                .find(|r| r.id == plan.title.root_folder_id)
                .ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_SELECTED_ROOT_NOT_FOUND,
                        "Selected root is missing; no default-root substitution",
                    )
                })?;
            let corrupt = plan.title.folder_path.as_deref().unwrap_or_default();
            if !path_is_strictly_within(&root.path, corrupt)
                && !folder_paths_match(&root.path, corrupt)
            {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_SELECTED_ROOT_OUTSIDE_ANCESTOR,
                    "Selected root is not below the corrupt ancestor",
                ));
            }
            for media in &live {
                let source = stored_path_to_path_buf(&media.file_path);
                let parent = source.parent().ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_MEDIA_PARENT_REQUIRED,
                        "Media has no parent folder",
                    )
                })?;
                if !folder_paths_match(&path_to_stored_string(parent), corrupt) {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_MEDIA_NOT_LOOSE_AT_ANCESTOR,
                        "Media is not loose at the corrupt ancestor",
                    ));
                }
            }
            let template = self.title_folder_template_for(&plan.title.facet).await?;
            path_to_stored_string(crate::library::rename::configured_title_folder_path(
                &root.path,
                &plan.title,
                &template,
                plan.title.year,
            ))
        };
        if custom_recycle
            .as_ref()
            .is_some_and(|recycle| overlaps(&destination, recycle))
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_RECYCLE_STORAGE_OVERLAP,
                "Recovery destination overlaps configured recycle storage",
            ));
        }
        let root = roots
            .iter()
            .filter(|r| path_is_strictly_within(&destination, &r.path))
            .max_by_key(|r| r.path.len())
            .ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_DESTINATION_OUTSIDE_LIBRARY,
                    "Destination is outside the title library",
                )
            })?;
        plan.destination = Some(destination.clone());
        plan.destination_root = Some(root.clone());
        if let Some(previous) = self
            .services
            .library
            .location_operations
            .get_location_operation_plan_json(&plan.operation_id())
            .await?
        {
            let previous: RecoveryPlan = serde_json::from_str(&previous)
                .map_err(|error| relay_failure(error.to_string()))?;
            if previous.generated_destination && previous.destination == plan.destination {
                plan.generated_destination = true;
            }
        }
        let destination_path = stored_path_to_path_buf(&destination);
        inspect_path(&destination_path, true).await?;
        let mut full_hash_backfill_on: Option<bool> = None;
        for media in live {
            let source = stored_path_to_path_buf(&media.file_path);
            let mut target = if stored_path_is_inside_folder(&destination, &media.file_path) {
                source.clone()
            } else {
                let parent = source.parent().ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_SOURCE_PARENT_UNAVAILABLE,
                        "Source parent is unavailable",
                    )
                })?;
                if !folder_paths_match(
                    &path_to_stored_string(parent),
                    plan.title.folder_path.as_deref().unwrap_or_default(),
                ) {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_SOURCE_LOCATION_UNPROVEN,
                        "Tracked source is neither in the proven folder nor loose at the corrupt ancestor",
                    ));
                }
                destination_path.join(source.file_name().ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_SOURCE_FILENAME_REQUIRED,
                        "Source filename is unavailable",
                    )
                })?)
            };
            let source_version =
                planned_source_version(&source, media.size_bytes.max(0) as u64).await?;
            let expected_hash = media
                .content_hashes
                .as_ref()
                .filter(|h| h.hash_computed_at.is_some())
                .map(|h| h.full_blake3.clone());
            let mut matched_by_name_and_size = false;
            if source_version.is_none() && expected_hash.is_none() {
                // A library that keeps the full-hash job off records no hash
                // for a file nothing else read whole; its missing sources are
                // found by name and length. Elsewhere a hash is required.
                let backfill_on = match full_hash_backfill_on {
                    Some(on) => on,
                    None => {
                        let on = self
                            .library_full_hash_backfill_enabled(std::slice::from_ref(
                                &plan.title.library_id,
                            ))
                            .await?
                            .get(&plan.title.library_id)
                            .copied()
                            .unwrap_or(true);
                        full_hash_backfill_on = Some(on);
                        on
                    }
                };
                if backfill_on {
                    return Err(fail(
                        crate::error_reasons::location::RECOVERY_SOURCE_FULL_HASH_REQUIRED,
                        "Missing source has no attested full hash",
                    ));
                }
                let name = source.file_name().ok_or_else(|| {
                    fail(
                        crate::error_reasons::location::RECOVERY_SOURCE_FILENAME_REQUIRED,
                        "Source filename is unavailable",
                    )
                })?;
                target = locate_hashed_destination(
                    &destination_path,
                    media.size_bytes.max(0) as u64,
                    MissingSourceMatch::Name(name),
                    custom_recycle.as_deref(),
                )
                .await?;
                matched_by_name_and_size = true;
            } else if source_version.is_none() {
                target = locate_hashed_destination(
                    &destination_path,
                    media.size_bytes.max(0) as u64,
                    MissingSourceMatch::FullHash(expected_hash.as_deref().ok_or_else(|| {
                        fail(
                            crate::error_reasons::location::RECOVERY_FULL_HASH_REQUIRED,
                            "Missing full hash",
                        )
                    })?),
                    custom_recycle.as_deref(),
                )
                .await?;
            }
            plan.files.push(RecoveryFile {
                media: RecoveryMedia {
                    id: media.id.clone(),
                    title_id: media.title_id.clone(),
                    file_path: media.file_path.clone(),
                    size_bytes: media.size_bytes,
                },
                destination: path_to_stored_string(target),
                source_version,
                expected_hash,
                matched_by_name_and_size,
            });
        }
        validate_catalog(plan, catalog)?;
        self.validate_generated_recovery_destination(plan).await
    }

    pub(super) async fn validate_generated_recovery_destination(
        &self,
        plan: &RecoveryPlan,
    ) -> AppResult<()> {
        let destination = plan.destination.as_deref().ok_or_else(|| {
            fail(
                crate::error_reasons::location::RECOVERY_DESTINATION_NOT_FOUND,
                "Recovery destination missing",
            )
        })?;
        if self
            .read_setting_string_value_for_scope(
                crate::SETTINGS_SCOPE_MEDIA,
                "recycle_bin.path",
                None,
            )
            .await?
            .as_ref()
            .is_some_and(|recycle| overlaps(destination, recycle))
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_RECYCLE_STORAGE_OVERLAP,
                "Recovery destination overlaps configured recycle storage",
            ));
        }
        if !plan.generated_destination {
            return Ok(());
        }
        let path = stored_path_to_path_buf(destination);
        match generated_destination_kind(&path).await? {
            None => return Ok(()),
            Some(EntryKind::Directory) => {}
            Some(_) => {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_GENERATED_DESTINATION_NOT_DIRECTORY,
                    "Generated destination is not a directory",
                ));
            }
        }
        // On a share the kind came from an inspection.
        let shared = on_share(&path);
        if !shared {
            inspect_path(&path, false).await?;
        }
        let store = &self.services.library.location_operations;
        let previous = store
            .get_location_operation_plan_json(&plan.operation_id())
            .await?
            .ok_or_else(|| {
                fail(
                    crate::error_reasons::location::RECOVERY_GENERATED_DESTINATION_UNCLAIMED,
                    "Generated destination already exists without ownership evidence",
                )
            })?;
        let previous: RecoveryPlan =
            serde_json::from_str(&previous).map_err(|error| relay_failure(error.to_string()))?;
        if !previous.generated_destination
            || previous.operation_id() != plan.operation_id()
            || previous.destination.as_deref() != Some(destination)
        {
            return Err(fail(
                crate::error_reasons::location::RECOVERY_GENERATED_DESTINATION_IDENTITY_MISMATCH,
                "Generated destination is not this recovery's recorded folder",
            ));
        }
        let mut allowed: BTreeSet<_> = plan
            .files
            .iter()
            .map(|file| path_key(&file.destination))
            .collect();
        allowed.extend(
            store
                .recovery_staging_paths(&plan.operation_id())
                .await?
                .into_iter()
                .map(|path| path_key(&path)),
        );
        let limit = (
            crate::error_reasons::location::RECOVERY_DESTINATION_INVENTORY_LIMIT_REACHED,
            "Generated destination inventory limit exceeded",
        );
        // Reading stops at the first entry that is not one of this recovery's files.
        let (entries, end) = listed(
            &path,
            MAX_DISCOVERY_ENTRIES,
            limit,
            move |entry| match entry.kind() {
                Ok(EntryKind::File)
                    if allowed.contains(&path_key(&path_to_stored_string(entry.path()))) =>
                {
                    ControlFlow::Continue(Ok(true))
                }
                Ok(_) => ControlFlow::Break(Ok(false)),
                Err(error) => ControlFlow::Break(Err(error)),
            },
        )
        .await?;
        for (entry_path, owned) in entries {
            if !shared {
                inspect_path(&entry_path, false).await?;
            }
            if !owned.map_err(|error| relay_failure(error.to_string()))? {
                return Err(fail(
                    crate::error_reasons::location::RECOVERY_DESTINATION_UNRELATED_CONTENT,
                    "Generated destination contains unrelated content; ownership remains unresolved",
                ));
            }
        }
        end
    }
}
