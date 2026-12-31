use std::{
    collections::{BTreeMap, BTreeSet},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::archive_extractor::archive_workspace_is_readable;
use crate::disk::{
    Access, Depth, Disk, DiskError, EntryKind, LinkAfter, LinkProof, Open, Parents, PathFault,
    Refused, Replace, Unproven, reason,
};
use crate::{AppError, AppResult, AppUseCase, stored_paths::path_to_stored_string};

const MAX_ENTRIES: usize = 100_000;
const MAX_DEPTH: usize = 16;
const MAX_SUBTITLE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_SUBTITLE_FILES: usize = 512;
const MAX_TOTAL_SUBTITLE_BYTES: u64 = 128 * 1024 * 1024;
const SUBTITLE_DISK_RESERVE_BYTES: u64 = 10 * 1024 * 1024;
const SUBTITLE_IO_TIMEOUT: Duration = Duration::from_mins(5);

#[derive(Clone)]
struct IoControl {
    cancellation: tokio_util::sync::CancellationToken,
    import_cancellation: Option<crate::ImportCancellation>,
    deadline: Instant,
}

impl Default for IoControl {
    fn default() -> Self {
        Self {
            cancellation: tokio_util::sync::CancellationToken::new(),
            import_cancellation: None,
            deadline: Instant::now() + SUBTITLE_IO_TIMEOUT,
        }
    }
}

impl IoControl {
    async fn cancelled(&self) {
        tokio::select! {
            _ = self.cancellation.cancelled() => {},
            _ = async {
                match &self.import_cancellation {
                    Some(cancellation) => cancellation.cancelled().await,
                    None => std::future::pending::<()>().await,
                }
            } => {},
        }
    }

    fn check(&self) -> AppResult<()> {
        if self.cancellation.is_cancelled()
            || self
                .import_cancellation
                .as_ref()
                .is_some_and(|cancellation| cancellation.is_cancelled())
        {
            return Err(AppError::Canceled(
                "scene subtitle operation cancelled; sources preserved".into(),
            ));
        }
        if Instant::now() >= self.deadline {
            return Err(AppError::Repository(
                "scene subtitle operation deadline exceeded; sources preserved".into(),
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug)]
struct DeliveryContext {
    import_id: String,
    library_id: String,
    facet: scryer_domain::MediaFacet,
}

/// Where a plan's subtitles are read from.
#[derive(Clone, Debug)]
enum SubtitleOrigin {
    /// Discovered inside Scryer's owned archive workspace, which also stages
    /// each copy before it is published.
    ArchiveWorkspace(PathBuf),
    /// The exact files the download client reported writing beside the media
    /// (the native HTTP client). Nothing else in the download is read, and a
    /// copy is staged beside its destination so it never crosses a volume.
    ClientReported,
}

#[derive(Clone, Debug, Default)]
pub(super) struct SceneSubtitlePlan {
    files: BTreeMap<PathBuf, Vec<(PathBuf, String)>>,
    origin: Option<SubtitleOrigin>,
    context: Option<DeliveryContext>,
    total_bytes: u64,
    unmapped_files: usize,
}

impl SceneSubtitlePlan {
    pub(super) async fn discover_for_import(
        app: &AppUseCase,
        title: &scryer_domain::Title,
        import_id: &str,
        videos: &[(PathBuf, PathBuf)],
        roots: &[PathBuf],
        client_sidecars: &[PathBuf],
    ) -> AppResult<Self> {
        let archive_root = {
            let roots = roots.to_vec();
            tokio::task::spawn_blocking(move || archive_workspaces(&roots))
                .await
                .map_err(|error| {
                    AppError::Repository(format!("scene subtitle worker failed: {error}"))
                })??
                .into_iter()
                .next()
        };
        let Some(root) = archive_root
            .as_deref()
            .or_else(|| client_sidecars.iter().find_map(|path| path.parent()))
        else {
            return Ok(Self::default());
        };
        let from_archive = archive_root.is_some();
        let stream = app
            .runtime
            .imports
            .active_streams
            .register(
                import_id,
                &title.library_id,
                title.facet.clone(),
                root,
                root,
            )
            .await;
        let control = IoControl {
            import_cancellation: Some(stream.cancellation_token()),
            ..Default::default()
        };
        let videos = videos.to_vec();
        let roots = roots.to_vec();
        let client_sidecars = client_sidecars.to_vec();
        let result = bounded_blocking(app, control, move |control| {
            if from_archive {
                Self::discover_with_control(&videos, &roots, &control)
            } else {
                let download = roots.first().map(PathBuf::as_path);
                Self::discover_client_reported(&videos, download, &client_sidecars, &control)
            }
        })
        .await;
        stream.finish().await;
        let mut plan = result?;
        plan.context = Some(DeliveryContext {
            import_id: import_id.to_string(),
            library_id: title.library_id.clone(),
            facet: title.facet.clone(),
        });
        Ok(plan)
    }

    // The complete video set is required even when the operator selects only
    // one member of a pack: selection must not make generic subtitles unambiguous.
    #[cfg(all(test, feature = "runtime-archives"))]
    pub(super) fn discover(videos: &[(PathBuf, PathBuf)], roots: &[PathBuf]) -> AppResult<Self> {
        Self::discover_with_control(videos, roots, &IoControl::default())
    }

    fn discover_with_control(
        videos: &[(PathBuf, PathBuf)],
        roots: &[PathBuf],
        control: &IoControl,
    ) -> AppResult<Self> {
        let workspaces = archive_workspaces(roots)?;
        let Some(staging_root) = workspaces.first() else {
            return Ok(Self::default());
        };
        let disk = Disk::process();
        let mut paths = BTreeMap::new();
        let mut count = 0;
        let mut replaced = BTreeSet::new();
        for root in &workspaces {
            control.check()?;
            replaced.extend(crate::archive_extractor::replaced_archive_sources(root)?);
            collect_subtitles(root, 0, &mut count, &mut paths, control)?;
        }
        let mut plan = Self {
            origin: Some(SubtitleOrigin::ArchiveWorkspace(staging_root.clone())),
            ..Default::default()
        };
        if paths.len() > MAX_SUBTITLE_FILES {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitleFileCountLimitExceeded,
                "scene subtitle file count limit exceeded; workspace preserved",
            ));
        }
        for (path, listed) in paths {
            control.check()?;
            let on_share = disk.is_on_network_share(&path);
            let size = match listed {
                // The listing read the name itself, and nothing on a share is
                // reached through a link.
                Some(size) if on_share => size,
                None if on_share => share_subtitle_size(&path)?,
                _ => open_owned_subtitle(&path, staging_root)?
                    .metadata()
                    .map_err(|error| AppError::Repository(error.to_string()))?
                    .len(),
            };
            if size > MAX_SUBTITLE_BYTES
                || plan.total_bytes.saturating_add(size) > MAX_TOTAL_SUBTITLE_BYTES
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::SceneSubtitleAggregateSizeLimitExceeded,
                    "scene subtitle aggregate size limit exceeded; workspace preserved",
                ));
            }
            plan.total_bytes += size;
            // A path on a share is its own canonical path.
            let was_replaced = if on_share {
                replaced.contains(&path)
            } else {
                disk.canonicalize_blocking(&path)
                    .is_ok_and(|canonical| replaced.contains(&canonical))
            };
            if was_replaced {
                continue;
            }
            plan.assign(path, videos);
        }
        Ok(plan)
    }

    /// A plan for the sidecars the download client reported writing beside
    /// the media. Only those files are read; the rest of the download is not
    /// walked, so a loose subtitle the client did not write is never imported.
    /// A reported file outside `download`, the path the client reported for
    /// the download itself, is not the download's and is left out.
    fn discover_client_reported(
        videos: &[(PathBuf, PathBuf)],
        download: Option<&Path>,
        sidecars: &[PathBuf],
        control: &IoControl,
    ) -> AppResult<Self> {
        let mut paths = sidecars.iter().cloned().collect::<BTreeSet<_>>();
        let folder = download.and_then(|download| {
            // A download of a single file is reported as that file.
            if videos.iter().any(|(physical, _)| physical == download) {
                download.parent()
            } else {
                Some(download)
            }
        });
        keep_sidecars_under(folder, &mut paths);
        if paths.is_empty() {
            return Ok(Self::default());
        }
        if paths.len() > MAX_SUBTITLE_FILES {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitleFileCountLimitExceeded,
                "scene subtitle file count limit exceeded; sources preserved",
            ));
        }
        let mut plan = Self {
            origin: Some(SubtitleOrigin::ClientReported),
            ..Default::default()
        };
        let mut share_folder = ReportedFolder::default();
        for path in paths {
            control.check()?;
            if !scryer_domain::is_subtitle_file(&path) {
                plan.unmapped_files += 1;
                tracing::warn!("client-reported sidecar skipped because it is not a subtitle");
                continue;
            }
            let size = if Disk::process().is_on_network_share(&path) {
                share_folder.subtitle_size(&path)?
            } else {
                open_client_subtitle(&path)?
                    .metadata()
                    .map_err(|error| AppError::Repository(error.to_string()))?
                    .len()
            };
            if size > MAX_SUBTITLE_BYTES
                || plan.total_bytes.saturating_add(size) > MAX_TOTAL_SUBTITLE_BYTES
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::SceneSubtitleAggregateSizeLimitExceeded,
                    "scene subtitle aggregate size limit exceeded; sources preserved",
                ));
            }
            plan.total_bytes += size;
            plan.assign(path, videos);
        }
        Ok(plan)
    }

    fn assign(&mut self, path: PathBuf, videos: &[(PathBuf, PathBuf)]) {
        let matches = videos
            .iter()
            .filter_map(|(physical, alias)| {
                subtitle_suffix(&path, physical, alias, videos.len() == 1)
                    .map(|suffix| (physical, suffix))
            })
            .collect::<Vec<_>>();
        match matches.as_slice() {
            [(source, suffix)] => self
                .files
                .entry((*source).clone())
                .or_default()
                .push((path, suffix.clone())),
            [] => {
                self.unmapped_files += 1;
                tracing::warn!("subtitle skipped because no imported video matches")
            }
            _ => {
                self.unmapped_files += 1;
                tracing::warn!("subtitle skipped because multiple imported videos match")
            }
        }
    }

    #[cfg(all(test, feature = "runtime-archives"))]
    pub(super) fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    pub(super) async fn deliver(
        &self,
        app: &AppUseCase,
        title_id: &str,
        source: &Path,
        destination: &Path,
    ) -> AppResult<()> {
        if !self.files.contains_key(source) {
            return Ok(());
        }
        let context = self.context.as_ref().ok_or_else(|| {
            AppError::validation_refused(
                crate::ImportReason::SceneSubtitleDeliveryContextUnavailable,
                "scene subtitle delivery context is unavailable",
            )
        })?;
        let stream = app
            .runtime
            .imports
            .active_streams
            .register(
                &context.import_id,
                &context.library_id,
                context.facet.clone(),
                source,
                destination,
            )
            .await;
        let control = IoControl {
            import_cancellation: Some(stream.cancellation_token()),
            ..Default::default()
        };
        let plan = self.clone();
        let source = source.to_path_buf();
        let copy_destination = destination.to_path_buf();
        let copied = bounded_blocking(app, control, move |control| {
            plan.copy_to_with_control(&source, &copy_destination, &control)
        })
        .await;
        stream.finish().await;
        if !copied? {
            return Ok(());
        }
        if let Some(media_file) = app
            .services
            .library
            .media_files
            .get_media_file_summary_by_path(&path_to_stored_string(destination))
            .await?
        {
            crate::subtitles::reconcile_external_subtitles_for_media_file(
                app,
                title_id,
                &media_file.id,
                media_file.episode_id.as_deref(),
                destination,
            )
            .await?;
        }
        Ok(())
    }

    #[cfg(all(test, feature = "runtime-archives"))]
    fn copy_to(&self, source: &Path, destination: &Path) -> AppResult<bool> {
        self.copy_to_with_control(source, destination, &IoControl::default())
    }

    fn copy_to_with_control(
        &self,
        source: &Path,
        destination: &Path,
        control: &IoControl,
    ) -> AppResult<bool> {
        control.check()?;
        let Some(files) = self.files.get(source) else {
            return Ok(false);
        };
        let stem = destination.file_stem().ok_or_else(|| {
            AppError::validation_refused(
                crate::ImportReason::ImportedVideoNoFilenameStem,
                "imported video has no filename stem",
            )
        })?;
        let parent = destination.parent().ok_or_else(|| {
            AppError::validation_refused(
                crate::ImportReason::ImportedVideoNoParentDirectory,
                "imported video has no parent directory",
            )
        })?;
        validate_disk_allowance(
            crate::disk::capacity::StorageCapacity::process()
                .refresh_blocking(parent)
                .map_err(|error| AppError::Repository(error.to_string()))?
                .available_bytes,
            self.total_bytes,
        )?;
        // Asked once here for a workspace on a share, not for every subtitle.
        if let Some(SubtitleOrigin::ArchiveWorkspace(workspace)) = &self.origin
            && Disk::process().is_on_network_share(workspace)
            && !archive_workspace_is_readable(workspace)?
        {
            return Err(staging_requires_workspace());
        }
        let mut targets = BTreeSet::new();
        for (_, suffix) in files {
            let mut name = stem.to_os_string();
            name.push(suffix);
            if !targets.insert(parent.join(name)) {
                return Err(AppError::validation_refused(
                    crate::ImportReason::MultipleSceneSubtitlesMapSameDestination,
                    "multiple scene subtitles map to the same destination; sources preserved",
                ));
            }
        }
        for (subtitle, suffix) in files {
            control.check()?;
            let mut name = stem.to_os_string();
            name.push(suffix);
            copy_subtitle_with_control(
                subtitle,
                &parent.join(name),
                self.origin.as_ref().ok_or_else(|| {
                    AppError::validation_refused(
                        crate::ImportReason::SceneSubtitleStagingWorkspaceUnavailable,
                        "scene subtitle staging workspace is unavailable",
                    )
                })?,
                control,
            )?;
        }
        Ok(true)
    }

    pub(super) fn retain_sources(&mut self, sources: &[PathBuf]) {
        let sources = sources.iter().collect::<BTreeSet<_>>();
        self.files.retain(|source, files| {
            if sources.contains(source) {
                true
            } else {
                self.unmapped_files += files.len();
                false
            }
        });
    }

    pub(super) fn has_pending_sources<'a>(
        &self,
        delivered: impl Iterator<Item = &'a Path>,
    ) -> bool {
        let delivered = delivered.collect::<BTreeSet<_>>();
        let pending = self
            .files
            .keys()
            .filter(|source| !delivered.contains(source.as_path()))
            .collect::<Vec<_>>();
        if !pending.is_empty() {
            tracing::warn!(
                count = pending.len(),
                "scene subtitles have no completed current import destination; workspace preserved"
            );
        }
        !pending.is_empty() || self.unmapped_files > 0
    }
}

fn staging_requires_workspace() -> AppError {
    AppError::validation_refused(
        crate::ImportReason::SceneSubtitleStagingRequiresOwnedArchiveWorkspace,
        "scene subtitle staging requires an owned archive workspace",
    )
}

/// The archive workspaces among `roots`, in their order.
fn archive_workspaces(roots: &[PathBuf]) -> AppResult<Vec<PathBuf>> {
    let mut workspaces = Vec::new();
    for root in roots {
        if archive_workspace_is_readable(root)? {
            workspaces.push(root.clone());
        }
    }
    Ok(workspaces)
}

/// A subtitle's name on a share that could not be read. A share that gave no
/// answer is a failure like any other, never a subtitle that is not there.
fn share_name_failure(fault: &PathFault) -> AppError {
    let reason = crate::import_read_reason_of(fault.cause()).code();
    AppError::RepositoryFailed {
        message: format!("a subtitle on a network share could not be read: {fault}"),
        reason,
    }
}

/// [`share_name_failure`] for an open or a listing.
fn share_disk_failure(error: &DiskError) -> AppError {
    let reason = match error.reason() {
        reason::DISK_PATH_MISSING => crate::ImportReason::FileNotFound.code(),
        reason::DISK_PERMISSION_DENIED => crate::ImportReason::PermissionDenied.code(),
        _ => crate::ImportReason::IoFailed.code(),
    };
    AppError::RepositoryFailed {
        message: format!("subtitles on a network share could not be read: {error}"),
        reason,
    }
}

fn subtitle_not_regular_file() -> AppError {
    AppError::validation_refused(
        crate::ImportReason::SceneSubtitleNotRegularFile,
        "scene subtitle is not a regular file",
    )
}

/// The size of a subtitle on a share by one read of its name.
fn share_subtitle_size(path: &Path) -> AppResult<u64> {
    let read = Disk::process()
        .read_name_blocking(path)
        .map_err(|fault| share_name_failure(&fault))?;
    if read.kind != EntryKind::File {
        return Err(subtitle_not_regular_file());
    }
    Ok(read.size)
}

/// Drops the reported sidecars that do not lie under the download's `folder`.
/// Reads: one resolve of the folder and of each distinct sidecar folder on
/// this machine; none on a share, where a path leads only to itself.
fn keep_sidecars_under(folder: Option<&Path>, sidecars: &mut BTreeSet<PathBuf>) {
    if sidecars.is_empty() {
        return;
    }
    let on_share = folder.is_some_and(super::is_where_shares_appear);
    let real = |path: &Path| Disk::process().canonicalize_blocking(path).ok();
    let real_folder = if on_share {
        None
    } else {
        folder.and_then(real)
    };
    let mut checked: Option<(PathBuf, bool)> = None;
    let reported = sidecars.len();
    sidecars.retain(|path| {
        let Some(parent) = path.parent() else {
            return false;
        };
        if on_share {
            return folder.is_some_and(|folder| {
                !path
                    .components()
                    .any(|component| component == std::path::Component::ParentDir)
                    && (super::path_is_under_root(parent, folder)
                        || super::share_spelling_is_under_root(parent, folder))
            });
        }
        // Sorted, so the sidecars of one folder come together.
        if let Some((_, inside)) = checked.as_ref().filter(|(folder, _)| folder == parent) {
            return *inside;
        }
        let inside = !super::is_where_shares_appear(parent)
            && real_folder
                .as_deref()
                .zip(real(parent))
                .is_some_and(|(folder, parent)| parent.starts_with(folder));
        checked = Some((parent.to_path_buf(), inside));
        inside
    });
    if sidecars.len() < reported {
        tracing::debug!(
            left_out = reported - sidecars.len(),
            "client-reported sidecars outside the download were left out"
        );
    }
}

/// The listing of the share folder reported sidecars lie in. The sidecars
/// come sorted, so one folder at a time is enough and each is listed once.
#[derive(Default)]
struct ReportedFolder {
    folder: Option<PathBuf>,
    entries: std::collections::HashMap<PathBuf, (Option<EntryKind>, Option<u64>)>,
}

impl ReportedFolder {
    fn subtitle_size(&mut self, path: &Path) -> AppResult<u64> {
        if let Some(folder) = path.parent()
            && self.folder.as_deref() != Some(folder)
        {
            self.entries = Disk::process()
                .list_blocking(folder)
                .map_err(|error| share_disk_failure(&error))?
                .into_iter()
                .filter(|entry| scryer_domain::is_subtitle_file(&entry.path))
                .map(|entry| (entry.path, (entry.reading.kind(), entry.reading.size())))
                .collect();
            self.folder = Some(folder.to_path_buf());
        }
        match self.entries.get(path) {
            Some((Some(EntryKind::File), Some(size))) => Ok(*size),
            Some((Some(EntryKind::File) | None, _)) => share_subtitle_size(path),
            Some((Some(_), _)) => Err(AppError::validation_refused(
                crate::ImportReason::ClientReportedSubtitleNotRegularFile,
                "client-reported subtitle is not a regular file",
            )),
            // Named another way than the listing does, or not there: the
            // share says which.
            None => share_subtitle_size(path),
        }
    }
}

async fn bounded_blocking<T: Send + 'static>(
    app: &AppUseCase,
    control: IoControl,
    operation: impl FnOnce(IoControl) -> AppResult<T> + Send + 'static,
) -> AppResult<T> {
    let permit = tokio::select! {
        biased;
        _ = control.cancelled() => return Err(AppError::Canceled("scene subtitle operation cancelled".into())),
        result = tokio::time::timeout(SUBTITLE_IO_TIMEOUT, app.runtime.imports.execution_coordinator.acquire_archive_extraction()) => result.map_err(|_| AppError::Repository("scene subtitle worker queue deadline exceeded".into()))?,
    };
    let worker_control = control.clone();
    let mut worker = tokio::task::spawn_blocking(move || {
        let _permit = permit;
        worker_control.check()?;
        operation(worker_control)
    });
    let result = tokio::select! {
        biased;
        _ = control.cancelled() => Err(AppError::Canceled("scene subtitle operation cancelled; workspace preserved".into())),
        result = tokio::time::timeout(SUBTITLE_IO_TIMEOUT, &mut worker) => match result {
            Ok(joined) => joined.map_err(|error| AppError::Repository(format!("scene subtitle worker failed: {error}")))?,
            Err(_) => { control.cancellation.cancel(); Err(AppError::Repository("scene subtitle worker deadline exceeded; workspace preserved".into())) }
        },
    };
    // A blocking syscall cannot be interrupted. The worker retains its bounded
    // permit and checks cancellation before publishing any final sidecar.
    result
}

fn validate_disk_allowance(available: u64, required: u64) -> AppResult<()> {
    if available < required.saturating_add(SUBTITLE_DISK_RESERVE_BYTES) {
        return Err(AppError::validation_refused(
            crate::ImportReason::InsufficientDiskAllowanceSceneSubtitles,
            "insufficient disk allowance for scene subtitles; workspace preserved",
        ));
    }
    Ok(())
}

// disk-guard: the subtitle is reached through directory handles, one component
// at a time without following links; the owner opens only regular files by path.
#[cfg(unix)]
#[allow(clippy::disallowed_methods)]
fn open_owned_subtitle(source: &Path, workspace: &Path) -> AppResult<std::fs::File> {
    use std::os::{
        fd::{AsRawFd, FromRawFd},
        unix::{ffi::OsStrExt, fs::OpenOptionsExt},
    };
    let relative = source.strip_prefix(workspace).map_err(|_| {
        AppError::validation_refused(
            crate::ImportReason::SceneSubtitleLiesOutsideOwnedWorkspace,
            "scene subtitle lies outside its owned workspace",
        )
    })?;
    let mut directory = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(workspace)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    if !crate::archive_extractor::is_owned_archive_workspace_handle(workspace, &directory) {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleWorkspaceIdentityChanged,
            "scene subtitle workspace identity changed",
        ));
    }
    let components = relative.components().collect::<Vec<_>>();
    for (index, component) in components.iter().enumerate() {
        let std::path::Component::Normal(name) = component else {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitlePathComponentInvalid,
                "invalid scene subtitle path component",
            ));
        };
        let name = std::ffi::CString::new(name.as_bytes()).map_err(|_| {
            AppError::validation_refused(
                crate::ImportReason::SceneSubtitlePathInvalid,
                "invalid scene subtitle path",
            )
        })?;
        let final_component = index + 1 == components.len();
        let flags = libc::O_RDONLY
            | libc::O_NOFOLLOW
            | libc::O_CLOEXEC
            | libc::O_NONBLOCK
            | if final_component {
                0
            } else {
                libc::O_DIRECTORY
            };
        // Each component is opened relative to the held directory handle, so
        // replacing a path with a symlink cannot redirect a subtitle read.
        let descriptor = unsafe { libc::openat(directory.as_raw_fd(), name.as_ptr(), flags) };
        if descriptor < 0 {
            return Err(AppError::Repository(
                std::io::Error::last_os_error().to_string(),
            ));
        }
        let file = unsafe { std::fs::File::from_raw_fd(descriptor) };
        if final_component {
            if !file
                .metadata()
                .map_err(|error| AppError::Repository(error.to_string()))?
                .is_file()
            {
                return Err(AppError::validation_refused(
                    crate::ImportReason::SceneSubtitleNotRegularFile,
                    "scene subtitle is not a regular file",
                ));
            }
            return Ok(file);
        }
        directory = file;
    }
    Err(AppError::validation_refused(
        crate::ImportReason::SceneSubtitlePathNoFilename,
        "scene subtitle path has no filename",
    ))
}

// disk-guard: the subtitle is reached through directory handles, one component
// at a time without following links; the owner opens only regular files by path.
#[cfg(windows)]
#[allow(clippy::disallowed_methods)]
fn open_owned_subtitle(source: &Path, workspace: &Path) -> AppResult<std::fs::File> {
    use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
    let mut directory_options = std::fs::OpenOptions::new();
    directory_options
        .read(true)
        .share_mode(3)
        .custom_flags(0x0220_0000);
    let directory = directory_options
        .open(workspace)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    if !crate::archive_extractor::is_owned_archive_workspace_handle(workspace, &directory) {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleWorkspaceIdentityChanged,
            "scene subtitle workspace identity changed",
        ));
    }
    let mut file_options = std::fs::OpenOptions::new();
    file_options
        .read(true)
        .share_mode(1)
        .custom_flags(0x0020_0000);
    let file = file_options
        .open(source)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let metadata = file
        .metadata()
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let root_path = final_windows_handle_path(&directory)?
        .trim_end_matches('\\')
        .to_lowercase();
    let final_path = final_windows_handle_path(&file)?.to_lowercase();
    if !metadata.is_file()
        || metadata.file_attributes() & 0x400 != 0
        || !final_path.starts_with(&format!("{root_path}\\"))
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleHandleLiesOutsideOwnedWorkspaceReparsePoint,
            "scene subtitle handle lies outside its owned workspace or is a reparse point",
        ));
    }
    Ok(file)
}

#[cfg(windows)]
// disk-guard: the containment check reads the path of a handle the owner
// opened, which the owner does not report.
#[allow(clippy::disallowed_methods)]
fn final_windows_handle_path(file: &std::fs::File) -> AppResult<String> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::GetFinalPathNameByHandleW;
    let mut buffer = vec![0u16; 32_768];
    let count = unsafe {
        GetFinalPathNameByHandleW(
            file.as_raw_handle(),
            buffer.as_mut_ptr(),
            buffer.len() as u32,
            0,
        )
    };
    if count == 0 || count as usize >= buffer.len() {
        return Err(AppError::Repository(
            "unable to resolve scene subtitle handle path".into(),
        ));
    }
    String::from_utf16(&buffer[..count as usize]).map_err(|_| {
        AppError::validation_refused(
            crate::ImportReason::SceneSubtitleHandlePathInvalidUtf16,
            "scene subtitle handle path is invalid UTF-16",
        )
    })
}

// disk-guard: each component is checked without following links before the
// open; the owner has no such walk.
#[cfg(not(any(unix, windows)))]
#[allow(clippy::disallowed_methods)]
fn open_owned_subtitle(source: &Path, workspace: &Path) -> AppResult<std::fs::File> {
    let relative = source.strip_prefix(workspace).map_err(|_| {
        AppError::validation_refused(
            crate::ImportReason::SceneSubtitleLiesOutsideOwnedWorkspace,
            "scene subtitle lies outside its owned workspace",
        )
    })?;
    if !crate::archive_extractor::is_owned_archive_workspace(workspace) {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleWorkspaceIdentityChanged,
            "scene subtitle workspace identity changed",
        ));
    }
    let mut path = workspace.to_path_buf();
    for component in relative.components() {
        let std::path::Component::Normal(name) = component else {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitlePathComponentInvalid,
                "invalid scene subtitle path component",
            ));
        };
        path.push(name);
        if std::fs::symlink_metadata(&path)
            .map_err(|error| AppError::Repository(error.to_string()))?
            .file_type()
            .is_symlink()
        {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitlePathContainsSymlink,
                "scene subtitle path contains a symlink",
            ));
        }
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(0x0020_0000); // FILE_FLAG_OPEN_REPARSE_POINT
    }
    let file = options
        .open(source)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    if !file
        .metadata()
        .map_err(|error| AppError::Repository(error.to_string()))?
        .is_file()
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleNotRegularFile,
            "scene subtitle is not a regular file",
        ));
    }
    Ok(file)
}

/// Open a sidecar the download client reported, refusing a symlink or reparse
/// point at that path and anything that is not a regular file.
// disk-guard: the open must not block on a FIFO in the client's folder and, on
// Windows, shares the file for reading only; the owner opens neither way.
#[allow(clippy::disallowed_methods)]
fn open_client_subtitle(source: &Path) -> AppResult<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1).custom_flags(0x0020_0000);
    }
    let file = options
        .open(source)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let metadata = file
        .metadata()
        .map_err(|error| AppError::Repository(error.to_string()))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Err(AppError::validation_refused(
                crate::ImportReason::ClientReportedSubtitleReparsePoint,
                "client-reported subtitle is a reparse point",
            ));
        }
    }
    if !metadata.is_file() {
        return Err(AppError::validation_refused(
            crate::ImportReason::ClientReportedSubtitleNotRegularFile,
            "client-reported subtitle is not a regular file",
        ));
    }
    Ok(file)
}

fn collect_subtitles(
    root: &Path,
    depth: usize,
    count: &mut usize,
    paths: &mut BTreeMap<PathBuf, Option<u64>>,
    control: &IoControl,
) -> AppResult<()> {
    control.check()?;
    if depth > MAX_DEPTH {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitleDirectoryNestingLimitExceeded,
            "scene subtitle directory nesting limit exceeded",
        ));
    }
    let disk = Disk::process();
    let entries = disk.list_blocking(root).map_err(|error| {
        if disk.is_on_network_share(root) {
            share_disk_failure(&error)
        } else {
            AppError::Repository(error.to_string())
        }
    })?;
    for entry in entries {
        control.check()?;
        *count += 1;
        if *count > MAX_ENTRIES {
            return Err(AppError::validation_refused(
                crate::ImportReason::SceneSubtitleDirectoryEntryLimitExceeded,
                "scene subtitle directory entry limit exceeded",
            ));
        }
        let kind = entry.reading.kind().ok_or_else(|| {
            AppError::Repository(format!("could not tell what {} is", entry.path.display()))
        })?;
        // Directory entries are inspected without following symlinks. A
        // sidecar outside the authorized download or workspace is never read.
        if kind == EntryKind::Directory {
            collect_subtitles(&entry.path, depth + 1, count, paths, control)?;
        } else if kind == EntryKind::File && scryer_domain::is_subtitle_file(&entry.path) {
            let size = entry.reading.size();
            paths.insert(entry.path, size);
        }
    }
    Ok(())
}

fn subtitle_suffix(
    subtitle: &Path,
    physical: &Path,
    alias: &Path,
    single_video: bool,
) -> Option<String> {
    let subtitle_stem = subtitle.file_stem()?.to_str()?;
    let extension = subtitle.extension()?.to_str()?.to_ascii_lowercase();
    for video in [physical, alias] {
        let stem = video.file_stem()?.to_str()?;
        if subtitle_stem.eq_ignore_ascii_case(stem) {
            return Some(format!(".{extension}"));
        }
        if subtitle_stem.len() > stem.len()
            && subtitle_stem
                .get(..stem.len())
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(stem))
            && subtitle_stem.as_bytes().get(stem.len()) == Some(&b'.')
        {
            return Some(format!("{}.{extension}", &subtitle_stem[stem.len()..]));
        }
        if subtitle.ancestors().skip(1).any(|parent| {
            parent
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.eq_ignore_ascii_case(stem))
        }) && let Some(suffix) = language_suffix(subtitle_stem)
        {
            return Some(format!(".{suffix}.{extension}"));
        }
    }
    single_video
        .then(|| language_suffix(subtitle_stem))
        .flatten()
        .map(|suffix| format!(".{suffix}.{extension}"))
}

/// The language and flag tokens of a subtitle named without its video's
/// name, such as `2_English.srt` or `eng.forced.srt`: `eng.forced`.
pub(crate) fn language_suffix(stem: &str) -> Option<String> {
    let stem = stem.trim_start_matches(|character: char| {
        character.is_ascii_digit() || matches!(character, '_' | '-' | ' ')
    });
    let mut tokens = stem
        .split(['.', '_', ' '])
        .filter(|token| !token.is_empty());
    let language =
        crate::media::language::normalize_detected_subtitle_language_code(tokens.next()?)?;
    let mut suffix = language;
    for token in tokens {
        let token = token.to_ascii_lowercase();
        if !matches!(
            token.as_str(),
            "forced" | "foreign" | "sdh" | "hi" | "cc" | "hoh"
        ) {
            return None;
        }
        suffix.push('.');
        suffix.push_str(&token);
    }
    Some(suffix)
}

#[cfg(all(test, feature = "runtime-archives"))]
fn copy_subtitle_without_replacement(
    source: &Path,
    destination: &Path,
    staging_root: &Path,
) -> AppResult<()> {
    copy_subtitle_with_control(
        source,
        destination,
        &SubtitleOrigin::ArchiveWorkspace(staging_root.to_path_buf()),
        &IoControl::default(),
    )
}

fn copy_subtitle_with_control(
    source: &Path,
    destination: &Path,
    origin: &SubtitleOrigin,
    control: &IoControl,
) -> AppResult<()> {
    copy_subtitle_with_writer(
        source,
        destination,
        origin,
        |file, bytes| {
            for chunk in bytes.chunks(16 * 1024) {
                control
                    .check()
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
                file.write_all(chunk)?;
            }
            // A share never confirms that data reached its disk, which is no
            // failure of the write; the commit finishes the file there.
            if Disk::process().is_on_network_share(destination) {
                return Ok(());
            }
            file.sync_all()
        },
        control,
    )
}

fn copy_subtitle_with_writer(
    source: &Path,
    destination: &Path,
    origin: &SubtitleOrigin,
    writer: impl FnOnce(&mut crate::disk::DiskFile, &[u8]) -> std::io::Result<()>,
    control: &IoControl,
) -> AppResult<()> {
    control.check()?;
    let disk = Disk::process();
    if disk.on_same_network_share(source, destination)
        && link_subtitle_on_share(source, destination, origin, control)?
    {
        return Ok(());
    }
    let mut opened = OpenSubtitle::open(source, destination, origin)?;
    let bytes = opened.read_bounded(control)?;
    let mut staging = disk
        .stage_blocking(destination, Parents::MustExist, Access::Default)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    // Files on a share have no permission bits, on either side.
    if let Some(permissions) = opened.permissions
        && !disk.is_on_network_share(destination)
    {
        staging
            .file()
            .set_permissions(permissions)
            .map_err(|error| AppError::Repository(error.to_string()))?;
    }
    writer(staging.file(), &bytes).map_err(|error| {
        AppError::Repository(format!(
            "scene subtitle staging failed; source preserved: {error}"
        ))
    })?;
    control.check()?;
    match staging.commit_blocking(Replace::Never) {
        Ok(_) => Ok(()),
        Err(error) if error.reason() == reason::DISK_DESTINATION_EXISTS => {
            if existing_subtitle_matches(destination, &bytes, control)? {
                Ok(())
            } else {
                Err(destination_differs())
            }
        }
        Err(error) => Err(AppError::Repository(format!(
            "scene subtitle delivery failed; source preserved: {error}"
        ))),
    }
}

fn destination_differs() -> AppError {
    AppError::validation_refused(
        crate::ImportReason::SceneSubtitleDestinationAlreadyExistsDifferentContents,
        "scene subtitle destination already exists with different contents; source preserved",
    )
}

/// A subtitle open for one bounded read.
struct OpenSubtitle {
    reader: Box<dyn Read>,
    /// Absent on a share, which keeps none.
    permissions: Option<std::fs::Permissions>,
}

impl OpenSubtitle {
    fn open(source: &Path, destination: &Path, origin: &SubtitleOrigin) -> AppResult<Self> {
        let disk = Disk::process();
        if disk.is_on_network_share(source) {
            check_share_origin(source, origin)?;
            let file = disk
                .open_blocking(source, Open::read().without_following_links())
                .map_err(|error| share_disk_failure(&error))?;
            let len = file
                .len()
                .map_err(|error| AppError::Repository(error.to_string()))?;
            return Self::bounded(Box::new(file), len, None);
        }
        let file = match origin {
            SubtitleOrigin::ArchiveWorkspace(staging_root) => {
                if !crate::archive_extractor::is_owned_archive_workspace(staging_root) {
                    return Err(staging_requires_workspace());
                }
                open_owned_subtitle(source, staging_root)?
            }
            SubtitleOrigin::ClientReported => {
                let file = open_client_subtitle(source)?;
                if destination.parent().is_none() {
                    return Err(AppError::validation_refused(
                        crate::ImportReason::ImportedVideoNoParentDirectory,
                        "imported video has no parent directory",
                    ));
                }
                file
            }
        };
        let metadata = file
            .metadata()
            .map_err(|error| AppError::Repository(error.to_string()))?;
        if !metadata.is_file() {
            return Err(not_bounded_regular_file());
        }
        Self::bounded(Box::new(file), metadata.len(), Some(metadata.permissions()))
    }

    fn bounded(
        reader: Box<dyn Read>,
        len: u64,
        permissions: Option<std::fs::Permissions>,
    ) -> AppResult<Self> {
        if len > MAX_SUBTITLE_BYTES {
            return Err(not_bounded_regular_file());
        }
        Ok(Self {
            reader,
            permissions,
        })
    }

    fn read_bounded(&mut self, control: &IoControl) -> AppResult<Vec<u8>> {
        let mut bytes = Vec::new();
        let mut buffer = [0u8; 16 * 1024];
        loop {
            control.check()?;
            let count = self
                .reader
                .read(&mut buffer)
                .map_err(|error| AppError::Repository(error.to_string()))?;
            if count == 0 {
                return Ok(bytes);
            }
            bytes.extend_from_slice(&buffer[..count]);
            if bytes.len() as u64 > MAX_SUBTITLE_BYTES {
                return Err(AppError::validation_refused(
                    crate::ImportReason::SceneSubtitleSizeLimitExceeded,
                    "scene subtitle size limit exceeded",
                ));
            }
        }
    }
}

fn not_bounded_regular_file() -> AppError {
    AppError::validation_refused(
        crate::ImportReason::SceneSubtitleNotBoundedRegularFile,
        "scene subtitle is not a bounded regular file",
    )
}

/// Holds a workspace's subtitle on a share to its workspace, by its path
/// alone: nothing on a share is reached through a link. That the folder is a
/// workspace was asked once for the whole delivery.
fn check_share_origin(source: &Path, origin: &SubtitleOrigin) -> AppResult<()> {
    let SubtitleOrigin::ArchiveWorkspace(workspace) = origin else {
        return Ok(());
    };
    let relative = source.strip_prefix(workspace).map_err(|_| {
        AppError::validation_refused(
            crate::ImportReason::SceneSubtitleLiesOutsideOwnedWorkspace,
            "scene subtitle lies outside its owned workspace",
        )
    })?;
    if relative
        .components()
        .any(|component| !matches!(component, std::path::Component::Normal(_)))
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::SceneSubtitlePathComponentInvalid,
            "invalid scene subtitle path component",
        ));
    }
    Ok(())
}

/// Gives a subtitle its library name by a hard link on the share both lie
/// on, so no byte crosses the network and the source stays. `false` when the
/// server makes no such link, and the subtitle is copied instead.
fn link_subtitle_on_share(
    source: &Path,
    destination: &Path,
    origin: &SubtitleOrigin,
    control: &IoControl,
) -> AppResult<bool> {
    check_share_origin(source, origin)?;
    let disk = Disk::process();
    let seen = disk
        .read_name_blocking(source)
        .map_err(|fault| share_name_failure(&fault))?;
    if seen.kind != EntryKind::File || seen.size > MAX_SUBTITLE_BYTES {
        return Err(not_bounded_regular_file());
    }
    let refusal = match disk.place_proven_blocking(
        source,
        destination,
        crate::disk::placement::proven_link(),
        &seen.mark,
        LinkProof::Name,
        Depth::Quick,
    ) {
        Ok(_) => return Ok(true),
        Err(refusal) => refusal,
    };
    if let Some(Unproven {
        after: LinkAfter::NotRemoved,
        ..
    }) = refusal.unproven
    {
        return Err(AppError::validation_refused_with_facts(
            crate::LocationReason::UnprovenLinkNotRemoved,
            "a subtitle link on the network share could not be proven and could not be removed",
            vec![crate::RefusalFact::new(
                crate::error_reasons::location::LEFT_BEHIND_PATH_FACT,
                path_to_stored_string(destination),
            )],
        ));
    }
    match refusal.refused {
        // The server refuses links in its own way; a copy that is refused too
        // says so itself.
        Refused::CannotLink(_) | Refused::Denied(_) => Ok(false),
        Refused::DestinationExists => {
            let held = disk
                .read_name_blocking(destination)
                .map_err(|fault| share_name_failure(&fault))?;
            // Linked by an earlier delivery: the same file already.
            if seen.identity.is_some() && held.identity == seen.identity {
                return Ok(true);
            }
            if held.kind != EntryKind::File || held.size != seen.size {
                return Err(destination_differs());
            }
            let mut opened = OpenSubtitle::open(source, destination, origin)?;
            let bytes = opened.read_bounded(control)?;
            let existing = disk
                .open_blocking(destination, Open::read().without_following_links())
                .map_err(|error| share_disk_failure(&error))?;
            if reads_as(existing, &bytes, control)? {
                Ok(true)
            } else {
                Err(destination_differs())
            }
        }
        _ => Err(AppError::Repository(format!(
            "scene subtitle delivery failed; source preserved: {refusal}"
        ))),
    }
}

/// Whether what holds the destination name is this subtitle already.
fn existing_subtitle_matches(
    destination: &Path,
    expected: &[u8],
    control: &IoControl,
) -> AppResult<bool> {
    let disk = Disk::process();
    if !disk.is_on_network_share(destination) {
        return existing_local_subtitle_matches(destination, expected, control);
    }
    let held = disk
        .read_name_blocking(destination)
        .map_err(|fault| share_name_failure(&fault))?;
    if held.kind != EntryKind::File || held.size != expected.len() as u64 {
        return Ok(false);
    }
    let file = disk
        .open_blocking(destination, Open::read().without_following_links())
        .map_err(|error| share_disk_failure(&error))?;
    reads_as(file, expected, control)
}

// disk-guard: the open must not block on a FIFO at the destination and, on
// Windows, shares the file for reading only; the owner opens neither way.
#[allow(clippy::disallowed_methods)]
fn existing_local_subtitle_matches(
    destination: &Path,
    expected: &[u8],
    control: &IoControl,
) -> AppResult<bool> {
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK | libc::O_CLOEXEC);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1).custom_flags(0x0020_0000);
    }
    let file = options
        .open(destination)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let metadata = file
        .metadata()
        .map_err(|error| AppError::Repository(error.to_string()))?;
    if !metadata.is_file() || metadata.len() != expected.len() as u64 {
        return Ok(false);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if metadata.file_attributes() & 0x400 != 0 {
            return Ok(false);
        }
    }
    reads_as(file, expected, control)
}

/// Whether `file` holds exactly `expected`, read a piece at a time and no
/// further than the first difference.
fn reads_as(mut file: impl Read, expected: &[u8], control: &IoControl) -> AppResult<bool> {
    let mut offset = 0;
    let mut buffer = [0u8; 16 * 1024];
    loop {
        control.check()?;
        let count = file
            .read(&mut buffer)
            .map_err(|error| AppError::Repository(error.to_string()))?;
        if count == 0 {
            return Ok(offset == expected.len());
        }
        if count > expected.len().saturating_sub(offset)
            || expected[offset..offset + count] != buffer[..count]
        {
            return Ok(false);
        }
        offset += count;
    }
}

#[cfg(all(test, feature = "runtime-archives", unit_test_group = "2"))]
mod tests {
    use super::*;
    use std::assert_matches;

    fn write(root: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn video(path: &Path) -> (PathBuf, PathBuf) {
        (path.to_path_buf(), path.to_path_buf())
    }

    fn workspace(root: &Path) -> PathBuf {
        crate::archive_extractor::create_test_archive_workspace(root)
    }

    #[test]
    fn loose_video_receives_subtitle_only_archive_output() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "download/release.mkv", b"video");
        let subtitle = write(&workspace, "nested-1/Subs/1_English.srt", b"subtitle");
        let destination = write(fixture.path(), "library/renamed.mkv", b"video");
        let plan = SceneSubtitlePlan::discover(
            &[video(&source)],
            &[fixture.path().join("download"), workspace],
        )
        .unwrap();
        assert!(plan.copy_to(&source, &destination).unwrap());
        assert_eq!(
            std::fs::read(destination.with_file_name("renamed.eng.srt")).unwrap(),
            b"subtitle"
        );
        assert!(subtitle.is_file());
    }

    #[test]
    fn nested_archive_sidecars_follow_recovered_video_name_and_keep_flags() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(&workspace, "out/opaque.mkv", b"video");
        write(
            &workspace,
            "nested-1/Scene.Release.en.forced.srt",
            b"subtitle",
        );
        let destination = write(fixture.path(), "library/renamed.mkv", b"video");
        let plan = SceneSubtitlePlan::discover(
            &[(source.clone(), source.with_file_name("Scene.Release.mkv"))],
            &[workspace],
        )
        .unwrap();
        plan.copy_to(&source, &destination).unwrap();
        assert_eq!(
            std::fs::read(destination.with_file_name("renamed.en.forced.srt")).unwrap(),
            b"subtitle"
        );
    }

    #[test]
    fn pack_generic_subtitles_are_skipped_but_video_scoped_pairs_are_delivered() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let first = write(fixture.path(), "download/Show.S01E01.mkv", b"first");
        let second = write(fixture.path(), "download/Show.S01E02.mkv", b"second");
        write(&workspace, "nested-1/Subs/English.srt", b"ambiguous");
        let index = write(
            &workspace,
            "nested-1/Subs/Show.S01E02/English.idx",
            b"index",
        );
        let sub = write(
            &workspace,
            "nested-1/Subs/Show.S01E02/English.sub",
            b"binary subtitles",
        );
        let destination = write(fixture.path(), "library/Episode 2.mkv", b"second");
        let plan = SceneSubtitlePlan::discover(
            &[video(&first), video(&second)],
            &[fixture.path().join("download"), workspace],
        )
        .unwrap();
        assert!(!plan.copy_to(&first, &destination).unwrap());
        plan.copy_to(&second, &destination).unwrap();
        assert_eq!(
            std::fs::read(destination.with_file_name("Episode 2.eng.idx")).unwrap(),
            b"index"
        );
        assert_eq!(
            std::fs::read(destination.with_file_name("Episode 2.eng.sub")).unwrap(),
            b"binary subtitles"
        );
        assert!(index.is_file() && sub.is_file());
        assert!(!destination.with_file_name("Episode 2.eng.srt").exists());
    }

    #[test]
    fn conflicting_destination_preserves_both_files_and_identical_retry_is_safe() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(&workspace, "out/source.srt", b"new subtitle");
        let destination = write(fixture.path(), "destination.srt", b"existing subtitle");
        assert!(copy_subtitle_without_replacement(&source, &destination, &workspace).is_err());
        assert_eq!(std::fs::read(&destination).unwrap(), b"existing subtitle");
        assert_eq!(std::fs::read(&source).unwrap(), b"new subtitle");
        let identical = write(fixture.path(), "identical.srt", b"new subtitle");
        copy_subtitle_without_replacement(&source, &identical, &workspace).unwrap();
    }

    #[test]
    fn duplicate_language_targets_fail_before_creating_any_sidecar() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "download/release.mkv", b"video");
        write(&workspace, "out/Subs/English.srt", b"first");
        write(&workspace, "out/Subs/en.srt", b"second");
        let destination = write(fixture.path(), "library/renamed.mkv", b"video");
        let plan = SceneSubtitlePlan::discover(
            &[video(&source)],
            &[fixture.path().join("download"), workspace],
        )
        .unwrap();
        assert!(plan.copy_to(&source, &destination).is_err());
        assert!(!destination.with_file_name("renamed.eng.srt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn discovery_and_copy_refuse_symlink_sidecars() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "download/release.mkv", b"video");
        let outside = write(fixture.path(), "outside/release.en.srt", b"outside");
        std::os::unix::fs::symlink(&outside, workspace.join("out/release.en.srt")).unwrap();
        std::os::unix::fs::symlink(outside.parent().unwrap(), workspace.join("out/Subs")).unwrap();
        let plan = SceneSubtitlePlan::discover(
            &[video(&source)],
            &[fixture.path().join("download"), workspace.clone()],
        )
        .unwrap();
        assert!(plan.is_empty());
        assert!(
            copy_subtitle_without_replacement(
                &workspace.join("out/release.en.srt"),
                &fixture.path().join("copied.srt"),
                &workspace
            )
            .is_err()
        );
        assert!(!fixture.path().join("copied.srt").exists());
    }

    #[test]
    fn failed_staging_write_leaves_no_partial_final_and_can_retry() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(&workspace, "out/source.srt", b"complete subtitle");
        let destination = fixture.path().join("final.srt");
        let entries_before = std::fs::read_dir(&workspace).unwrap().count();
        let result = copy_subtitle_with_writer(
            &source,
            &destination,
            &SubtitleOrigin::ArchiveWorkspace(workspace.clone()),
            |file, bytes| {
                file.write_all(&bytes[..4])?;
                Err(std::io::Error::other("synthetic write failure"))
            },
            &IoControl::default(),
        );
        assert!(result.is_err());
        assert!(!destination.exists());
        assert_eq!(
            std::fs::read_dir(&workspace).unwrap().count(),
            entries_before
        );
        assert_eq!(std::fs::read(&source).unwrap(), b"complete subtitle");
        copy_subtitle_without_replacement(&source, &destination, &workspace).unwrap();
        assert_eq!(std::fs::read(&destination).unwrap(), b"complete subtitle");
    }

    #[test]
    fn repaired_subtitle_replaces_only_candidate_selection_and_preserves_damaged_original() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(&workspace, "out/release.mkv", b"repaired video");
        let damaged = write(
            fixture.path(),
            "download/release.eng.srt",
            b"damaged subtitle",
        );
        write(&workspace, "out/release.eng.srt", b"repaired subtitle");
        write(
            &workspace,
            ".source-replacements-out.json",
            &scryer_codec::json::to_vec(&vec![damaged.canonicalize().unwrap()]).unwrap(),
        );
        let destination = write(fixture.path(), "library/renamed.mkv", b"repaired video");
        let plan = SceneSubtitlePlan::discover(
            &[video(&source)],
            &[fixture.path().join("download"), workspace],
        )
        .unwrap();
        plan.copy_to(&source, &destination).unwrap();
        assert_eq!(
            std::fs::read(destination.with_file_name("renamed.eng.srt")).unwrap(),
            b"repaired subtitle"
        );
        assert_eq!(std::fs::read(damaged).unwrap(), b"damaged subtitle");
    }

    #[test]
    fn scene_subtitle_count_and_aggregate_size_are_bounded_before_delivery() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "release.mkv", b"video");
        for index in 0..=MAX_SUBTITLE_FILES {
            write(&workspace, &format!("out/release.eng.{index}.srt"), b"s");
        }
        assert!(
            SceneSubtitlePlan::discover(&[video(&source)], &[workspace])
                .unwrap_err()
                .to_string()
                .contains("file count limit")
        );

        let size_fixture = tempfile::tempdir().unwrap();
        let workspace =
            crate::archive_extractor::create_test_archive_workspace(size_fixture.path());
        for (index, size) in [MAX_SUBTITLE_BYTES, MAX_SUBTITLE_BYTES, 1]
            .into_iter()
            .enumerate()
        {
            let path = write(&workspace, &format!("out/release.eng.{index}.srt"), b"");
            std::fs::OpenOptions::new()
                .write(true)
                .open(path)
                .unwrap()
                .set_len(size)
                .unwrap();
        }
        assert!(
            SceneSubtitlePlan::discover(&[video(&source)], &[workspace])
                .unwrap_err()
                .to_string()
                .contains("aggregate size limit")
        );
    }

    #[test]
    fn pending_source_mapping_prevents_workspace_release() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "release.mkv", b"video");
        write(&workspace, "out/release.eng.srt", b"subtitle");
        let plan = SceneSubtitlePlan::discover(&[video(&source)], &[workspace]).unwrap();
        assert!(plan.has_pending_sources(std::iter::empty()));
        assert!(plan.has_pending_sources(std::iter::once(Path::new("catalog/old-original.mkv"))));
        assert!(!plan.has_pending_sources(std::iter::once(source.as_path())));
    }

    #[test]
    fn cancelled_and_expired_scene_subtitle_writes_preserve_sources_without_publishing() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(&workspace, "out/source.srt", b"subtitle");
        let destination = fixture.path().join("final.srt");
        let origin = SubtitleOrigin::ArchiveWorkspace(workspace.clone());
        let cancelled = IoControl::default();
        cancelled.cancellation.cancel();
        assert_matches!(
            copy_subtitle_with_control(&source, &destination, &origin, &cancelled),
            Err(AppError::Canceled(_))
        );
        let expired = IoControl {
            deadline: Instant::now(),
            ..Default::default()
        };
        assert!(copy_subtitle_with_control(&source, &destination, &origin, &expired).is_err());
        assert!(!destination.exists());
        assert_eq!(std::fs::read(&source).unwrap(), b"subtitle");
        assert!(validate_disk_allowance(SUBTITLE_DISK_RESERVE_BYTES - 1, 0).is_err());
        validate_disk_allowance(
            SUBTITLE_DISK_RESERVE_BYTES + MAX_TOTAL_SUBTITLE_BYTES,
            MAX_TOTAL_SUBTITLE_BYTES,
        )
        .unwrap();
    }

    #[test]
    fn mutable_download_root_subtitles_are_not_part_of_archive_delivery() {
        let fixture = tempfile::tempdir().unwrap();
        let workspace = workspace(fixture.path());
        let source = write(fixture.path(), "download/release.mkv", b"video");
        let outside = write(
            fixture.path(),
            "download/release.eng.srt",
            b"loose subtitle",
        );
        let plan = SceneSubtitlePlan::discover(
            &[video(&source)],
            &[fixture.path().join("download"), workspace],
        )
        .unwrap();
        assert!(plan.is_empty());
        assert_eq!(std::fs::read(outside).unwrap(), b"loose subtitle");
    }

    #[test]
    fn a_workspace_on_a_share_delivers_its_subtitles_with_and_without_file_numbers() {
        use crate::disk::test_support::{ShareCall, TestShare};
        for numbers in [true, false] {
            let share = TestShare::mount();
            share.set_file_numbers(numbers);
            share.put_file("library/Fixture Movie (2000).mkv", b"video");
            let workspace = workspace(&share.path("library"));
            let inside = workspace.strip_prefix(share.root()).unwrap();
            let inside = inside.to_str().unwrap();
            share.put_file(
                &format!("{inside}/out/Fixture.Movie.2000.1080p-GRP.mkv"),
                b"video",
            );
            let subtitle = format!("{inside}/out/Fixture.Movie.2000.1080p-GRP.eng.srt");
            share.put_file(&subtitle, b"subtitle");
            let source = workspace.join("out/Fixture.Movie.2000.1080p-GRP.mkv");

            let plan = SceneSubtitlePlan::discover(&[video(&source)], &[workspace]).unwrap();
            share.reset_calls();
            assert!(
                plan.copy_to(&source, &share.path("library/Fixture Movie (2000).mkv"))
                    .unwrap()
            );
            assert_eq!(
                share
                    .file_bytes("library/Fixture Movie (2000).eng.srt")
                    .unwrap(),
                b"subtitle"
            );
            assert_eq!(share.file_bytes(&subtitle).unwrap(), b"subtitle");
            assert_eq!(share.calls(ShareCall::WriteBytes), 0, "numbers: {numbers}");
        }
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod client_reported_tests {
    use super::*;

    fn write(root: &Path, relative: &str, bytes: &[u8]) -> PathBuf {
        let path = root.join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, bytes).unwrap();
        path
    }

    fn names(directory: &Path) -> Vec<String> {
        let mut names = std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        names.sort();
        names
    }

    #[test]
    fn reported_sidecar_lands_beside_the_imported_video_with_its_language() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let subtitle = write(fixture.path(), "job/Show.S01E01.eng.srt", b"subtitle");
        let destination = write(fixture.path(), "library/Show - S01E01.mkv", b"video");
        let plan = SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            std::slice::from_ref(&subtitle),
            &IoControl::default(),
        )
        .unwrap();
        assert!(
            plan.copy_to_with_control(&media, &destination, &IoControl::default())
                .unwrap()
        );
        assert_eq!(
            std::fs::read(destination.with_file_name("Show - S01E01.eng.srt")).unwrap(),
            b"subtitle"
        );
        assert_eq!(
            names(&fixture.path().join("library")),
            ["Show - S01E01.eng.srt", "Show - S01E01.mkv"],
            "nothing but the subtitle is left beside the video"
        );
        assert_eq!(std::fs::read(&subtitle).unwrap(), b"subtitle");
        assert!(!plan.has_pending_sources(std::iter::once(media.as_path())));
    }

    #[test]
    fn a_reported_sidecar_outside_the_download_is_left_out() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let inside = write(fixture.path(), "job/Subs/Show.S01E01.eng.srt", b"inside");
        let outside = write(fixture.path(), "elsewhere/Show.S01E01.fre.srt", b"outside");
        let climbing = fixture.path().join("job/../elsewhere/Show.S01E01.fre.srt");
        let destination = write(fixture.path(), "library/Episode.mkv", b"video");
        // The download reported as its folder, and as its one file.
        for download in [media.parent().unwrap(), media.as_path()] {
            let plan = SceneSubtitlePlan::discover_client_reported(
                &[(media.clone(), media.clone())],
                Some(download),
                &[inside.clone(), outside.clone(), climbing.clone()],
                &IoControl::default(),
            )
            .unwrap();
            let planned = plan.files.values().flatten().map(|(path, _)| path);
            assert_eq!(planned.collect::<Vec<_>>(), [&inside]);
            assert_eq!(plan.unmapped_files, 0);
            assert!(
                plan.copy_to_with_control(&media, &destination, &IoControl::default())
                    .unwrap()
            );
        }
        assert_eq!(
            names(&fixture.path().join("library")),
            ["Episode.eng.srt", "Episode.mkv"]
        );
        assert_eq!(std::fs::read(outside).unwrap(), b"outside");
    }

    #[cfg(unix)]
    #[test]
    fn a_linked_folder_does_not_bring_a_sidecar_into_the_download() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let outside = write(fixture.path(), "elsewhere/Show.S01E01.eng.srt", b"outside");
        std::os::unix::fs::symlink(outside.parent().unwrap(), fixture.path().join("job/Subs"))
            .unwrap();
        let plan = SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            &[fixture.path().join("job/Subs/Show.S01E01.eng.srt")],
            &IoControl::default(),
        )
        .unwrap();
        assert!(plan.files.is_empty());
        assert_eq!(std::fs::read(outside).unwrap(), b"outside");
    }

    #[test]
    fn only_reported_sidecars_are_read_from_the_download() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let loose = write(fixture.path(), "job/Show.S01E01.fre.srt", b"loose");
        let destination = write(fixture.path(), "library/Episode.mkv", b"video");
        let plan = SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            &[],
            &IoControl::default(),
        )
        .unwrap();
        assert!(
            !plan
                .copy_to_with_control(&media, &destination, &IoControl::default())
                .unwrap()
        );
        assert!(!destination.with_file_name("Episode.fre.srt").exists());
        assert_eq!(std::fs::read(loose).unwrap(), b"loose");
        assert!(!plan.has_pending_sources(std::iter::empty()));
    }

    #[test]
    fn an_existing_different_subtitle_is_kept_and_the_source_preserved() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let subtitle = write(fixture.path(), "job/Show.S01E01.eng.srt", b"new");
        let destination = write(fixture.path(), "library/Episode.mkv", b"video");
        let existing = write(fixture.path(), "library/Episode.eng.srt", b"operator");
        let plan = SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            std::slice::from_ref(&subtitle),
            &IoControl::default(),
        )
        .unwrap();
        assert!(
            plan.copy_to_with_control(&media, &destination, &IoControl::default())
                .is_err()
        );
        assert_eq!(std::fs::read(existing).unwrap(), b"operator");
        assert_eq!(std::fs::read(subtitle).unwrap(), b"new");
        assert_eq!(
            names(&fixture.path().join("library")),
            ["Episode.eng.srt", "Episode.mkv"]
        );
    }

    #[cfg(unix)]
    #[test]
    fn a_reported_symlink_is_refused() {
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "job/Show.S01E01.mkv", b"video");
        let target = write(fixture.path(), "elsewhere/secret.srt", b"secret");
        let link = fixture.path().join("job/Show.S01E01.eng.srt");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(
            SceneSubtitlePlan::discover_client_reported(
                &[(media.clone(), media.clone())],
                media.parent(),
                &[link],
                &IoControl::default(),
            )
            .is_err()
        );
        assert_eq!(std::fs::read(target).unwrap(), b"secret");
    }

    use crate::disk::test_support::{ConnectRefusal, ShareCall, TestShare};

    const JOB: &str = "job/Fixture.Movie.2000.1080p-GRP";
    const LIBRARY: &str = "library/Fixture Movie (2000)";

    fn share_with_movie() -> TestShare {
        let share = TestShare::mount();
        share.put_file(&format!("{JOB}.mkv"), b"video");
        share.put_file(&format!("{JOB}.eng.srt"), b"english");
        share.put_file(&format!("{JOB}.spa.srt"), b"spanish");
        share.put_file(&format!("{LIBRARY}.mkv"), b"video");
        share.put_file("library/keep.srt", b"keep");
        share
    }

    fn deliver(share: &TestShare, languages: &[&str]) -> AppResult<bool> {
        let media = share.path(&format!("{JOB}.mkv"));
        let sidecars: Vec<_> = languages
            .iter()
            .map(|language| share.path(&format!("{JOB}.{language}.srt")))
            .collect();
        let control = IoControl::default();
        SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            &sidecars,
            &control,
        )?
        .copy_to_with_control(&media, &share.path(&format!("{LIBRARY}.mkv")), &control)
    }

    #[test]
    fn sidecars_on_a_share_are_linked_beside_the_library_file() {
        let share = share_with_movie();
        share.reset_calls();
        assert!(deliver(&share, &["eng", "spa"]).unwrap());
        let calls = share.total_calls();

        for call in [
            ShareCall::OpenToRead,
            ShareCall::ReadBytes,
            ShareCall::WriteWhole,
            ShareCall::StartFile,
            ShareCall::WriteBytes,
        ] {
            assert_eq!(share.calls(call), 0, "{call:?}");
        }
        assert_eq!(share.calls(ShareCall::HardLink), 2);
        assert_eq!(share.calls(ShareCall::List), 1);
        assert_eq!(share.calls(ShareCall::FreeSpace), 1);
        for (language, bytes) in [("eng", b"english"), ("spa", b"spanish")] {
            assert_eq!(
                share
                    .file_bytes(&format!("{LIBRARY}.{language}.srt"))
                    .unwrap(),
                bytes
            );
            assert_eq!(share.link_count(&format!("{JOB}.{language}.srt")), Some(2));
        }
        assert_eq!(share.file_bytes("library/keep.srt").unwrap(), b"keep");
        assert_eq!(calls, 10, "round trips for two sidecars");
    }

    #[test]
    fn sidecars_are_copied_where_the_share_makes_no_links() {
        let share = share_with_movie();
        share.set_hard_links(false);
        assert!(deliver(&share, &["eng"]).unwrap());
        assert_eq!(
            share.file_bytes(&format!("{LIBRARY}.eng.srt")).unwrap(),
            b"english"
        );
        assert_eq!(share.link_count(&format!("{JOB}.eng.srt")), Some(1));
        // A second delivery finds the copy and leaves it.
        assert!(deliver(&share, &["eng"]).unwrap());
        let mut names = share.names("library").unwrap();
        names.sort();
        assert_eq!(
            names,
            [
                "Fixture Movie (2000).eng.srt",
                "Fixture Movie (2000).mkv",
                "keep.srt"
            ]
        );
    }

    #[test]
    fn a_reported_sidecar_on_this_machine_is_copied_to_a_share() {
        let share = share_with_movie();
        let fixture = tempfile::tempdir().unwrap();
        let media = write(fixture.path(), "Fixture.Movie.2000.1080p-GRP.mkv", b"video");
        let subtitle = write(
            fixture.path(),
            "Fixture.Movie.2000.1080p-GRP.eng.srt",
            b"subtitle",
        );
        let control = IoControl::default();
        let plan = SceneSubtitlePlan::discover_client_reported(
            &[(media.clone(), media.clone())],
            media.parent(),
            std::slice::from_ref(&subtitle),
            &control,
        )
        .unwrap();
        assert!(
            plan.copy_to_with_control(&media, &share.path(&format!("{LIBRARY}.mkv")), &control)
                .unwrap()
        );
        assert_eq!(
            share.file_bytes(&format!("{LIBRARY}.eng.srt")).unwrap(),
            b"subtitle"
        );
        assert!(subtitle.is_file());
    }

    #[test]
    fn an_existing_subtitle_on_a_share_is_recognised_or_kept() {
        let share = share_with_movie();
        let held = format!("{LIBRARY}.eng.srt");
        share.put_file(&held, b"english");
        assert!(deliver(&share, &["eng"]).unwrap());
        assert_eq!(share.link_count(&held), Some(1), "the held file is kept");

        // The same length, so that only the bytes tell them apart.
        share.put_file(&format!("{LIBRARY}.spa.srt"), b"changed");
        let error = deliver(&share, &["spa"]).unwrap_err();
        assert!(matches!(
            error,
            AppError::ValidationRefused { reason, .. }
                if reason == crate::ImportReason::SceneSubtitleDestinationAlreadyExistsDifferentContents.code()
        ));
        assert_eq!(
            share.file_bytes(&format!("{LIBRARY}.spa.srt")).unwrap(),
            b"changed"
        );
        assert_eq!(
            share.file_bytes(&format!("{JOB}.spa.srt")).unwrap(),
            b"spanish"
        );
    }

    #[test]
    fn an_oversized_sidecar_on_a_share_is_refused_before_it_is_read() {
        let share = share_with_movie();
        share.put_file(
            &format!("{JOB}.ger.srt"),
            &vec![0u8; MAX_SUBTITLE_BYTES as usize + 1],
        );
        share.reset_calls();
        let error = deliver(&share, &["ger"]).unwrap_err();
        assert!(matches!(
            error,
            AppError::ValidationRefused { reason, .. }
                if reason == crate::ImportReason::SceneSubtitleAggregateSizeLimitExceeded.code()
        ));
        assert_eq!(share.calls(ShareCall::OpenToRead), 0);
        assert_eq!(share.calls(ShareCall::ReadBytes), 0);
    }

    #[test]
    fn a_share_that_gives_no_answer_is_not_a_missing_sidecar() {
        let share = share_with_movie();
        let reason_of = |result: AppResult<bool>| match result.unwrap_err() {
            AppError::RepositoryFailed { reason, .. } => reason,
            other => panic!("untyped failure: {other:?}"),
        };
        assert_eq!(
            reason_of(deliver(&share, &["fre"])),
            crate::ImportReason::FileNotFound.code()
        );
        share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
        assert_eq!(
            reason_of(deliver(&share, &["eng"])),
            crate::ImportReason::IoFailed.code()
        );
        assert!(share.file_bytes(&format!("{JOB}.eng.srt")).is_some());
        assert!(share.file_bytes(&format!("{LIBRARY}.eng.srt")).is_none());
    }
}
