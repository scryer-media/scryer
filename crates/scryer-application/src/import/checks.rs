//! Pre-import validation pipeline.
//!
//! Each check is a pure function that returns [`ImportVerdict`].
//! `run_import_checks` executes them in order and short-circuits on the first
//! `Reject`.

use std::path::{Path, PathBuf};

use crate::disk::{Disk, PathReading};
use crate::release_parser::ParsedReleaseMetadata;
use crate::types::TitleMediaFile;

/// Outcome of a single import check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportVerdict {
    Accept,
    Reject {
        reason: String,
        code: ImportCheckCode,
    },
}

impl ImportVerdict {
    pub fn is_accept(&self) -> bool {
        matches!(self, Self::Accept)
    }
}

/// Stable reason for an import-check rejection.
///
/// The string representation is persisted with import artifacts, but import
/// behavior must branch on this enum so additions remain exhaustive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportCheckCode {
    InvalidExtension,
    SampleFile,
    SampleDirectory,
    StillUnpacking,
    DuplicateFile,
    InsufficientDiskSpace,
}

impl ImportCheckCode {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::InvalidExtension => "invalid_extension",
            Self::SampleFile => "sample_file",
            Self::SampleDirectory => "sample_directory",
            Self::StillUnpacking => "still_unpacking",
            Self::DuplicateFile => "duplicate_file",
            Self::InsufficientDiskSpace => "insufficient_disk_space",
        }
    }

    pub const fn is_duplicate_file(self) -> bool {
        matches!(self, Self::DuplicateFile)
    }
}

impl std::fmt::Display for ImportCheckCode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// All inputs needed by the check pipeline.
pub struct ImportCheckContext<'a> {
    pub source_path: &'a Path,
    pub dest_path: &'a Path,
    pub source_size: u64,
    pub import_mode: scryer_domain::ImportMode,
    pub parsed: &'a ParsedReleaseMetadata,
    pub existing_files: &'a [TitleMediaFile],
    /// Set only when a content probe qualified the extensionless source as
    /// video, so it may lack a known video extension. Every other check still
    /// runs.
    pub content_qualified_video: bool,
}

const DISK_SPACE_RESERVE_BYTES: u64 = 500 * 1024 * 1024;

fn disk_space_verdict(available: u64, source_size: u64) -> ImportVerdict {
    let required = u128::from(source_size) + u128::from(DISK_SPACE_RESERVE_BYTES);
    if u128::from(available) < required {
        ImportVerdict::Reject {
            reason: format!(
                "insufficient disk space: {:.1} GB available, need {:.1} GB",
                available as f64 / 1_073_741_824.0,
                required as f64 / 1_073_741_824.0,
            ),
            code: ImportCheckCode::InsufficientDiskSpace,
        }
    } else {
        ImportVerdict::Accept
    }
}

fn disk_space_verdict_for_measurement(available: Option<u64>, source_size: u64) -> ImportVerdict {
    available
        .map(|available| disk_space_verdict(available, source_size))
        .unwrap_or(ImportVerdict::Accept)
}

fn destination_directory(dest_path: &Path) -> &Path {
    match dest_path.parent() {
        Some(parent) if parent.is_empty() => Path::new("."),
        Some(parent) => parent,
        None => dest_path,
    }
}

fn available_disk_space(path: &Path) -> std::io::Result<u64> {
    Ok(crate::disk::capacity::StorageCapacity::process()
        .refresh_blocking(path)?
        .available_bytes)
}

/// Prove a same-sized destination holds the source's bytes, through the disk
/// service at the operator's verification depth: at full depth both are read
/// whole, otherwise their sampled head and tail. Runs on the blocking pool.
fn files_have_identical_contents(
    source_path: &Path,
    dest_path: &Path,
    depth: crate::disk::Depth,
) -> bool {
    Disk::process().check_blocking(source_path, dest_path, depth) == crate::disk::Check::Same
}

// ── Individual checks ────────────────────────────────────────────────────────

/// Reject files with extensions outside the known video set, unless a content
/// probe qualified the source as video.
pub fn check_valid_extension(ctx: &ImportCheckContext<'_>) -> ImportVerdict {
    if ctx.content_qualified_video || scryer_domain::is_standalone_video_file(ctx.source_path) {
        ImportVerdict::Accept
    } else {
        let ext = ctx
            .source_path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("<none>")
            .to_string();
        ImportVerdict::Reject {
            reason: format!("unsupported extension: {ext}"),
            code: ImportCheckCode::InvalidExtension,
        }
    }
}

/// Reject files that look like samples (name contains "sample" or parent dir
/// is "sample"/"samples").
pub fn check_not_sample(ctx: &ImportCheckContext<'_>) -> ImportVerdict {
    let filename = ctx
        .source_path
        .file_stem()
        .map_or_default(|s| s.to_string_lossy().into_owned())
        .to_ascii_lowercase();

    if filename.contains("sample") {
        return ImportVerdict::Reject {
            reason: "filename contains 'sample'".into(),
            code: ImportCheckCode::SampleFile,
        };
    }

    // Parent directory named "sample" or "samples"
    if let Some(parent) = ctx.source_path.parent() {
        let dir_name = parent
            .file_name()
            .map_or_default(|s| s.to_string_lossy().into_owned())
            .to_ascii_lowercase();
        if dir_name == "sample" || dir_name == "samples" {
            return ImportVerdict::Reject {
                reason: "file is inside a sample directory".into(),
                code: ImportCheckCode::SampleDirectory,
            };
        }
    }

    ImportVerdict::Accept
}

/// Reject files that are still being unpacked by a download client.
pub fn check_not_unpacking(ctx: &ImportCheckContext<'_>) -> ImportVerdict {
    let path_str = ctx.source_path.to_string_lossy();

    // Active-download markers
    for marker in &[".!qB", ".part", "._unpack"] {
        if path_str.ends_with(marker) {
            return ImportVerdict::Reject {
                reason: format!("file has active-download marker: {marker}"),
                code: ImportCheckCode::StillUnpacking,
            };
        }
    }

    // Check for sibling marker files (e.g. foo.mkv.!qB alongside foo.mkv)
    if let Some(file_name) = ctx.source_path.file_name()
        && let Some(parent) = ctx.source_path.parent()
    {
        for marker in &[".!qB", ".part", "._unpack"] {
            let mut marker_name = file_name.to_os_string();
            marker_name.push(marker);
            let marker_path = parent.join(marker_name);
            if Disk::process().follow_blocking(&marker_path).exists() == Some(true) {
                return ImportVerdict::Reject {
                    reason: format!("sibling marker file exists: {}", marker_path.display()),
                    code: ImportCheckCode::StillUnpacking,
                };
            }
        }
    }

    ImportVerdict::Accept
}

/// Skip a destination only when its same-sized contents are identical, at
/// the operator's verification `depth`.
pub fn check_not_already_imported(
    ctx: &ImportCheckContext<'_>,
    depth: crate::disk::Depth,
) -> ImportVerdict {
    // A run that failed after it placed its file, before the catalog
    // recorded it, leaves that file at the destination. Whatever the import
    // mode, a destination no catalog row holds, of any title, slot or role,
    // goes to the importer, which adopts it as this import's result only when
    // its content is the source's at the operator's verification depth, and
    // refuses a different file with a reason of its own. A destination a row
    // already holds is a duplicate here; the runner adds that row.
    //
    // Rows are matched by exact path, and a case- or normalization-
    // insensitive volume opens a row's file under another spelling too. So
    // a destination no row holds is adopted only when its folder lists its
    // name byte for byte as spelled; one the folder lists in another
    // spelling may be a row's file, and is judged as one held: a duplicate
    // when its content is the source's. One listing of the destination's
    // folder, only for a destination that is there and no row holds.
    let held = ctx
        .existing_files
        .iter()
        .any(|file| Path::new(&file.file_path) == ctx.dest_path);
    let disk = Disk::process();
    let PathReading::Known { len, .. } = disk.follow_blocking(ctx.dest_path) else {
        return ImportVerdict::Accept;
    };
    if !held {
        match disk.listed_as_spelled_blocking(ctx.dest_path) {
            Ok(true) => return ImportVerdict::Accept,
            Ok(false) => {}
            Err(error) => tracing::debug!(
                dest = %ctx.dest_path.display(),
                reason = error.reason(),
                "the import destination's folder could not be listed; it is not adopted"
            ),
        }
    }
    let existing_size = len.unwrap_or(0);

    // Files of other lengths hold other content: that is answered here
    // rather than by reading both whole at full depth.
    if existing_size == ctx.source_size
        && files_have_identical_contents(ctx.source_path, ctx.dest_path, depth)
    {
        ImportVerdict::Reject {
            reason: format!(
                "destination exists with identical contents ({} bytes)",
                ctx.source_size
            ),
            code: ImportCheckCode::DuplicateFile,
        }
    } else {
        // Different size → allow (will be handled as upgrade or overwrite)
        ImportVerdict::Accept
    }
}

/// Which volume an import's destination is on. Blocked imports waiting for
/// room on the same volume are one incident, so two destinations compare equal
/// here only when they draw on the same free space.
#[derive(Clone, Debug, PartialEq, Eq)]
enum DestinationVolume {
    /// A local disk, by its raw device number.
    #[cfg_attr(not(unix), allow(dead_code))]
    Device(u64),
    /// A network share Scryer reaches itself, by where it is mounted.
    Share(PathBuf),
    /// The platform gave no volume identity; the title's root stands in.
    Unknown,
}

impl DestinationVolume {
    // disk-guard: the volume key is the raw device number, which owner readings
    // keep opaque and drop entirely on filesystems that report a zero inode.
    #[allow(clippy::disallowed_methods)]
    fn of(path: &Path) -> Self {
        // The mount table answers for a share, with no call to its server.
        if let Some(root) = Disk::process().network_share_root_of(path) {
            return Self::Share(root);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::MetadataExt;
            std::fs::metadata(path).map_or(Self::Unknown, |metadata| Self::Device(metadata.dev()))
        }
        #[cfg(not(unix))]
        Self::Unknown
    }

    /// The incident's stored key. None when the title's root has to stand in.
    fn incident_key(&self) -> Option<String> {
        match self {
            Self::Device(device) => Some(format!("device:{device}")),
            Self::Share(root) => Some(format!("share:{}", root.to_string_lossy())),
            Self::Unknown => None,
        }
    }
}

/// Free bytes at the destination, and the volume they were measured on.
type SpaceReading = (u64, DestinationVolume);

/// Reject if available disk space is insufficient.
///
/// Requires at least `source_size + 500 MB` free on the destination volume.
fn measured_disk_space(ctx: &ImportCheckContext<'_>) -> (ImportVerdict, Option<SpaceReading>) {
    let target_dir = destination_directory(ctx.dest_path);
    let disk = Disk::process();
    let stat_path = disk
        .nearest_existing_blocking(target_dir)
        .unwrap_or(target_dir);
    let available = match available_disk_space(stat_path) {
        Ok(available) => Some(available),
        Err(error) => {
            tracing::debug!(
                path = %stat_path.display(),
                %error,
                "unable to query available import destination space"
            );
            None
        }
    };
    let identity = available.map(|available| (available, DestinationVolume::of(stat_path)));
    (
        disk_space_verdict_for_measurement(available, ctx.source_size),
        identity,
    )
}

// ── Pipeline ─────────────────────────────────────────────────────────────────

/// Run all pre-import checks in order. Short-circuits on the first `Reject`.
#[cfg(test)]
pub fn run_import_checks(ctx: &ImportCheckContext<'_>) -> ImportVerdict {
    run_observed_checks(ctx, crate::disk::Depth::Quick).0
}

fn run_observed_checks(
    ctx: &ImportCheckContext<'_>,
    depth: crate::disk::Depth,
) -> (ImportVerdict, Option<SpaceReading>) {
    run_checks_with_measurement(ctx, depth, measured_disk_space)
}

/// `run_observed_checks` on the blocking pool: the checks stat the source,
/// the destination and its volume, and may compare file contents.
async fn run_observed_checks_off_runtime(
    ctx: &ImportCheckContext<'_>,
    depth: crate::disk::Depth,
) -> (ImportVerdict, Option<SpaceReading>) {
    let source_path = ctx.source_path.to_path_buf();
    let dest_path = ctx.dest_path.to_path_buf();
    let source_size = ctx.source_size;
    let import_mode = ctx.import_mode;
    let parsed = ctx.parsed.clone();
    let existing_files = ctx.existing_files.to_vec();
    let content_qualified_video = ctx.content_qualified_video;
    let span = tracing::Span::current();
    match tokio::task::spawn_blocking(move || {
        span.in_scope(|| {
            run_observed_checks(
                &ImportCheckContext {
                    source_path: &source_path,
                    dest_path: &dest_path,
                    source_size,
                    import_mode,
                    parsed: &parsed,
                    existing_files: &existing_files,
                    content_qualified_video,
                },
                depth,
            )
        })
    })
    .await
    {
        Ok(result) => result,
        Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
        // The blocking pool refused the task (runtime shutting down).
        Err(_) => run_observed_checks(ctx, depth),
    }
}

fn run_checks_with_measurement(
    ctx: &ImportCheckContext<'_>,
    depth: crate::disk::Depth,
    measure: impl FnOnce(&ImportCheckContext<'_>) -> (ImportVerdict, Option<SpaceReading>),
) -> (ImportVerdict, Option<SpaceReading>) {
    let checks: &[fn(&ImportCheckContext<'_>) -> ImportVerdict] = &[
        // Active-download suffixes change the apparent extension, so this
        // transient check must run before extension validation.
        check_not_unpacking,
        check_valid_extension,
        check_not_sample,
    ];

    for check in checks {
        let verdict = check(ctx);
        if !verdict.is_accept() {
            return (verdict, None);
        }
    }

    let (verdict, measurement) = measure(ctx);
    if !verdict.is_accept() {
        return (verdict, measurement);
    }
    (check_not_already_imported(ctx, depth), measurement)
}

/// Observation and retirement read `client_type` from different records, so
/// fold its casing and padding here; otherwise a retire keyed `"NZBGet"` would
/// miss an incident observed as `"nzbget"`.
#[expect(
    clippy::disallowed_methods,
    reason = "a stored key, matched against keys written earlier; pinned by a golden test"
)]
pub(crate) fn space_job_key(
    client_type: &str,
    client_id: &str,
    item_id: &str,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    let client_type = client_type.trim().to_ascii_lowercase();
    // serde_json on purpose: a stored key, matched against keys written
    // earlier; pinned by a golden test.
    Ok(serde_json::to_string(&(client_type, client_id, item_id))?)
}

#[expect(
    clippy::disallowed_methods,
    reason = "a stored key, matched against keys written earlier; pinned by a golden test"
)]
fn space_path_key(path: &std::path::Path) -> Result<String, crate::helpers::IdentityEncodeError> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        // serde_json on purpose: a stored key, matched against keys written
        // earlier; pinned by a golden test.
        Ok(serde_json::to_string(
            &path.as_os_str().encode_wide().collect::<Vec<_>>(),
        )?)
    }
    #[cfg(not(windows))]
    {
        // serde_json on purpose: a stored key, matched against keys written
        // earlier; pinned by a golden test.
        Ok(serde_json::to_string(path.as_os_str().as_encoded_bytes())?)
    }
}

/// The key of one source file's membership in a disk-space incident.
#[expect(
    clippy::disallowed_methods,
    reason = "a stored key, matched against keys written earlier; pinned by a golden test"
)]
fn space_member_key(
    job_key: &str,
    source_path: &std::path::Path,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    // serde_json on purpose: a stored key, matched against keys written
    // earlier; pinned by a golden test.
    Ok(serde_json::to_string(&(
        job_key,
        space_path_key(source_path)?,
    ))?)
}

/// The job key of a disk-space incident for an import with no download job.
fn manual_space_job_key(
    source_path: &std::path::Path,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    Ok(format!("manual:{}", space_path_key(source_path)?))
}

fn normalized_space_root(root: &std::path::Path) -> String {
    use std::path::Component;
    let absolute = Disk::process()
        .canonicalize_blocking(root)
        .or_else(|_| std::path::absolute(root))
        .unwrap_or_else(|_| root.to_path_buf());
    let mut normalized = std::path::PathBuf::new();
    for component in absolute.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(
                    normalized.components().next_back(),
                    Some(Component::Normal(_))
                ) {
                    normalized.pop();
                } else if !normalized.has_root() {
                    normalized.push(component.as_os_str());
                }
            }
            _ => normalized.push(component.as_os_str()),
        }
    }
    let root = normalized.to_string_lossy().into_owned();
    #[cfg(windows)]
    let root = root.replace('/', "\\").to_lowercase();
    format!("root:{root}")
}

pub(crate) async fn retire_space_blocks(
    app: &crate::AppUseCase,
    source: &crate::ClientJobLocator,
    download_id: Option<&scryer_domain::download_identity::DownloadId>,
) {
    let Some(client_id) = source.client_id.as_deref() else {
        return;
    };
    let job_key = match space_job_key(&source.client_type, client_id, &source.item_id) {
        Ok(job_key) => job_key,
        Err(error) => {
            tracing::warn!(%error, "unable to key import disk-space incident retirement");
            return;
        }
    };
    let update = scryer_domain::import_space::SpaceIncidentUpdate::Retired {
        job_key,
        download_id: download_id.map(ToString::to_string),
    };
    if let Err(error) = app
        .services
        .events
        .domain_events
        .update_import_space_incident(update)
        .await
    {
        tracing::warn!(%error, "unable to retire import disk-space incident membership");
    }
}

/// The title's rows the checks see, with the catalog row that holds the
/// destination added when it belongs elsewhere: another title, another slot,
/// or a role the caller did not pass. A destination any row holds is never
/// adopted as an earlier run's uncataloged copy. A lookup that fails counts
/// as held. None when the caller's rows already hold the destination or no
/// row does. One indexed lookup of the destination's path.
async fn destination_rows(
    app: &crate::AppUseCase,
    ctx: &ImportCheckContext<'_>,
) -> Option<Vec<TitleMediaFile>> {
    if ctx
        .existing_files
        .iter()
        .any(|file| Path::new(&file.file_path) == ctx.dest_path)
    {
        return None;
    }
    let stored = crate::stored_paths::path_to_stored_string(ctx.dest_path);
    let row = match app
        .services
        .library
        .media_files
        .get_media_file_by_path(&stored)
        .await
    {
        Ok(row) => row?,
        Err(error) => {
            tracing::warn!(
                dest = %ctx.dest_path.display(),
                %error,
                "whether a catalog row holds the import destination could not be read; it counts as held"
            );
            TitleMediaFile {
                file_path: stored,
                ..Default::default()
            }
        }
    };
    let mut rows = ctx.existing_files.to_vec();
    rows.push(row);
    Some(rows)
}

/// The operator's verification setting as the disk service's depth: one read
/// of the setting, made when the returned future is awaited.
pub(crate) async fn verification_disk_depth(app: &crate::AppUseCase) -> crate::disk::Depth {
    crate::location::verify::disk_depth(app.resolve_verification_depth().await)
}

/// Observability is best effort and never changes an admission decision.
pub(crate) async fn run_import_checks_and_report(
    app: &crate::AppUseCase,
    ctx: &ImportCheckContext<'_>,
    completed: Option<&scryer_domain::CompletedDownload>,
    title: &scryer_domain::Title,
) -> ImportVerdict {
    use scryer_domain::import_space::{SpaceIncidentUpdate, SpaceMeasurement};
    let held = destination_rows(app, ctx).await;
    let ctx = &ImportCheckContext {
        existing_files: held.as_deref().unwrap_or(ctx.existing_files),
        ..*ctx
    };
    let depth = verification_disk_depth(app).await;
    let (verdict, measured) = run_observed_checks_off_runtime(ctx, depth).await;
    if let Some((available_bytes, volume)) = measured {
        let destination = destination_directory(ctx.dest_path)
            .to_string_lossy()
            .into_owned();
        let destination_key = if let Some(key) = volume.incident_key() {
            key
        } else {
            let root = match app.title_root_folder_path_override(title).await {
                Ok(root) => root,
                Err(error) => {
                    tracing::warn!(%error, "unable to identify import space incident root");
                    return verdict;
                }
            };
            normalized_space_root(std::path::Path::new(&root))
        };
        let keys = completed
            .map_or_else(
                || manual_space_job_key(ctx.source_path),
                |job| {
                    space_job_key(
                        &job.client_type,
                        &job.client_id,
                        &job.download_client_item_id,
                    )
                },
            )
            .and_then(|job_key| {
                let member_key = space_member_key(&job_key, ctx.source_path)?;
                Ok((job_key, member_key))
            });
        let (job_key, member_key) = match keys {
            Ok(keys) => keys,
            Err(error) => {
                tracing::warn!(%error, "unable to key import disk-space observation");
                return verdict;
            }
        };
        let update = SpaceIncidentUpdate::Observed {
            member_key,
            job_key,
            download_id: completed.and_then(|job| job.download_id.clone()),
            measurement: SpaceMeasurement {
                destination_key,
                destination,
                available_bytes,
                required_bytes: u128::from(ctx.source_size) + u128::from(DISK_SPACE_RESERVE_BYTES),
            },
            blocked: matches!(
                verdict,
                ImportVerdict::Reject {
                    code: ImportCheckCode::InsufficientDiskSpace,
                    ..
                }
            ),
        };
        match app
            .services
            .events
            .domain_events
            .update_import_space_incident(update)
            .await
        {
            Ok(events) => {
                for event in events {
                    app.publish_stored_domain_event(&event).await;
                }
            }
            Err(error) => tracing::warn!(%error, "unable to persist import disk-space observation"),
        }
    }
    verdict
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;
    use crate::release_parser::parse_release_metadata;
    use std::assert_matches;
    use std::path::PathBuf;

    #[test]
    fn space_job_key_folds_client_type_case_and_padding() {
        let observed = space_job_key("nzbget", "client-1", "item-7").unwrap();
        assert_eq!(
            space_job_key(" NZBGet ", "client-1", "item-7").unwrap(),
            observed
        );
        assert_ne!(
            space_job_key("nzbget", "client-1", "ITEM-7").unwrap(),
            observed
        );
        assert_ne!(
            space_job_key("nzbget", "Client-1", "item-7").unwrap(),
            observed
        );
    }

    fn dummy_ctx<'a>(
        source: &'a Path,
        dest: &'a Path,
        source_size: u64,
        parsed: &'a ParsedReleaseMetadata,
        existing_files: &'a [TitleMediaFile],
    ) -> ImportCheckContext<'a> {
        ImportCheckContext {
            source_path: source,
            dest_path: dest,
            source_size,
            import_mode: scryer_domain::ImportMode::HardlinkOrCopy,
            parsed,
            existing_files,
            content_qualified_video: false,
        }
    }

    #[test]
    fn valid_extension_accepts_mkv() {
        let parsed = parse_release_metadata("Movie.2024.1080p.BluRay.x264");
        let src = PathBuf::from("/tmp/Movie.2024.1080p.BluRay.x264.mkv");
        let dst = PathBuf::from("/data/Movie (2024)/Movie.2024.1080p.BluRay.x264.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(check_valid_extension(&ctx).is_accept());
    }

    #[test]
    fn valid_extension_accepts_strm() {
        let parsed = parse_release_metadata("Movie.2024.1080p.BluRay.x264");
        let src = PathBuf::from("/tmp/Movie.2024.1080p.BluRay.x264.strm");
        let dst = PathBuf::from("/data/Movie (2024)/Movie.2024.1080p.BluRay.x264.strm");
        let ctx = dummy_ctx(&src, &dst, 1_024, &parsed, &[]);
        assert!(check_valid_extension(&ctx).is_accept());
    }

    #[test]
    fn valid_extension_rejects_txt() {
        let parsed = parse_release_metadata("readme");
        let src = PathBuf::from("/tmp/readme.txt");
        let dst = PathBuf::from("/data/readme.txt");
        let ctx = dummy_ctx(&src, &dst, 100, &parsed, &[]);
        assert!(!check_valid_extension(&ctx).is_accept());
    }

    #[test]
    fn valid_extension_accepts_extensionless_source_only_when_content_qualified() {
        let parsed = parse_release_metadata("dXRUKoYEAJ58jradJdxMKKxgczVTvt");
        let src = PathBuf::from("/tmp/dXRUKoYEAJ58jradJdxMKKxgczVTvt");
        let dst = PathBuf::from("/data/Show/Season 01/Show - S01E01.mkv");
        let mut ctx = dummy_ctx(&src, &dst, 32 * 1024 * 1024, &parsed, &[]);
        assert_eq!(
            run_import_checks(&ctx),
            ImportVerdict::Reject {
                reason: "unsupported extension: <none>".into(),
                code: ImportCheckCode::InvalidExtension,
            }
        );

        ctx.content_qualified_video = true;
        assert!(check_valid_extension(&ctx).is_accept());
        let sample_src = PathBuf::from("/tmp/sample/dXRUKoYEAJ58jradJdxMKKxgczVTvt");
        ctx.source_path = &sample_src;
        assert_matches!(
            run_import_checks(&ctx),
            ImportVerdict::Reject {
                code: ImportCheckCode::SampleDirectory,
                ..
            }
        );
    }

    #[test]
    fn sample_detected_in_filename() {
        let parsed = parse_release_metadata("sample-movie");
        let src = PathBuf::from("/tmp/sample-movie.mkv");
        let dst = PathBuf::from("/data/movie.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(!check_not_sample(&ctx).is_accept());
    }

    #[cfg(unix)]
    #[test]
    fn sample_detected_in_non_utf8_filename() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let parsed = parse_release_metadata("sample-movie");
        let src = PathBuf::from(OsStr::from_bytes(b"/tmp/\xFFsample-movie.mkv"));
        let dst = PathBuf::from("/data/movie.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(!check_not_sample(&ctx).is_accept());
    }

    #[test]
    fn sample_detected_in_parent_dir() {
        let parsed = parse_release_metadata("movie");
        let src = PathBuf::from("/tmp/Sample/movie.mkv");
        let dst = PathBuf::from("/data/movie.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(!check_not_sample(&ctx).is_accept());
    }

    #[test]
    fn unpacking_marker_rejects() {
        let parsed = parse_release_metadata("movie");
        let src = PathBuf::from("/tmp/movie.mkv.!qB");
        let dst = PathBuf::from("/data/movie.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert_matches!(
            run_import_checks(&ctx),
            ImportVerdict::Reject {
                code: ImportCheckCode::StillUnpacking,
                ..
            }
        );
    }

    #[test]
    fn sibling_unpacking_marker_rejects_with_the_same_typed_code() {
        let temp = tempfile::tempdir().expect("create temp directory");
        let parsed = parse_release_metadata("movie");
        let src = temp.path().join("movie.mkv");
        let marker = temp.path().join("movie.mkv.!qB");
        std::fs::write(&marker, "active").expect("write sibling marker");
        let dst = temp.path().join("destination.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);

        assert_matches!(
            run_import_checks(&ctx),
            ImportVerdict::Reject {
                code: ImportCheckCode::StillUnpacking,
                ..
            }
        );
    }

    #[test]
    fn clean_file_passes_unpacking() {
        let parsed = parse_release_metadata("movie");
        let src = PathBuf::from("/tmp/movie.mkv");
        let dst = PathBuf::from("/data/movie.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(check_not_unpacking(&ctx).is_accept());
    }

    fn cataloged(path: &Path) -> TitleMediaFile {
        TitleMediaFile {
            id: "cataloged-file".to_string(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: 5,
            ..Default::default()
        }
    }

    /// A destination the catalog does not hold reaches the importer in every
    /// mode, which adopts it only when its content is the source's; one the
    /// catalog holds with the source's content is a duplicate.
    #[test]
    fn uncataloged_destination_reaches_content_verification_in_every_mode() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("destination.mkv");
        std::fs::write(&source, b"video").unwrap();
        std::fs::write(&dest, b"video").unwrap();
        let parsed = parse_release_metadata("movie");
        for mode in [
            scryer_domain::ImportMode::HardlinkOrCopy,
            scryer_domain::ImportMode::Move,
        ] {
            let mut ctx = dummy_ctx(&source, &dest, 5, &parsed, &[]);
            ctx.import_mode = mode;
            assert!(
                check_not_already_imported(&ctx, crate::disk::Depth::Quick).is_accept(),
                "{mode:?}"
            );
        }

        let rows = [cataloged(&dest)];
        for mode in [
            scryer_domain::ImportMode::HardlinkOrCopy,
            scryer_domain::ImportMode::Move,
        ] {
            let mut ctx = dummy_ctx(&source, &dest, 5, &parsed, &rows);
            ctx.import_mode = mode;
            assert_matches!(
                check_not_already_imported(&ctx, crate::disk::Depth::Quick),
                ImportVerdict::Reject {
                    code: ImportCheckCode::DuplicateFile,
                    ..
                },
                "{mode:?}"
            );
        }
        assert_eq!(std::fs::read(&dest).unwrap(), b"video");
        assert_eq!(std::fs::read(&source).unwrap(), b"video");
    }

    /// A destination its folder lists only in another spelling may be an
    /// existing row's file opened through a case-insensitive volume: it is
    /// not sent to adoption, and is judged as a held destination, a
    /// duplicate when its content is the source's, at either depth. Where
    /// the volume tells the spellings apart nothing is there and the import
    /// goes ahead as for an empty destination. Nothing is changed.
    #[test]
    fn a_destination_listed_only_in_another_spelling_is_not_adopted() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.mkv");
        let listed = dir.path().join("Destination.mkv");
        let respelled = dir.path().join("destination.mkv");
        std::fs::write(&source, b"video").unwrap();
        std::fs::write(&listed, b"video").unwrap();
        let parsed = parse_release_metadata("movie");
        let insensitive = std::fs::metadata(&respelled).is_ok();
        for depth in [crate::disk::Depth::Quick, crate::disk::Depth::Full] {
            // The spelling the folder lists is adopted.
            let ctx = dummy_ctx(&source, &listed, 5, &parsed, &[]);
            assert!(check_not_already_imported(&ctx, depth).is_accept());
            let ctx = dummy_ctx(&source, &respelled, 5, &parsed, &[]);
            if insensitive {
                assert_matches!(
                    check_not_already_imported(&ctx, depth),
                    ImportVerdict::Reject {
                        code: ImportCheckCode::DuplicateFile,
                        ..
                    },
                    "{depth:?}"
                );
            } else {
                assert!(check_not_already_imported(&ctx, depth).is_accept());
            }
        }
        assert_eq!(std::fs::read(&listed).unwrap(), b"video");
        assert_eq!(std::fs::read(&source).unwrap(), b"video");
    }

    #[test]
    fn same_sized_different_content_is_not_treated_as_duplicate() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source.mkv");
        let dest = dir.path().join("destination.mkv");
        std::fs::write(&source, b"av1!").unwrap();
        std::fs::write(&dest, b"h264").unwrap();
        let parsed = parse_release_metadata("movie");
        let ctx = dummy_ctx(&source, &dest, 4, &parsed, &[]);

        assert!(check_not_already_imported(&ctx, crate::disk::Depth::Quick).is_accept());
    }

    #[test]
    fn pipeline_accepts_clean_file() {
        let parsed = parse_release_metadata("Movie.2024.1080p.BluRay.x264");
        let src = PathBuf::from("/tmp/Movie.2024.1080p.BluRay.x264.mkv");
        let dst = PathBuf::from("/nonexistent/Movie (2024)/Movie.2024.1080p.BluRay.x264.mkv");
        let ctx = dummy_ctx(&src, &dst, 1_000_000, &parsed, &[]);
        assert!(run_import_checks(&ctx).is_accept());
    }

    #[test]
    fn disk_space_accepts_exact_requirement() {
        let source_size = 1_000_000;
        let available = source_size + DISK_SPACE_RESERVE_BYTES;
        assert!(disk_space_verdict(available, source_size).is_accept());
    }

    #[test]
    fn disk_space_zero_length_source_still_requires_reserve() {
        assert!(disk_space_verdict(DISK_SPACE_RESERVE_BYTES, 0).is_accept());
        assert_matches!(
            disk_space_verdict(DISK_SPACE_RESERVE_BYTES - 1, 0),
            ImportVerdict::Reject {
                code: ImportCheckCode::InsufficientDiskSpace,
                ..
            }
        );
    }

    #[test]
    fn disk_space_query_failure_is_non_blocking() {
        assert!(disk_space_verdict_for_measurement(None, u64::MAX).is_accept());
    }

    #[test]
    #[cfg(unix)]
    fn import_space_members_preserve_non_utf8_path_identity() {
        use std::os::unix::ffi::OsStrExt;
        let first = std::path::Path::new(std::ffi::OsStr::from_bytes(b"episode-\xff.mkv"));
        let second = std::path::Path::new(std::ffi::OsStr::from_bytes(b"episode-\xfe.mkv"));
        assert_eq!(first.to_string_lossy(), second.to_string_lossy());
        assert_ne!(
            space_path_key(first).unwrap(),
            space_path_key(second).unwrap()
        );
    }

    #[test]
    fn import_space_root_groups_equivalent_missing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("missing-library");
        assert_eq!(
            normalized_space_root(&root),
            normalized_space_root(&root.join("nested").join("..").join("."))
        );
        assert_ne!(
            normalized_space_root(&root),
            normalized_space_root(&dir.path().join("other"))
        );
    }

    #[test]
    fn import_space_unknown_measurement_cannot_report_recovery() {
        let dir = tempfile::tempdir().unwrap();
        let parsed = parse_release_metadata("Show.S01E01");
        let src = dir.path().join("episode.mkv");
        let dest = dir.path().join("destination.mkv");
        let ctx = dummy_ctx(&src, &dest, 5, &parsed, &[]);
        let (verdict, measurement) =
            run_checks_with_measurement(&ctx, crate::disk::Depth::Quick, |_| {
                (ImportVerdict::Accept, None)
            });
        assert!(verdict.is_accept());
        assert!(measurement.is_none());
    }

    #[test]
    fn import_space_pass_is_observed_even_when_a_later_check_rejects() {
        let dir = tempfile::tempdir().unwrap();
        let parsed = parse_release_metadata("Show.S01E01");
        let src = dir.path().join("episode.mkv");
        let dest = dir.path().join("destination.mkv");
        std::fs::write(&src, b"video").unwrap();
        std::fs::write(&dest, b"video").unwrap();
        let rows = [cataloged(&dest)];
        let ctx = dummy_ctx(&src, &dest, 5, &parsed, &rows);
        let (verdict, measurement) =
            run_checks_with_measurement(&ctx, crate::disk::Depth::Quick, |_| {
                (
                    ImportVerdict::Accept,
                    Some((123, DestinationVolume::Device(7))),
                )
            });
        assert_matches!(
            verdict,
            ImportVerdict::Reject {
                code: ImportCheckCode::DuplicateFile,
                ..
            }
        );
        assert_eq!(measurement, Some((123, DestinationVolume::Device(7))));
        assert_eq!(std::fs::read(&dest).unwrap(), b"video");
    }

    fn measured_volume(dest: &Path) -> DestinationVolume {
        let parsed = parse_release_metadata("Fixture.Movie.2000");
        let source = Path::new("/fixture/Fixture.Movie.2000.mkv");
        let ctx = dummy_ctx(source, dest, 5, &parsed, &[]);
        let (_, measured) = measured_disk_space(&ctx);
        measured.expect("free space is measured").1
    }

    #[test]
    fn a_share_destination_is_one_volume_and_no_other() {
        let first = crate::disk::test_support::TestShare::mount();
        let second = crate::disk::test_support::TestShare::mount();
        let local = tempfile::tempdir().unwrap();
        first.put_folder("movies/Fixture Movie (2000)");
        second.put_folder("movies/Fixture Movie (2000)");

        // The folder is there for one destination and not yet for the other.
        let there = measured_volume(&first.path("movies/Fixture Movie (2000)/Fixture Movie.mkv"));
        let not_yet = measured_volume(&first.path("movies/Fixture Movie (2001)/Fixture Movie.mkv"));
        assert_eq!(there, DestinationVolume::Share(first.root().to_path_buf()));
        assert_eq!(there, not_yet);
        assert_eq!(there.incident_key(), not_yet.incident_key());

        let other = measured_volume(&second.path("movies/Fixture Movie (2000)/Fixture Movie.mkv"));
        assert_ne!(there, other);
        assert_ne!(there.incident_key(), other.incident_key());

        let on_disk = measured_volume(&local.path().join("Fixture Movie.mkv"));
        assert_ne!(there, on_disk);
        assert_ne!(there.incident_key(), on_disk.incident_key());
    }

    #[test]
    fn naming_a_share_destinations_volume_asks_its_server_nothing() {
        let share = crate::disk::test_support::TestShare::mount();
        share.put_folder("movies");
        share.reset_calls();
        assert_eq!(
            DestinationVolume::of(&share.path("movies")),
            DestinationVolume::Share(share.root().to_path_buf())
        );
        assert_eq!(share.total_calls(), 0);
    }

    #[cfg(unix)]
    #[test]
    fn a_local_destinations_volume_is_its_device_number() {
        use std::os::unix::fs::MetadataExt;
        let temp = tempfile::tempdir().unwrap();
        let device = std::fs::metadata(temp.path()).unwrap().dev();
        let volume = measured_volume(&temp.path().join("absent").join("Fixture Movie.mkv"));
        assert_eq!(volume, DestinationVolume::Device(device));
        assert_eq!(volume.incident_key(), Some(format!("device:{device}")));
        assert_eq!(DestinationVolume::Unknown.incident_key(), None);
    }

    #[test]
    fn disk_space_rejects_one_byte_below_requirement() {
        let source_size = 1_000_000;
        let available = source_size + DISK_SPACE_RESERVE_BYTES - 1;
        assert_matches!(
            disk_space_verdict(available, source_size),
            ImportVerdict::Reject {
                code: ImportCheckCode::InsufficientDiskSpace,
                ..
            }
        );
    }

    #[test]
    fn disk_space_requirement_does_not_overflow_for_large_sources() {
        assert_matches!(
            disk_space_verdict(u64::MAX - 1, u64::MAX),
            ImportVerdict::Reject {
                code: ImportCheckCode::InsufficientDiskSpace,
                ..
            }
        );
        assert_matches!(
            disk_space_verdict(u64::MAX, u64::MAX),
            ImportVerdict::Reject {
                code: ImportCheckCode::InsufficientDiskSpace,
                ..
            }
        );
    }

    #[test]
    fn disk_space_uses_nearest_existing_ancestor() {
        let temp = tempfile::tempdir().expect("create temp directory");
        let missing = temp.path().join("missing").join("destination");
        assert_eq!(
            Disk::process().nearest_existing_blocking(&missing),
            Some(temp.path())
        );
    }

    #[test]
    fn disk_space_uses_current_directory_for_bare_destination_filename() {
        assert_eq!(
            destination_directory(Path::new("movie.mkv")),
            Path::new(".")
        );
    }

    #[cfg(windows)]
    #[test]
    fn windows_disk_space_query_smoke_test() {
        let temp = tempfile::tempdir().expect("create temp directory");
        assert!(available_disk_space(temp.path()).expect("query available space") > 0);
    }

    #[tokio::test]
    async fn off_runtime_checks_match_inline_checks() {
        let temp = tempfile::tempdir().expect("create temp directory");
        let source = temp.path().join("Emberfall.S01E01.1080p.mkv");
        let duplicate = temp.path().join("library").join("Emberfall - S01E01.mkv");
        let different = temp.path().join("library").join("Emberfall - S01E02.mkv");
        let missing = temp.path().join("absent").join("Emberfall - S01E03.mkv");
        let sample = temp.path().join("sample-emberfall.mkv");
        let text = temp.path().join("Emberfall.nfo");
        std::fs::create_dir_all(duplicate.parent().unwrap()).unwrap();
        std::fs::write(&source, b"emberfall bytes").unwrap();
        std::fs::write(&duplicate, b"emberfall bytes").unwrap();
        std::fs::write(&different, b"cinderwake byte").unwrap();
        std::fs::write(&sample, b"emberfall bytes").unwrap();
        std::fs::write(&text, b"ashgrove").unwrap();
        let parsed = parse_release_metadata("Emberfall.S01E01.1080p");
        let rows = [cataloged(&duplicate), cataloged(&different)];
        for (src, dest) in [
            (&source, &duplicate),
            (&source, &different),
            (&source, &missing),
            (&sample, &missing),
            (&text, &missing),
        ] {
            let ctx = dummy_ctx(src, dest, 15, &parsed, &rows);
            // Free space moves between calls; compare the verdict and volume.
            let observed = |(verdict, measured): (ImportVerdict, Option<SpaceReading>)| {
                (verdict, measured.map(|(_, volume)| volume))
            };
            assert_eq!(
                observed(run_observed_checks_off_runtime(&ctx, crate::disk::Depth::Quick).await),
                observed(run_observed_checks(&ctx, crate::disk::Depth::Quick)),
                "{} -> {}",
                src.display(),
                dest.display()
            );
        }
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod space_key_golden_tests {
    use super::{manual_space_job_key, space_job_key, space_member_key, space_path_key};
    use std::path::Path;

    /// Incident rows written earlier are matched by these keys; their
    /// encoding must not drift.
    #[test]
    fn space_job_key_is_pinned() {
        assert_eq!(
            space_job_key(" NZBGet ", "client-1", "item \"7\"").unwrap(),
            r#"["nzbget","client-1","item \"7\""]"#
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn space_path_and_member_keys_are_pinned() {
        let path = Path::new("/dl/é");
        assert_eq!(space_path_key(path).unwrap(), "[47,100,108,47,195,169]");
        assert_eq!(
            manual_space_job_key(path).unwrap(),
            "manual:[47,100,108,47,195,169]"
        );
        assert_eq!(
            space_member_key(r#"["sab","c","i"]"#, path).unwrap(),
            r#"["[\"sab\",\"c\",\"i\"]","[47,100,108,47,195,169]"]"#
        );
        #[cfg(unix)]
        {
            use std::os::unix::ffi::OsStrExt;
            let raw = std::ffi::OsStr::from_bytes(b"/x\xff");
            assert_eq!(space_path_key(Path::new(raw)).unwrap(), "[47,120,255]");
        }
    }

    #[cfg(windows)]
    #[test]
    fn space_path_and_member_keys_are_pinned() {
        let path = Path::new(r"C:\dl\é");
        assert_eq!(space_path_key(path).unwrap(), "[67,58,92,100,108,92,233]");
        assert_eq!(
            manual_space_job_key(path).unwrap(),
            "manual:[67,58,92,100,108,92,233]"
        );
        assert_eq!(
            space_member_key(r#"["sab","c","i"]"#, path).unwrap(),
            r#"["[\"sab\",\"c\",\"i\"]","[67,58,92,100,108,92,233]"]"#
        );
    }
}
